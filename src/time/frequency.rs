//! Frequency quantity and units.

use crate::systems::metric::{GIGA, KILO, MEGA, TERA};

crate::quantity! {
    /// A quantity of frequency.
    ///
    /// Frequency represents the number of cycles or occurrences per unit time.
    /// The SI unit is Hertz (Hz), which is cycles per second.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let f1 = Frequency::hertz(1000.0);
    /// let f2 = Frequency::kilohertz(1.0);
    ///
    /// // These represent the same frequency
    /// assert!((f1.to(FrequencyUnit::Hertz) - f2.to(FrequencyUnit::Hertz)).abs() < 1e-10);
    /// ```
    pub quantity Frequency {
        unit: FrequencyUnit;
        dimension: FrequencyDimension;
        conversions: FrequencyConversions;
        name: "Frequency";
        primary: Hertz;
        si: Hertz;

        units {
            /// Hertz (Hz) - cycles per second, SI unit
            Hertz {
                symbol: "Hz",
                factor: 1.0,
                ctor: hertz,
                to: to_hertz,
                si: true
            },
            /// Kilohertz (kHz) - 10^3 Hz
            Kilohertz {
                symbol: "kHz",
                factor: KILO,
                ctor: kilohertz,
                to: to_kilohertz,
                si: true
            },
            /// Megahertz (MHz) - 10^6 Hz
            Megahertz {
                symbol: "MHz",
                factor: MEGA,
                ctor: megahertz,
                to: to_megahertz,
                si: true
            },
            /// Gigahertz (GHz) - 10^9 Hz
            Gigahertz {
                symbol: "GHz",
                factor: GIGA,
                ctor: gigahertz,
                to: to_gigahertz,
                si: true
            },
            /// Terahertz (THz) - 10^12 Hz
            Terahertz {
                symbol: "THz",
                factor: TERA,
                ctor: terahertz,
                to: to_terahertz,
                si: true
            },
            /// Revolutions per minute (rpm)
            RevolutionsPerMinute {
                symbol: "rpm",
                factor: 1.0 / 60.0,
                ctor: rpm,
                to: to_rpm,
                si: false
            }
        }
    }
}

impl Frequency {
    /// Returns the period (1 / frequency) in seconds.
    pub fn period_seconds(&self) -> f64 {
        1.0 / self.to_hertz()
    }
}
