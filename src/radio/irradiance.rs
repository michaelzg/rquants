//! Irradiance quantity and units.
crate::quantity! {
    /// A quantity of irradiance.
    ///
    /// Irradiance represents power per unit area.
    /// SI unit: W/m²
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let irr = Irradiance::watts_per_square_meter(1000.0);
    /// let area = Area::square_meters(2.0);
    ///
    /// // Irradiance * Area = Power
    /// let power = irr * area;
    /// assert_eq!(power.to_watts(), 2000.0);
    /// ```
    pub quantity Irradiance {
        unit: IrradianceUnit;
        dimension: IrradianceDimension;
        conversions: IrradianceConversions;
        name: "Irradiance";
        primary: WattsPerSquareMeter;
        si: WattsPerSquareMeter;

        units {
            /// Watts per square meter (W/m²) - SI unit
            WattsPerSquareMeter {
                symbol: "W/m²",
                factor: 1.0,
                ctor: watts_per_square_meter,
                to: to_watts_per_square_meter,
                si: true
            }
        }
    }
}
