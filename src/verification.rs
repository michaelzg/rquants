//! Kani proof harnesses.
//!
//! Each harness checks a property for every value of its inputs, including
//! NaN, ±infinity, ±0, subnormals and every unit, not a random sample of
//! them. Run them with `cargo kani`. See `VERIFICATION.md` for what each one
//! covers and the bugs they found.

use crate::core::dimension::parse_value_and_unit;
use crate::core::quantity_range::QuantityRange;
use crate::core::{Dimension, Quantity, UnitOfMeasure};
use crate::market::{Currency, CurrencyExchangeRate};
use crate::space::Length;
use crate::thermal::{Temperature, TemperatureScale};

fn any_unit<D: Dimension>() -> D::Unit {
    let units = D::units();
    let index: usize = kani::any();
    kani::assume(index < units.len());
    units[index]
}

fn any_quantity<D: Dimension>() -> D::Quantity {
    D::Quantity::new(kani::any(), any_unit::<D>())
}

fn any_length() -> Length {
    any_quantity::<crate::space::length::LengthDimension>()
}

fn any_temperature_scale() -> TemperatureScale {
    let index: usize = kani::any();
    kani::assume(index < TemperatureScale::ALL.len());
    TemperatureScale::ALL[index]
}

fn any_currency() -> Currency {
    let index: usize = kani::any();
    kani::assume(index < Currency::ALL.len());
    Currency::ALL[index]
}

/// Same value bits and same unit: stricter than `==`, which compares in the
/// primary unit and treats `-0.0` and `0.0` as equal.
fn identical<Q: Quantity>(a: Q, b: Q) -> bool {
    a.value().to_bits() == b.value().to_bits() && a.unit() == b.unit()
}

// QuantityRange

/// `new` returns `Ok` only when `lower < upper`, the documented invariant.
/// Found bug: NaN bounds were accepted.
#[kani::proof]
fn range_new_enforces_invariant() {
    let lower = any_length();
    let upper = any_length();
    if let Ok(range) = QuantityRange::new(lower, upper) {
        assert!(range.lower().to_primary() < range.upper().to_primary());
    }
}

/// `contract` returns `Some` only for a range that still satisfies the
/// invariant, after the bounds are converted back to their units.
/// Found bug: a NaN amount returned `Some` with NaN bounds.
#[kani::proof]
fn range_contract_preserves_invariant() {
    let Ok(range) = QuantityRange::new(any_length(), any_length()) else {
        return;
    };
    if let Some(contracted) = range.contract(any_length()) {
        assert!(contracted.lower().to_primary() < contracted.upper().to_primary());
    }
}

/// `divide(n)` partitions the range: it returns `n` contiguous, ordered parts
/// whose outer bounds are exactly the original bounds, and no NaN bounds.
/// Found bug: the endpoints could miss the original bounds by an ulp, and
/// infinite ranges produced NaN parts.
#[kani::proof]
#[kani::unwind(5)]
fn range_divide_partitions_exactly() {
    let Ok(range) = QuantityRange::new(any_length(), any_length()) else {
        return;
    };
    let n: usize = kani::any();
    kani::assume(n >= 1 && n <= 3);

    let parts = range.divide(n);

    assert_eq!(parts.len(), n);
    assert!(identical(parts[0].lower(), range.lower()));
    assert!(identical(parts[n - 1].upper(), range.upper()));
    for i in 0..n {
        let part = parts[i];
        assert!(!part.lower().to_primary().is_nan());
        assert!(!part.upper().to_primary().is_nan());
        assert!(part.lower().to_primary() <= part.upper().to_primary());
        if i + 1 < n {
            assert!(identical(part.upper(), parts[i + 1].lower()));
        }
    }
}

// Generic quantity behavior, checked for a few dimensions whose conversion
// factors span a wide range: length (1e-10 to 3e16), energy (1.6e-19 for
// electron volts) and information (powers of two and ten).

/// `max` and `min` return one of their inputs, unchanged, and order it
/// correctly against both inputs.
/// Found bug: they converted the result to `self`'s unit, which rounds, so
/// `a.max(b)` could be less than `b`, or overflow to infinity.
fn check_max_min<D: Dimension>() {
    let a = any_quantity::<D>();
    let b = any_quantity::<D>();
    let max = a.max(b);
    let min = a.min(b);

    assert!(identical(max, a) || identical(max, b));
    assert!(identical(min, a) || identical(min, b));

    if !a.value().is_nan() && !b.value().is_nan() {
        assert!(!(max < a) && !(max < b));
        assert!(!(min > a) && !(min > b));
    }
}

