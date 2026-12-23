//! Thermal capacity (entropy) quantity and units.
use std::ops::Mul;

crate::quantity! {
    /// A quantity of thermal capacity (also represents entropy).
    ///
    /// Thermal capacity represents the ability of a substance to store thermal energy
    /// per unit of temperature change.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::thermal::thermal_capacity::{ThermalCapacity, ThermalCapacityUnit};
    /// use rquants::thermal::temperature::Temperature;
    /// use rquants::core::Quantity;
    ///
    /// let tc = ThermalCapacity::joules_per_kelvin(4186.0); // water, ~1 kg
    /// let temp = Temperature::kelvin(300.0);
    ///
    /// // Energy = ThermalCapacity * Temperature
    /// let energy = tc * temp;
    /// assert!((energy.to_joules() - 1_255_800.0).abs() < 1.0);
    /// ```
    pub quantity ThermalCapacity {
        unit: ThermalCapacityUnit;
        dimension: ThermalCapacityDimension;
        conversions: ThermalCapacityConversions;
        name: "ThermalCapacity";
        primary: JoulesPerKelvin;
        si: JoulesPerKelvin;

        units {
            /// Joules per kelvin (J/K) - SI unit
            JoulesPerKelvin {
                symbol: "J/K",
                factor: 1.0,
                ctor: joules_per_kelvin,
                to: to_joules_per_kelvin,
                si: true
            }
        }
    }
}

// ThermalCapacity * Temperature = Energy
use super::temperature::Temperature;
use crate::energy::Energy;

impl Mul<Temperature> for ThermalCapacity {
    type Output = Energy;

    fn mul(self, rhs: Temperature) -> Self::Output {
        Energy::joules(self.to_joules_per_kelvin() * rhs.to_kelvin_scale())
    }
}
