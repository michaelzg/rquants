//! Quantity range types.
//!
//! Represents ranges of quantities with operations for containment checking,
//! iteration, and range manipulation.

use crate::core::Quantity;
use crate::core::quantity::from_primary;
use std::cmp::Ordering;
use std::fmt;

/// Error type for quantity range operations.
#[derive(Debug, Clone, PartialEq)]
pub struct QuantityRangeError {
    message: String,
}

impl fmt::Display for QuantityRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for QuantityRangeError {}

/// A range of quantities from a lower bound to an upper bound.
///
/// The range is defined by two quantities of the same type, with the
/// lower bound strictly less than the upper bound.
///
/// # Example
///
/// ```rust
/// use rquants::prelude::*;
/// use rquants::core::quantity_range::QuantityRange;
///
/// let range = QuantityRange::new(
///     Length::meters(0.0),
///     Length::meters(100.0)
/// ).unwrap();
///
/// assert!(range.contains(&Length::meters(50.0)));
/// assert!(!range.contains(&Length::meters(150.0)));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct QuantityRange<Q: Quantity> {
    lower: Q,
    upper: Q,
}

impl<Q: Quantity> QuantityRange<Q> {
    /// Creates a new quantity range.
    ///
    /// Returns an error unless lower < upper. A NaN bound is always an error.
    pub fn new(lower: Q, upper: Q) -> Result<Self, QuantityRangeError> {
        // Anything but `Less` is an error, including `None` from a NaN bound.
        if lower.to_primary().partial_cmp(&upper.to_primary()) != Some(Ordering::Less) {
            return Err(QuantityRangeError {
                message: "QuantityRange upper bound must be strictly greater than the lower bound"
                    .to_string(),
            });
        }
        Ok(Self { lower, upper })
    }

    /// Creates a new quantity range without checking bounds.
    ///
    /// # Invariants
    ///
    /// Caller must ensure lower < upper.
    pub fn new_unchecked(lower: Q, upper: Q) -> Self {
        debug_assert!(
            lower < upper,
            "QuantityRange::new_unchecked requires lower < upper"
        );
        Self { lower, upper }
    }

    /// Returns the lower bound of the range.
    pub fn lower(&self) -> Q {
        self.lower
    }

    /// Returns the upper bound of the range.
    pub fn upper(&self) -> Q {
        self.upper
    }

    /// Returns the size of the range (upper - lower) as a quantity.
    pub fn size(&self) -> Q {
        from_primary(
            self.upper.to_primary() - self.lower.to_primary(),
            self.lower.unit(),
        )
    }

    /// Returns true if the quantity is contained within this range.
    ///
    /// This check is exclusive of the upper limit: lower <= q < upper.
    pub fn contains(&self, q: &Q) -> bool {
        let v = q.to_primary();
        v >= self.lower.to_primary() && v < self.upper.to_primary()
    }

    /// Returns true if the quantity is included within this range.
    ///
    /// This check is inclusive of both limits: lower <= q <= upper.
    pub fn includes(&self, q: &Q) -> bool {
        let v = q.to_primary();
        v >= self.lower.to_primary() && v <= self.upper.to_primary()
    }

    /// Returns true if `that` range is completely contained within `this` range.
    ///
    /// Uses exclusive upper bound semantics.
    pub fn contains_range(&self, that: &QuantityRange<Q>) -> bool {
        self.overlaps(that) && self.includes_range(that)
    }

    /// Returns true if `that` range is completely included in `this` range.
    ///
    /// Uses inclusive semantics.
    pub fn includes_range(&self, that: &QuantityRange<Q>) -> bool {
        self.includes(&that.lower) && self.includes(&that.upper)
    }

    /// Returns true if `that` range overlaps with `this` range.
    pub fn overlaps(&self, that: &QuantityRange<Q>) -> bool {
        that.lower.to_primary() < self.upper.to_primary()
            && that.upper.to_primary() > self.lower.to_primary()
    }

    /// Moves each bound by an amount in the primary unit, keeping its unit.
    ///
    /// Returns None unless the result has lower < upper. That compares the
    /// bounds as stored, after the unit conversion, so rounding can't produce
    /// an empty range. NaN fails the comparison too.
    fn move_bounds(&self, lower_by: f64, upper_by: f64) -> Option<Self> {
        Self::new(
            from_primary(self.lower.to_primary() + lower_by, self.lower.unit()),
            from_primary(self.upper.to_primary() + upper_by, self.upper.unit()),
        )
        .ok()
    }

    /// Moves the lower bound down and the upper bound up by an amount in the
    /// primary unit.
    fn widen(&self, amount: f64) -> Option<Self> {
        if amount == f64::NEG_INFINITY {
            // Always empties the range. Returning here also avoids computing
            // `inf - inf`, which is NaN, for an infinite bound.
            return None;
        }
        self.move_bounds(-amount, amount)
    }

