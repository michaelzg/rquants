//! Luminous energy quantity and units.
crate::quantity! {
    /// A quantity of luminous energy.
    ///
    /// Luminous energy represents the time integral of luminous flux.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let energy = LuminousEnergy::lumen_seconds(1000.0);
    /// let time = Time::seconds(10.0);
    ///
    /// // LuminousEnergy / Time = LuminousFlux
    /// let flux = energy / time;
    /// assert!((flux.to_lumens() - 100.0).abs() < 1e-10);
    /// ```
    pub quantity LuminousEnergy {
        unit: LuminousEnergyUnit;
        dimension: LuminousEnergyDimension;
        conversions: LuminousEnergyConversions;
        name: "LuminousEnergy";
        primary: LumenSeconds;
        si: LumenSeconds;

        units {
            /// Lumen-seconds (lm·s) - SI unit
            LumenSeconds {
                symbol: "lm·s",
                factor: 1.0,
                ctor: lumen_seconds,
                to: to_lumen_seconds,
                si: true
            }
        }
    }
}
