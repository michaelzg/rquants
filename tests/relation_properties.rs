//! Relations between quantities (`Length / Time = Velocity`, ...).
//!
//! Each operator is checked against the SI definition of its operands, for
//! any units: `si(a * b) == si(a) * si(b)`. The SI values come from the unit
//! tables, not from the accessors the operator itself uses, so an operator
//! that mixes up its units or operands fails.

#[macro_use]
mod support;

use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use rquants::prelude::*;
use std::collections::HashSet;
use std::ops::{Div, Mul};
use support::dimensions::*;
use support::*;

/// Value in coherent SI units.
fn si<D: Dimension>(q: D::Quantity) -> f64 {
    let value = q.to(D::si_unit());
    // The one dimension whose reference unit (W/h) isn't coherent SI (W/s).
    if D::name() == "PowerRamp" {
        value / 3600.0
    } else {
        value
    }
}

fn check_product<A, B, C>(a: A::Quantity, b: B::Quantity) -> Result<(), TestCaseError>
where
    A: Dimension,
    B: Dimension,
    C: Dimension,
    A::Quantity: Mul<B::Quantity, Output = C::Quantity>,
    B::Quantity: Mul<A::Quantity, Output = C::Quantity>,
{
    prop_assert!(close(si::<C>(a * b), si::<A>(a) * si::<B>(b)));
    prop_assert!(identical(a * b, b * a), "{} * {} doesn't commute", a, b);
    Ok(())
}

fn check_quotient<A, B, C>(a: A::Quantity, b: B::Quantity) -> Result<(), TestCaseError>
where
    A: Dimension,
    B: Dimension,
    C: Dimension,
    A::Quantity: Div<B::Quantity, Output = C::Quantity>,
{
    prop_assert!(close(si::<C>(a / b), si::<A>(a) / si::<B>(b)));
    Ok(())
}

macro_rules! relations {
    ($check:ident: $($name:ident: $a:ident, $b:ident => $c:ident;)+) => {
        proptest! {
            #![proptest_config(config(64))]
            $(
                #[test]
                fn $name(a in quantity_of::<$a>(nonzero()), b in quantity_of::<$b>(nonzero())) {
                    $check::<$a, $b, $c>(a, b)?;
                }
            )+
        }

        pub fn pairs() -> HashSet<(&'static str, &'static str)> {
            HashSet::from([$((stringify!($a), stringify!($b))),+])
        }
    };
}

mod products {
    use super::*;

