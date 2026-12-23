//! Conversion factors of every unit, against independent definitions.
//!
//! The property tests can't notice a wrong factor, because they get their
//! expected values from the same unit tables. The values here are written
//! out from the definitions of the units instead, and cover the constructor,
//! the accessor, the `f64` extension method and the symbol of every unit.

#[macro_use]
mod support;

use rquants::prelude::*;
use std::collections::HashSet;
use std::f64::consts::PI;
use support::dimensions::*;

fn assert_close(actual: f64, expected: f64, what: &str) {
    let error = (actual / expected - 1.0).abs();
    assert!(error < 1e-9, "{what}: {actual:e}, expected {expected:e}");
}

macro_rules! reference_values {
    ($($quantity:ident ($dimension:ident, $conversions:ident) in $reference:ident / $to_reference:ident {
        $($ctor:ident / $to:ident $symbol:literal = $value:expr;)+
    })+) => {
        #[test]
        #[allow(non_snake_case)]
        fn units_match_their_definitions() {
            $({
                let mut units = HashSet::new();
                $(
                    let what = concat!(stringify!($quantity), "::", stringify!($ctor));
                    let expected: f64 = $value;
                    let one = $quantity::$ctor(1.0);
                    assert_eq!(one.unit().symbol(), $symbol, "{what}");
                    assert_eq!(one.value(), 1.0, "{what}");
                    assert_close(one.$to_reference(), expected, what);
                    assert_close($quantity::$reference(expected).$to(), 1.0, what);
                    let extension = $conversions::$ctor(1.0);
                    assert_eq!((extension.value(), extension.unit()), (1.0, one.unit()));
                    assert!(units.insert(one.unit()), "{what} repeats a unit");
                )+
                assert_eq!(units.len(), $dimension::units().len(), "{}", $dimension::name());
            })+
        }

        fn dimensions_with_reference_values() -> HashSet<&'static str> {
            HashSet::from([$($dimension::name()),+])
        }
    };
}

/// International avoirdupois pound in kilograms.
const LB: f64 = 0.45359237;
/// International foot, inch and mile in meters.
const FT: f64 = 0.3048;
const IN: f64 = 0.0254;
const MI: f64 = 1609.344;
/// US gallon (231 cubic inches) in cubic meters.
const GAL: f64 = 231.0 * IN * IN * IN;
/// Standard gravity in m/s².
const G0: f64 = 9.80665;
/// Pound-force in newtons.
const LBF: f64 = LB * G0;
/// International Table BTU in joules: 4.1868 J/g per °C, over 1 lb and 1 °F.
const BTU: f64 = 4186.8 * LB / 1.8;
/// Elementary charge in coulombs.
const EV: f64 = 1.602176634e-19;
/// Millimeter of mercury in pascals.
const MMHG: f64 = 13.5951 * G0;
/// Troy grain in kilograms.
const GRAIN: f64 = LB / 7000.0;
/// Seconds in a Julian year times the speed of light, in meters.
const LIGHT_YEAR: f64 = 365.25 * 86400.0 * 299_792_458.0;
const AU: f64 = 149_597_870_700.0;

