//! Money quantity and operations.

use super::currency::Currency;
use crate::core::error::QuantityError;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Represents a quantity of money in a specific currency.
///
/// Money is unique among quantities in that it uses a Currency instead of
/// a simple UnitOfMeasure. This is because exchange rates between currencies
/// are not fixed and must be supplied at runtime.
///
/// # Example
///
/// ```rust
/// use rquants::prelude::*;
///
/// let price = Money::usd(100.0);
/// let tax = Money::usd(10.0);
/// let total = (price + tax).unwrap();
/// assert_eq!(total.to_amount(), 110.0);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Money {
    amount: f64,
    currency: Currency,
}

impl Money {
    /// Creates a new Money quantity.
    pub fn new(amount: f64, currency: Currency) -> Self {
        Self { amount, currency }
    }

    /// Returns the amount of money.
    pub fn to_amount(&self) -> f64 {
        self.amount
    }

    /// Returns the currency of this money.
    pub fn currency(&self) -> Currency {
        self.currency
    }

    /// Returns a formatted string with the currency symbol.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rquants::prelude::*;
    ///
    /// let money = Money::usd(123.456);
    /// assert_eq!(money.to_formatted_string(), "$123.46");
    /// ```
    pub fn to_formatted_string(&self) -> String {
        let decimals = self.currency.format_decimals() as usize;
        format!("{}{:.decimals$}", self.currency.symbol(), self.amount)
    }

    /// Checks if this money can be operated with another (same currency).
    fn can_operate_with(&self, other: &Money) -> Result<(), QuantityError> {
        if self.currency == other.currency {
            Ok(())
        } else {
            Err(QuantityError::UnsupportedOperation(format!(
                "Cannot operate on different currencies: {} and {}",
                self.currency.code(),
                other.currency.code()
            )))
        }
    }

    /// Adds two money amounts, returning an error if currencies differ.
    pub fn checked_add(self, rhs: Money) -> Result<Money, QuantityError> {
        self.can_operate_with(&rhs)?;
        Ok(Money::new(self.amount + rhs.amount, self.currency))
    }

    /// Subtracts two money amounts, returning an error if currencies differ.
    pub fn checked_sub(self, rhs: Money) -> Result<Money, QuantityError> {
        self.can_operate_with(&rhs)?;
        Ok(Money::new(self.amount - rhs.amount, self.currency))
    }

    /// Divides two money amounts, returning an error if currencies differ.
    pub fn checked_ratio(self, rhs: Money) -> Result<f64, QuantityError> {
        self.can_operate_with(&rhs)?;
        Ok(self.amount / rhs.amount)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency.code())
    }
}

impl PartialEq for Money {
    fn eq(&self, other: &Self) -> bool {
        self.currency == other.currency && self.amount == other.amount
    }
}

impl PartialOrd for Money {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self.currency != other.currency {
            None
        } else {
            self.amount.partial_cmp(&other.amount)
        }
    }
}

// Arithmetic operations - only work on same currency

impl Add for Money {
    type Output = Result<Money, QuantityError>;

    fn add(self, rhs: Self) -> Self::Output {
        self.checked_add(rhs)
    }
}

impl Sub for Money {
    type Output = Result<Money, QuantityError>;

    fn sub(self, rhs: Self) -> Self::Output {
        self.checked_sub(rhs)
    }
}

impl Mul<f64> for Money {
    type Output = Money;

    fn mul(self, rhs: f64) -> Self::Output {
        Money::new(self.amount * rhs, self.currency)
    }
}

impl Mul<Money> for f64 {
    type Output = Money;

    fn mul(self, rhs: Money) -> Self::Output {
        Money::new(self * rhs.amount, rhs.currency)
    }
}

impl Div<f64> for Money {
    type Output = Money;

    fn div(self, rhs: f64) -> Self::Output {
        Money::new(self.amount / rhs, self.currency)
    }
}

impl Div<Money> for Money {
    type Output = Result<f64, QuantityError>;

    fn div(self, rhs: Money) -> Self::Output {
        self.checked_ratio(rhs)
    }
}

impl Neg for Money {
    type Output = Money;

    fn neg(self) -> Self::Output {
        Money::new(-self.amount, self.currency)
    }
}

macro_rules! money_constructors {
    ($($(#[$meta:meta])* $ctor:ident => $currency:ident;)+) => {
        impl Money {
            $(
                $(#[$meta])*
                pub fn $ctor(amount: f64) -> Self {
                    Self::new(amount, Currency::$currency)
                }
            )+
        }

        /// Extension trait for creating Money quantities from numeric types.
        pub trait MoneyConversions {
            $(
                $(#[$meta])*
                fn $ctor(self) -> Money;
            )+
        }

        impl MoneyConversions for f64 {
            $(
                fn $ctor(self) -> Money {
                    Money::$ctor(self)
                }
            )+
        }
    };
}

money_constructors! {
    /// Creates Money in US Dollars.
    usd => USD;
    /// Creates Money in Euros.
    eur => EUR;
    /// Creates Money in British Pounds.
    gbp => GBP;
    /// Creates Money in Japanese Yen.
    jpy => JPY;
    /// Creates Money in Swiss Francs.
    chf => CHF;
    /// Creates Money in Canadian Dollars.
    cad => CAD;
    /// Creates Money in Australian Dollars.
    aud => AUD;
    /// Creates Money in Chinese Yuan.
    cny => CNY;
    /// Creates Money in Indian Rupees.
    inr => INR;
    /// Creates Money in Bitcoin.
    btc => BTC;
}
