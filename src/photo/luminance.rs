//! Luminance quantity and units.
crate::quantity! {
    /// A quantity of luminance.
    ///
    /// Luminance represents the luminous intensity per unit area of light traveling
    /// in a given direction.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let luminance = Luminance::candelas_per_square_meter(1000.0);
    /// let area = Area::square_meters(0.5);
    ///
    /// // Luminance * Area = LuminousIntensity
    /// let intensity = luminance * area;
    /// assert!((intensity.to_candelas() - 500.0).abs() < 1e-10);
    /// ```
    pub quantity Luminance {
        unit: LuminanceUnit;
        dimension: LuminanceDimension;
        conversions: LuminanceConversions;
        name: "Luminance";
        primary: CandelasPerSquareMeter;
        si: CandelasPerSquareMeter;

        units {
            /// Candelas per square meter (cd/m²) - SI unit
            CandelasPerSquareMeter {
                symbol: "cd/m²",
                factor: 1.0,
                ctor: candelas_per_square_meter,
                to: to_candelas_per_square_meter,
                si: true
            }
        }
    }
}
