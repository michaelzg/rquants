//! Power ramp quantity and units.

crate::quantity! {
    /// A quantity of power ramp (rate of power change).
    ///
    /// Power ramp represents how fast power changes over time.
    /// dP/dt = PowerRamp
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let ramp = PowerRamp::kilowatts_per_hour(100.0);
    /// let time = Time::hours(2.0);
    ///
    /// // Power change = PowerRamp * Time
    /// let power_change = ramp * time;
    /// assert!((power_change.to_kilowatts() - 200.0).abs() < 1e-10);
    /// ```
    pub quantity PowerRamp {
        unit: PowerRampUnit;
        dimension: PowerRampDimension;
        conversions: PowerRampConversions;
        name: "PowerRamp";
        primary: WattsPerHour;
        si: WattsPerHour;

        units {
            /// Watts per hour (W/h) - primary unit
            WattsPerHour {
                symbol: "W/h",
                factor: 1.0,
                ctor: watts_per_hour,
                to: to_watts_per_hour,
                si: false
            },
            /// Watts per minute (W/min)
            WattsPerMinute {
                symbol: "W/min",
                factor: 60.0,
                ctor: watts_per_minute,
                to: to_watts_per_minute,
                si: false
            },
            /// Kilowatts per hour (kW/h)
            KilowattsPerHour {
                symbol: "kW/h",
                factor: 1e3,
                ctor: kilowatts_per_hour,
                to: to_kilowatts_per_hour,
                si: false
            },
            /// Kilowatts per minute (kW/min)
            KilowattsPerMinute {
                symbol: "kW/min",
                factor: 1e3 * 60.0,
                ctor: kilowatts_per_minute,
                to: to_kilowatts_per_minute,
                si: false
            },
            /// Megawatts per hour (MW/h)
            MegawattsPerHour {
                symbol: "MW/h",
                factor: 1e6,
                ctor: megawatts_per_hour,
                to: to_megawatts_per_hour,
                si: false
            },
            /// Gigawatts per hour (GW/h)
            GigawattsPerHour {
                symbol: "GW/h",
                factor: 1e9,
                ctor: gigawatts_per_hour,
                to: to_gigawatts_per_hour,
                si: false
            }
        }
    }
}
