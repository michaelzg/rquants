//! Solid angle quantity and units.

use std::f64::consts::PI;

crate::quantity! {
    /// A quantity of solid angle.
    ///
    /// Solid angle represents a two-dimensional angle subtended at a point.
    /// A full sphere subtends 4π steradians.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    /// use std::f64::consts::PI;
    ///
    /// let sa = SolidAngle::spheres(1.0);
    /// assert!((sa.to_steradians() - 4.0 * PI).abs() < 1e-10);
    /// ```
    pub quantity SolidAngle {
        unit: SolidAngleUnit;
        dimension: SolidAngleDimension;
        conversions: SolidAngleConversions;
        name: "SolidAngle";
        primary: Steradians;
        si: Steradians;

        units {
            /// Steradians (sr) - SI unit
            Steradians {
                symbol: "sr",
                factor: 1.0,
                ctor: steradians,
                to: to_steradians,
                si: true
            },
            /// Square degrees
            SquareDegrees {
                symbol: "deg²",
                factor: (PI / 180.0) * (PI / 180.0),
                ctor: square_degrees,
                to: to_square_degrees,
                si: false
            },
            /// Spheres (complete sphere = 4π steradians)
            Spheres {
                symbol: "sphere",
                factor: 4.0 * PI,
                ctor: spheres,
                to: to_spheres,
                si: false
            }
        }
    }
}
