//! Luminous exposure quantity and units.
crate::quantity! {
    /// A quantity of luminous exposure.
    ///
    /// Luminous exposure represents the time integral of illuminance.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let exposure = LuminousExposure::lux_seconds(600.0);
    /// let time = Time::seconds(3.0);
    ///
    /// // LuminousExposure / Time = Illuminance
    /// let illuminance = exposure / time;
    /// assert!((illuminance.to_lux() - 200.0).abs() < 1e-10);
    /// ```
    pub quantity LuminousExposure {
        unit: LuminousExposureUnit;
        dimension: LuminousExposureDimension;
        conversions: LuminousExposureConversions;
        name: "LuminousExposure";
        primary: LuxSeconds;
        si: LuxSeconds;

        units {
            /// Lux-seconds (lx·s) - SI unit
            LuxSeconds {
                symbol: "lx·s",
                factor: 1.0,
                ctor: lux_seconds,
                to: to_lux_seconds,
                si: true
            }
        }
    }
}
