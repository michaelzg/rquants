//! Concrete counterexamples for the bugs the Kani harnesses in
//! `src/verification.rs` found (see `VERIFICATION.md`). They keep the fixes
//! covered by `cargo test`, which runs everywhere Kani doesn't.

use rquants::core::quantity_range::QuantityRange;
use rquants::energy::Energy;
use rquants::market::{Currency, CurrencyExchangeRate};
use rquants::prelude::*;
use rquants::{Quantity, UnitOfMeasure};

fn identical<Q: Quantity>(a: Q, b: Q) -> bool {
    a.value().to_bits() == b.value().to_bits() && a.unit() == b.unit()
}

/// Bug 1: NaN bounds were accepted.
#[test]
fn range_new_rejects_nan_bounds() {
    let nan = Length::meters(f64::NAN);
    let one = Length::meters(1.0);
    assert!(QuantityRange::new(nan, one).is_err());
    assert!(QuantityRange::new(one, nan).is_err());
    assert!(QuantityRange::new(nan, nan).is_err());
}

/// Bug 2: divide's outer bounds drifted from the range's bounds, and
/// infinite ranges produced NaN parts.
#[test]
fn range_divide_covers_exactly_the_range() {
    for i in 0..1000 {
        let lower = i as f64 * 0.37 + 0.013;
        let upper = lower + 1.0 + i as f64 * 0.011;
        let range = QuantityRange::new(Length::feet(lower), Length::inches(upper * 12.0)).unwrap();
        for n in 1..8 {
            let parts = range.divide(n).unwrap();
            assert_eq!(parts.len(), n);
            assert!(identical(parts[0].lower(), range.lower()));
            assert!(identical(parts[n - 1].upper(), range.upper()));
            for pair in parts.windows(2) {
                assert!(identical(pair[0].upper(), pair[1].lower()));
            }
        }
    }

    let infinite = QuantityRange::new(
        Length::meters(f64::NEG_INFINITY),
        Length::meters(f64::INFINITY),
    )
    .unwrap();
    assert!(infinite.divide(3).is_none());
    assert_eq!(infinite.divide(1).unwrap(), [infinite]);

    let wide = QuantityRange::new(Length::meters(-f64::MAX), Length::meters(f64::MAX)).unwrap();
    let halves = wide.divide(2).unwrap();
    assert_eq!(halves[0].upper().to_meters(), 0.0);
}

/// Bug 9: these operations returned empty or inverted ranges.
#[test]
fn range_operations_reject_empty_and_inverted_results() {
    let range =
        |lower, upper| QuantityRange::new(Length::meters(lower), Length::meters(upper)).unwrap();

    // Expanding by a negative amount returned `[6 m, 4 m)`.
    assert!(range(0.0, 10.0).expand(Length::meters(-6.0)).is_none());
    assert_eq!(
        range(0.0, 10.0).expand(Length::meters(-2.0)),
        Some(range(2.0, 8.0))
    );

    // Both bounds round to 1e17.
    let unit = range(0.0, 1.0);
    for amount in [1e17, -1e17, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert!(unit.shift(Length::meters(amount)).is_none(), "{amount}");
    }

    // An infinite range has an infinite size to move by.
    let from_zero = range(0.0, f64::INFINITY);
    assert!(from_zero.increment().is_none());
    assert!(from_zero.decrement().is_none());
    assert_eq!(
        from_zero.shift(Length::meters(1.0)),
        Some(range(1.0, f64::INFINITY))
    );

    // No `f64` lies between the bounds, so there's no valid middle.
    assert!(range(1.0, 1.0_f64.next_up()).divide(2).is_none());
    assert!(range(0.0, 5e-324).divide(2).is_none());
    assert!(unit.divide(0).is_none());
}

/// `step * i` overflowed for the later boundaries of a range wider than
/// `f64::MAX`, which left the last parts empty.
#[test]
fn range_divide_handles_ranges_wider_than_f64_max() {
    let wide = QuantityRange::new(Length::meters(-f64::MAX), Length::meters(f64::MAX)).unwrap();
    for n in 1..=9 {
        let parts = wide.divide(n).unwrap();
        assert_eq!(parts.len(), n);
        for part in parts {
            // Dividing first keeps the width finite.
            let width = part.upper().to_meters() / 2.0 - part.lower().to_meters() / 2.0;
            let expected = f64::MAX / n as f64;
            assert!((width / expected - 1.0).abs() < 1e-12, "{n}: {part}");
        }
    }
}

/// Bug 9: contract with a NaN amount returned a NaN range.
#[test]
fn range_contract_rejects_nan_amount() {
    let range = QuantityRange::new(Length::meters(0.0), Length::meters(10.0)).unwrap();
    assert!(range.contract(Length::meters(f64::NAN)).is_none());
}

