//! Electric current quantity and units.
crate::quantity! {
    /// A quantity of electric current.
    ///
    /// Electric current is the flow of electric charge through a conductor.
    /// I = Q / t (current = charge / time)
    ///
    /// # Relationships
    ///
    /// - Current × Time = Charge (Q = It)
    /// - Current × Resistance = Potential (V = IR, Ohm's law)
    /// - Current × Potential = Power (P = IV)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let current = ElectricCurrent::amperes(2.0);
    /// let resistance = ElectricalResistance::ohms(5.0);
    ///
    /// // Ohm's law: V = IR
    /// let voltage = current * resistance;
    /// assert!((voltage.to_volts() - 10.0).abs() < 1e-10);
    /// ```
    pub quantity ElectricCurrent {
        unit: ElectricCurrentUnit;
        dimension: ElectricCurrentDimension;
        conversions: ElectricCurrentConversions;
        name: "ElectricCurrent";
        primary: Amperes;
        si: Amperes;

        units {
            /// Amperes (A) - SI unit
            Amperes {
                symbol: "A",
                factor: 1.0,
                ctor: amperes,
                to: to_amperes,
                si: true
            },
            /// Milliamperes (mA)
            Milliamperes {
                symbol: "mA",
                factor: 1e-3,
                ctor: milliamperes,
                to: to_milliamperes,
                si: true
            }
        }
    }
}
