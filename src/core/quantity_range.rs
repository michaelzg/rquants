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
    /// The result can be empty or inverted.
    fn move_bounds(&self, lower_by: f64, upper_by: f64) -> Self {
        Self {
            lower: from_primary(self.lower.to_primary() + lower_by, self.lower.unit()),
            upper: from_primary(self.upper.to_primary() + upper_by, self.upper.unit()),
        }
    }

    /// Increments both bounds by the given quantity.
    pub fn shift(&self, amount: Q) -> Self {
        let amount = amount.to_primary();
        self.move_bounds(amount, amount)
    }

    /// Increments both bounds by the range size.
    pub fn increment(&self) -> Self {
        self.shift(self.size())
    }

    /// Decrements both bounds by the range size.
    pub fn decrement(&self) -> Self {
        self.shift(self.size().negate())
    }

    /// Expands the range by the given amount on both sides.
    pub fn expand(&self, amount: Q) -> Self {
        let amount = amount.to_primary();
        self.move_bounds(-amount, amount)
    }

    /// Contracts the range by the given amount on both sides.
    ///
    /// Returns None if the contraction would make lower >= upper.
    pub fn contract(&self, amount: Q) -> Option<Self> {
        let amount = amount.to_primary();
        if amount == f64::INFINITY {
            // Always empties the range. Returning here also avoids computing
            // `inf - inf`, which is NaN, for an infinite bound.
            return None;
        }
        let contracted = self.move_bounds(amount, -amount);
        // Check the bounds as stored, after the unit conversion, so that
        // rounding can't produce an empty range. NaN fails this check too.
        (contracted.lower.to_primary() < contracted.upper.to_primary()).then_some(contracted)
    }

    /// Divides the range into n equal parts.
    ///
    /// Returns a Vec of QuantityRanges.
    pub fn divide(&self, n: usize) -> Vec<QuantityRange<Q>> {
        if n == 0 {
            return vec![];
        }
        let lower = self.lower.to_primary();
        let upper = self.upper.to_primary();
        let mut step_size = (upper - lower) / n as f64;
        if !step_size.is_finite() {
            // `upper - lower` overflowed; this form doesn't.
            step_size = upper / n as f64 - lower / n as f64;
        }
        let unit = self.lower.unit();
        // Each boundary is shared by the parts on either side of it, so the
        // parts are contiguous, and the outer boundaries are the original
        // bounds, so together they cover exactly this range. Interior
        // boundaries are clamped so rounding can't take them out of order.
        let mut start = self.lower;
        (1..=n)
            .map(|i| {
                let end = if i == n {
                    self.upper
                } else {
                    // With an infinite lower bound every boundary is -inf;
                    // adding an infinite step to it would give NaN instead.
                    let boundary = if lower == f64::NEG_INFINITY {
                        lower
                    } else {
                        lower + step_size * i as f64
                    };
                    let candidate: Q = from_primary(boundary, unit);
                    let candidate_primary = candidate.to_primary();
                    match candidate_primary.partial_cmp(&start.to_primary()) {
                        None | Some(Ordering::Less) => start,
                        _ if candidate_primary > upper => self.upper,
                        _ => candidate,
                    }
                };
                let part = QuantityRange {
                    lower: start,
                    upper: end,
                };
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