/// Kani's NaN checks: contracting an infinite range by an infinite amount
/// computed `inf - inf`. The result was already rejected; these pin the
/// behavior now that the NaN is never computed.
#[test]
fn range_contract_by_infinite_amounts() {
    let infinite = QuantityRange::new(
        Length::meters(f64::NEG_INFINITY),
        Length::meters(f64::INFINITY),
    )
    .unwrap();
    assert!(infinite.contract(Length::meters(f64::INFINITY)).is_none());

    let finite = QuantityRange::new(Length::meters(0.0), Length::meters(10.0)).unwrap();
    assert!(finite.contract(Length::meters(f64::INFINITY)).is_none());
    let expanded = finite.contract(Length::meters(f64::NEG_INFINITY)).unwrap();
    assert_eq!(expanded.lower().value(), f64::NEG_INFINITY);
    assert_eq!(expanded.upper().value(), f64::INFINITY);
}

/// Bug 3: max/min converted the winner to self's unit, which rounds.
#[test]
fn max_min_return_an_input_unchanged() {
    let feet = Length::feet(4.1);
    let just_above = Length::meters(f64::from_bits(feet.to_primary().to_bits() + 1));
    assert!(identical(feet.max(just_above), just_above));
    assert!(identical(just_above.min(feet), feet));
    assert!(feet.max(just_above) >= just_above);

    // Converting 2e300 m to nanometers would overflow.
    let huge = Length::meters(2e300);
    assert!(identical(Length::nanometers(1.0).max(huge), huge));
}

/// Bug 4: conversions overflowed in the primary unit.
#[test]
fn conversion_does_not_overflow_through_primary() {
    let au = Length::kilometers(1e308).to(LengthUnit::AstronomicalUnits);
    assert!(au.is_finite());
    let expected = 1e308 * (1000.0 / LengthUnit::AstronomicalUnits.conversion_factor());
    assert!((au - expected).abs() <= expected * 1e-15);

    // 1e-300 eV is about 1.6e-319 J, a subnormal with only a few significant
    // bits, but the result in MeV is a normal number and keeps full precision.
    let mev = Energy::electron_volts(1e-300).to(EnergyUnit::MegaElectronVolts);
    assert!((mev - 1e-306).abs() <= 1e-306 * 1e-15, "{mev:e}");
}

/// Ordinary conversions give the same results as before the fix.
#[test]
fn conversion_results_unchanged_in_normal_range() {
    for &unit in LengthUnit::ALL {
        for &target in LengthUnit::ALL {
            for value in [1.0, -3.5, 1000.0, 0.3048, 1e-9, 1e20] {
                let direct = target.convert_from_primary(unit.convert_to_primary(value));
                assert_eq!(unit.convert_to(value, &target).to_bits(), direct.to_bits());
            }
        }
    }
}

/// Bug 5: the inverse of a subnormal rate was infinite.
#[test]
fn exchange_rate_rejects_rates_without_a_valid_inverse() {
    for rate in [1e-310, 5e-324, 1e308, f64::MAX] {
        assert!(CurrencyExchangeRate::try_new(Currency::USD, Currency::EUR, rate).is_err());
    }
    for rate in [f64::MIN_POSITIVE, 1e-300, 0.85, 1e300] {
        let valid = CurrencyExchangeRate::try_new(Currency::USD, Currency::EUR, rate).unwrap();
        let inverse = valid.inverse();
        assert!(
            CurrencyExchangeRate::try_new(inverse.base(), inverse.counter(), inverse.rate())
                .is_ok()
        );
    }
}

/// Bugs 6 and 7: non-finite values and units starting with `e`/`E` didn't
/// parse. `tests/quantity_properties.rs` checks every unit; these are the
/// original reports.
#[test]
fn parse_accepts_non_finite_and_e_prefixed_units() {
    assert_eq!(
        "inf m".parse::<Length>().unwrap().to_meters(),
        f64::INFINITY
    );
    assert_eq!(
        "-inf m".parse::<Length>().unwrap().to_meters(),
        f64::NEG_INFINITY
    );
    assert!("NaN m".parse::<Length>().unwrap().to_meters().is_nan());

    let ev: Energy = "10eV".parse().unwrap();
    assert_eq!(ev.unit(), EnergyUnit::ElectronVolts);
    assert_eq!(ev.value(), 10.0);
    let kev: Energy = "1e3eV".parse().unwrap();
    assert_eq!(kev.value(), 1000.0);
    assert_eq!(
        "5EB".parse::<Information>().unwrap().unit(),
        InformationUnit::Exabytes
    );
    assert_eq!(
        "3ea".parse::<Dimensionless>().unwrap().unit(),
        DimensionlessUnit::Each
    );
}
