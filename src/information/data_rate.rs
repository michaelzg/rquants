//! DataRate quantity and units.

// Conversion factors relative to BytesPerSecond
const BITS_PER_BYTE: f64 = 8.0;

crate::quantity! {
    /// A quantity of data rate.
    ///
    /// DataRate represents the rate of information transfer.
    /// DataRate = Information / Time
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let rate = DataRate::megabits_per_second(100.0);
    /// let time = Time::seconds(10.0);
    ///
    /// // Information = DataRate * Time
    /// let info = rate * time;
    /// assert!((info.to_megabits() - 1000.0).abs() < 1e-10);
    /// ```
    pub quantity DataRate {
        unit: DataRateUnit;
        dimension: DataRateDimension;
        conversions: DataRateConversions;
        name: "DataRate";
        primary: BytesPerSecond;
        si: BytesPerSecond;

        units {
            /// Bytes per second (B/s) - primary unit
            BytesPerSecond {
                symbol: "B/s",
                factor: 1.0,
                ctor: bytes_per_second,
                to: to_bytes_per_second,
                si: true
            },
            /// Bits per second (bps)
            BitsPerSecond {
                symbol: "bps",
                factor: 1.0 / BITS_PER_BYTE,
                ctor: bits_per_second,
                to: to_bits_per_second,
                si: false
            },
            /// Kilobytes per second (KB/s)
            KilobytesPerSecond {
                symbol: "KB/s",
                factor: 1e3,
                ctor: kilobytes_per_second,
                to: to_kilobytes_per_second,
                si: true
            },
            /// Megabytes per second (MB/s)
            MegabytesPerSecond {
                symbol: "MB/s",
                factor: 1e6,
                ctor: megabytes_per_second,
                to: to_megabytes_per_second,
                si: true
            },
            /// Gigabytes per second (GB/s)
            GigabytesPerSecond {
                symbol: "GB/s",
                factor: 1e9,
                ctor: gigabytes_per_second,
                to: to_gigabytes_per_second,
                si: true
            },
            /// Kilobits per second (Kbps)
            KilobitsPerSecond {
                symbol: "Kbps",
                factor: 1e3 / BITS_PER_BYTE,
                ctor: kilobits_per_second,
                to: to_kilobits_per_second,
                si: false
            },
            /// Megabits per second (Mbps)
            MegabitsPerSecond {
                symbol: "Mbps",
                factor: 1e6 / BITS_PER_BYTE,
                ctor: megabits_per_second,
                to: to_megabits_per_second,
                si: false
            },
            /// Gigabits per second (Gbps)
            GigabitsPerSecond {
                symbol: "Gbps",
                factor: 1e9 / BITS_PER_BYTE,
                ctor: gigabits_per_second,
                to: to_gigabits_per_second,
                si: false
            }
        }
    }
}
