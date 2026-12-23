//! Force quantity and units.

use super::acceleration::Acceleration;
use crate::mass::Mass;

// Conversion factors to Newtons
const STANDARD_GRAVITY: f64 = 9.80665;
const POUND_TO_KG: f64 = 0.45359237;

crate::quantity! {
    /// A quantity of force.
    ///
    /// Force represents a push or pull on an object.
    /// F = m * a (Newton's second law)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let mass = Mass::kilograms(10.0);
    /// let acceleration = Acceleration::meters_per_second_squared(9.8);
    ///
    /// // Force = Mass * Acceleration
    /// let force = mass * acceleration;
    /// assert!((force.to_newtons() - 98.0).abs() < 1e-10);
    /// ```
    pub quantity Force {
        unit: ForceUnit;
        dimension: ForceDimension;
        conversions: ForceConversions;
        name: "Force";
        primary: Newtons;
        si: Newtons;

        units {
            /// Newtons (N) - SI unit
            Newtons {
                symbol: "N",
                factor: 1.0,
                ctor: newtons,
                to: to_newtons,
                si: true
            },
            /// Kilonewtons (kN)
            Kilonewtons {
                symbol: "kN",
                factor: 1000.0,
                ctor: kilonewtons,
                to: to_kilonewtons,
                si: true
            },
            /// Kilogram-force (kgf)
            KilogramForce {
                symbol: "kgf",
                factor: STANDARD_GRAVITY,
                ctor: kilogram_force,
                to: to_kilogram_force,
                si: false
            },
            /// Pound-force (lbf)
            PoundForce {
                symbol: "lbf",
                factor: POUND_TO_KG * STANDARD_GRAVITY,
                ctor: pound_force,
                to: to_pound_force,
                si: false
            },
            /// Dynes (dyn) - CGS unit
            Dynes {
                symbol: "dyn",
                factor: 1e-5,
                ctor: dynes,
                to: to_dynes,
                si: true
            }
        }
    }
}

impl Force {
    /// Creates a Force from mass and acceleration (F = ma).
    pub fn from_mass_and_acceleration(mass: Mass, acceleration: Acceleration) -> Self {
        mass * acceleration
    }
}
