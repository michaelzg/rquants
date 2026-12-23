//! Radiant intensity quantity and units.
crate::quantity! {
    /// A quantity of radiant intensity.
    ///
    /// Radiant intensity represents power per unit solid angle.
    /// SI unit: W/sr
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let ri = RadiantIntensity::watts_per_steradian(100.0);
    /// let angle = SolidAngle::steradians(2.0);
    ///
    /// // RadiantIntensity * SolidAngle = Power
    /// let power = ri * angle;
    /// assert_eq!(power.to_watts(), 200.0);
    /// ```
    pub quantity RadiantIntensity {
        unit: RadiantIntensityUnit;
        dimension: RadiantIntensityDimension;
        conversions: RadiantIntensityConversions;
        name: "RadiantIntensity";
        primary: WattsPerSteradian;
        si: WattsPerSteradian;

        units {
            /// Watts per steradian (W/sr) - SI unit
            WattsPerSteradian {
                symbol: "W/sr",
                factor: 1.0,
                ctor: watts_per_steradian,
                to: to_watts_per_steradian,
                si: true
            }
        }
    }
}
