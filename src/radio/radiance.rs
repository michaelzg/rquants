//! Radiance quantity and units.
crate::quantity! {
    /// A quantity of radiance.
    ///
    /// Radiance represents power per unit solid angle per unit area.
    /// SI unit: W/(sr·m²)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let rad = Radiance::watts_per_steradian_per_square_meter(100.0);
    /// assert_eq!(rad.to_watts_per_steradian_per_square_meter(), 100.0);
    /// ```
    pub quantity Radiance {
        unit: RadianceUnit;
        dimension: RadianceDimension;
        conversions: RadianceConversions;
        name: "Radiance";
        primary: WattsPerSteradianPerSquareMeter;
        si: WattsPerSteradianPerSquareMeter;

        units {
            /// Watts per steradian per square meter (W/(sr·m²)) - SI unit
            WattsPerSteradianPerSquareMeter {
                symbol: "W/(sr·m²)",
                factor: 1.0,
                ctor: watts_per_steradian_per_square_meter,
                to: to_watts_per_steradian_per_square_meter,
                si: true
            }
        }
    }
}
