//! Type-safe quantities and units of measure.
//!
//! rquants is a port of the Scala library [squants](https://github.com/typelevel/squants).
//! Each quantity is a separate type. Operators between quantities return the
//! correct type, so the compiler finds dimension errors.
//!
//! ```rust
//! use rquants::prelude::*;
//!
//! // Length / Time gives Velocity.
//! let speed = Length::meters(100.0) / Time::seconds(9.58);
//! assert!((speed.to_meters_per_second() - 10.438).abs() < 0.001);
//!
//! // Power * Time gives Energy.
//! let energy = Power::kilowatts(1.5) * Time::hours(3.0);
//! assert!((energy.to_kilowatt_hours() - 4.5).abs() < 1e-10);
//!
//! // Extension methods on f64.
//! let force = 10.0.kilograms() * 9.8.meters_per_second_squared();
//! assert!((force.to_newtons() - 98.0).abs() < 1e-10);
//! ```
//!
//! Operators that make no physical sense don't exist:
//!
//! ```rust,compile_fail,E0308
//! use rquants::prelude::*;
//!
//! let nonsense = Length::meters(100.0) + Time::seconds(9.58);
//! ```
//!
//! # Units
//!
//! Each value keeps the unit that you gave it. Use `to_<unit>()` to read the
//! value in a different unit. Use [`Quantity::in_unit`] to change the unit.
//! Equality and ordering compare the physical value.
//!
//! ```rust
//! use rquants::prelude::*;
//!
//! let marathon = Length::kilometers(42.195);
//! assert!((marathon.to_miles() - 26.219).abs() < 0.001);
//! assert_eq!(Length::meters(1000.0), Length::kilometers(1.0));
//!
//! let parsed: Length = "42.195 km".parse().unwrap();
//! assert_eq!(parsed, marathon);
//! ```
//!
//! # Cargo features
//!
//! - `serde`: serializes quantities as strings, for example `"100 m"`.
//!
//! # Limitations
//!
//! - All values are `f64`. Do not use [`market::Money`] for accounting.
//! - [`thermal::Temperature`] does not implement [`Quantity`], because its
//!   conversions are not linear.

// Module names intentionally mirror their parent (e.g., energy::energy, mass::mass)
// to match the Scala squants source structure.
#![allow(clippy::module_inception)]

pub mod core;
pub mod electro;
pub mod energy;
pub mod information;
mod macros;
pub mod market;
pub mod mass;
pub mod motion;
pub mod photo;
pub mod prelude;
pub mod radio;
mod relations;
pub mod space;
pub mod systems;
pub mod thermal;
pub mod time;

#[cfg(kani)]
mod verification;

// Re-export commonly used items at crate root
pub use crate::core::error::{QuantityError, QuantityParseError};
pub use crate::core::{Dimension, Quantity, UnitOfMeasure};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(doctest)]
#[doc = include_str!("../TUTORIAL.md")]
struct TutorialDoctests;
