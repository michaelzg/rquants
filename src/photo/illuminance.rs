//! Illuminance quantity and units.
crate::quantity! {
    /// A quantity of illuminance.
    ///
    /// Illuminance represents the luminous flux incident on a surface per unit area.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let illuminance = Illuminance::lux(500.0);
    /// let area = Area::square_meters(4.0);
    ///
    /// // Illuminance * Area = LuminousFlux
    /// let flux = illuminance * area;
    /// assert!((flux.to_lumens() - 2000.0).abs() < 1e-10);
    /// ```
    pub quantity Illuminance {
        unit: IlluminanceUnit;
        dimension: IlluminanceDimension;
        conversions: IlluminanceConversions;
        name: "Illuminance";
        primary: Lux;
        si: Lux;

        units {
            /// Lux (lx) - SI unit (lm/m²)
            Lux {
                symbol: "lx",
                factor: 1.0,
                ctor: lux,
                to: to_lux,
                si: true
            }
        }
    }
}
