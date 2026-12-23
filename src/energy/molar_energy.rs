//! Molar energy quantity and units.

crate::quantity! {
    /// A quantity of molar energy (energy per chemical amount).
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let me = MolarEnergy::joules_per_mole(500.0);
    /// let amount = ChemicalAmount::moles(2.0);
    ///
    /// // Energy = MolarEnergy * ChemicalAmount
    /// let energy = me * amount;
    /// assert!((energy.to_joules() - 1000.0).abs() < 1e-10);
    /// ```
    pub quantity MolarEnergy {
        unit: MolarEnergyUnit;
        dimension: MolarEnergyDimension;
        conversions: MolarEnergyConversions;
        name: "MolarEnergy";
        primary: JoulesPerMole;
        si: JoulesPerMole;

        units {
            /// Joules per mole (J/mol) - SI unit
            JoulesPerMole {
                symbol: "J/mol",
                factor: 1.0,
                ctor: joules_per_mole,
                to: to_joules_per_mole,
                si: true
            },
            /// Kilojoules per mole (kJ/mol)
            KilojoulesPerMole {
                symbol: "kJ/mol",
                factor: 1e3,
                ctor: kilojoules_per_mole,
                to: to_kilojoules_per_mole,
                si: true
            }
        }
    }
}