    relations! { check_product:
        capacitance_potential: CapacitanceDimension, ElectricPotentialDimension => ElectricChargeDimension;
        conductivity_length: ConductivityDimension, LengthDimension => ElectricalConductanceDimension;
        current_time: ElectricCurrentDimension, TimeDimension => ElectricChargeDimension;
        current_resistance: ElectricCurrentDimension, ElectricalResistanceDimension => ElectricPotentialDimension;
        current_potential: ElectricCurrentDimension, ElectricPotentialDimension => PowerDimension;
        resistance_length: ElectricalResistanceDimension, LengthDimension => ResistivityDimension;
        inductance_current: InductanceDimension, ElectricCurrentDimension => MagneticFluxDimension;
        flux_density_area: MagneticFluxDensityDimension, AreaDimension => MagneticFluxDimension;
        potential_charge: ElectricPotentialDimension, ElectricChargeDimension => EnergyDimension;
        potential_time: ElectricPotentialDimension, TimeDimension => MagneticFluxDimension;
        energy_density_volume: EnergyDensityDimension, VolumeDimension => EnergyDimension;
        molar_energy_amount: MolarEnergyDimension, ChemicalAmountDimension => EnergyDimension;
        power_time: PowerDimension, TimeDimension => EnergyDimension;
        power_density_volume: PowerDensityDimension, VolumeDimension => PowerDimension;
        power_ramp_time: PowerRampDimension, TimeDimension => PowerDimension;
        specific_energy_mass: SpecificEnergyDimension, MassDimension => EnergyDimension;
        data_rate_time: DataRateDimension, TimeDimension => InformationDimension;
        density_volume: DensityDimension, VolumeDimension => MassDimension;
        area_density_area: AreaDensityDimension, AreaDimension => MassDimension;
        mass_area: MassDimension, AreaDimension => MomentOfInertiaDimension;
        mass_acceleration: MassDimension, AccelerationDimension => ForceDimension;
        mass_velocity: MassDimension, VelocityDimension => MomentumDimension;
        velocity_time: VelocityDimension, TimeDimension => LengthDimension;
        acceleration_time: AccelerationDimension, TimeDimension => VelocityDimension;
        pressure_area: PressureDimension, AreaDimension => ForceDimension;
        length_length: LengthDimension, LengthDimension => AreaDimension;
        area_length: AreaDimension, LengthDimension => VolumeDimension;
        illuminance_area: IlluminanceDimension, AreaDimension => LuminousFluxDimension;
        illuminance_time: IlluminanceDimension, TimeDimension => LuminousExposureDimension;
        luminance_area: LuminanceDimension, AreaDimension => LuminousIntensityDimension;
        luminous_flux_time: LuminousFluxDimension, TimeDimension => LuminousEnergyDimension;
        luminous_intensity_solid_angle: LuminousIntensityDimension, SolidAngleDimension => LuminousFluxDimension;
        irradiance_area: IrradianceDimension, AreaDimension => PowerDimension;
        radiance_area: RadianceDimension, AreaDimension => RadiantIntensityDimension;
        radiant_intensity_solid_angle: RadiantIntensityDimension, SolidAngleDimension => PowerDimension;
        spectral_power_length: SpectralPowerDimension, LengthDimension => PowerDimension;
    }
}

mod quotients {
    use super::*;

