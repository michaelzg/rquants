//! Spectral irradiance quantity and units.
crate::quantity! {
    /// A quantity of spectral irradiance.
    ///
    /// Spectral irradiance represents power per unit area per unit wavelength.
    /// SI unit: W/m³
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let si = SpectralIrradiance::watts_per_cubic_meter(100.0);
    /// assert_eq!(si.to_watts_per_cubic_meter(), 100.0);
    /// ```
    pub quantity SpectralIrradiance {
        unit: SpectralIrradianceUnit;
        dimension: SpectralIrradianceDimension;
        conversions: SpectralIrradianceConversions;
        name: "SpectralIrradiance";
        primary: WattsPerCubicMeter;
        si: WattsPerCubicMeter;

        units {
            /// Watts per cubic meter (W/m³) - SI unit
            WattsPerCubicMeter {
                symbol: "W/m³",
                factor: 1.0,
                ctor: watts_per_cubic_meter,
                to: to_watts_per_cubic_meter,
                si: true
            }
        }
    }
}
