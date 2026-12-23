//! Luminous flux quantity and units.
crate::quantity! {
    /// A quantity of luminous flux.
    ///
    /// Luminous flux represents the total amount of visible light emitted by a source,
    /// weighted by the sensitivity of the human eye.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let flux = LuminousFlux::lumens(1000.0);
    /// let area = Area::square_meters(10.0);
    ///
    /// // LuminousFlux / Area = Illuminance
    /// let illuminance = flux / area;
    /// assert!((illuminance.to_lux() - 100.0).abs() < 1e-10);
    /// ```
    pub quantity LuminousFlux {
        unit: LuminousFluxUnit;
        dimension: LuminousFluxDimension;
        conversions: LuminousFluxConversions;
        name: "LuminousFlux";
        primary: Lumens;
        si: Lumens;

        units {
            /// Lumens (lm) - SI unit
            Lumens {
                symbol: "lm",
                factor: 1.0,
                ctor: lumens,
                to: to_lumens,
                si: true
            }
        }
    }
}
