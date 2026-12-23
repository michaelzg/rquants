//! Electric charge quantity and units.
crate::quantity! {
    /// A quantity of electric charge.
    ///
    /// Electric charge is a fundamental property of matter that causes it to experience
    /// a force when placed in an electromagnetic field.
    /// Q = I × t (charge = current × time)
    ///
    /// # Relationships
    ///
    /// - Charge / Time = Current (I = Q/t)
    /// - Charge / Capacitance = Potential (V = Q/C)
    /// - Charge × Potential = Energy (E = QV)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let charge = ElectricCharge::coulombs(10.0);
    /// let time = Time::seconds(2.0);
    ///
    /// // Current = Charge / Time
    /// let current = charge / time;
    /// assert!((current.to_amperes() - 5.0).abs() < 1e-10);
    /// ```
    pub quantity ElectricCharge {
        unit: ElectricChargeUnit;
        dimension: ElectricChargeDimension;
        conversions: ElectricChargeConversions;
        name: "ElectricCharge";
        primary: Coulombs;
        si: Coulombs;

        units {
            /// Coulombs (C) - SI unit
            Coulombs {
                symbol: "C",
                factor: 1.0,
                ctor: coulombs,
                to: to_coulombs,
                si: true
            },
            /// Milliampere-hours (mAh)
            Milliamperehours {
                symbol: "mAh",
                factor: 3.6,
                ctor: milliamperehours,
                to: to_milliamperehours,
                si: false
            },
            /// Ampere-hours (Ah)
            Amperehours {
                symbol: "Ah",
                factor: 3600.0,
                ctor: amperehours,
                to: to_amperehours,
                si: false
            }
        }
    }
}
