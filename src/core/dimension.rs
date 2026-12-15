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
    fn unit_by_symbol(symbol: &str) -> Option<Self::Unit> {
        Self::units().iter().find(|u| u.symbol() == symbol).copied()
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

        // Try to find the split between value and unit
        // Handle formats like "10m", "10 m", "10.5 m", "-10.5 m"
        let (value_str, unit_str) = parse_value_and_unit(s, Self::name())?;

        let value: f64 = value_str.parse().map_err(|_| QuantityParseError {
            dimension: Self::name().to_string(),
            input: s.to_string(),
        })?;

        let unit = Self::unit_by_symbol(unit_str.trim()).ok_or_else(|| QuantityParseError {
            dimension: Self::name().to_string(),
            input: s.to_string(),
        })?;

        Ok(Self::Quantity::new(value, unit))
    }
}

/// Helper function to parse a value and unit from a string.
pub(crate) fn parse_value_and_unit<'a>(
    s: &'a str,
    dimension: &str,
) -> Result<(&'a str, &'a str), QuantityParseError> {
    let s = s.trim_start();
    let value_end = numeric_prefix_len(s.as_bytes());

    if value_end == 0 {
        return Err(QuantityParseError {
            dimension: dimension.to_string(),
            input: s.to_string(),
        });
    }

    let (value_str, unit_str) = s.split_at(value_end);
    let unit_str = unit_str.trim();

    if unit_str.is_empty() {
        return Err(QuantityParseError {
            dimension: dimension.to_string(),
            input: s.to_string(),
        });
    }

    Ok((value_str, unit_str))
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

    #[test]
    fn test_parse_value_and_unit() {
        assert_eq!(parse_value_and_unit("10 m", "Test").unwrap(), ("10", "m"));
        assert_eq!(parse_value_and_unit("10m", "Test").unwrap(), ("10", "m"));
        assert_eq!(
            parse_value_and_unit("-10.5 kg", "Test").unwrap(),
            ("-10.5", "kg")
        );
        assert_eq!(
            parse_value_and_unit("1.5e10 m", "Test").unwrap(),
            ("1.5e10", "m")
        );
        assert_eq!(
            parse_value_and_unit("1.5E-10 m", "Test").unwrap(),
            ("1.5E-10", "m")
        );
        assert_eq!(parse_value_and_unit("10µm", "Test").unwrap(), ("10", "µm"));
        assert_eq!(parse_value_and_unit("10eV", "Test").unwrap(), ("10", "eV"));
        assert_eq!(
            parse_value_and_unit("1e3eV", "Test").unwrap(),
            ("1e3", "eV")
        );
        assert_eq!(
            parse_value_and_unit("1e-3 EB", "Test").unwrap(),
            ("1e-3", "EB")
        );
        assert_eq!(parse_value_and_unit(".5 m", "Test").unwrap(), (".5", "m"));
        assert_eq!(parse_value_and_unit("inf m", "Test").unwrap(), ("inf", "m"));
        assert_eq!(
            parse_value_and_unit("-inf m", "Test").unwrap(),
            ("-inf", "m")
        );
        assert_eq!(parse_value_and_unit("NaN m", "Test").unwrap(), ("NaN", "m"));
        assert_eq!(
            parse_value_and_unit("+Infinity m", "Test").unwrap(),
            ("+Infinity", "m")
        );
    }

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

    #[test]
    fn test_parse_value_and_unit_errors() {
        let err = parse_value_and_unit("m", "Length").unwrap_err();
        assert_eq!(err.dimension, "Length");

        assert!(parse_value_and_unit("10", "Length").is_err()); // No unit
        assert!(parse_value_and_unit("", "Length").is_err()); // Empty
        assert!(parse_value_and_unit("- 5 m", "Length").is_err()); // Sign alone
        assert!(parse_value_and_unit(". m", "Length").is_err()); // No digits
        assert!(parse_value_and_unit("inf", "Length").is_err()); // No unit
    }
}
