//! Power quantity and units.

use super::energy::BTU_TO_WH;

// Conversion factors relative to Watts
const BTU_PER_HOUR_TO_W: f64 = BTU_TO_WH; // BTU/h to Wh/h
const HORSEPOWER_TO_W: f64 = 745.6998715822702; // Mechanical, 550 ft·lbf/s
const SOLAR_LUMINOSITY_TO_W: f64 = 3.828e26;

crate::quantity! {
    /// A quantity of power.
    ///
    /// Power represents the rate of energy transfer.
    /// P = E / t = dE/dt
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let power = Power::kilowatts(1.0);
    /// let time = Time::hours(2.0);
    ///
    /// // Energy = Power * Time
    /// let energy = power * time;
    /// assert!((energy.to_kilowatt_hours() - 2.0).abs() < 1e-10);
    /// ```
    pub quantity Power {
        unit: PowerUnit;
        dimension: PowerDimension;
        conversions: PowerConversions;
        name: "Power";
        primary: Watts;
        si: Watts;

        units {
            /// Watts (W) - SI unit
            Watts {
                symbol: "W",
                factor: 1.0,
                ctor: watts,
                to: to_watts,
                si: true
            },
            /// Milliwatts (mW)
            Milliwatts {
                symbol: "mW",
                factor: 1e-3,
                ctor: milliwatts,
                to: to_milliwatts,
                si: true
            },
            /// Kilowatts (kW)
            Kilowatts {
                symbol: "kW",
                factor: 1e3,
                ctor: kilowatts,
                to: to_kilowatts,
                si: true
            },
            /// Megawatts (MW)
            Megawatts {
                symbol: "MW",
                factor: 1e6,
                ctor: megawatts,
                to: to_megawatts,
                si: true
            },
            /// Gigawatts (GW)
            Gigawatts {
                symbol: "GW",
                factor: 1e9,
                ctor: gigawatts,
                to: to_gigawatts,
                si: true
            },
            /// BTU per hour
            BtusPerHour {
                symbol: "BTU/h",
                factor: BTU_PER_HOUR_TO_W,
                ctor: btus_per_hour,
                to: to_btus_per_hour,
                si: false
            },
            /// Ergs per second
            ErgsPerSecond {
                symbol: "erg/s",
                factor: 1e-7,
                ctor: ergs_per_second,
                to: to_ergs_per_second,
                si: false
            },
            /// Horsepower (mechanical)
            Horsepower {
                symbol: "hp",
                factor: HORSEPOWER_TO_W,
                ctor: horsepower,
                to: to_horsepower,
                si: false
            },
            /// Solar luminosities
            SolarLuminosities {
                symbol: "L☉",
                factor: SOLAR_LUMINOSITY_TO_W,
                ctor: solar_luminosities,
                to: to_solar_luminosities,
                si: false
            }
        }
    }
}