reference_values! {
    Dimensionless (DimensionlessDimension, DimensionlessConversions) in each / to_each {
        each / to_each "ea" = 1.0;
        percent / to_percent "%" = 0.01;
        dozen / to_dozen "dz" = 12.0;
        score / to_score "score" = 20.0;
        gross / to_gross "gr" = 144.0;
    }
    Capacitance (CapacitanceDimension, CapacitanceConversions) in farads / to_farads {
        farads / to_farads "F" = 1.0;
        picofarads / to_picofarads "pF" = 1e-12;
        nanofarads / to_nanofarads "nF" = 1e-9;
        microfarads / to_microfarads "µF" = 1e-6;
        millifarads / to_millifarads "mF" = 1e-3;
    }
    Conductivity (ConductivityDimension, ConductivityConversions) in siemens_per_meter / to_siemens_per_meter {
        siemens_per_meter / to_siemens_per_meter "S/m" = 1.0;
    }
    ElectricCharge (ElectricChargeDimension, ElectricChargeConversions) in coulombs / to_coulombs {
        coulombs / to_coulombs "C" = 1.0;
        milliamperehours / to_milliamperehours "mAh" = 3.6;
        amperehours / to_amperehours "Ah" = 3600.0;
    }
    ElectricCurrent (ElectricCurrentDimension, ElectricCurrentConversions) in amperes / to_amperes {
        amperes / to_amperes "A" = 1.0;
        milliamperes / to_milliamperes "mA" = 1e-3;
    }
    ElectricPotential (ElectricPotentialDimension, ElectricPotentialConversions) in volts / to_volts {
        volts / to_volts "V" = 1.0;
        microvolts / to_microvolts "µV" = 1e-6;
        millivolts / to_millivolts "mV" = 1e-3;
        kilovolts / to_kilovolts "kV" = 1e3;
        megavolts / to_megavolts "MV" = 1e6;
    }
    ElectricalConductance (ElectricalConductanceDimension, ElectricalConductanceConversions) in siemens / to_siemens {
        siemens / to_siemens "S" = 1.0;
        millisiemens / to_millisiemens "mS" = 1e-3;
        microsiemens / to_microsiemens "µS" = 1e-6;
    }
    ElectricalResistance (ElectricalResistanceDimension, ElectricalResistanceConversions) in ohms / to_ohms {
        ohms / to_ohms "Ω" = 1.0;
        milliohms / to_milliohms "mΩ" = 1e-3;
        kilohms / to_kilohms "kΩ" = 1e3;
        megohms / to_megohms "MΩ" = 1e6;
    }
    Inductance (InductanceDimension, InductanceConversions) in henrys / to_henrys {
        henrys / to_henrys "H" = 1.0;
        microhenrys / to_microhenrys "µH" = 1e-6;
        millihenrys / to_millihenrys "mH" = 1e-3;
    }
    MagneticFlux (MagneticFluxDimension, MagneticFluxConversions) in webers / to_webers {
        webers / to_webers "Wb" = 1.0;
    }
    MagneticFluxDensity (MagneticFluxDensityDimension, MagneticFluxDensityConversions) in teslas / to_teslas {
        teslas / to_teslas "T" = 1.0;
        gauss / to_gauss "G" = 1e-4;
    }
    Resistivity (ResistivityDimension, ResistivityConversions) in ohm_meters / to_ohm_meters {
        ohm_meters / to_ohm_meters "Ω·m" = 1.0;
    }
    Energy (EnergyDimension, EnergyConversions) in joules / to_joules {
        watt_hours / to_watt_hours "Wh" = 3600.0;
        milliwatt_hours / to_milliwatt_hours "mWh" = 3.6;
        kilowatt_hours / to_kilowatt_hours "kWh" = 3.6e6;
        megawatt_hours / to_megawatt_hours "MWh" = 3.6e9;
        gigawatt_hours / to_gigawatt_hours "GWh" = 3.6e12;
        joules / to_joules "J" = 1.0;
        picojoules / to_picojoules "pJ" = 1e-12;
        nanojoules / to_nanojoules "nJ" = 1e-9;
        microjoules / to_microjoules "µJ" = 1e-6;
        millijoules / to_millijoules "mJ" = 1e-3;
        kilojoules / to_kilojoules "kJ" = 1e3;
        megajoules / to_megajoules "MJ" = 1e6;
        gigajoules / to_gigajoules "GJ" = 1e9;
        terajoules / to_terajoules "TJ" = 1e12;
        btus / to_btus "BTU" = BTU;
        mbtus / to_mbtus "MBtu" = BTU * 1e3;
        mmbtus / to_mmbtus "MMBtu" = BTU * 1e6;
        electron_volts / to_electron_volts "eV" = EV;
        milli_electron_volts / to_milli_electron_volts "meV" = EV * 1e-3;
        kilo_electron_volts / to_kilo_electron_volts "keV" = EV * 1e3;
        mega_electron_volts / to_mega_electron_volts "MeV" = EV * 1e6;
        giga_electron_volts / to_giga_electron_volts "GeV" = EV * 1e9;
        tera_electron_volts / to_tera_electron_volts "TeV" = EV * 1e12;
        ergs / to_ergs "erg" = 1e-7;
        calories / to_calories "cal" = 4.184;
        kilocalories / to_kilocalories "kcal" = 4184.0;
    }
    EnergyDensity (EnergyDensityDimension, EnergyDensityConversions) in joules_per_cubic_meter / to_joules_per_cubic_meter {
        joules_per_cubic_meter / to_joules_per_cubic_meter "J/m³" = 1.0;
    }
    MolarEnergy (MolarEnergyDimension, MolarEnergyConversions) in joules_per_mole / to_joules_per_mole {
        joules_per_mole / to_joules_per_mole "J/mol" = 1.0;
        kilojoules_per_mole / to_kilojoules_per_mole "kJ/mol" = 1e3;
    }
    Power (PowerDimension, PowerConversions) in watts / to_watts {
        watts / to_watts "W" = 1.0;
        milliwatts / to_milliwatts "mW" = 1e-3;
        kilowatts / to_kilowatts "kW" = 1e3;
        megawatts / to_megawatts "MW" = 1e6;
        gigawatts / to_gigawatts "GW" = 1e9;
        btus_per_hour / to_btus_per_hour "BTU/h" = BTU / 3600.0;
        ergs_per_second / to_ergs_per_second "erg/s" = 1e-7;
        horsepower / to_horsepower "hp" = 550.0 * FT * LBF;
        solar_luminosities / to_solar_luminosities "L☉" = 3.828e26;
    }
    PowerDensity (PowerDensityDimension, PowerDensityConversions) in watts_per_cubic_meter / to_watts_per_cubic_meter {
        watts_per_cubic_meter / to_watts_per_cubic_meter "W/m³" = 1.0;
    }
    PowerRamp (PowerRampDimension, PowerRampConversions) in watts_per_hour / to_watts_per_hour {
        watts_per_hour / to_watts_per_hour "W/h" = 1.0;
        watts_per_minute / to_watts_per_minute "W/min" = 60.0;
        kilowatts_per_hour / to_kilowatts_per_hour "kW/h" = 1e3;
        kilowatts_per_minute / to_kilowatts_per_minute "kW/min" = 6e4;
        megawatts_per_hour / to_megawatts_per_hour "MW/h" = 1e6;
        gigawatts_per_hour / to_gigawatts_per_hour "GW/h" = 1e9;
    }
    SpecificEnergy (SpecificEnergyDimension, SpecificEnergyConversions) in grays / to_grays {
        grays / to_grays "Gy" = 1.0;
        rads / to_rads "rad" = 0.01;
        ergs_per_gram / to_ergs_per_gram "erg/g" = 1e-7 / 1e-3;
    }
    DataRate (DataRateDimension, DataRateConversions) in bytes_per_second / to_bytes_per_second {
        bytes_per_second / to_bytes_per_second "B/s" = 1.0;
        bits_per_second / to_bits_per_second "bps" = 0.125;
        kilobytes_per_second / to_kilobytes_per_second "KB/s" = 1e3;
        megabytes_per_second / to_megabytes_per_second "MB/s" = 1e6;
        gigabytes_per_second / to_gigabytes_per_second "GB/s" = 1e9;
        kilobits_per_second / to_kilobits_per_second "Kbps" = 125.0;
        megabits_per_second / to_megabits_per_second "Mbps" = 125e3;
        gigabits_per_second / to_gigabits_per_second "Gbps" = 125e6;
    }
    Information (InformationDimension, InformationConversions) in bytes / to_bytes {
        bytes / to_bytes "B" = 1.0;
        bits / to_bits "bit" = 0.125;
        kilobytes / to_kilobytes "KB" = 1e3;
        megabytes / to_megabytes "MB" = 1e6;
        gigabytes / to_gigabytes "GB" = 1e9;
        terabytes / to_terabytes "TB" = 1e12;
        petabytes / to_petabytes "PB" = 1e15;
        exabytes / to_exabytes "EB" = 1e18;
        kibibytes / to_kibibytes "KiB" = 2f64.powi(10);
        mebibytes / to_mebibytes "MiB" = 2f64.powi(20);
        gibibytes / to_gibibytes "GiB" = 2f64.powi(30);
        tebibytes / to_tebibytes "TiB" = 2f64.powi(40);
        pebibytes / to_pebibytes "PiB" = 2f64.powi(50);
        exbibytes / to_exbibytes "EiB" = 2f64.powi(60);
        kilobits / to_kilobits "Kbit" = 125.0;
        megabits / to_megabits "Mbit" = 125e3;
        gigabits / to_gigabits "Gbit" = 125e6;
        terabits / to_terabits "Tbit" = 125e9;
    }
    AreaDensity (AreaDensityDimension, AreaDensityConversions) in kilograms_per_square_meter / to_kilograms_per_square_meter {
        kilograms_per_square_meter / to_kilograms_per_square_meter "kg/m²" = 1.0;
        kilograms_per_hectare / to_kilograms_per_hectare "kg/ha" = 1e-4;
        grams_per_square_centimeter / to_grams_per_square_centimeter "g/cm²" = 10.0;
        pounds_per_acre / to_pounds_per_acre "lb/ac" = LB / (43560.0 * FT * FT);
    }
    ChemicalAmount (ChemicalAmountDimension, ChemicalAmountConversions) in moles / to_moles {
        moles / to_moles "mol" = 1.0;
        pound_moles / to_pound_moles "lb-mol" = LB * 1e3;
    }
    Density (DensityDimension, DensityConversions) in kilograms_per_cubic_meter / to_kilograms_per_cubic_meter {
        kilograms_per_cubic_meter / to_kilograms_per_cubic_meter "kg/m³" = 1.0;
        kilograms_per_liter / to_kilograms_per_liter "kg/L" = 1e3;
        grams_per_liter / to_grams_per_liter "g/L" = 1.0;
        milligrams_per_liter / to_milligrams_per_liter "mg/L" = 1e-3;
        grams_per_milliliter / to_grams_per_milliliter "g/mL" = 1e3;
        grams_per_cubic_centimeter / to_grams_per_cubic_centimeter "g/cm³" = 1e3;
        pounds_per_cubic_foot / to_pounds_per_cubic_foot "lb/ft³" = LB / (FT * FT * FT);
        pounds_per_gallon / to_pounds_per_gallon "lb/gal" = LB / GAL;
    }
    Mass (MassDimension, MassConversions) in kilograms / to_kilograms {
        nanograms / to_nanograms "ng" = 1e-12;
        micrograms / to_micrograms "mcg" = 1e-9;
        milligrams / to_milligrams "mg" = 1e-6;
        grams / to_grams "g" = 1e-3;
        kilograms / to_kilograms "kg" = 1.0;
        tonnes / to_tonnes "t" = 1e3;
        ounces / to_ounces "oz" = LB / 16.0;
        pounds / to_pounds "lb" = LB;
        kilopounds / to_kilopounds "klb" = LB * 1e3;
        megapounds / to_megapounds "Mlb" = LB * 1e6;
        stone / to_stone "st" = LB * 14.0;
        troy_grains / to_troy_grains "gr" = GRAIN;
        pennyweights / to_pennyweights "dwt" = GRAIN * 24.0;
        troy_ounces / to_troy_ounces "oz t" = GRAIN * 480.0;
        troy_pounds / to_troy_pounds "lb t" = GRAIN * 5760.0;
        tolas / to_tolas "tola" = GRAIN * 180.0;
        carats / to_carats "ct" = 2e-4;
        solar_masses / to_solar_masses "M☉" = 1.98855e30;
        daltons / to_daltons "Da" = 1.66053906660e-27;
    }
    MomentOfInertia (MomentOfInertiaDimension, MomentOfInertiaConversions) in kilogram_meters_squared / to_kilogram_meters_squared {
        kilogram_meters_squared / to_kilogram_meters_squared "kg·m²" = 1.0;
        pound_feet_squared / to_pound_feet_squared "lb·ft²" = LB * FT * FT;
    }
    Acceleration (AccelerationDimension, AccelerationConversions) in meters_per_second_squared / to_meters_per_second_squared {
        meters_per_second_squared / to_meters_per_second_squared "m/s²" = 1.0;
        millimeters_per_second_squared / to_millimeters_per_second_squared "mm/s²" = 1e-3;
        feet_per_second_squared / to_feet_per_second_squared "ft/s²" = FT;
        miles_per_hour_squared / to_miles_per_hour_squared "mph²" = MI / 12.96e6;
        earth_gravities / to_earth_gravities "g" = G0;
    }
    Force (ForceDimension, ForceConversions) in newtons / to_newtons {
        newtons / to_newtons "N" = 1.0;
        kilonewtons / to_kilonewtons "kN" = 1e3;
        kilogram_force / to_kilogram_force "kgf" = G0;
        pound_force / to_pound_force "lbf" = LBF;
        dynes / to_dynes "dyn" = 1e-5;
    }
    Momentum (MomentumDimension, MomentumConversions) in kilogram_meters_per_second / to_kilogram_meters_per_second {
        kilogram_meters_per_second / to_kilogram_meters_per_second "kg·m/s" = 1.0;
        newton_seconds / to_newton_seconds "N·s" = 1.0;
        pound_feet_per_second / to_pound_feet_per_second "lb·ft/s" = LB * FT;
    }
    Pressure (PressureDimension, PressureConversions) in pascals / to_pascals {
        pascals / to_pascals "Pa" = 1.0;
        kilopascals / to_kilopascals "kPa" = 1e3;
        megapascals / to_megapascals "MPa" = 1e6;
        bars / to_bars "bar" = 1e5;
        psi / to_psi "psi" = LBF / (IN * IN);
        atmospheres / to_atmospheres "atm" = 101_325.0;
        millimeters_of_mercury / to_millimeters_of_mercury "mmHg" = MMHG;
        inches_of_mercury / to_inches_of_mercury "inHg" = MMHG * 25.4;
        torr / to_torr "Torr" = 101_325.0 / 760.0;
    }
    Velocity (VelocityDimension, VelocityConversions) in meters_per_second / to_meters_per_second {
        meters_per_second / to_meters_per_second "m/s" = 1.0;
        millimeters_per_second / to_millimeters_per_second "mm/s" = 1e-3;
        kilometers_per_second / to_kilometers_per_second "km/s" = 1e3;
        kilometers_per_hour / to_kilometers_per_hour "km/h" = 1.0 / 3.6;
        feet_per_second / to_feet_per_second "ft/s" = FT;
        miles_per_hour / to_miles_per_hour "mph" = 0.44704;
        knots / to_knots "kn" = 1852.0 / 3600.0;
    }
    Illuminance (IlluminanceDimension, IlluminanceConversions) in lux / to_lux {
        lux / to_lux "lx" = 1.0;
    }
    Luminance (LuminanceDimension, LuminanceConversions) in candelas_per_square_meter / to_candelas_per_square_meter {
        candelas_per_square_meter / to_candelas_per_square_meter "cd/m²" = 1.0;
    }
    LuminousEnergy (LuminousEnergyDimension, LuminousEnergyConversions) in lumen_seconds / to_lumen_seconds {
        lumen_seconds / to_lumen_seconds "lm·s" = 1.0;
    }
    LuminousExposure (LuminousExposureDimension, LuminousExposureConversions) in lux_seconds / to_lux_seconds {
        lux_seconds / to_lux_seconds "lx·s" = 1.0;
    }
    LuminousFlux (LuminousFluxDimension, LuminousFluxConversions) in lumens / to_lumens {
        lumens / to_lumens "lm" = 1.0;
    }
    LuminousIntensity (LuminousIntensityDimension, LuminousIntensityConversions) in candelas / to_candelas {
        candelas / to_candelas "cd" = 1.0;
    }
    Activity (ActivityDimension, ActivityConversions) in becquerels / to_becquerels {
        becquerels / to_becquerels "Bq" = 1.0;
        curies / to_curies "Ci" = 3.7e10;
    }
    Dose (DoseDimension, DoseConversions) in sieverts / to_sieverts {
        sieverts / to_sieverts "Sv" = 1.0;
        rems / to_rems "rem" = 0.01;
    }
    Irradiance (IrradianceDimension, IrradianceConversions) in watts_per_square_meter / to_watts_per_square_meter {
        watts_per_square_meter / to_watts_per_square_meter "W/m²" = 1.0;
    }
    ParticleFlux (ParticleFluxDimension, ParticleFluxConversions) in becquerels_per_square_meter_second / to_becquerels_per_square_meter_second {
        becquerels_per_square_meter_second / to_becquerels_per_square_meter_second "Bq/(m²·s)" = 1.0;
    }
    Radiance (RadianceDimension, RadianceConversions) in watts_per_steradian_per_square_meter / to_watts_per_steradian_per_square_meter {
        watts_per_steradian_per_square_meter / to_watts_per_steradian_per_square_meter "W/(sr·m²)" = 1.0;
    }
    RadiantIntensity (RadiantIntensityDimension, RadiantIntensityConversions) in watts_per_steradian / to_watts_per_steradian {
        watts_per_steradian / to_watts_per_steradian "W/sr" = 1.0;
    }
    SpectralIrradiance (SpectralIrradianceDimension, SpectralIrradianceConversions) in watts_per_cubic_meter / to_watts_per_cubic_meter {
        watts_per_cubic_meter / to_watts_per_cubic_meter "W/m³" = 1.0;
    }
    SpectralPower (SpectralPowerDimension, SpectralPowerConversions) in watts_per_meter / to_watts_per_meter {
        watts_per_meter / to_watts_per_meter "W/m" = 1.0;
    }
    Angle (AngleDimension, AngleConversions) in radians / to_radians {
        radians / to_radians "rad" = 1.0;
        degrees / to_degrees "°" = PI / 180.0;
        gradians / to_gradians "gon" = PI / 200.0;
        turns / to_turns "tr" = 2.0 * PI;
        arc_minutes / to_arc_minutes "'" = PI / 10_800.0;
        arc_seconds / to_arc_seconds "''" = PI / 648_000.0;
    }
    SolidAngle (SolidAngleDimension, SolidAngleConversions) in steradians / to_steradians {
        steradians / to_steradians "sr" = 1.0;
        square_degrees / to_square_degrees "deg²" = (PI / 180.0) * (PI / 180.0);
        spheres / to_spheres "sphere" = 4.0 * PI;
    }
    Area (AreaDimension, AreaConversions) in square_meters / to_square_meters {
        square_millimeters / to_square_millimeters "mm²" = 1e-6;
        square_centimeters / to_square_centimeters "cm²" = 1e-4;
        square_meters / to_square_meters "m²" = 1.0;
        square_kilometers / to_square_kilometers "km²" = 1e6;
        hectares / to_hectares "ha" = 1e4;
        square_inches / to_square_inches "in²" = IN * IN;
        square_feet / to_square_feet "ft²" = FT * FT;
        square_yards / to_square_yards "yd²" = 9.0 * FT * FT;
        square_miles / to_square_miles "mi²" = MI * MI;
        acres / to_acres "ac" = 43560.0 * FT * FT;
    }
    Length (LengthDimension, LengthConversions) in meters / to_meters {
        angstroms / to_angstroms "Å" = 1e-10;
        nanometers / to_nanometers "nm" = 1e-9;
        micrometers / to_micrometers "µm" = 1e-6;
        millimeters / to_millimeters "mm" = 1e-3;
        centimeters / to_centimeters "cm" = 1e-2;
        decimeters / to_decimeters "dm" = 1e-1;
        meters / to_meters "m" = 1.0;
        hectometers / to_hectometers "hm" = 1e2;
        kilometers / to_kilometers "km" = 1e3;
        inches / to_inches "in" = IN;
        feet / to_feet "ft" = FT;
        yards / to_yards "yd" = 3.0 * FT;
        miles / to_miles "mi" = MI;
        nautical_miles / to_nautical_miles "nmi" = 1852.0;
        astronomical_units / to_astronomical_units "au" = AU;
        light_years / to_light_years "ly" = LIGHT_YEAR;
        parsecs / to_parsecs "pc" = AU * 648_000.0 / PI;
    }
    Volume (VolumeDimension, VolumeConversions) in cubic_meters / to_cubic_meters {
        cubic_millimeters / to_cubic_millimeters "mm³" = 1e-9;
        cubic_centimeters / to_cubic_centimeters "cm³" = 1e-6;
        cubic_meters / to_cubic_meters "m³" = 1.0;
        cubic_kilometers / to_cubic_kilometers "km³" = 1e9;
        milliliters / to_milliliters "mL" = 1e-6;
        liters / to_liters "L" = 1e-3;
        cubic_inches / to_cubic_inches "in³" = IN * IN * IN;
        cubic_feet / to_cubic_feet "ft³" = FT * FT * FT;
        cubic_yards / to_cubic_yards "yd³" = 27.0 * FT * FT * FT;
        us_fluid_ounces / to_us_fluid_ounces "fl oz" = GAL / 128.0;
        us_cups / to_us_cups "cup" = GAL / 16.0;
        us_pints / to_us_pints "pt" = GAL / 8.0;
        us_quarts / to_us_quarts "qt" = GAL / 4.0;
        us_gallons / to_us_gallons "gal" = GAL;
    }
    ThermalCapacity (ThermalCapacityDimension, ThermalCapacityConversions) in joules_per_kelvin / to_joules_per_kelvin {
        joules_per_kelvin / to_joules_per_kelvin "J/K" = 1.0;
    }
    Frequency (FrequencyDimension, FrequencyConversions) in hertz / to_hertz {
        hertz / to_hertz "Hz" = 1.0;
        kilohertz / to_kilohertz "kHz" = 1e3;
        megahertz / to_megahertz "MHz" = 1e6;
        gigahertz / to_gigahertz "GHz" = 1e9;
        terahertz / to_terahertz "THz" = 1e12;
        rpm / to_rpm "rpm" = 1.0 / 60.0;
    }
    Time (TimeDimension, TimeConversions) in seconds / to_seconds {
        nanoseconds / to_nanoseconds "ns" = 1e-9;
        microseconds / to_microseconds "µs" = 1e-6;
        milliseconds / to_milliseconds "ms" = 1e-3;
        seconds / to_seconds "s" = 1.0;
        minutes / to_minutes "min" = 60.0;
        hours / to_hours "h" = 3600.0;
        days / to_days "d" = 86400.0;
    }
}

macro_rules! all_dimension_names {
    ($($name:ident => $dimension:ident;)+) => {
        [$($dimension::name()),+]
    };
}

#[test]
fn every_dimension_has_reference_values() {
    let all = HashSet::from(with_all_dimensions!(all_dimension_names));
    assert_eq!(all, dimensions_with_reference_values());
}
