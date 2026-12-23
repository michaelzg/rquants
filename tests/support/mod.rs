//! Shared strategies and helpers for the property tests.
#![allow(dead_code, unused_imports, unused_macros)]

use proptest::prelude::*;
use proptest::sample::select;
use rquants::{Dimension, Quantity};

/// Every dimension marker type, under its short name.
pub mod dimensions {
    pub use rquants::core::dimensionless::DimensionlessDimension;
    pub use rquants::electro::{
        capacitance::CapacitanceDimension, conductivity::ConductivityDimension,
        electric_charge::ElectricChargeDimension, electric_current::ElectricCurrentDimension,
        electric_potential::ElectricPotentialDimension,
        electrical_conductance::ElectricalConductanceDimension,
        electrical_resistance::ElectricalResistanceDimension, inductance::InductanceDimension,
        magnetic_flux::MagneticFluxDimension, magnetic_flux_density::MagneticFluxDensityDimension,
        resistivity::ResistivityDimension,
    };
    pub use rquants::energy::{
        energy::EnergyDimension, energy_density::EnergyDensityDimension,
        molar_energy::MolarEnergyDimension, power::PowerDimension,
        power_density::PowerDensityDimension, power_ramp::PowerRampDimension,
        specific_energy::SpecificEnergyDimension,
    };
    pub use rquants::information::{
        data_rate::DataRateDimension, information::InformationDimension,
    };
    pub use rquants::mass::{
        area_density::AreaDensityDimension, chemical_amount::ChemicalAmountDimension,
        density::DensityDimension, mass::MassDimension,
        moment_of_inertia::MomentOfInertiaDimension,
    };
    pub use rquants::motion::{
        acceleration::AccelerationDimension, force::ForceDimension, momentum::MomentumDimension,
        pressure::PressureDimension, velocity::VelocityDimension,
    };
    pub use rquants::photo::{
        illuminance::IlluminanceDimension, luminance::LuminanceDimension,
        luminous_energy::LuminousEnergyDimension, luminous_exposure::LuminousExposureDimension,
        luminous_flux::LuminousFluxDimension, luminous_intensity::LuminousIntensityDimension,
    };
    pub use rquants::radio::{
        activity::ActivityDimension, dose::DoseDimension, irradiance::IrradianceDimension,
        particle_flux::ParticleFluxDimension, radiance::RadianceDimension,
        radiant_intensity::RadiantIntensityDimension,
        spectral_irradiance::SpectralIrradianceDimension, spectral_power::SpectralPowerDimension,
    };
    pub use rquants::space::{
        angle::AngleDimension, area::AreaDimension, length::LengthDimension,
        solid_angle::SolidAngleDimension, volume::VolumeDimension,
    };
    pub use rquants::thermal::thermal_capacity::ThermalCapacityDimension;
    pub use rquants::time::{frequency::FrequencyDimension, time::TimeDimension};
}

/// Calls `$callback!` with a `name => Dimension;` list of every dimension.
#[macro_export]
macro_rules! with_all_dimensions {
    ($callback:ident) => {
        $callback! {
            dimensionless => DimensionlessDimension;
            capacitance => CapacitanceDimension;
            conductivity => ConductivityDimension;
            electric_charge => ElectricChargeDimension;
            electric_current => ElectricCurrentDimension;
            electric_potential => ElectricPotentialDimension;
            electrical_conductance => ElectricalConductanceDimension;
            electrical_resistance => ElectricalResistanceDimension;
            inductance => InductanceDimension;
            magnetic_flux => MagneticFluxDimension;
            magnetic_flux_density => MagneticFluxDensityDimension;
            resistivity => ResistivityDimension;
            energy => EnergyDimension;
            energy_density => EnergyDensityDimension;
            molar_energy => MolarEnergyDimension;
            power => PowerDimension;
            power_density => PowerDensityDimension;
            power_ramp => PowerRampDimension;
            specific_energy => SpecificEnergyDimension;
            data_rate => DataRateDimension;
            information => InformationDimension;
            area_density => AreaDensityDimension;
            chemical_amount => ChemicalAmountDimension;
            density => DensityDimension;
            mass => MassDimension;
            moment_of_inertia => MomentOfInertiaDimension;
            acceleration => AccelerationDimension;
            force => ForceDimension;
            momentum => MomentumDimension;
            pressure => PressureDimension;
            velocity => VelocityDimension;
            illuminance => IlluminanceDimension;
            luminance => LuminanceDimension;
            luminous_energy => LuminousEnergyDimension;
            luminous_exposure => LuminousExposureDimension;
            luminous_flux => LuminousFluxDimension;
            luminous_intensity => LuminousIntensityDimension;
            activity => ActivityDimension;
            dose => DoseDimension;
            irradiance => IrradianceDimension;
            particle_flux => ParticleFluxDimension;
            radiance => RadianceDimension;
            radiant_intensity => RadiantIntensityDimension;
            spectral_irradiance => SpectralIrradianceDimension;
            spectral_power => SpectralPowerDimension;
            angle => AngleDimension;
            area => AreaDimension;
            length => LengthDimension;
            solid_angle => SolidAngleDimension;
            volume => VolumeDimension;
            thermal_capacity => ThermalCapacityDimension;
            frequency => FrequencyDimension;
            time => TimeDimension;
        }
    };
}

