//! Energy density quantity and units.
crate::quantity! {
    /// A quantity of energy density (energy per unit volume).
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let ed = EnergyDensity::joules_per_cubic_meter(1000.0);
    /// let volume = Volume::cubic_meters(2.0);
    ///
    /// // Energy = EnergyDensity * Volume
    /// let energy = ed * volume;
    /// assert!((energy.to_joules() - 2000.0).abs() < 1e-10);
    /// ```
    pub quantity EnergyDensity {
        unit: EnergyDensityUnit;
        dimension: EnergyDensityDimension;
        conversions: EnergyDensityConversions;
        name: "EnergyDensity";
        primary: JoulesPerCubicMeter;
        si: JoulesPerCubicMeter;

        units {
            /// Joules per cubic meter (J/m³) - SI unit
            JoulesPerCubicMeter {
                symbol: "J/m³",
                factor: 1.0,
                ctor: joules_per_cubic_meter,
                to: to_joules_per_cubic_meter,
                si: true
            }
        }
    }
}
