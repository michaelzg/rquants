//! Properties of the core building blocks: ranges, ratios, `Dimensionless`,
//! parsing and the prefix tables.

mod support;

use proptest::prelude::*;
use rquants::core::quantity_range::QuantityRange;
use rquants::core::ratio::{LikeQuantityRatio, LikeRatio, QuantityRatio, Rate, Ratio};
use rquants::prelude::*;
use std::error::Error;
use support::dimensions::*;
use support::*;

type LengthRange = QuantityRange<Length>;

fn length() -> impl Strategy<Value = Length> {
    quantity_of::<LengthDimension>(everyday())
}

fn nonzero_length() -> impl Strategy<Value = Length> {
    quantity_of::<LengthDimension>(nonzero())
}

/// A valid range with bounds in any units.
fn range() -> impl Strategy<Value = LengthRange> {
    (length(), length()).prop_filter_map("empty range", |(a, b)| {
        LengthRange::new(a.min(b), a.max(b)).ok()
    })
}

/// Largest magnitude in a range, the scale of its rounding errors.
fn scale(range: &LengthRange) -> f64 {
    let (lower, upper) = range.to_tuple();
    lower.to_primary().abs().max(upper.to_primary().abs())
}

proptest! {
    #![proptest_config(config(512))]

    /// `new` accepts exactly the pairs with `lower < upper`, for every `f64`.
    #[test]
    fn range_new_requires_lower_below_upper(
        lower in quantity_of::<LengthDimension>(any_f64()),
        upper in quantity_of::<LengthDimension>(any_f64()),
    ) {
        match LengthRange::new(lower, upper) {
            Ok(range) => {
                prop_assert!(lower < upper);
                prop_assert!(identical(range.lower(), lower) && identical(range.upper(), upper));
                prop_assert_eq!(range.to_string(), format!("[{lower}, {upper})"));
                prop_assert_eq!(range, LengthRange::new_unchecked(lower, upper));
            }
            Err(error) => {
                prop_assert!(lower.partial_cmp(&upper) != Some(std::cmp::Ordering::Less));
                prop_assert!(error.to_string().contains("strictly greater"));
            }
        }
        prop_assert!(LengthRange::new(lower, lower).is_err());
    }

    /// Membership is half-open for `contains` and closed for `includes`.
    #[test]
    fn range_membership(range in range(), q in length()) {
        let (lower, upper) = range.to_tuple();
        prop_assert!(range.contains(&lower) && !range.contains(&upper));
        prop_assert!(range.includes(&lower) && range.includes(&upper));
        prop_assert_eq!(range.contains(&q), lower <= q && q < upper);
        prop_assert_eq!(range.includes(&q), lower <= q && q <= upper);
    }

    #[test]
    fn range_relations(a in range(), b in range(), q in length()) {
        // One range lies in another exactly when both its ends do.
        let inside = a.lower() <= b.lower() && b.upper() <= a.upper();
        prop_assert_eq!(a.contains_range(&b), inside);
        prop_assert_eq!(a.includes_range(&b), inside);
        prop_assert!(a.contains_range(&a) && a.includes_range(&a) && a.overlaps(&a));

        // Two ranges overlap exactly when they share the larger lower bound.
        let start = a.lower().max(b.lower());
        prop_assert_eq!(a.overlaps(&b), a.contains(&start) && b.contains(&start));
        prop_assert_eq!(a.overlaps(&b), b.overlaps(&a));
        prop_assert!(!(a.contains(&q) && b.contains(&q)) || a.overlaps(&b));
        prop_assert_eq!(a == b, inside && b.contains_range(&a));
    }

    #[test]
    fn range_shift_and_resize(range in range(), amount in length()) {
        let (lower, upper) = (range.lower().to_primary(), range.upper().to_primary());
        let by = amount.to_primary();
        let size = range.size();
        let error = scale(&range).max(by.abs());
        prop_assert_eq!(size.unit(), range.lower().unit());
        prop_assert!(close_at(size.to_primary(), upper - lower, error));

        let width = upper - lower;
        for (result, new_lower, new_upper) in [
            (range.shift(amount), lower + by, upper + by),
            (range.expand(amount), lower - by, upper + by),
            (range.contract(amount), lower + by, upper - by),
            (range.increment(), upper, upper + width),
            (range.decrement(), lower - width, lower),
        ] {
            match result {
                Some(result) => {
                    prop_assert!(result.lower() < result.upper());
                    prop_assert!(close_at(result.lower().to_primary(), new_lower, 3.0 * error));
                    prop_assert!(close_at(result.upper().to_primary(), new_upper, 3.0 * error));
                    prop_assert_eq!(result.lower().unit(), range.lower().unit());
                    prop_assert_eq!(result.upper().unit(), range.upper().unit());
                }
                // Allow for rounding where the result is just barely empty.
                None => prop_assert!(new_upper - new_lower <= 4.0 * error * 1e-12),
            }
        }
    }

    /// Every operation that returns a range returns a valid one, for every
    /// `f64`.
    #[test]
    fn range_operations_keep_lower_below_upper(
        a in quantity_of::<LengthDimension>(any_f64()),
        b in quantity_of::<LengthDimension>(any_f64()),
        amount in quantity_of::<LengthDimension>(any_f64()),
        n in 0..8usize,
    ) {
        if let Ok(range) = LengthRange::new(a, b) {
            let moved = [
                range.shift(amount),
                range.expand(amount),
                range.contract(amount),
                range.increment(),
                range.decrement(),
            ];
            for result in moved.into_iter().flatten().chain(range.divide(n).into_iter().flatten()) {
                prop_assert!(result.lower() < result.upper(), "{range} gave {result}");
            }
        }
    }

    /// `divide` returns contiguous, ordered, nearly equal parts that cover
    /// exactly the range.
    #[test]
    fn range_divide_partitions(range in range(), n in 0..20usize) {
        let step = range.size().to_primary() / n as f64;
        let Some(parts) = range.divide(n) else {
            // No division into 0 parts, or into parts lost to rounding.
            prop_assert!(n == 0 || step <= 4.0 * scale(&range) * 1e-12);
            return Ok(());
        };
        prop_assert_eq!(parts.len(), n);
        prop_assert!(identical(parts[0].lower(), range.lower()));
        prop_assert!(identical(parts[n - 1].upper(), range.upper()));
        for pair in parts.windows(2) {
            prop_assert!(identical(pair[0].upper(), pair[1].lower()));
        }
        for part in &parts {
            prop_assert!(part.lower() < part.upper());
            prop_assert!(close_at(part.size().to_primary(), step, 4.0 * scale(&range)));
        }
    }

    #[test]
    fn ratio_converts_both_ways(
        base in quantity_of::<MassDimension>(nonzero()),
        counter in quantity_of::<VolumeDimension>(nonzero()),
        volume in quantity_of::<VolumeDimension>(everyday()),
    ) {
        let ratio = QuantityRatio::new(base, counter);
        prop_assert!(identical(ratio.base(), base) && identical(ratio.counter(), counter));

        let mass = ratio.convert_to_base(volume);
        prop_assert_eq!(mass.unit(), base.unit());
        prop_assert!(close(
            mass.to_primary() * counter.to_primary(),
            volume.to_primary() * base.to_primary()
        ));
        let back = ratio.convert_to_counter(mass);
        prop_assert_eq!(back.unit(), counter.unit());
        prop_assert!(close(back.to_primary(), volume.to_primary()));

        let inverse = ratio.inverse();
        prop_assert!(identical(inverse.convert_to_counter(volume), mass));
        prop_assert!(identical(inverse.convert_to_base(mass), back));

        let rate = Rate::new(base, counter);
        prop_assert!(identical(rate.numerator(), base));
        prop_assert!(identical(rate.denominator(), counter));
        prop_assert!(close(rate.value(), base.to_primary() / counter.to_primary()));
        prop_assert!(identical(rate.times(volume), mass));
    }

    #[test]
    fn like_ratio(base in nonzero_length(), counter in nonzero_length(), q in length()) {
        let ratio = LikeQuantityRatio::new(base, counter);
        let inverse = ratio.inverse();
        prop_assert!(close(ratio.ratio(), base / counter));
        prop_assert!(close(ratio.ratio() * ratio.inverse_ratio(), 1.0));
        prop_assert_eq!(inverse.ratio(), ratio.inverse_ratio());
        prop_assert!(close(ratio.convert_to_base(q) / base, q / counter));
        prop_assert!(identical(inverse.convert_to_counter(q), ratio.convert_to_base(q)));
    }

    #[test]
    fn dimensionless_acts_like_a_number(
        a in quantity_of::<DimensionlessDimension>(everyday()),
        b in quantity_of::<DimensionlessDimension>(everyday()),
        x in everyday(),
    ) {
        prop_assert_eq!(f64::from(a), a.to_each());
        prop_assert!(identical(a * b, Dimensionless::each(a.to_each() * b.to_each())));
        prop_assert!(identical(a + x, a + Dimensionless::each(x)));
        prop_assert!(identical(a - x, a - Dimensionless::each(x)));
        prop_assert!(identical(Dimensionless::hundred(x), Dimensionless::each(x * 1e2)));
        prop_assert!(identical(Dimensionless::thousand(x), Dimensionless::each(x * 1e3)));
        prop_assert!(identical(Dimensionless::million(x), Dimensionless::each(x * 1e6)));
    }

    /// Parsing never panics, and a rejected input is reported back.
    #[test]
    fn parsing_arbitrary_text_never_panics(text in "\\PC{0,12}|[-+0-9.eEinfaN]{0,6} ?\\PC{0,4}") {
        if let Err(error) = text.parse::<Length>() {
            prop_assert_eq!(&error, &QuantityParseError::new("Length", text.trim()));
            prop_assert_eq!(
                error.to_string(),
                format!("Unable to parse Length: '{}'", text.trim())
            );
            let wrapped = QuantityError::from(error.clone());
            prop_assert_eq!(wrapped.source().unwrap().to_string(), error.to_string());
        }
    }

    /// Any spelling `f64` accepts is accepted before a unit.
    #[test]
    fn parsing_accepts_every_number_format(
        value in any_f64(),
        unit in unit::<EnergyDimension>(),
        space in " {0,3}",
    ) {
        for number in [format!("{value}"), format!("{value:e}"), format!("{value:E}")] {
            let parsed: Energy = format!("{number}{space}{unit}").parse().unwrap();
            prop_assert!(identical(parsed, Energy::new(value, unit)));
        }
    }
}

