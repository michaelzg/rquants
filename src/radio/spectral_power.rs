//! Spectral power quantity and units.
crate::quantity! {
    /// A quantity of spectral power.
    ///
    /// Spectral power represents power per unit wavelength.
    /// SI unit: W/m
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let sp = SpectralPower::watts_per_meter(50.0);
    /// let length = Length::meters(2.0);
    ///
    /// // SpectralPower * Length = Power
    /// let power = sp * length;
    /// assert_eq!(power.to_watts(), 100.0);
    /// ```
    pub quantity SpectralPower {
        unit: SpectralPowerUnit;
        dimension: SpectralPowerDimension;
        conversions: SpectralPowerConversions;
        name: "SpectralPower";
        primary: WattsPerMeter;
        si: WattsPerMeter;

        units {
            /// Watts per meter (W/m) - SI unit
            WattsPerMeter {
                symbol: "W/m",
                factor: 1.0,
                ctor: watts_per_meter,
                to: to_watts_per_meter,
                si: true
            }
        }
    }
}