/// A conversion whose true result is comfortably inside the `f64` range
/// never comes back infinite.
/// Found bug: conversions went through the primary unit and overflowed
/// there, e.g. `1e308 km` to astronomical units returned `inf`.
fn check_conversion_no_spurious_overflow<D: Dimension>() {
    let value: f64 = kani::any();
    kani::assume(value.is_finite());
    let source = any_unit::<D>();
    let target = any_unit::<D>();

    let estimate = value * (source.conversion_factor() / target.conversion_factor());
    kani::assume(estimate.abs() < f64::MAX / 4.0);

    assert!(source.convert_to(value, &target).is_finite());
}

/// Converting to another unit never reorders two values, as long as both
/// results are normal numbers. (In the subnormal range, results are rounded
/// twice and can tie differently.)
fn check_conversion_is_monotone<D: Dimension>() {
    let a: f64 = kani::any();
    let b: f64 = kani::any();
    kani::assume(a <= b);
    let source = any_unit::<D>();
    let target = any_unit::<D>();

    let converted_a = source.convert_to(a, &target);
    let converted_b = source.convert_to(b, &target);
    kani::assume(converted_a.is_normal() && converted_b.is_normal());

    assert!(converted_a <= converted_b);
}

macro_rules! dimension_harnesses {
    ($($dimension:ty => $max_min:ident, $overflow:ident, $monotone:ident;)+) => {
        $(
            #[kani::proof]
            fn $max_min() {
                check_max_min::<$dimension>();
            }

            #[kani::proof]
            fn $overflow() {
                check_conversion_no_spurious_overflow::<$dimension>();
            }

            #[kani::proof]
            fn $monotone() {
                check_conversion_is_monotone::<$dimension>();
            }
        )+
    };
}

dimension_harnesses! {
    crate::space::length::LengthDimension =>
        length_max_min_return_an_input,
        length_conversion_no_spurious_overflow,
        length_conversion_is_monotone;
    crate::energy::energy::EnergyDimension =>
        energy_max_min_return_an_input,
        energy_conversion_no_spurious_overflow,
        energy_conversion_is_monotone;
    crate::information::information::InformationDimension =>
        information_max_min_return_an_input,
        information_conversion_no_spurious_overflow,
        information_conversion_is_monotone;
}

// Temperature

/// Converting between temperature scales never reorders two temperatures.
/// Guards the scale parameters: a wrong sign or a negative ratio would fail.
#[kani::proof]
fn temperature_conversion_is_monotone() {
    let a: f64 = kani::any();
    let b: f64 = kani::any();
    kani::assume(a <= b);
    let source = any_temperature_scale();
    let target = any_temperature_scale();

    let converted_a = Temperature::new(a, source).to_scale(target);
    let converted_b = Temperature::new(b, source).to_scale(target);

    assert!(converted_a <= converted_b);
}

// Market

/// The inverse of any valid exchange rate is itself valid.
/// Found bug: `try_new` accepted subnormal rates such as `1e-310`, whose
/// inverse is infinite.
#[kani::proof]
fn exchange_rate_inverse_is_valid() {
    let base = any_currency();
    let counter = any_currency();
    let Ok(rate) = CurrencyExchangeRate::try_new(base, counter, kani::any()) else {
        return;
    };
    let inverse = rate.inverse();

    assert!(
        CurrencyExchangeRate::try_new(inverse.base(), inverse.counter(), inverse.rate()).is_ok()
    );
}

// Parsing

/// Splitting any short string into value and unit never panics, and a
/// successful split is well-formed: a non-empty number, then a non-empty,
/// trimmed unit, both taken from the input in order.
///
/// Covers every valid UTF-8 string up to `MAX_LEN` bytes, including
/// multi-byte characters, so it also proves the split is always on a char
/// boundary.
#[kani::proof]
#[kani::unwind(10)]
fn parse_split_never_panics() {
    const MAX_LEN: usize = 6;
    let bytes: [u8; MAX_LEN] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= MAX_LEN);
    let Ok(input) = std::str::from_utf8(&bytes[..len]) else {
        return;
    };

    if let Ok((value, unit)) = parse_value_and_unit(input, "Test") {
        assert!(!value.is_empty());
        assert!(!unit.is_empty());
        assert_eq!(unit, unit.trim());
        let value_start = input.len() - input.trim_start().len();
        assert!(input[value_start..].starts_with(value));
        assert!(input.trim_end().ends_with(unit));
    }
}
