//! Core quantity trait and implementations.

use super::unit::UnitOfMeasure;
use std::cmp::Ordering;
use std::fmt::{Debug, Display};

/// Core trait for all measurable quantities.
///
/// A quantity represents a measurable value with an associated unit of measure.
/// This trait provides the foundational interface for all quantity types in rquants.
///
/// # Type Parameters
///
/// Implementing types should be self-referential (e.g., `Length: Quantity<Unit = LengthUnit>`)
/// to ensure type safety when performing operations.
///
/// # Example
///
/// ```rust
/// use rquants::{Quantity, UnitOfMeasure};
/// use std::fmt;
///
/// #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd)]
/// pub enum LengthUnit {
///     Meters,
/// }
///
/// impl fmt::Display for LengthUnit {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         write!(f, "m")
///     }
/// }
///
/// impl UnitOfMeasure for LengthUnit {
///     fn symbol(&self) -> &'static str {
///         "m"
///     }
///
///     fn conversion_factor(&self) -> f64 {
///         1.0
///     }
/// }
///
/// #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
/// pub struct Length {
///     value: f64,
///     unit: LengthUnit,
/// }
///
/// impl fmt::Display for Length {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         write!(f, "{} {}", self.value, self.unit)
///     }
/// }
///
/// impl Quantity for Length {
///     type Unit = LengthUnit;
///
///     fn new(value: f64, unit: Self::Unit) -> Self {
///         Length { value, unit }
///     }
///
///     fn value(&self) -> f64 {
///         self.value
///     }
///
///     fn unit(&self) -> Self::Unit {
///         self.unit
///     }
/// }
/// ```
pub trait Quantity: Clone + Copy + Debug + Display + PartialEq + PartialOrd {
    /// The unit type associated with this quantity.
    type Unit: UnitOfMeasure;

    /// Creates a new quantity with the given value and unit.
    fn new(value: f64, unit: Self::Unit) -> Self;

    /// Returns the numeric value of this quantity.
    fn value(&self) -> f64;

    /// Returns the unit of this quantity.
    fn unit(&self) -> Self::Unit;

    /// Returns the value converted to the primary unit.
    fn to_primary(&self) -> f64 {
        self.unit().convert_to_primary(self.value())
    }

    /// Converts this quantity to a value in the specified unit.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::space::{Length, LengthUnit};
    /// use rquants::Quantity;
    ///
    /// let length = Length::meters(1000.0);
    /// assert_eq!(length.to(LengthUnit::Kilometers), 1.0);
    /// ```
    fn to(&self, target_unit: Self::Unit) -> f64 {
        if self.unit() == target_unit {
            self.value()
        } else {
            self.unit().convert_to(self.value(), &target_unit)
        }
    }

    /// Returns a new quantity with the same value but expressed in a different unit.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::space::{Length, LengthUnit};
    /// use rquants::Quantity;
    ///
    /// let length = Length::meters(1000.0);
    /// let length_km = length.in_unit(LengthUnit::Kilometers);
    /// assert_eq!(length_km.value(), 1.0);
    /// assert_eq!(length_km.unit(), LengthUnit::Kilometers);
    /// ```
    fn in_unit(&self, target_unit: Self::Unit) -> Self {
        if self.unit() == target_unit {
            *self
        } else {
            Self::new(self.to(target_unit), target_unit)
        }
    }

    /// Returns the negation of this quantity.
    fn negate(&self) -> Self {
        Self::new(-self.value(), self.unit())
    }

    /// Returns the absolute value of this quantity.
    fn abs(&self) -> Self {
        Self::new(self.value().abs(), self.unit())
    }

    /// Returns the smallest integer value greater than or equal to this quantity.
    fn ceil(&self) -> Self {
        Self::new(self.value().ceil(), self.unit())
    }

    /// Returns the largest integer value less than or equal to this quantity.
    fn floor(&self) -> Self {
        Self::new(self.value().floor(), self.unit())
    }

    /// Returns the nearest integer to this quantity.
    fn round(&self) -> Self {
        Self::new(self.value().round(), self.unit())
    }

    /// Applies a function to the underlying value, returning a new quantity.
    fn map<F>(&self, f: F) -> Self
    where
        F: FnOnce(f64) -> f64,
    {
        Self::new(f(self.value()), self.unit())
    }

    /// Compares this quantity to another using a total ordering.
    ///
    /// Quantities are compared by their values in the primary unit. NaN values
    /// are ordered according to [`f64::total_cmp`].
    fn compare(&self, other: &Self) -> Ordering {
        self.to_primary().total_cmp(&other.to_primary())
    }

    /// Returns the maximum of this quantity and another.
    ///
    /// The result is one of the two inputs, unchanged, in its own unit.
    /// Converting it would round, and could make the result smaller than
    /// the input it came from.
    fn max(&self, other: Self) -> Self {
        if self.compare(&other) == Ordering::Greater {
            *self
        } else {
            other
        }
    }

    /// Returns the minimum of this quantity and another.
    ///
    /// The result is one of the two inputs, unchanged, in its own unit.
    fn min(&self, other: Self) -> Self {
        if self.compare(&other) == Ordering::Less {
            *self
        } else {
            other
        }
    }

    /// Returns a tuple of (value, symbol).
    fn to_tuple(&self) -> (f64, &'static str) {
        (self.value(), self.unit().symbol())
    }

    /// Returns a tuple of (value, symbol) in the specified unit.
    fn to_tuple_in(&self, unit: Self::Unit) -> (f64, &'static str) {
        (self.to(unit), unit.symbol())
    }
}

/// Creates a quantity in `unit` from a value in the primary unit.
pub(crate) fn from_primary<Q: Quantity>(value: f64, unit: Q::Unit) -> Q {
    Q::new(unit.convert_from_primary(value), unit)
}

/// Trait for approximate equality comparisons.
///
/// This is useful when comparing quantities that may have small floating-point errors.
pub trait ApproxEq<Rhs = Self> {
    /// The type used for tolerance.
    type Tolerance;

    /// Returns true if self and other are approximately equal within the given tolerance.
    fn approx_eq(&self, other: &Rhs, tolerance: &Self::Tolerance) -> bool;

    /// Returns true if self and other are approximately equal within 1e-10.
    fn approx_eq_default(&self, other: &Rhs) -> bool;
}

impl<Q: Quantity> ApproxEq for Q {
    type Tolerance = Q;

    fn approx_eq(&self, other: &Q, tolerance: &Q) -> bool {
        let diff = (self.to_primary() - other.to_primary()).abs();
        diff <= tolerance.to_primary().abs()
    }

    fn approx_eq_default(&self, other: &Q) -> bool {
        let diff = (self.to_primary() - other.to_primary()).abs();
        diff <= 1e-10
    }
}
