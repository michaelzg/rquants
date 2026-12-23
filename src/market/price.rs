//! Price functionality - represents money per unit of quantity.

use super::money::Money;
use crate::core::Quantity;
use std::fmt;
use std::ops::{Div, Mul};

/// Represents a price - the ratio of Money to some Quantity.
///
/// A Price is generic over any quantity type Q and represents
/// how much money is required per unit of that quantity.
///
/// # Example
///
/// ```rust
/// use rquants::prelude::*;
///
/// let price = Price::new(Money::usd(10.0), Length::meters(1.0));
/// let cost = price * Length::meters(5.0);
/// assert_eq!(cost.to_amount(), 50.0);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Price<Q: Quantity> {
    money: Money,
    quantity: Q,
}

impl<Q: Quantity + Mul<f64, Output = Q>> Price<Q> {
    /// Creates a new Price.
    ///
    /// # Arguments
    ///
    /// * `money` - The money amount
    /// * `quantity` - The quantity amount
    pub fn new(money: Money, quantity: Q) -> Self {
        Self { money, quantity }
    }

    /// Returns the money component of this price.
    pub fn money(&self) -> Money {
        self.money
    }

    /// Returns the quantity component of this price.
    pub fn quantity(&self) -> Q {
        self.quantity
    }

    /// Returns the price per primary quantity unit.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let price = Price::new(Money::usd(10.0), Length::meters(2.0));
    /// assert_eq!(price.per_unit_amount(), 5.0);
    /// ```
    pub fn per_unit_amount(&self) -> f64 {
        self.money.to_amount() / self.quantity.to_primary()
    }

    /// Calculates how much quantity can be purchased with the given money.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let price = Price::new(Money::usd(10.0), Length::meters(1.0));
    /// let budget = Money::usd(25.0);
    /// let qty = price.in_currency(budget);
    /// assert_eq!(qty.value(), 2.5);
    /// ```
    pub fn in_currency(&self, money: Money) -> Q {
        money / *self
    }
}

impl<Q: Quantity + Mul<f64, Output = Q>> PartialEq for Price<Q> {
    fn eq(&self, other: &Self) -> bool {
        self.money.currency() == other.money.currency()
            && self.per_unit_amount() == other.per_unit_amount()
    }
}

impl<Q: Quantity + Mul<f64, Output = Q>> fmt::Display for Price<Q> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.money, self.quantity)
    }
}

// Price * Quantity = Money
impl<Q: Quantity + Mul<f64, Output = Q>> Mul<Q> for Price<Q> {
    type Output = Money;

    fn mul(self, rhs: Q) -> Self::Output {
        let ratio = rhs.to_primary() / self.quantity.to_primary();
        self.money * ratio
    }
}

// Price * f64 = Price (scale the money)
impl<Q: Quantity + Mul<f64, Output = Q>> Mul<f64> for Price<Q> {
    type Output = Price<Q>;

    fn mul(self, rhs: f64) -> Self::Output {
        Price::new(self.money * rhs, self.quantity)
    }
}

// f64 * Price = Price
impl<Q: Quantity + Mul<f64, Output = Q>> Mul<Price<Q>> for f64 {
    type Output = Price<Q>;

    fn mul(self, rhs: Price<Q>) -> Self::Output {
        rhs * self
    }
}

// Price / f64 = Price (scale the money)
impl<Q: Quantity + Mul<f64, Output = Q>> Div<f64> for Price<Q> {
    type Output = Price<Q>;

    fn div(self, rhs: f64) -> Self::Output {
        Price::new(self.money / rhs, self.quantity)
    }
}

// Money / Quantity = Price
impl<Q: Quantity + Mul<f64, Output = Q>> Div<Q> for Money {
    type Output = Price<Q>;

    fn div(self, rhs: Q) -> Self::Output {
        Price::new(self, rhs)
    }
}

// Money / Price = Quantity
impl<Q: Quantity + Mul<f64, Output = Q>> Div<Price<Q>> for Money {
    type Output = Q;

    fn div(self, rhs: Price<Q>) -> Self::Output {
        let ratio = self.to_amount() / rhs.money.to_amount();
        rhs.quantity * ratio
    }
}
