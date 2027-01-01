//! Dimension trait for quantity metadata and parsing.

use super::error::QuantityParseError;
use super::quantity::Quantity;
use super::unit::UnitOfMeasure;

/// Trait for dimension metadata and factory operations.
///
/// A dimension represents a type of physical quantity (e.g., Length, Mass, Time).
/// It provides metadata about the dimension and methods for parsing quantities
/// from strings.
///
/// # Example
///
/// ```rust
/// use rquants::space::{Length, LengthUnit};
/// use rquants::Dimension;
///
/// pub struct LengthDimension;
///
/// impl Dimension for LengthDimension {
///     type Quantity = Length;
///     type Unit = LengthUnit;
///
///     fn name() -> &'static str {
///         "Length"
///     }
///
///     fn primary_unit() -> Self::Unit {
///         LengthUnit::Meters
///     }
///
///     fn si_unit() -> Self::Unit {
///         LengthUnit::Meters
///     }
///
///     fn units() -> &'static [Self::Unit] {
///         &[LengthUnit::Meters, LengthUnit::Kilometers, LengthUnit::Feet]
///     }
/// }
/// ```
pub trait Dimension {
    /// The quantity type for this dimension.
    type Quantity: Quantity<Unit = Self::Unit>;

    /// The unit type for this dimension.
    type Unit: UnitOfMeasure + 'static;

    /// Returns the name of this dimension (e.g., "Length", "Mass").
    fn name() -> &'static str;

    /// Returns the primary (reference) unit for this dimension.
    ///
    /// The primary unit has a conversion factor of 1.0.
    fn primary_unit() -> Self::Unit;

    /// Returns the SI unit for this dimension.
    ///
    /// For base SI dimensions, this is typically the same as the primary unit.
    fn si_unit() -> Self::Unit;

    /// Returns all available units for this dimension.
    fn units() -> &'static [Self::Unit];

    /// Attempts to find a unit by its symbol.
    ///
    /// The micro sign `µ` (U+00B5), which the unit symbols use, and the Greek
    /// letter `μ` (U+03BC) look the same, so either one matches the other.
    fn unit_by_symbol(symbol: &str) -> Option<Self::Unit> {
        let unify_micro = |c| if c == '\u{3bc}' { '\u{b5}' } else { c };
        Self::units()
            .iter()
            .find(|unit| {
                let unit_symbol = unit.symbol().chars().map(unify_micro);
                unit_symbol.eq(symbol.chars().map(unify_micro))
            })
            .copied()
    }

    /// Parses a string into a quantity.
    ///
    /// The string should be in the format "value unit" (e.g., "10 m", "5.5 kg").
    ///
    /// # Errors
    ///
    /// Returns a `QuantityParseError` if the string cannot be parsed.
    fn parse(s: &str) -> Result<Self::Quantity, QuantityParseError> {
        let s = s.trim();
        let (value, unit) = parse_value_and_unit(s, Self::name())?;
        match (value.parse(), Self::unit_by_symbol(unit)) {
            (Ok(value), Some(unit)) => Ok(Self::Quantity::new(value, unit)),
            _ => Err(QuantityParseError::new(Self::name(), s)),
        }
    }
}

/// Splits a string such as `"10m"` or `"-10.5 m"` into its number and its
/// trimmed unit.
pub(crate) fn parse_value_and_unit<'a>(
    s: &'a str,
    dimension: &str,
) -> Result<(&'a str, &'a str), QuantityParseError> {
    let s = s.trim_start();
    let (value, unit) = s.split_at(numeric_prefix_len(s.as_bytes()));
    let unit = unit.trim();
    if value.is_empty() || unit.is_empty() {
        return Err(QuantityParseError::new(dimension, s));
    }
    Ok((value, unit))
}

/// Returns the length of the longest prefix of `bytes` that looks like an `f64`
/// literal, or 0 if there is none.
///
/// Follows the grammar `f64::from_str` accepts: an optional sign, then either
/// `inf`, `infinity` or `nan` (any case), or digits with an optional fraction
/// and an optional exponent. An `e`/`E` only counts as an exponent when
/// digits follow it, so in `"10eV"` the number is `"10"` and the unit is
/// `"eV"`. The prefix is all ASCII, so the result is a char boundary.
pub(crate) fn numeric_prefix_len(bytes: &[u8]) -> usize {
    let mut i = 0;
    if matches!(bytes.first(), Some(b'+' | b'-')) {
        i += 1;
    }

    for word in ["infinity", "inf", "nan"] {
        let word = word.as_bytes();
        if bytes
            .get(i..i + word.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(word))
        {
            return i + word.len();
        }
    }

    let skip_digits = |mut i: usize| {
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    };

    let int_end = skip_digits(i);
    let mut mantissa_digits = int_end - i;
    i = int_end;
    if bytes.get(i) == Some(&b'.') {
        let frac_end = skip_digits(i + 1);
        mantissa_digits += frac_end - (i + 1);
        i = frac_end;
    }
    if mantissa_digits == 0 {
        return 0;
    }

    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(bytes.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        let exp_end = skip_digits(j);
        if exp_end > j {
            i = exp_end;
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exhaustive over every string of up to 5 characters from an alphabet
    /// of float-literal characters: the scanner takes the whole string
    /// exactly when `f64::from_str` accepts it.
    #[test]
    fn test_numeric_prefix_matches_f64_grammar() {
        const ALPHABET: &[u8] = b"01.eE+-infaNIty";
        let mut candidates = vec![String::new()];
        let mut frontier = vec![String::new()];
        for _ in 0..5 {
            frontier = frontier
                .iter()
                .flat_map(|prefix| {
                    ALPHABET.iter().map(move |&c| {
                        let mut next = prefix.clone();
                        next.push(c as char);
                        next
                    })
                })
                .collect();
            candidates.extend(frontier.iter().cloned());
        }
        candidates.extend(
            [
                "infinity",
                "-Infinity",
                "+INFINITY",
                "infinit",
                "1e+10",
                "-1.5e-7",
                "12345.678",
            ]
            .map(String::from),
        );

        for candidate in &candidates {
            let whole = numeric_prefix_len(candidate.as_bytes()) == candidate.len()
                && !candidate.is_empty();
            assert_eq!(
                whole,
                candidate.parse::<f64>().is_ok(),
                "scanner and f64::from_str disagree on {candidate:?}"
            );
        }
    }
}
