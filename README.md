# rquants

[![crates.io](https://img.shields.io/crates/v/rquants.svg)](https://crates.io/crates/rquants)
[![docs.rs](https://img.shields.io/docsrs/rquants)](https://docs.rs/rquants)
[![CI](https://github.com/michaelzg/rquants/actions/workflows/ci.yml/badge.svg)](https://github.com/michaelzg/rquants/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/badge/rustc-1.98+-orange.svg)](https://blog.rust-lang.org/)

Type-safe quantities and units of measure for Rust.
rquants is a port of the Scala library [squants](https://github.com/typelevel/squants).

```toml
[dependencies]
rquants = "0.1"
```

## Example

```rust
use rquants::prelude::*;

let distance = Length::kilometers(42.195);
let time = Time::hours(2.0);

// Length / Time gives Velocity.
let speed = distance / time;
assert!((speed.to_kilometers_per_hour() - 21.0975).abs() < 1e-9);

// Mass * Acceleration gives Force.
let force = 75.0.kilograms() * 9.80665.meters_per_second_squared();
assert!((force.to_newtons() - 735.49875).abs() < 1e-9);

// Equality compares the physical value, not the unit.
assert_eq!(Length::meters(1000.0), Length::kilometers(1.0));

// Parse a quantity from a string.
let height: Length = "8848 m".parse().unwrap();
assert!((height.to_feet() - 29028.87).abs() < 0.01);
```

`Length + Time` does not compile. The compiler finds dimension errors.

## Features

- More than 50 quantity types and 250 units in 11 domains.
- Operators return the correct type: `Length / Time` is `Velocity`.
- Each value keeps its unit. Conversion occurs only when you ask for it.
- Extension methods on `f64`: `100.0.meters()`, `5.0.seconds()`.
- Approximate equality with `ApproxEq::approx_eq`.
- `FromStr`, `Display`, `Sum`, and comparison across units.
- Temperature with scale (thermometer) and degree (difference) conversions.
- Money, exchange rates, and `Price<Q>` for the price of any quantity.
- No required dependencies. Optional `serde` support.

## Domains

| Module        | Quantities |
|---------------|------------|
| `time`        | `Time`, `Frequency` |
| `space`       | `Length`, `Area`, `Volume`, `Angle`, `SolidAngle` |
| `mass`        | `Mass`, `Density`, `AreaDensity`, `ChemicalAmount`, `MomentOfInertia` |
| `motion`      | `Velocity`, `Acceleration`, `Force`, `Momentum`, `Pressure` |
| `energy`      | `Energy`, `Power`, `PowerRamp`, `SpecificEnergy`, `EnergyDensity`, `PowerDensity`, `MolarEnergy` |
| `thermal`     | `Temperature`, `ThermalCapacity` |
| `electro`     | `ElectricCurrent`, `ElectricCharge`, `ElectricPotential`, `ElectricalResistance`, `ElectricalConductance`, `Capacitance`, `Inductance`, `MagneticFlux`, `MagneticFluxDensity`, `Resistivity`, `Conductivity` |
| `information` | `Information`, `DataRate` |
| `radio`       | `Activity`, `Dose`, `Irradiance`, `Radiance`, `RadiantIntensity`, `SpectralPower`, `SpectralIrradiance`, `ParticleFlux` |
| `photo`       | `LuminousIntensity`, `LuminousFlux`, `Illuminance`, `Luminance`, `LuminousEnergy`, `LuminousExposure` |
| `market`      | `Money`, `Currency`, `CurrencyExchangeRate`, `Price<Q>` |

## rquants or uom?

[`uom`](https://crates.io/crates/uom) is the most-used units crate. Use the table to select one.

|                         | rquants                          | uom                                |
|-------------------------|----------------------------------|------------------------------------|
| Unit storage            | Value and unit, set at run time  | SI base unit only                  |
| Numeric type            | `f64`                            | Generic (`f32`, `f64`, integers, rationals) |
| Cost                    | One unit tag per value           | Zero cost                          |
| `no_std`                | No                               | Yes                                |
| Money and prices        | Yes                              | No                                 |
| API                     | `Length::meters(5.0)`            | `Length::new::<meter>(5.0)`        |

Use rquants for readable application code, runtime unit selection, or prices.
Use uom for embedded targets, generic numeric types, or zero-cost code.

## Cargo features

| Feature | Effect |
|---------|--------|
| `serde` | Serializes quantities as strings, for example `"100 m"`. |

## Limitations

- `Money` uses `f64`. Do not use it for accounting. Use a decimal type at system boundaries.
- `Money + Money` returns `Result`. Different currencies give an error.
- `Temperature` does not implement `Quantity`, because its conversions are not linear.
- Some squants quantities are not available yet, for example `Torque` and `VolumeFlow`.
- `QuantityRange::shift`, `expand`, `increment`, `decrement` and `divide` can return an
  empty or inverted range, for example when you expand by a negative amount.
  See [VERIFICATION.md](VERIFICATION.md#9-range-operations-can-break-the-lower--upper-invariant-open).
- `ElectricPotential / Power` and `ElectricPotential / Energy` compute the inverse, as squants
  does. See [VERIFICATION.md](VERIFICATION.md#15-dividing-a-potential-by-a-power-or-energy-is-inverted-open).
- `Money / Price` does not check that the currencies match.
- Unit and currency enums are `#[non_exhaustive]`. New units can come in minor releases.
  When you match on a unit, add a `_` arm.

## Verification

Property tests in [tests](tests) cover every quantity, unit and operator. rquants also has [Kani](https://github.com/model-checking/kani)
proofs for range invariants, `max`/`min`, conversion overflow, exchange rates and
parsing. They check every `f64`, including NaN, infinities and subnormals. Conversion
properties a solver can't prove are tested on every unit pair across the whole `f64`
range instead. Read [VERIFICATION.md](VERIFICATION.md) for what each covers and the
bugs they found.

## Coming from squants

Read [TUTORIAL.md](TUTORIAL.md). It shows each squants feature and its rquants equivalent.

## Examples

```bash
cargo run --example basic_usage
```

The [examples](examples) directory has one example for each domain.

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

This software is provided "as is", without warranty of any kind.
