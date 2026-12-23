//! Luminous intensity quantity and units.
crate::quantity! {
    /// A quantity of luminous intensity.
    ///
    /// Luminous intensity represents the luminous flux emitted per unit solid angle
    /// in a particular direction.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let intensity = LuminousIntensity::candelas(100.0);
    /// let solid_angle = SolidAngle::steradians(2.0);
    ///
    /// // LuminousIntensity * SolidAngle = LuminousFlux
    /// let flux = intensity * solid_angle;
    /// assert!((flux.to_lumens() - 200.0).abs() < 1e-10);
    /// ```
    pub quantity LuminousIntensity {
        unit: LuminousIntensityUnit;
        dimension: LuminousIntensityDimension;
        conversions: LuminousIntensityConversions;
        name: "LuminousIntensity";
        primary: Candelas;
        si: Candelas;

        units {
            /// Candelas (cd) - SI unit
            Candelas {
                symbol: "cd",
                factor: 1.0,
                ctor: candelas,
                to: to_candelas,
                si: true
            }
        }
    }
}
