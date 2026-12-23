//! Pressure quantity and units.

use super::force::Force;
use crate::space::area::Area;

// Conversion factors to Pascals
const BAR_TO_PA: f64 = 100_000.0;
const ATM_TO_PA: f64 = 101_325.0;
const PSI_TO_PA: f64 = 6894.757293168;
const MMHG_TO_PA: f64 = 133.322387415;
const INHG_TO_PA: f64 = MMHG_TO_PA * 25.4;
const TORR_TO_PA: f64 = ATM_TO_PA / 760.0;

crate::quantity! {
    /// A quantity of pressure (force per unit area).
    ///
    /// Pressure represents force distributed over an area.
    /// P = F / A
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let pressure = Pressure::atmospheres(1.0);
    /// let area = Area::square_meters(1.0);
    ///
    /// // Force = Pressure * Area
    /// let force = pressure * area;
    /// assert!((force.to_newtons() - 101325.0).abs() < 1.0);
    /// ```
    pub quantity Pressure {
        unit: PressureUnit;
        dimension: PressureDimension;
        conversions: PressureConversions;
        name: "Pressure";
        primary: Pascals;
        si: Pascals;

        units {
            /// Pascals (Pa) - SI unit (N/m²)
            Pascals {
                symbol: "Pa",
                factor: 1.0,
                ctor: pascals,
                to: to_pascals,
                si: true
            },
            /// Kilopascals (kPa)
            Kilopascals {
                symbol: "kPa",
                factor: 1000.0,
                ctor: kilopascals,
                to: to_kilopascals,
                si: true
            },
            /// Megapascals (MPa)
            Megapascals {
                symbol: "MPa",
                factor: 1_000_000.0,
                ctor: megapascals,
                to: to_megapascals,
                si: true
            },
            /// Bars (bar)
            Bars {
                symbol: "bar",
                factor: BAR_TO_PA,
                ctor: bars,
                to: to_bars,
                si: false
            },
            /// Pounds per square inch (psi)
            PoundsPerSquareInch {
                symbol: "psi",
                factor: PSI_TO_PA,
                ctor: psi,
                to: to_psi,
                si: false
            },
            /// Standard atmospheres (atm)
            Atmospheres {
                symbol: "atm",
                factor: ATM_TO_PA,
                ctor: atmospheres,
                to: to_atmospheres,
                si: false
            },
            /// Millimeters of mercury (mmHg)
            MillimetersOfMercury {
                symbol: "mmHg",
                factor: MMHG_TO_PA,
                ctor: millimeters_of_mercury,
                to: to_millimeters_of_mercury,
                si: false
            },
            /// Inches of mercury (inHg)
            InchesOfMercury {
                symbol: "inHg",
                factor: INHG_TO_PA,
                ctor: inches_of_mercury,
                to: to_inches_of_mercury,
                si: false
            },
            /// Torr
            Torr {
                symbol: "Torr",
                factor: TORR_TO_PA,
                ctor: torr,
                to: to_torr,
                si: false
            }
        }
    }
}

impl Pressure {
    /// Creates a Pressure from force and area (P = F/A).
    pub fn from_force_and_area(force: Force, area: Area) -> Self {
        force / area
    }
}