    relations! { check_quotient:
        charge_time: ElectricChargeDimension, TimeDimension => ElectricCurrentDimension;
        charge_current: ElectricChargeDimension, ElectricCurrentDimension => TimeDimension;
        charge_capacitance: ElectricChargeDimension, CapacitanceDimension => ElectricPotentialDimension;
        charge_potential: ElectricChargeDimension, ElectricPotentialDimension => CapacitanceDimension;
        potential_current: ElectricPotentialDimension, ElectricCurrentDimension => ElectricalResistanceDimension;
        potential_resistance: ElectricPotentialDimension, ElectricalResistanceDimension => ElectricCurrentDimension;
        conductance_length: ElectricalConductanceDimension, LengthDimension => ConductivityDimension;
        resistivity_length: ResistivityDimension, LengthDimension => ElectricalResistanceDimension;
        flux_area: MagneticFluxDimension, AreaDimension => MagneticFluxDensityDimension;
        flux_flux_density: MagneticFluxDimension, MagneticFluxDensityDimension => AreaDimension;
        flux_current: MagneticFluxDimension, ElectricCurrentDimension => InductanceDimension;
        flux_inductance: MagneticFluxDimension, InductanceDimension => ElectricCurrentDimension;
        flux_time: MagneticFluxDimension, TimeDimension => ElectricPotentialDimension;
        flux_potential: MagneticFluxDimension, ElectricPotentialDimension => TimeDimension;
        energy_time: EnergyDimension, TimeDimension => PowerDimension;
        energy_power: EnergyDimension, PowerDimension => TimeDimension;
        energy_mass: EnergyDimension, MassDimension => SpecificEnergyDimension;
        energy_specific_energy: EnergyDimension, SpecificEnergyDimension => MassDimension;
        energy_volume: EnergyDimension, VolumeDimension => EnergyDensityDimension;
        energy_energy_density: EnergyDimension, EnergyDensityDimension => VolumeDimension;
        energy_amount: EnergyDimension, ChemicalAmountDimension => MolarEnergyDimension;
        energy_molar_energy: EnergyDimension, MolarEnergyDimension => ChemicalAmountDimension;
        energy_force: EnergyDimension, ForceDimension => LengthDimension;
        energy_length: EnergyDimension, LengthDimension => ForceDimension;
        power_time: PowerDimension, TimeDimension => PowerRampDimension;
        power_power_ramp: PowerDimension, PowerRampDimension => TimeDimension;
        power_volume: PowerDimension, VolumeDimension => PowerDensityDimension;
        power_power_density: PowerDimension, PowerDensityDimension => VolumeDimension;
        power_irradiance: PowerDimension, IrradianceDimension => AreaDimension;
        power_radiant_intensity: PowerDimension, RadiantIntensityDimension => SolidAngleDimension;
        power_spectral_power: PowerDimension, SpectralPowerDimension => LengthDimension;
        radiant_intensity_radiance: RadiantIntensityDimension, RadianceDimension => AreaDimension;
        information_time: InformationDimension, TimeDimension => DataRateDimension;
        information_data_rate: InformationDimension, DataRateDimension => TimeDimension;
        mass_volume: MassDimension, VolumeDimension => DensityDimension;
        mass_density: MassDimension, DensityDimension => VolumeDimension;
        mass_area: MassDimension, AreaDimension => AreaDensityDimension;
        mass_area_density: MassDimension, AreaDensityDimension => AreaDimension;
        moment_of_inertia_area: MomentOfInertiaDimension, AreaDimension => MassDimension;
        length_time: LengthDimension, TimeDimension => VelocityDimension;
        velocity_time: VelocityDimension, TimeDimension => AccelerationDimension;
        velocity_acceleration: VelocityDimension, AccelerationDimension => TimeDimension;
        force_mass: ForceDimension, MassDimension => AccelerationDimension;
        force_acceleration: ForceDimension, AccelerationDimension => MassDimension;
        force_area: ForceDimension, AreaDimension => PressureDimension;
        force_pressure: ForceDimension, PressureDimension => AreaDimension;
        momentum_mass: MomentumDimension, MassDimension => VelocityDimension;
        momentum_velocity: MomentumDimension, VelocityDimension => MassDimension;
        luminous_exposure_time: LuminousExposureDimension, TimeDimension => IlluminanceDimension;
        luminous_exposure_illuminance: LuminousExposureDimension, IlluminanceDimension => TimeDimension;
        luminous_intensity_area: LuminousIntensityDimension, AreaDimension => LuminanceDimension;
        luminous_intensity_luminance: LuminousIntensityDimension, LuminanceDimension => AreaDimension;
        luminous_flux_area: LuminousFluxDimension, AreaDimension => IlluminanceDimension;
        luminous_flux_illuminance: LuminousFluxDimension, IlluminanceDimension => AreaDimension;
        luminous_flux_solid_angle: LuminousFluxDimension, SolidAngleDimension => LuminousIntensityDimension;
        luminous_flux_intensity: LuminousFluxDimension, LuminousIntensityDimension => SolidAngleDimension;
        luminous_energy_time: LuminousEnergyDimension, TimeDimension => LuminousFluxDimension;
        luminous_energy_flux: LuminousEnergyDimension, LuminousFluxDimension => TimeDimension;
    }
}