/// `cases` random cases, without regression files.
pub fn config(cases: u32) -> ProptestConfig {
    ProptestConfig {
        cases,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

/// Nonzero values of either sign, spread evenly over 18 orders of magnitude.
pub fn nonzero() -> impl Strategy<Value = f64> {
    (any::<bool>(), 1.0..10.0f64, -9..9i32).prop_map(|(negative, mantissa, exponent)| {
        let magnitude = mantissa * 10f64.powi(exponent);
        if negative { -magnitude } else { magnitude }
    })
}

/// Everyday values: [`nonzero`] plus zero and small integers.
pub fn everyday() -> impl Strategy<Value = f64> {
    prop_oneof![8 => nonzero(), 1 => Just(0.0), 1 => (-1000..1000i32).prop_map(f64::from)]
}

/// Values where floating-point code tends to go wrong.
pub const EDGE_VALUES: &[f64] = &[
    0.0,
    -0.0,
    1.5,
    -2.25,
    1e-300,
    f64::MIN_POSITIVE,
    5e-324,
    f64::MAX,
    f64::MIN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
];

/// Every `f64`: uniformly random bits, mixed with [`EDGE_VALUES`].
pub fn any_f64() -> impl Strategy<Value = f64> {
    prop_oneof![3 => any::<u64>().prop_map(f64::from_bits), 1 => select(EDGE_VALUES)]
}

/// Any unit of `D`.
pub fn unit<D: Dimension>() -> impl Strategy<Value = D::Unit> {
    select(D::units())
}

/// A quantity of `D` in any unit, with its value drawn from `values`.
pub fn quantity_of<D: Dimension>(
    values: impl Strategy<Value = f64>,
) -> impl Strategy<Value = D::Quantity> {
    (values, unit::<D>()).prop_map(|(value, unit)| D::Quantity::new(value, unit))
}

/// Equal up to a relative error of 1e-12.
pub fn close(left: f64, right: f64) -> bool {
    close_at(left, right, left.abs().max(right.abs()))
}

/// Equal up to an error of 1e-12 relative to `scale`. Use the magnitude of
/// the operands as the scale when a subtraction can cancel digits.
pub fn close_at(left: f64, right: f64, scale: f64) -> bool {
    left == right || (left - right).abs() <= scale.abs() * 1e-12
}

/// Same bits, treating every NaN as equal.
pub fn same_value(left: f64, right: f64) -> bool {
    left.to_bits() == right.to_bits() || (left.is_nan() && right.is_nan())
}

/// Same value bits and same unit: stricter than `==`, which compares in the
/// primary unit.
pub fn identical<Q: Quantity>(left: Q, right: Q) -> bool {
    same_value(left.value(), right.value()) && left.unit() == right.unit()
}

/// Sorted probe values covering the whole `f64` range: every power of ten
/// from the smallest subnormal to `f64::MAX`, their neighbors one ulp away,
/// the range limits, zero and both signs.
pub fn probe_values() -> Vec<f64> {
    let mut magnitudes = vec![0.0, 5e-324, f64::MIN_POSITIVE, f64::MAX];
    for exponent in -323..=308 {
        let power: f64 = format!("1e{exponent}").parse().unwrap();
        magnitudes.extend([power.next_down(), power, power.next_up()]);
    }
    let mut values: Vec<f64> = magnitudes
        .iter()
        .flat_map(|&m| [m, -m])
        .filter(|v| v.is_finite())
        .collect();
    values.sort_by(f64::total_cmp);
    values.dedup();
    values
}
