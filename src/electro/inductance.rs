//! Inductance quantity and units.
crate::quantity! {
    /// A quantity of inductance.
    ///
    /// Inductance is the property of an electrical conductor by which a change in current
    /// through it induces an electromotive force in both the conductor itself and in any
    /// nearby conductors by mutual inductance.
    ///
    /// # Relationships
    ///
    /// - Inductance × Current = MagneticFlux (Φ = LI)
    /// - Inductance = MagneticFlux / Current (L = Φ/I)
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let inductance = Inductance::millihenrys(50.0);
    /// let current = ElectricCurrent::amperes(2.0);
    ///
    /// // MagneticFlux = Inductance × Current
    /// let flux = inductance * current;
    /// assert!((flux.to_webers() - 0.1).abs() < 1e-10);
    /// ```
    pub quantity Inductance {
        unit: InductanceUnit;
        dimension: InductanceDimension;
        conversions: InductanceConversions;
        name: "Inductance";
        primary: Henrys;
        si: Henrys;

        units {
            /// Henrys (H) - SI unit
            Henrys {
                symbol: "H",
                factor: 1.0,
                ctor: henrys,
                to: to_henrys,
                si: true
            },
            /// Microhenrys (µH)
            Microhenrys {
                symbol: "µH",
                factor: 1e-6,
                ctor: microhenrys,
                to: to_microhenrys,
                si: true
            },
            /// Millihenrys (mH)
            Millihenrys {
                symbol: "mH",
                factor: 1e-3,
                ctor: millihenrys,
                to: to_millihenrys,
                si: true
            }
        }
    }
}
