//! Momentum quantity and units.

use super::velocity::Velocity;
use crate::mass::Mass;

// Conversion factors to kg·m/s
const LB_TO_KG: f64 = 0.45359237;
const FT_TO_M: f64 = 0.3048;

crate::quantity! {
    /// A quantity of momentum (mass in motion).
    ///
    /// Momentum is the product of mass and velocity.
    /// p = m * v
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let mass = Mass::kilograms(10.0);
    /// let velocity = Velocity::meters_per_second(5.0);
    ///
    /// // Momentum = Mass * Velocity
    /// let momentum = mass * velocity;
    /// assert!((momentum.to_kilogram_meters_per_second() - 50.0).abs() < 1e-10);
    /// ```
    pub quantity Momentum {
        unit: MomentumUnit;
        dimension: MomentumDimension;
        conversions: MomentumConversions;
        name: "Momentum";
        primary: KilogramMetersPerSecond;
        si: KilogramMetersPerSecond;

        units {
            /// Kilogram-meters per second (kg·m/s) - SI unit
            KilogramMetersPerSecond {
                symbol: "kg·m/s",
                factor: 1.0,
                ctor: kilogram_meters_per_second,
                to: to_kilogram_meters_per_second,
                si: true
            },
            /// Newton-seconds (N·s) - equivalent to kg·m/s
            NewtonSeconds {
                symbol: "N·s",
                factor: 1.0,
                ctor: newton_seconds,
                to: to_newton_seconds,
                si: true
            },
            /// Pound-feet per second (lb·ft/s)
            PoundFeetPerSecond {
                symbol: "lb·ft/s",
                factor: LB_TO_KG * FT_TO_M,
                ctor: pound_feet_per_second,
                to: to_pound_feet_per_second,
                si: false
            }
        }
    }
}

impl Momentum {
    /// Creates a Momentum from mass and velocity (p = mv).
    pub fn from_mass_and_velocity(mass: Mass, velocity: Velocity) -> Self {
        mass * velocity
    }
}