    /// Increments both bounds by the given quantity.
    ///
    /// Returns None if the result would not have lower < upper. That happens
    /// when the amount is so large that both bounds round to the same value,
    /// or when it is infinite or NaN.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    /// use rquants::core::quantity_range::QuantityRange;
    ///
    /// let range = QuantityRange::new(Length::meters(0.0), Length::meters(1.0)).unwrap();
    ///
    /// let shifted = range.shift(Length::meters(5.0)).unwrap();
    /// assert_eq!(shifted.to_tuple(), (Length::meters(5.0), Length::meters(6.0)));
    ///
    /// // Near 1e17, `f64` values are 16 apart, so both bounds would be equal.
    /// assert!(range.shift(Length::meters(1e17)).is_none());
    /// ```
    pub fn shift(&self, amount: Q) -> Option<Self> {
        let amount = amount.to_primary();
        if amount.is_infinite() {
            // Always empties the range; see `widen`.
            return None;
        }
        self.move_bounds(amount, amount)
    }

    /// Increments both bounds by the range size.
    ///
    /// Returns None in the same cases as [`shift`](Self::shift), so always
    /// for an infinite range.
    pub fn increment(&self) -> Option<Self> {
        self.shift(self.size())
    }

    /// Decrements both bounds by the range size.
    ///
    /// Returns None in the same cases as [`shift`](Self::shift), so always
    /// for an infinite range.
    pub fn decrement(&self) -> Option<Self> {
        self.shift(self.size().negate())
    }

    /// Expands the range by the given amount on both sides.
    ///
    /// A negative amount contracts the range. Returns None if the result
    /// would not have lower < upper.
    pub fn expand(&self, amount: Q) -> Option<Self> {
        self.widen(amount.to_primary())
    }

    /// Contracts the range by the given amount on both sides.
    ///
    /// A negative amount expands the range. Returns None if the result would
    /// not have lower < upper.
    pub fn contract(&self, amount: Q) -> Option<Self> {
        self.widen(-amount.to_primary())
    }

    /// Divides the range into n equal parts.
    ///
    /// The parts are contiguous and cover exactly this range.
    ///
    /// Returns None if there is no such division: when n is 0, when the range
    /// is infinite and n is more than 1, or when the range is too narrow for
    /// every part to have lower < upper after rounding.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    /// use rquants::core::quantity_range::QuantityRange;
    ///
    /// let range = QuantityRange::new(Length::meters(0.0), Length::meters(100.0)).unwrap();
    ///
    /// let quarters = range.divide(4).unwrap();
    /// assert_eq!(quarters.len(), 4);
    /// assert_eq!(quarters[1].to_tuple(), (Length::meters(25.0), Length::meters(50.0)));
    ///
    /// assert!(range.divide(0).is_none());
    /// ```
    pub fn divide(&self, n: usize) -> Option<Vec<QuantityRange<Q>>> {
        let lower = self.lower.to_primary();
        let upper = self.upper.to_primary();
        if n == 0 || (n > 1 && (lower.is_infinite() || upper.is_infinite())) {
            return None;
        }
        let mut step_size = (upper - lower) / n as f64;
        if step_size.is_infinite() {
            // `upper - lower` overflowed; this form doesn't, for n > 1.
            step_size = upper / n as f64 - lower / n as f64;
        }
        // Each boundary is shared by the parts on either side of it, so the
        // parts are contiguous, and the outer boundaries are the original
        // bounds, so together they cover exactly this range. `new` rejects
        // the division if rounding made a part empty or inverted.
        let mut start = self.lower;
        (1..=n)
            .map(|i| {
                let end = if i == n {
                    self.upper
                } else {
                    let offset = step_size * i as f64;
                    let boundary = if offset.is_finite() {
                        lower + offset
                    } else {
                        // The size of a range can be up to twice `f64::MAX`,
                        // so compute at half scale, where it can't overflow.
                        2.0 * (lower / 2.0 + step_size / 2.0 * i as f64)
                    };
                    from_primary(boundary, self.lower.unit())
                };
                let part = Self::new(start, end).ok();
                start = end;
                part
            })
            .collect()
    }

    /// Returns the range boundaries as a tuple.
    pub fn to_tuple(&self) -> (Q, Q) {
        (self.lower, self.upper)
    }
}

impl<Q: Quantity> fmt::Display for QuantityRange<Q> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}, {})", self.lower, self.upper)
    }
}

impl<Q: Quantity> PartialEq for QuantityRange<Q> {
    fn eq(&self, other: &Self) -> bool {
        self.lower.to_primary() == other.lower.to_primary()
            && self.upper.to_primary() == other.upper.to_primary()
    }
}