proptest! {
    #![proptest_config(config(256))]

    /// The named constructors agree with the operators.
    #[test]
    fn named_constructors_match_operators(
        mass in quantity_of::<MassDimension>(nonzero()),
        length in quantity_of::<LengthDimension>(nonzero()),
        area in quantity_of::<AreaDimension>(nonzero()),
        volume in quantity_of::<VolumeDimension>(nonzero()),
        time in quantity_of::<TimeDimension>(nonzero()),
        velocity in quantity_of::<VelocityDimension>(nonzero()),
        acceleration in quantity_of::<AccelerationDimension>(nonzero()),
        force in quantity_of::<ForceDimension>(nonzero()),
    ) {
        prop_assert!(identical(Density::from_mass_and_volume(mass, volume), mass / volume));
        prop_assert!(identical(AreaDensity::from_mass_and_area(mass, area), mass / area));
        prop_assert!(identical(Velocity::from_length_and_time(length, time), length / time));
        prop_assert!(identical(
            Acceleration::from_velocity_and_time(velocity, time),
            velocity / time
        ));
        prop_assert!(identical(
            Force::from_mass_and_acceleration(mass, acceleration),
            mass * acceleration
        ));
        prop_assert!(identical(
            Momentum::from_mass_and_velocity(mass, velocity),
            mass * velocity
        ));
        prop_assert!(identical(Pressure::from_force_and_area(force, area), force / area));
    }

    #[test]
    fn length_powers_and_moment_of_inertia(
        mass in quantity_of::<MassDimension>(nonzero()),
        radius in quantity_of::<LengthDimension>(nonzero()),
    ) {
        let r = radius.to_meters();
        prop_assert!(close(radius.squared().to_square_meters(), r * r));
        prop_assert!(close(radius.cubed().to_cubic_meters(), r * r * r));

        let inertia = mass.on_radius(radius);
        prop_assert!(close(
            inertia.to_kilogram_meters_squared(),
            mass.to_kilograms() * r * r
        ));
        prop_assert!(close(inertia.at_center(radius).to_grams(), mass.to_grams()));
    }

    /// Accelerating a mass over a distance does as much work as the kinetic
    /// energy it gains: F * d == m * v^2 / 2 with d = v^2 / (2 * a).
    #[test]
    fn kinetic_energy_equals_work(
        mass in quantity_of::<MassDimension>(nonzero()),
        velocity in quantity_of::<VelocityDimension>(nonzero()),
        acceleration in quantity_of::<AccelerationDimension>(nonzero()),
    ) {
        let kinetic = Energy::kinetic(mass, velocity);
        let distance = velocity * (velocity / acceleration) / 2.0;
        prop_assert!(close(
            (kinetic / (mass * acceleration)).to_meters(),
            distance.to_meters()
        ));
    }

    #[test]
    fn conductance_is_the_reciprocal_of_resistance(
        resistance in quantity_of::<ElectricalResistanceDimension>(nonzero()),
    ) {
        let conductance = ElectricalConductance::from_resistance(resistance);
        prop_assert!(close(conductance.to_siemens() * resistance.to_ohms(), 1.0));
        prop_assert!(close(conductance.to_resistance().to_ohms(), resistance.to_ohms()));
    }

    #[test]
    fn frequency_period_and_time_millis(
        frequency in quantity_of::<FrequencyDimension>(nonzero()),
        time in quantity_of::<TimeDimension>(nonzero()),
    ) {
        prop_assert!(close(frequency.period_seconds() * frequency.to_hertz(), 1.0));
        prop_assert_eq!(time.millis(), time.to_milliseconds() as i64);
    }

    #[test]
    fn trigonometry(
        angle in quantity_of::<AngleDimension>(-100.0..100.0f64),
        ratio in -1.0..=1.0f64,
        x in nonzero(),
        y in nonzero(),
    ) {
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let (sin, cos) = (angle.sin(), angle.cos());
        prop_assert!(near(sin * sin + cos * cos, 1.0));
        prop_assert!(close(angle.tan(), sin / cos));
        prop_assert!(near((angle + Angle::turns(1.0)).sin(), sin));
        prop_assert!(near((Angle::degrees(90.0) - angle).sin(), cos));

        prop_assert!(near(Angle::asin(ratio).sin(), ratio));
        prop_assert!(near(Angle::acos(ratio).cos(), ratio));
        prop_assert!(near(Angle::atan(ratio).tan(), ratio));
        let direction = Angle::atan2(y, x);
        let length = x.hypot(y);
        prop_assert!(near(direction.sin(), y / length) && near(direction.cos(), x / length));
    }
}

