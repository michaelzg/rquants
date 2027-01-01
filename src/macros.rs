//! Internal macros for generating quantity boilerplate.

#[doc(hidden)]
#[macro_export]
macro_rules! quantity {
    (
        $(#[$quantity_meta:meta])*
        pub quantity $quantity:ident {
            $(#[$unit_type_meta:meta])*
            unit: $unit:ident;
            $(#[$dimension_meta:meta])*
            dimension: $dimension:ident;
            $(#[$conversions_meta:meta])*
            conversions: $conversions:ident;
            name: $name:expr;
            primary: $primary:ident;
            si: $si_unit:ident;

            units {
                $(
                    $(#[$unit_meta:meta])*
                    $unit_variant:ident {
                        symbol: $symbol:expr,
                        factor: $factor:expr,
                        ctor: $ctor:ident,
                        to: $to:ident,
                        si: $is_si:expr
                    }
                ),+ $(,)?
            }
        }
    ) => {
        #[doc = concat!("Units of [`", stringify!($quantity), "`].")]
        $(#[$unit_type_meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $unit {
            $(
                $(#[$unit_meta])*
                $unit_variant,
            )+
        }

        impl $unit {
            /// Every unit, in declaration order.
            pub const ALL: &'static [$unit] = &[
                $($unit::$unit_variant,)+
            ];

            /// Returns the symbol of this unit, as `Display` prints it.
            pub fn symbol(&self) -> &'static str {
                match self {
                    $($unit::$unit_variant => $symbol,)+
                }
            }

            /// Returns the size of this unit in the primary unit.
            pub fn conversion_factor(&self) -> f64 {
                match self {
                    $($unit::$unit_variant => $factor,)+
                }
            }

            /// Returns true if this is the primary unit, whose factor is 1.
            pub fn is_primary(&self) -> bool {
                matches!(self, $unit::$primary)
            }

            /// Returns true if this is an SI unit.
            pub fn is_si(&self) -> bool {
                match self {
                    $($unit::$unit_variant => $is_si,)+
                }
            }
        }

        impl ::std::fmt::Display for $unit {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(self.symbol())
            }
        }

        impl $crate::core::UnitOfMeasure for $unit {
            fn symbol(&self) -> &'static str {
                $unit::symbol(self)
            }

            fn conversion_factor(&self) -> f64 {
                $unit::conversion_factor(self)
            }

            fn is_primary(&self) -> bool {
                $unit::is_primary(self)
            }

            fn is_si(&self) -> bool {
                $unit::is_si(self)
            }
        }

        $(#[$quantity_meta])*
        #[derive(Debug, Clone, Copy)]
        pub struct $quantity {
            value: f64,
            unit: $unit,
        }

        impl $quantity {
            /// Creates a new quantity with the given value and unit.
            pub const fn new_const(value: f64, unit: $unit) -> Self {
                Self { value, unit }
            }

            $(
                $(#[$unit_meta])*
                pub fn $ctor(value: f64) -> Self {
                    Self::new_const(value, $unit::$unit_variant)
                }

                $(#[$unit_meta])*
                pub fn $to(&self) -> f64 {
                    $crate::core::Quantity::to(self, $unit::$unit_variant)
                }
            )+
        }

        impl ::std::fmt::Display for $quantity {
            /// Formatting options such as precision and width apply to the
            /// value: `{:.2}` gives `1.23 m`.
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                ::std::fmt::Display::fmt(&self.value, f)?;
                write!(f, " {}", self.unit)
            }
        }

        impl ::std::cmp::PartialEq for $quantity {
            fn eq(&self, other: &Self) -> bool {
                $crate::core::Quantity::to_primary(self)
                    == $crate::core::Quantity::to_primary(other)
            }
        }

        impl ::std::cmp::PartialOrd for $quantity {
            fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> {
                $crate::core::Quantity::to_primary(self)
                    .partial_cmp(&$crate::core::Quantity::to_primary(other))
            }
        }

        impl $crate::core::Quantity for $quantity {
            type Unit = $unit;

            fn new(value: f64, unit: Self::Unit) -> Self {
                Self { value, unit }
            }

            fn value(&self) -> f64 {
                self.value
            }

            fn unit(&self) -> Self::Unit {
                self.unit
            }
        }

        impl ::std::ops::Add for $quantity {
            type Output = $quantity;

            fn add(self, rhs: Self) -> Self::Output {
                let rhs = $crate::core::Quantity::to(&rhs, self.unit);
                $quantity::new_const(self.value + rhs, self.unit)
            }
        }

        impl ::std::ops::AddAssign for $quantity {
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl ::std::ops::Sub for $quantity {
            type Output = $quantity;

            fn sub(self, rhs: Self) -> Self::Output {
                let rhs = $crate::core::Quantity::to(&rhs, self.unit);
                $quantity::new_const(self.value - rhs, self.unit)
            }
        }

        impl ::std::ops::SubAssign for $quantity {
            fn sub_assign(&mut self, rhs: Self) {
                *self = *self - rhs;
            }
        }

        impl ::std::ops::Mul<f64> for $quantity {
            type Output = $quantity;

            fn mul(self, rhs: f64) -> Self::Output {
                $quantity::new_const(self.value * rhs, self.unit)
            }
        }

        impl ::std::ops::MulAssign<f64> for $quantity {
            fn mul_assign(&mut self, rhs: f64) {
                self.value *= rhs;
            }
        }

        impl ::std::ops::Mul<$quantity> for f64 {
            type Output = $quantity;

            fn mul(self, rhs: $quantity) -> Self::Output {
                rhs * self
            }
        }

        impl ::std::ops::Div<f64> for $quantity {
            type Output = $quantity;

            fn div(self, rhs: f64) -> Self::Output {
                $quantity::new_const(self.value / rhs, self.unit)
            }
        }

        impl ::std::ops::DivAssign<f64> for $quantity {
            fn div_assign(&mut self, rhs: f64) {
                self.value /= rhs;
            }
        }

        impl ::std::ops::Div<$quantity> for $quantity {
            type Output = f64;

            fn div(self, rhs: $quantity) -> Self::Output {
                $crate::core::Quantity::to_primary(&self)
                    / $crate::core::Quantity::to_primary(&rhs)
            }
        }

        impl ::std::ops::Neg for $quantity {
            type Output = $quantity;

            fn neg(self) -> Self::Output {
                $quantity::new_const(-self.value, self.unit)
            }
        }

        impl ::std::iter::Sum for $quantity {
            fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
                let total = iter.fold(0.0, |total, quantity| {
                    total + $crate::core::Quantity::to_primary(&quantity)
                });
                $quantity::new_const(total, $unit::$primary)
            }
        }

        impl<'a> ::std::iter::Sum<&'a $quantity> for $quantity {
            fn sum<I: Iterator<Item = &'a $quantity>>(iter: I) -> Self {
                iter.copied().sum()
            }
        }

        impl ::std::str::FromStr for $quantity {
            type Err = $crate::core::error::QuantityParseError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                <$dimension as $crate::core::Dimension>::parse(s)
            }
        }

        #[cfg(feature = "serde")]
        impl ::serde::Serialize for $quantity {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                serializer.serialize_str(&self.to_string())
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> ::serde::Deserialize<'de> for $quantity {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                let s = <::std::string::String as ::serde::Deserialize>::deserialize(deserializer)?;
                <Self as ::std::str::FromStr>::from_str(&s)
                    .map_err(::serde::de::Error::custom)
            }
        }

        #[doc = concat!("The dimension of [`", stringify!($quantity), "`]: its units and parsing.")]
        $(#[$dimension_meta])*
        pub struct $dimension;

        impl $crate::core::Dimension for $dimension {
            type Quantity = $quantity;
            type Unit = $unit;

            fn name() -> &'static str {
                $name
            }

            fn primary_unit() -> Self::Unit {
                $unit::$primary
            }

            fn si_unit() -> Self::Unit {
                $unit::$si_unit
            }

            fn units() -> &'static [Self::Unit] {
                $unit::ALL
            }
        }

        #[doc = concat!("Methods on `f64` that create a [`", stringify!($quantity), "`].")]
        $(#[$conversions_meta])*
        pub trait $conversions {
            $(
                $(#[$unit_meta])*
                fn $ctor(self) -> $quantity;
            )+
        }

        impl $conversions for f64 {
            $(
                fn $ctor(self) -> $quantity {
                    $quantity::$ctor(self)
                }
            )+
        }
    };
}
