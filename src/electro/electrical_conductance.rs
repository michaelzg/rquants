//! Electrical conductance quantity and units.
use super::electrical_resistance::ElectricalResistance;

crate::quantity! {
    /// A quantity of electrical conductance.
    ///
    /// Electrical conductance is the reciprocal of electrical resistance,
    /// representing the ease with which electric current flows through a conductor.
    /// G = 1 / R (conductance = 1 / resistance)
    ///
    /// # Relationships
    ///
    /// - Conductance = 1 / Resistance
    /// - Resistance = 1 / Conductance
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let conductance = ElectricalConductance::siemens(0.01);
    /// let resistance = ElectricalResistance::ohms(100.0);
    ///
    /// // Conductance = 1 / Resistance
    /// assert!((conductance.to_siemens() - 1.0 / resistance.to_ohms()).abs() < 1e-10);
    /// ```
    pub quantity ElectricalConductance {
        unit: ElectricalConductanceUnit;
        dimension: ElectricalConductanceDimension;
        conversions: ElectricalConductanceConversions;
        name: "ElectricalConductance";
        primary: Siemens;
        si: Siemens;

        units {
            /// Siemens (S) - SI unit
            Siemens {
                symbol: "S",
                factor: 1.0,
                ctor: siemens,
                to: to_siemens,
                si: true
            },
            /// Millisiemens (mS)
            Millisiemens {
                symbol: "mS",
                factor: 1e-3,
                ctor: millisiemens,
                to: to_millisiemens,
                si: true
            },
            /// Microsiemens (µS)
            Microsiemens {
                symbol: "µS",
                factor: 1e-6,
                ctor: microsiemens,
                to: to_microsiemens,
                si: true
            }
        }
    }
}

impl ElectricalConductance {
    /// Creates an ElectricalConductance from resistance (G = 1/R).
    pub fn from_resistance(resistance: ElectricalResistance) -> Self {
        Self::siemens(1.0 / resistance.to_ohms())
    }

    /// Converts to resistance (R = 1/G).
    pub fn to_resistance(&self) -> ElectricalResistance {
        ElectricalResistance::ohms(1.0 / self.to_siemens())
    }
}
