//! Specific energy quantity and units.

crate::quantity! {
    /// A quantity of specific energy (energy per unit mass).
    ///
    /// Specific energy is the energy per unit mass of a substance.
    /// Also used for absorbed radiation dose (Gray, Rad).
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let se = SpecificEnergy::grays(10.0);
    /// let mass = Mass::kilograms(5.0);
    ///
    /// // Energy = SpecificEnergy * Mass
    /// let energy = se * mass;
    /// assert!((energy.to_joules() - 50.0).abs() < 1e-10);
    /// ```
    pub quantity SpecificEnergy {
        unit: SpecificEnergyUnit;
        dimension: SpecificEnergyDimension;
        conversions: SpecificEnergyConversions;
        name: "SpecificEnergy";
        primary: Grays;
        si: Grays;

        units {
            /// Grays (Gy) - SI unit (J/kg)
            Grays {
                symbol: "Gy",
                factor: 1.0,
                ctor: grays,
                to: to_grays,
                si: true
            },
            /// Rads (rad) - CGS unit
            Rads {
                symbol: "rad",
                factor: 0.01,
                ctor: rads,
                to: to_rads,
                si: false
            },
            /// Ergs per gram (erg/g)
            ErgsPerGram {
                symbol: "erg/g",
                factor: 0.0001,
                ctor: ergs_per_gram,
                to: to_ergs_per_gram,
                si: false
            }
        }
    }
}
