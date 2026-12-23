//! Relations between quantities: every operator that multiplies or divides two
//! quantities of different types.
//!
//! Each line reads the operands in the given units and builds the result with
//! the given constructor. A product works in either order.

use crate::electro::*;
use crate::energy::*;
use crate::information::*;
use crate::mass::*;
use crate::motion::*;
use crate::photo::*;
use crate::radio::*;
use crate::space::*;
use crate::time::*;
use std::ops::{Div, Mul};

macro_rules! relations {
    ($($a:ident[$to_a:ident] $op:tt $b:ident[$to_b:ident] = $c:ident[$new:ident];)+) => {
        $(relations!(@$op $a[$to_a] $b[$to_b] $c[$new]);)+
    };
    (@* $a:ident[$to_a:ident] $b:ident[$to_b:ident] $c:ident[$new:ident]) => {
        impl Mul<$b> for $a {
            type Output = $c;

            fn mul(self, rhs: $b) -> $c {
                $c::$new(self.$to_a() * rhs.$to_b())
            }
        }

        impl Mul<$a> for $b {
            type Output = $c;

            fn mul(self, rhs: $a) -> $c {
                rhs * self
            }
        }
    };
    (@/ $a:ident[$to_a:ident] $b:ident[$to_b:ident] $c:ident[$new:ident]) => {
        impl Div<$b> for $a {
            type Output = $c;

            fn div(self, rhs: $b) -> $c {
                $c::$new(self.$to_a() / rhs.$to_b())
            }
        }
    };
}

