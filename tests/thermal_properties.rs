//! Properties of temperature scales, degrees and thermal capacity.

mod support;

use proptest::prelude::*;
use proptest::sample::select;
use rquants::prelude::*;
use support::dimensions::*;
use support::*;

/// Magnitude below which the scale offsets (up to 459.67) dominate rounding.
const OFFSET: f64 = 1e3;

fn scale() -> impl Strategy<Value = TemperatureScale> {
    select(TemperatureScale::ALL)
}

fn temperature() -> impl Strategy<Value = Temperature> {
    (everyday(), scale()).prop_map(|(value, scale)| Temperature::new(value, scale))
}

/// Degrees of `scale` per kelvin.
fn degrees_per_kelvin(scale: TemperatureScale) -> f64 {
    match scale {
        TemperatureScale::Kelvin | TemperatureScale::Celsius => 1.0,
        _ => 1.8,
    }
}

proptest! {
    #![proptest_config(config(512))]

    #[test]
    fn scale_conversion_round_trips(t in temperature(), via in scale()) {
        let converted = t.in_scale(via);
        prop_assert_eq!(converted.scale(), via);
        prop_assert!(same_value(converted.value(), t.to_scale(via)));
        let size = t.value().abs().max(OFFSET) * 2.0;
        prop_assert!(close_at(converted.to_scale(t.scale()), t.value(), size));
        // Going through a third scale gives the same reading.
        prop_assert!(close_at(
            converted.to_kelvin_scale(),
            t.to_kelvin_scale(),
            size
        ));
    }

    /// Two readings differ by the same amount in every scale, up to the size
    /// of the degree.
    #[test]
    fn scales_are_linear(a in temperature(), b in temperature(), target in scale()) {
        let kelvins = a.to_kelvin_scale() - b.to_kelvin_scale();
        let degrees = a.to_scale(target) - b.to_scale(target);
        let size = a.value().abs().max(b.value().abs()).max(OFFSET) * 8.0;
        prop_assert!(close_at(degrees, kelvins * degrees_per_kelvin(target), size));
    }

    /// Degree conversions ignore the offset.
    #[test]
    fn degree_conversion_is_proportional(t in temperature()) {
        let kelvins = t.value() / degrees_per_kelvin(t.scale());
        prop_assert!(close(t.to_kelvin_degrees(), kelvins));
        prop_assert!(close(t.to_celsius_degrees(), kelvins));
        prop_assert!(close(t.to_fahrenheit_degrees(), kelvins * 1.8));
        prop_assert!(close(t.to_rankine_degrees(), kelvins * 1.8));
    }

    /// The named accessors match the generic ones.
    #[test]
    fn named_accessors(t in temperature(), x in everyday()) {
        use TemperatureScale::*;
        prop_assert!(same_value(t.to_kelvin_scale(), t.to_scale(Kelvin)));
        prop_assert!(same_value(t.to_celsius_scale(), t.to_scale(Celsius)));
        prop_assert!(same_value(t.to_fahrenheit_scale(), t.to_scale(Fahrenheit)));
        prop_assert!(same_value(t.to_rankine_scale(), t.to_scale(Rankine)));
        prop_assert_eq!(t.in_kelvin().scale(), Kelvin);
        prop_assert_eq!(t.in_celsius().scale(), Celsius);
        prop_assert_eq!(t.in_fahrenheit().scale(), Fahrenheit);
        for (created, extension, scale) in [
            (Temperature::kelvin(x), x.kelvin(), Kelvin),
            (Temperature::celsius(x), x.celsius(), Celsius),
            (Temperature::fahrenheit(x), x.fahrenheit(), Fahrenheit),
            (Temperature::rankine(x), x.rankine(), Rankine),
        ] {
            prop_assert_eq!((created.value(), created.scale()), (x, scale));
            prop_assert_eq!((extension.value(), extension.scale()), (x, scale));
        }
    }

    /// The right operand of `+` and `-` is a difference in degrees.
    #[test]
    fn arithmetic(a in temperature(), b in temperature(), k in nonzero()) {
        let degrees = b.to_kelvin_degrees() * degrees_per_kelvin(a.scale());
        let size = a.value().abs().max(degrees.abs());
        prop_assert!(close_at((a + b).value(), a.value() + degrees, size));
        prop_assert!(close_at((a - b).value(), a.value() - degrees, size));
        prop_assert!(same_value((a * k).value(), a.value() * k));
        prop_assert!(same_value((k * a).value(), a.value() * k));
        prop_assert!(same_value((-a).value(), -a.value()));
        for result in [a + b, a - b, a * k, k * a, -a] {
            prop_assert_eq!(result.scale(), a.scale());
        }
    }

    #[test]
    fn ordering_compares_kelvin(a in temperature(), b in temperature()) {
        prop_assert_eq!(
            a.partial_cmp(&b),
            a.to_kelvin_scale().partial_cmp(&b.to_kelvin_scale())
        );
        prop_assert_eq!(a == b, a.to_kelvin_scale() == b.to_kelvin_scale());
    }

    /// Energy = capacity * absolute temperature, in either order.
    #[test]
    fn thermal_capacity_times_temperature(
        t in temperature(),
        capacity in quantity_of::<ThermalCapacityDimension>(everyday()),
    ) {
        let energy = capacity * t;
        prop_assert!(identical(t * capacity, energy));
        prop_assert!(close(
            energy.to_joules(),
            capacity.to_joules_per_kelvin() * t.to_kelvin_scale()
        ));
    }

    /// Kelvin has a space before its symbol and no degree sign.
    #[test]
    fn display(t in temperature()) {
        let separator = if t.scale() == TemperatureScale::Kelvin { " " } else { "" };
        prop_assert_eq!(t.to_string(), format!("{}{separator}{}", t.value(), t.scale()));
    }
}

/// The properties above hold for any offsets, so pin the real ones.
#[test]
fn fixed_points() {
    for (kelvin, celsius, fahrenheit, rankine) in [
        (0.0, -273.15, -459.67, 0.0),
        (273.15, 0.0, 32.0, 491.67),
        (373.15, 100.0, 212.0, 671.67),
        (233.15, -40.0, -40.0, 419.67),
    ] {
        for t in [
            Temperature::kelvin(kelvin),
            Temperature::celsius(celsius),
            Temperature::fahrenheit(fahrenheit),
            Temperature::rankine(rankine),
        ] {
            assert!((t.to_kelvin_scale() - kelvin).abs() < 1e-10);
            assert!((t.to_celsius_scale() - celsius).abs() < 1e-10);
            assert!((t.to_fahrenheit_scale() - fahrenheit).abs() < 1e-10);
            assert!((t.to_rankine_scale() - rankine).abs() < 1e-10);
        }
    }
    let symbols: Vec<_> = TemperatureScale::ALL.iter().map(|s| s.symbol()).collect();
    assert_eq!(symbols, ["K", "°C", "°F", "°R"]);
}

/// The same probes as the unit conversions in `quantity_properties.rs`.
#[test]
fn temperature_conversion_is_monotone_for_every_scale_pair() {
    let probes = probe_values();
    for &source in TemperatureScale::ALL {
        for &target in TemperatureScale::ALL {
            let converted: Vec<f64> = probes
                .iter()
                .map(|&value| Temperature::new(value, source).to_scale(target))
                .collect();
            for (pair, values) in converted.windows(2).zip(probes.windows(2)) {
                assert!(
                    pair[0].partial_cmp(&pair[1]) != Some(std::cmp::Ordering::Greater),
                    "{source:?} to {target:?} reorders {} and {}",
                    values[0],
                    values[1],
                );
            }
        }
    }
}
