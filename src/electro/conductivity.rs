//! Conductivity quantity and units.
crate::quantity! {
    /// A quantity of conductivity.
    ///
    /// Conductivity is an intrinsic property of a material that quantifies how easily
    /// it conducts electric current. It is the inverse of resistivity.
    /// σ = 1/ρ (conductivity = 1/resistivity)
    ///
    /// # Relationships
    ///
    /// - Conductivity = Conductance / Length
    /// - Conductivity × Length = Conductance
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let conductivity = Conductivity::siemens_per_meter(5.96e7); // Copper
    /// let length = Length::meters(10.0);
    ///
    /// // Conductance = Conductivity × Length
    /// let conductance = conductivity * length;
    /// assert!((conductance.to_siemens() - 5.96e8).abs() < 1e2);
    /// ```
    pub quantity Conductivity {
        unit: ConductivityUnit;
        dimension: ConductivityDimension;
        conversions: ConductivityConversions;
        name: "Conductivity";
        primary: SiemensPerMeter;
        si: SiemensPerMeter;

        units {
            /// Siemens per meter (S/m) - SI unit
            SiemensPerMeter {
                symbol: "S/m",
                factor: 1.0,
                ctor: siemens_per_meter,
                to: to_siemens_per_meter,
                si: true
            }
        }
    }
}