relations! {
    // Space, mass and motion
    AreaDensity[to_kilograms_per_square_meter] * Area[to_square_meters] = Mass[kilograms];
    Density[to_kilograms_per_cubic_meter] * Volume[to_cubic_meters] = Mass[kilograms];
    Mass[to_kilograms] * Area[to_square_meters] = MomentOfInertia[kilogram_meters_squared]; // I = mr²
    Acceleration[to_meters_per_second_squared] * Time[to_seconds] = Velocity[meters_per_second];
    Mass[to_kilograms] * Acceleration[to_meters_per_second_squared] = Force[newtons]; // F = ma
    Mass[to_kilograms] * Velocity[to_meters_per_second] = Momentum[kilogram_meters_per_second]; // p = mv
    Pressure[to_pascals] * Area[to_square_meters] = Force[newtons];
    Velocity[to_meters_per_second] * Time[to_seconds] = Length[meters];
    Area[to_square_meters] * Length[to_meters] = Volume[cubic_meters];

    Mass[to_kilograms] / Area[to_square_meters] = AreaDensity[kilograms_per_square_meter];
    Mass[to_kilograms] / AreaDensity[to_kilograms_per_square_meter] = Area[square_meters];
    Mass[to_kilograms] / Volume[to_cubic_meters] = Density[kilograms_per_cubic_meter];
    Mass[to_kilograms] / Density[to_kilograms_per_cubic_meter] = Volume[cubic_meters];
    MomentOfInertia[to_kilogram_meters_squared] / Area[to_square_meters] = Mass[kilograms];
    Velocity[to_meters_per_second] / Time[to_seconds] = Acceleration[meters_per_second_squared];
    Velocity[to_meters_per_second] / Acceleration[to_meters_per_second_squared] = Time[seconds];
    Force[to_newtons] / Mass[to_kilograms] = Acceleration[meters_per_second_squared];
    Force[to_newtons] / Acceleration[to_meters_per_second_squared] = Mass[kilograms];
    Momentum[to_kilogram_meters_per_second] / Mass[to_kilograms] = Velocity[meters_per_second];
    Momentum[to_kilogram_meters_per_second] / Velocity[to_meters_per_second] = Mass[kilograms];
    Force[to_newtons] / Area[to_square_meters] = Pressure[pascals];
    Force[to_newtons] / Pressure[to_pascals] = Area[square_meters];
    Length[to_meters] / Time[to_seconds] = Velocity[meters_per_second];

    // Energy
    EnergyDensity[to_joules_per_cubic_meter] * Volume[to_cubic_meters] = Energy[joules];
    MolarEnergy[to_joules_per_mole] * ChemicalAmount[to_moles] = Energy[joules];
    Power[to_watts] * Time[to_seconds] = Energy[joules];
    PowerDensity[to_watts_per_cubic_meter] * Volume[to_cubic_meters] = Power[watts];
    PowerRamp[to_watts_per_hour] * Time[to_hours] = Power[watts];
    SpecificEnergy[to_grays] * Mass[to_kilograms] = Energy[joules];

    Energy[to_joules] / Time[to_seconds] = Power[watts];
    Energy[to_joules] / Power[to_watts] = Time[seconds];
    Energy[to_joules] / Mass[to_kilograms] = SpecificEnergy[grays];
    Energy[to_joules] / SpecificEnergy[to_grays] = Mass[kilograms];
    Energy[to_joules] / Volume[to_cubic_meters] = EnergyDensity[joules_per_cubic_meter];
    Energy[to_joules] / EnergyDensity[to_joules_per_cubic_meter] = Volume[cubic_meters];
    Energy[to_joules] / ChemicalAmount[to_moles] = MolarEnergy[joules_per_mole];
    Energy[to_joules] / MolarEnergy[to_joules_per_mole] = ChemicalAmount[moles];
    Energy[to_joules] / Force[to_newtons] = Length[meters];
    Energy[to_joules] / Length[to_meters] = Force[newtons];
    Power[to_watts] / Time[to_hours] = PowerRamp[watts_per_hour];
    Power[to_watts] / PowerRamp[to_watts_per_hour] = Time[hours];
    Power[to_watts] / Volume[to_cubic_meters] = PowerDensity[watts_per_cubic_meter];
    Power[to_watts] / PowerDensity[to_watts_per_cubic_meter] = Volume[cubic_meters];

    // Electromagnetism
    Capacitance[to_farads] * ElectricPotential[to_volts] = ElectricCharge[coulombs]; // Q = CV
    Conductivity[to_siemens_per_meter] * Length[to_meters] = ElectricalConductance[siemens];
    ElectricCharge[to_coulombs] * ElectricPotential[to_volts] = Energy[joules]; // E = QV
    ElectricCurrent[to_amperes] * Time[to_seconds] = ElectricCharge[coulombs];
    ElectricCurrent[to_amperes] * ElectricalResistance[to_ohms] = ElectricPotential[volts]; // Ohm's law, V = IR
    ElectricCurrent[to_amperes] * ElectricPotential[to_volts] = Power[watts]; // P = IV
    ElectricPotential[to_volts] * Time[to_seconds] = MagneticFlux[webers]; // Faraday's law
    ElectricalResistance[to_ohms] * Length[to_meters] = Resistivity[ohm_meters];
    Inductance[to_henrys] * ElectricCurrent[to_amperes] = MagneticFlux[webers]; // Φ = LI
    MagneticFluxDensity[to_teslas] * Area[to_square_meters] = MagneticFlux[webers]; // Φ = BA

    ElectricCharge[to_coulombs] / Time[to_seconds] = ElectricCurrent[amperes];
    ElectricCharge[to_coulombs] / ElectricCurrent[to_amperes] = Time[seconds];
    ElectricCharge[to_coulombs] / Capacitance[to_farads] = ElectricPotential[volts];
    ElectricCharge[to_coulombs] / ElectricPotential[to_volts] = Capacitance[farads];
    ElectricPotential[to_volts] / ElectricCurrent[to_amperes] = ElectricalResistance[ohms];
    ElectricPotential[to_volts] / ElectricalResistance[to_ohms] = ElectricCurrent[amperes];
    ElectricalConductance[to_siemens] / Length[to_meters] = Conductivity[siemens_per_meter];
    MagneticFlux[to_webers] / Area[to_square_meters] = MagneticFluxDensity[teslas];
    MagneticFlux[to_webers] / MagneticFluxDensity[to_teslas] = Area[square_meters];
    MagneticFlux[to_webers] / ElectricCurrent[to_amperes] = Inductance[henrys];
    MagneticFlux[to_webers] / Inductance[to_henrys] = ElectricCurrent[amperes];
    MagneticFlux[to_webers] / Time[to_seconds] = ElectricPotential[volts];
    MagneticFlux[to_webers] / ElectricPotential[to_volts] = Time[seconds];
    Resistivity[to_ohm_meters] / Length[to_meters] = ElectricalResistance[ohms];

    // Information
    DataRate[to_bytes_per_second] * Time[to_seconds] = Information[bytes];

    Information[to_bytes] / DataRate[to_bytes_per_second] = Time[seconds];
    Information[to_bytes] / Time[to_seconds] = DataRate[bytes_per_second];

    // Light
    Illuminance[to_lux] * Area[to_square_meters] = LuminousFlux[lumens];
    Illuminance[to_lux] * Time[to_seconds] = LuminousExposure[lux_seconds];
    Luminance[to_candelas_per_square_meter] * Area[to_square_meters] = LuminousIntensity[candelas];
    LuminousFlux[to_lumens] * Time[to_seconds] = LuminousEnergy[lumen_seconds];
    LuminousIntensity[to_candelas] * SolidAngle[to_steradians] = LuminousFlux[lumens];

    LuminousEnergy[to_lumen_seconds] / Time[to_seconds] = LuminousFlux[lumens];
    LuminousEnergy[to_lumen_seconds] / LuminousFlux[to_lumens] = Time[seconds];
    LuminousExposure[to_lux_seconds] / Time[to_seconds] = Illuminance[lux];
    LuminousExposure[to_lux_seconds] / Illuminance[to_lux] = Time[seconds];
    LuminousFlux[to_lumens] / Area[to_square_meters] = Illuminance[lux];
    LuminousFlux[to_lumens] / Illuminance[to_lux] = Area[square_meters];
    LuminousFlux[to_lumens] / SolidAngle[to_steradians] = LuminousIntensity[candelas];
    LuminousFlux[to_lumens] / LuminousIntensity[to_candelas] = SolidAngle[steradians];
    LuminousIntensity[to_candelas] / Area[to_square_meters] = Luminance[candelas_per_square_meter];
    LuminousIntensity[to_candelas] / Luminance[to_candelas_per_square_meter] = Area[square_meters];

    // Radiation
    Irradiance[to_watts_per_square_meter] * Area[to_square_meters] = Power[watts];
    Radiance[to_watts_per_steradian_per_square_meter] * Area[to_square_meters] = RadiantIntensity[watts_per_steradian];
    RadiantIntensity[to_watts_per_steradian] * SolidAngle[to_steradians] = Power[watts];
    SpectralPower[to_watts_per_meter] * Length[to_meters] = Power[watts];

    Power[to_watts] / Irradiance[to_watts_per_square_meter] = Area[square_meters];
    RadiantIntensity[to_watts_per_steradian] / Radiance[to_watts_per_steradian_per_square_meter] = Area[square_meters];
    Power[to_watts] / RadiantIntensity[to_watts_per_steradian] = SolidAngle[steradians];
    Power[to_watts] / SpectralPower[to_watts_per_meter] = Length[meters];
}

// These two compute `rhs / self`: volts per watt isn't a current. They are
// kept for compatibility with squants. See `VERIFICATION.md`.

impl Div<Power> for ElectricPotential {
    type Output = ElectricCurrent;

    fn div(self, rhs: Power) -> ElectricCurrent {
        ElectricCurrent::amperes(rhs.to_watts() / self.to_volts())
    }
}

impl Div<Energy> for ElectricPotential {
    type Output = ElectricCharge;

    fn div(self, rhs: Energy) -> ElectricCharge {
        ElectricCharge::coulombs(rhs.to_joules() / self.to_volts())
    }
}
