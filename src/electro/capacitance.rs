//! Capacitance quantity and units.
crate::quantity! {
    /// A quantity of capacitance.
    ///
    /// Capacitance is the ability of a component or circuit to store electrical charge.
    /// C = Q / V (capacitance = charge / voltage)
    ///
    /// # Relationships
    ///
    /// - Capacitance × Potential = Charge (Q = CV)
    /// - Capacitance = Charge / Potential (C = Q/V)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let capacitance = Capacitance::microfarads(100.0);
    /// let voltage = ElectricPotential::volts(10.0);
    ///
    /// // Charge = Capacitance × Voltage
    /// let charge = capacitance * voltage;
    /// assert!((charge.to_coulombs() - 0.001).abs() < 1e-10);
    /// ```
    pub quantity Capacitance {
        unit: CapacitanceUnit;
        dimension: CapacitanceDimension;
        conversions: CapacitanceConversions;
        name: "Capacitance";
        primary: Farads;
        si: Farads;

        units {
            /// Farads (F) - SI unit
            Farads {
                symbol: "F",
                factor: 1.0,
                ctor: farads,
                to: to_farads,
                si: true
            },
            /// Picofarads (pF)
            Picofarads {
                symbol: "pF",
                factor: 1e-12,
                ctor: picofarads,
                to: to_picofarads,
                si: true
            },
            /// Nanofarads (nF)
            Nanofarads {
                symbol: "nF",
                factor: 1e-9,
                ctor: nanofarads,
                to: to_nanofarads,
                si: true
            },
            /// Microfarads (µF)
            Microfarads {
                symbol: "µF",
                factor: 1e-6,
                ctor: microfarads,
                to: to_microfarads,
                si: true
            },
            /// Millifarads (mF)
            Millifarads {
                symbol: "mF",
                factor: 1e-3,
                ctor: millifarads,
                to: to_millifarads,
                si: true
            }
        }
    }
}
