//! Magnetic flux quantity and units.
crate::quantity! {
    /// A quantity of magnetic flux.
    ///
    /// Magnetic flux is a measure of the total magnetic field passing through a given area.
    /// It is defined as the surface integral of the magnetic field.
    /// Φ = ∫B·dA
    ///
    /// # Relationships
    ///
    /// - MagneticFlux / Area = MagneticFluxDensity (B = Φ/A)
    /// - MagneticFlux / Current = Inductance (L = Φ/I)
    /// - MagneticFlux / Time = Potential (V = dΦ/dt, Faraday's law)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let flux = MagneticFlux::webers(0.5);
    /// let area = Area::square_meters(2.0);
    ///
    /// // Magnetic flux density = Flux / Area
    /// let density = flux / area;
    /// assert!((density.to_teslas() - 0.25).abs() < 1e-10);
    /// ```
    pub quantity MagneticFlux {
        unit: MagneticFluxUnit;
        dimension: MagneticFluxDimension;
        conversions: MagneticFluxConversions;
        name: "MagneticFlux";
        primary: Webers;
        si: Webers;

        units {
            /// Webers (Wb) - SI unit
            Webers {
                symbol: "Wb",
                factor: 1.0,
                ctor: webers,
                to: to_webers,
                si: true
            }
        }
    }
}
