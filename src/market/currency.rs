//! Currency definitions for money quantities.

use std::fmt;

macro_rules! currencies {
    ($($(#[$meta:meta])* $code:ident, $name:literal, $symbol:literal, $decimals:literal;)+) => {
        /// Currency represents a unit of money.
        ///
        /// Each currency has a code (e.g., "USD"), name (e.g., "US Dollar"),
        /// symbol (e.g., "$"), and the number of decimal places for formatting.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Currency {
            $($(#[$meta])* $code,)+
        }

        impl Currency {
            /// All available currencies.
            pub const ALL: &'static [Currency] = &[$(Currency::$code),+];

            /// Returns the currency code (e.g., "USD").
            pub fn code(&self) -> &'static str {
                match self {
                    $(Currency::$code => stringify!($code),)+
                }
            }

            /// Returns the full currency name (e.g., "US Dollar").
            pub fn name(&self) -> &'static str {
                match self {
                    $(Currency::$code => $name,)+
                }
            }

            /// Returns the currency symbol (e.g., "$").
            pub fn symbol(&self) -> &'static str {
                match self {
                    $(Currency::$code => $symbol,)+
                }
            }

            /// Returns the number of decimal places used for formatting (e.g., 2 for USD, 0 for JPY).
            pub fn format_decimals(&self) -> u8 {
                match self {
                    $(Currency::$code => $decimals,)+
                }
            }
        }
    };
}

currencies! {
    /// United States Dollar
    USD, "US Dollar", "$", 2;
    /// Euro
    EUR, "Euro", "€", 2;
    /// British Pound Sterling
    GBP, "British Pound Sterling", "£", 2;
    /// Japanese Yen
    JPY, "Japanese Yen", "¥", 0;
    /// Swiss Franc
    CHF, "Swiss Franc", "CHF", 2;
    /// Canadian Dollar
    CAD, "Canadian Dollar", "C$", 2;
    /// Australian Dollar
    AUD, "Australian Dollar", "A$", 2;
    /// Chinese Yuan Renminbi
    CNY, "Chinese Yuan Renminbi", "¥", 2;
    /// Indian Rupee
    INR, "Indian Rupee", "₹", 2;
    /// Bitcoin
    BTC, "Bitcoin", "₿", 8;
}

impl Currency {
    /// Attempts to parse a currency from a code string.
    pub fn from_code(code: &str) -> Option<Currency> {
        Self::ALL
            .iter()
            .find(|currency| currency.code() == code)
            .copied()
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code())
    }
}