proptest! {
    #![proptest_config(config(64))]

    /// Known quirk: `potential / power` and `potential / energy` compute the
    /// inverse, `power / potential` and `energy / potential`. This pins the
    /// current behavior; see "Open issues" in `VERIFICATION.md`.
    #[test]
    fn potential_divided_by_power_or_energy_is_inverted(
        volts in quantity_of::<ElectricPotentialDimension>(nonzero()),
        power in quantity_of::<PowerDimension>(nonzero()),
        energy in quantity_of::<EnergyDimension>(nonzero()),
    ) {
        let v = si::<ElectricPotentialDimension>(volts);
        let current: ElectricCurrent = volts / power;
        prop_assert!(close(current.to_amperes(), si::<PowerDimension>(power) / v));
        let charge: ElectricCharge = volts / energy;
        prop_assert!(close(charge.to_coulombs(), si::<EnergyDimension>(energy) / v));
    }
}

/// `probe!(name: Trait)` makes `name::Probe::<A, B>::EXISTS` true exactly when
/// `A: Trait<B>`. The inherent constant wins over the trait's, but it's there
/// only when the bound holds.
macro_rules! probe {
    ($($name:ident: $operator:path;)+) => {$(
        mod $name {
            pub struct Probe<A, B>(std::marker::PhantomData<(A, B)>);

            impl<A: $operator, B> Probe<A, B> {
                pub const EXISTS: bool = true;
            }
        }
    )+};
}

trait Missing {
    const EXISTS: bool = false;
}

impl<T> Missing for T {}

probe! {
    add: std::ops::Add<B>;
    sub: std::ops::Sub<B>;
    mul: std::ops::Mul<B>;
    div: std::ops::Div<B>;
    eq: PartialEq<B>;
    ord: PartialOrd<B>;
}

/// `(left, right, [+, -, *, /, ==, <])` for every pair of dimensions.
macro_rules! operator_matrix {
    ($($name:ident => $dimension:ident;)+) => {
        operator_matrix!(@rows [$($dimension)+] $($dimension)+)
    };
    (@rows $all:tt $($a:ident)+) => {
        [$(operator_matrix!(@row $a $all)),+].concat()
    };
    (@row $a:ident [$($b:ident)+]) => {{
        type A = <$a as Dimension>::Quantity;
        [$((stringify!($a), stringify!($b), {
            type B = <$b as Dimension>::Quantity;
            [
                add::Probe::<A, B>::EXISTS,
                sub::Probe::<A, B>::EXISTS,
                mul::Probe::<A, B>::EXISTS,
                div::Probe::<A, B>::EXISTS,
                eq::Probe::<A, B>::EXISTS,
                ord::Probe::<A, B>::EXISTS,
            ]
        })),+]
    }};
}

/// An operator exists only where it has a meaning, so `Length + Time` doesn't
/// compile, and every one that exists is tested above.
#[test]
fn no_other_operators_exist() {
    let mut products = products::pairs();
    // Tested in `core_properties.rs`.
    products.insert(("DimensionlessDimension", "DimensionlessDimension"));
    let mut quotients = quotients::pairs();
    // The inverted ones, tested in
    // `potential_divided_by_power_or_energy_is_inverted`.
    quotients.insert(("ElectricPotentialDimension", "PowerDimension"));
    quotients.insert(("ElectricPotentialDimension", "EnergyDimension"));

    let mut wrong = Vec::new();
    for (a, b, exists) in with_all_dimensions!(operator_matrix) {
        let same = a == b;
        let product = products.contains(&(a, b)) || products.contains(&(b, a));
        let quotient = same || quotients.contains(&(a, b));
        let expected = [same, same, product, quotient, same, same];
        if exists != expected {
            wrong.push(format!("{a}, {b}: {exists:?}, expected {expected:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "[+, -, *, /, ==, <]:\n{}",
        wrong.join("\n")
    );
}