#[test]
fn parsing_rejects_malformed_text() {
    for text in [
        "",
        "m",
        "10",
        "inf",
        "- 5 m",
        ". m",
        "10 parsecs?",
        "10 M",
        "1,5 m",
    ] {
        assert!(text.parse::<Length>().is_err(), "{text:?}");
    }
}

/// The micro sign (U+00B5) and the Greek letter mu (U+03BC) look the same.
/// Both parse, and the metric prefix is the one in the unit symbols.
#[test]
fn micro_sign_and_greek_mu_are_interchangeable() {
    for micro in ["\u{b5}", "\u{3bc}"] {
        assert_eq!(
            format!("3 {micro}m").parse::<Length>(),
            Ok(Length::micrometers(3.0))
        );
        assert_eq!(
            format!("3{micro}s").parse::<Time>(),
            Ok(Time::microseconds(3.0))
        );
    }
    assert!("3 \u{3bc}".parse::<Length>().is_err());

    let prefix = metric_symbol(-6).unwrap();
    assert_eq!(LengthUnit::Micrometers.symbol(), format!("{prefix}m"));
}

/// The prefix functions agree with the named constants.
#[test]
fn prefix_tables() {
    let metric = [
        (-30, QUECTO, "q"),
        (-27, RONTO, "r"),
        (-24, YOCTO, "y"),
        (-21, ZEPTO, "z"),
        (-18, ATTO, "a"),
        (-15, FEMTO, "f"),
        (-12, PICO, "p"),
        (-9, NANO, "n"),
        (-6, MICRO, "µ"),
        (-3, MILLI, "m"),
        (-2, CENTI, "c"),
        (-1, DECI, "d"),
        (1, DECA, "da"),
        (2, HECTO, "h"),
        (3, KILO, "k"),
        (6, MEGA, "M"),
        (9, GIGA, "G"),
        (12, TERA, "T"),
        (15, PETA, "P"),
        (18, EXA, "E"),
        (21, ZETTA, "Z"),
        (24, YOTTA, "Y"),
        (27, RONNA, "R"),
        (30, QUETTA, "Q"),
    ];
    for exponent in -40..=40 {
        let entry = metric.iter().find(|entry| entry.0 == exponent);
        assert_eq!(metric_symbol(exponent), entry.map(|entry| entry.2));
        let exact: f64 = format!("1e{exponent}").parse().unwrap();
        assert!(close(metric_prefix(exponent), exact));
        if let Some(&(_, constant, _)) = entry {
            assert_eq!(constant, exact);
            assert_eq!(metric_prefix(exponent), exact, "metric_prefix({exponent})");
        }
    }

    let binary = [
        (KIBI, "Ki"),
        (MEBI, "Mi"),
        (GIBI, "Gi"),
        (TEBI, "Ti"),
        (PEBI, "Pi"),
        (EXBI, "Ei"),
        (ZEBI, "Zi"),
        (YOBI, "Yi"),
    ];
    assert_eq!((binary_prefix(0), binary_symbol(0)), (1.0, None));
    for (power, (constant, symbol)) in (1..).zip(binary) {
        assert_eq!(binary_symbol(power), Some(symbol));
        assert_eq!(binary_prefix(power), constant);
        assert_eq!(constant, 2f64.powi(10 * power as i32));
    }
    assert_eq!(binary_symbol(9), None);
    // Powers above `i32::MAX` used to wrap to negative ones.
    assert_eq!(binary_prefix(u32::MAX), f64::INFINITY);
}
