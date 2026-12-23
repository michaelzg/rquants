//! Electric potential (voltage) quantity and units.
crate::quantity! {
    /// A quantity of electric potential (voltage).
    ///
    /// Electric potential is the electric potential energy per unit charge.
    /// It represents the work needed to move a unit charge from a reference point
    /// to a specific point in an electric field.
    ///
    /// # Relationships
    ///
    /// - Potential / Current = Resistance (R = V/I, Ohm's law)
    /// - Potential / Resistance = Current (I = V/R)
    /// - Potential × Current = Power (P = VI)
    /// - Potential × Charge = Energy (E = VQ)
    /// - Potential × Time = MagneticFlux (Wb = V·s)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let voltage = ElectricPotential::volts(12.0);
    /// let current = ElectricCurrent::amperes(2.0);
    ///
    /// // Power = Voltage × Current
    /// let power = voltage * current;
    /// assert!((power.to_watts() - 24.0).abs() < 1e-10);
    /// ```
    pub quantity ElectricPotential {
        unit: ElectricPotentialUnit;
        dimension: ElectricPotentialDimension;
        conversions: ElectricPotentialConversions;
        name: "ElectricPotential";
        primary: Volts;
        si: Volts;

        units {
            /// Volts (V) - SI unit
            Volts {
                symbol: "V",
                factor: 1.0,
                ctor: volts,
                to: to_volts,
                si: true
            },
            /// Microvolts (µV)
            Microvolts {
                symbol: "µV",
                factor: 1e-6,
                ctor: microvolts,
                to: to_microvolts,
                si: true
            },
            /// Millivolts (mV)
            Millivolts {
                symbol: "mV",
                factor: 1e-3,
                ctor: millivolts,
                to: to_millivolts,
                si: true
            },
            /// Kilovolts (kV)
            Kilovolts {
                symbol: "kV",
                factor: 1e3,
                ctor: kilovolts,
                to: to_kilovolts,
                si: true
            },
            /// Megavolts (MV)
            Megavolts {
                symbol: "MV",
                factor: 1e6,
                ctor: megavolts,
                to: to_megavolts,
                si: true
            }
        }
    }
}
