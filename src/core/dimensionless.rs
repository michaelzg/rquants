//! Dimensionless quantity and units.
//!
//! Represents quantities with no physical dimension, such as counts,
//! percentages, and ratios between like quantities.

use std::ops::{Add, Mul, Sub};

crate::quantity! {
    /// A dimensionless quantity such as a count, percentage, or ratio.
    ///
    /// Dividing quantities of the same dimension returns a bare `f64` for
    /// ergonomic ratio arithmetic. Use `Dimensionless` when the result should
    /// retain an explicit unit such as percent or dozen.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let percentage = Dimensionless::percent(50.0);
    /// let count = Dimensionless::each(100.0);
    /// let result = count.to_each() * percentage.to_each();
    ///
    /// assert!((result - 50.0).abs() < 1e-10);
    /// ```
    pub quantity Dimensionless {
        /// Units of dimensionless measurement.
        unit: DimensionlessUnit;
        /// Dimension marker for dimensionless quantities.
        dimension: DimensionlessDimension;
        /// Extension trait for creating dimensionless quantities from `f64`.
        conversions: DimensionlessConversions;
        name: "Dimensionless";
        primary: Each;
        si: Each;

        units {
            /// Single units.
            Each {
                symbol: "ea",
                factor: 1.0,
                ctor: each,
                to: to_each,
                si: true
            },
            /// Hundredths.
            Percent {
                symbol: "%",
                factor: 0.01,
                ctor: percent,
                to: to_percent,
                si: false
            },
            /// Groups of 12.
            Dozen {
                symbol: "dz",
                factor: 12.0,
                ctor: dozen,
                to: to_dozen,
                si: false
            },
            /// Groups of 20.
            Score {
                symbol: "score",
                factor: 20.0,
                ctor: score,
                to: to_score,
                si: false
            },
            /// Groups of 144.
            Gross {
                symbol: "gr",
                factor: 144.0,
                ctor: gross,
                to: to_gross,
                si: false
            }
        }
    }
}

impl Dimensionless {
    /// Creates a dimensionless quantity of 100 each.
    pub fn hundred(value: f64) -> Self {
        Self::each(value * 100.0)
    }

    /// Creates a dimensionless quantity of 1,000 each.
    pub fn thousand(value: f64) -> Self {
        Self::each(value * 1_000.0)
    }

    /// Creates a dimensionless quantity of 1,000,000 each.
    pub fn million(value: f64) -> Self {
        Self::each(value * 1_000_000.0)
    }
}

impl Add<f64> for Dimensionless {
    type Output = Dimensionless;

    fn add(self, rhs: f64) -> Self::Output {
        self + Dimensionless::each(rhs)
    }
}

impl Sub<f64> for Dimensionless {
    type Output = Dimensionless;

    fn sub(self, rhs: f64) -> Self::Output {
        self - Dimensionless::each(rhs)
    }
}

impl Mul<Dimensionless> for Dimensionless {
    type Output = Dimensionless;

    fn mul(self, rhs: Dimensionless) -> Self::Output {
        Dimensionless::each(self.to_each() * rhs.to_each())
    }
}

impl From<Dimensionless> for f64 {
    fn from(dimensionless: Dimensionless) -> Self {
        dimensionless.to_each()
    }
}
