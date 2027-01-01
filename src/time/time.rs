//! Time quantity and units.

use crate::systems::metric::{MICRO, MILLI, NANO};

/// Time conversion constants.
pub mod constants {
    /// Nanoseconds per second.
    pub const NANOSECONDS_PER_SECOND: f64 = 1.0e9;
    /// Microseconds per second.
    pub const MICROSECONDS_PER_SECOND: f64 = 1.0e6;
    /// Milliseconds per second.
    pub const MILLISECONDS_PER_SECOND: f64 = 1.0e3;
    /// Seconds per minute.
    pub const SECONDS_PER_MINUTE: f64 = 60.0;
    /// Seconds per hour.
    pub const SECONDS_PER_HOUR: f64 = 3600.0;
    /// Seconds per day.
    pub const SECONDS_PER_DAY: f64 = 86400.0;
    /// Minutes per hour.
    pub const MINUTES_PER_HOUR: f64 = 60.0;
    /// Hours per day.
    pub const HOURS_PER_DAY: f64 = 24.0;
}

use constants::*;

crate::quantity! {
    /// A quantity of time.
    ///
    /// Time is one of the seven SI base quantities, with the second as its SI base unit.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let t1 = Time::seconds(60.0);
    /// let t2 = Time::minutes(1.0);
    ///
    /// // These represent the same duration
    /// assert!((t1.to(TimeUnit::Seconds) - t2.to(TimeUnit::Seconds)).abs() < 1e-10);
    ///
    /// // Arithmetic operations
    /// let t3 = t1 + t2;
    /// assert_eq!(t3.to(TimeUnit::Seconds), 120.0);
    /// ```
    pub quantity Time {
        unit: TimeUnit;
        dimension: TimeDimension;
        conversions: TimeConversions;
        name: "Time";
        primary: Seconds;
        si: Seconds;

        units {
            /// Nanoseconds (ns) - 10^-9 seconds
            Nanoseconds {
                symbol: "ns",
                factor: NANO,
                ctor: nanoseconds,
                to: to_nanoseconds,
                si: true
            },
            /// Microseconds (µs) - 10^-6 seconds
            Microseconds {
                symbol: "µs",
                factor: MICRO,
                ctor: microseconds,
                to: to_microseconds,
                si: true
            },
            /// Milliseconds (ms) - 10^-3 seconds
            Milliseconds {
                symbol: "ms",
                factor: MILLI,
                ctor: milliseconds,
                to: to_milliseconds,
                si: true
            },
            /// Seconds (s) - SI base unit
            Seconds {
                symbol: "s",
                factor: 1.0,
                ctor: seconds,
                to: to_seconds,
                si: true
            },
            /// Minutes (min) - 60 seconds
            Minutes {
                symbol: "min",
                factor: SECONDS_PER_MINUTE,
                ctor: minutes,
                to: to_minutes,
                si: false
            },
            /// Hours (h) - 3600 seconds
            Hours {
                symbol: "h",
                factor: SECONDS_PER_HOUR,
                ctor: hours,
                to: to_hours,
                si: false
            },
            /// Days (d) - 86400 seconds
            Days {
                symbol: "d",
                factor: SECONDS_PER_DAY,
                ctor: days,
                to: to_days,
                si: false
            }
        }
    }
}

impl Time {
    /// Returns the value in whole milliseconds, truncated toward zero.
    ///
    /// Values outside the range of `i64` give `i64::MIN` or `i64::MAX`, and NaN
    /// gives 0.
    pub fn millis(&self) -> i64 {
        self.to_milliseconds() as i64
    }
}
