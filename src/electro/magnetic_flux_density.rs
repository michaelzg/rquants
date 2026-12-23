//! Magnetic flux density quantity and units.
crate::quantity! {
    /// A quantity of magnetic flux density.
    ///
    /// Magnetic flux density (also known as magnetic induction or magnetic field strength)
    /// is the measure of the magnetic field strength at a point in space.
    /// B = Φ / A (magnetic flux density = flux / area)
    ///
    /// # Relationships
    ///
    /// - MagneticFluxDensity × Area = MagneticFlux (Φ = B·A)
    /// - MagneticFluxDensity = MagneticFlux / Area (B = Φ/A)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let density = MagneticFluxDensity::teslas(0.5);
    /// let area = Area::square_meters(2.0);
    ///
    /// // Magnetic flux = Density × Area
    /// let flux = density * area;
    /// assert!((flux.to_webers() - 1.0).abs() < 1e-10);
    /// ```
    pub quantity MagneticFluxDensity {
        unit: MagneticFluxDensityUnit;
        dimension: MagneticFluxDensityDimension;
        conversions: MagneticFluxDensityConversions;
        name: "MagneticFluxDensity";
        primary: Teslas;
        si: Teslas;

        units {
            /// Teslas (T) - SI unit
            Teslas {
                symbol: "T",
                factor: 1.0,
                ctor: teslas,
                to: to_teslas,
                si: true
            },
            /// Gauss (G)
            Gauss {
                symbol: "G",
                factor: 1e-4,
                ctor: gauss,
                to: to_gauss,
                si: false
            }
        }
    }
}
