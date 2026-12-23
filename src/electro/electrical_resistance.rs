//! Electrical resistance quantity and units.
crate::quantity! {
    /// A quantity of electrical resistance.
    ///
    /// Electrical resistance is a measure of the opposition to current flow in an electrical circuit.
    /// R = V / I (Ohm's law)
    ///
    /// # Relationships
    ///
    /// - Resistance × Current = Potential (V = IR)
    /// - Resistance = 1 / Conductance
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let resistance = ElectricalResistance::ohms(100.0);
    /// let current = ElectricCurrent::amperes(0.5);
    ///
    /// // Voltage = Resistance × Current
    /// let voltage = resistance * current;
    /// assert!((voltage.to_volts() - 50.0).abs() < 1e-10);
    /// ```
    pub quantity ElectricalResistance {
        unit: ElectricalResistanceUnit;
        dimension: ElectricalResistanceDimension;
        conversions: ElectricalResistanceConversions;
        name: "ElectricalResistance";
        primary: Ohms;
        si: Ohms;

        units {
            /// Ohms (Ω) - SI unit
            Ohms {
                symbol: "Ω",
                factor: 1.0,
                ctor: ohms,
                to: to_ohms,
                si: true
            },
            /// Milliohms (mΩ)
            Milliohms {
                symbol: "mΩ",
                factor: 1e-3,
                ctor: milliohms,
                to: to_milliohms,
                si: true
            },
            /// Kilohms (kΩ)
            Kilohms {
                symbol: "kΩ",
                factor: 1e3,
                ctor: kilohms,
                to: to_kilohms,
                si: true
            },
            /// Megohms (MΩ)
            Megohms {
                symbol: "MΩ",
                factor: 1e6,
                ctor: megohms,
                to: to_megohms,
                si: true
            }
        }
    }
}
