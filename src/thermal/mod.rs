//! Temperature and thermal capacity.
//!
//! Temperature scales have different zero points. Thus, there are two types of conversion:
//!
//! - **Scale conversion** includes the zero offset. A reading of 5 °C is 41 °F.
//! - **Degree conversion** does not include the offset. A change of 5 °C is a change of 9 °F.
//!
//! Addition and subtraction use the right operand as a degree value.
//! Thus, you can mix scales in one expression.

pub mod temperature;
pub mod thermal_capacity;

pub use temperature::{Temperature, TemperatureConversions, TemperatureScale};
pub use thermal_capacity::{ThermalCapacity, ThermalCapacityConversions, ThermalCapacityUnit};
