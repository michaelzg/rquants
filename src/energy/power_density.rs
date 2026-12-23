//! Power density quantity and units.
crate::quantity! {
    /// A quantity of power density (power per unit volume).
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let pd = PowerDensity::watts_per_cubic_meter(500.0);
    /// let volume = Volume::cubic_meters(2.0);
    ///
    /// // Power = PowerDensity * Volume
    /// let power = pd * volume;
    /// assert!((power.to_watts() - 1000.0).abs() < 1e-10);
    /// ```
    pub quantity PowerDensity {
        unit: PowerDensityUnit;
        dimension: PowerDensityDimension;
        conversions: PowerDensityConversions;
        name: "PowerDensity";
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
