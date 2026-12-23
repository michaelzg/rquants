//! Acceleration quantity and units.

use super::velocity::Velocity;
use crate::time::Time;

// Conversion factors to m/s²
const MM_PER_M: f64 = 0.001;
const FT_PER_M: f64 = 0.3048;
const MILE_PER_M: f64 = 1609.344;
const SECONDS_PER_HOUR: f64 = 3600.0;
const STANDARD_GRAVITY: f64 = 9.80665;

crate::quantity! {
    /// A quantity of acceleration (rate of change of velocity).
    ///
    /// Acceleration represents change in velocity per unit time.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let a = Acceleration::meters_per_second_squared(9.8);
    /// let time = Time::seconds(2.0);
    ///
    /// // Velocity = Acceleration * Time
    /// let velocity = a * time;
    /// assert!((velocity.to_meters_per_second() - 19.6).abs() < 1e-10);
    /// ```
    pub quantity Acceleration {
        unit: AccelerationUnit;
        dimension: AccelerationDimension;
        conversions: AccelerationConversions;
        name: "Acceleration";
        primary: MetersPerSecondSquared;
        si: MetersPerSecondSquared;

        units {
            /// Meters per second squared (m/s²) - SI unit
            MetersPerSecondSquared {
                symbol: "m/s²",
                factor: 1.0,
                ctor: meters_per_second_squared,
                to: to_meters_per_second_squared,
                si: true
            },
            /// Millimeters per second squared (mm/s²)
            MillimetersPerSecondSquared {
                symbol: "mm/s²",
                factor: MM_PER_M,
                ctor: millimeters_per_second_squared,
                to: to_millimeters_per_second_squared,
                si: true
            },
            /// Feet per second squared (ft/s²)
            FeetPerSecondSquared {
                symbol: "ft/s²",
                factor: FT_PER_M,
                ctor: feet_per_second_squared,
                to: to_feet_per_second_squared,
                si: false
            },
            /// Miles per hour squared (mph²)
            MilesPerHourSquared {
                symbol: "mph²",
                factor: MILE_PER_M / (SECONDS_PER_HOUR * SECONDS_PER_HOUR),
                ctor: miles_per_hour_squared,
                to: to_miles_per_hour_squared,
                si: false
            },
            /// Standard gravity (g) ≈ 9.80665 m/s²
            EarthGravities {
                symbol: "g",
                factor: STANDARD_GRAVITY,
                ctor: earth_gravities,
                to: to_earth_gravities,
                si: false
            }
        }
    }
}

impl Acceleration {
    /// Creates an Acceleration from velocity and time.
    pub fn from_velocity_and_time(velocity: Velocity, time: Time) -> Self {
        velocity / time
    }
}
