//! Resistivity quantity and units.
crate::quantity! {
    /// A quantity of resistivity.
    ///
    /// Resistivity is an intrinsic property of a material that quantifies how strongly
    /// it resists electric current. It is the inverse of conductivity.
    /// ρ = R × A / L (resistivity = resistance × area / length)
    ///
    /// # Relationships
    ///
    /// - Resistivity = Resistance × Length
    /// - Resistivity / Length = Resistance
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let resistivity = Resistivity::ohm_meters(1.68e-8); // Copper
    /// let length = Length::meters(10.0);
    ///
    /// // Resistance = Resistivity / Length
    /// let resistance = resistivity / length;
    /// assert!((resistance.to_ohms() - 1.68e-9).abs() < 1e-15);
    /// ```
    pub quantity Resistivity {
        unit: ResistivityUnit;
        dimension: ResistivityDimension;
        conversions: ResistivityConversions;
        name: "Resistivity";
        primary: OhmMeters;
        si: OhmMeters;

        units {
            /// Ohm-meters (Ω·m) - SI unit
            OhmMeters {
                symbol: "Ω·m",
                factor: 1.0,
                ctor: ohm_meters,
                to: to_ohm_meters,
                si: true
            }
        }
    }
}
