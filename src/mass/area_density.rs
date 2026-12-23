//! Area density quantity and units (mass per area).

use super::mass::Mass;
use crate::space::area::Area;

// Conversion factors to kg/m² (primary unit)
// 1 hectare = 10,000 m², so 1 kg/ha = 0.0001 kg/m²
const KG_PER_HECTARE_FACTOR: f64 = 0.0001;
// 1 cm² = 0.0001 m², 1 g = 0.001 kg, so 1 g/cm² = 0.001/0.0001 = 10 kg/m²
const G_PER_CM2_FACTOR: f64 = 10.0;
// 1 lb ≈ 0.4536 kg, 1 acre ≈ 4046.86 m², so 1 lb/ac ≈ 0.000112 kg/m²
const LB_PER_ACRE_FACTOR: f64 = 0.45359237 / 4046.8564224;

crate::quantity! {
    /// A quantity of area density (mass per area).
    ///
    /// Area density represents the ratio of mass to area, useful for
    /// surface coatings, agricultural applications, and material science.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let coating = AreaDensity::kilograms_per_square_meter(0.5);
    /// let surface = Area::square_meters(10.0);
    ///
    /// // Mass = AreaDensity * Area
    /// let mass = coating * surface;
    /// assert!((mass.to_kilograms() - 5.0).abs() < 1e-10);
    /// ```
    pub quantity AreaDensity {
        unit: AreaDensityUnit;
        dimension: AreaDensityDimension;
        conversions: AreaDensityConversions;
        name: "AreaDensity";
        primary: KilogramsPerSquareMeter;
        si: KilogramsPerSquareMeter;

        units {
            /// Kilograms per square meter (kg/m²) - SI unit
            KilogramsPerSquareMeter {
                symbol: "kg/m²",
                factor: 1.0,
                ctor: kilograms_per_square_meter,
                to: to_kilograms_per_square_meter,
                si: true
            },
            /// Kilograms per hectare (kg/ha)
            KilogramsPerHectare {
                symbol: "kg/ha",
                factor: KG_PER_HECTARE_FACTOR,
                ctor: kilograms_per_hectare,
                to: to_kilograms_per_hectare,
                si: false
            },
            /// Grams per square centimeter (g/cm²)
            GramsPerSquareCentimeter {
                symbol: "g/cm²",
                factor: G_PER_CM2_FACTOR,
                ctor: grams_per_square_centimeter,
                to: to_grams_per_square_centimeter,
                si: true
            },
            /// Pounds per acre (lb/ac)
            PoundsPerAcre {
                symbol: "lb/ac",
                factor: LB_PER_ACRE_FACTOR,
                ctor: pounds_per_acre,
                to: to_pounds_per_acre,
                si: false
            }
        }
    }
}

impl AreaDensity {
    /// Creates an AreaDensity from mass and area.
    pub fn from_mass_and_area(mass: Mass, area: Area) -> Self {
        mass / area
    }
}
