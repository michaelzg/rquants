//! Properties of money, exchange rates and prices.

mod support;

use proptest::prelude::*;
use proptest::sample::select;
use rquants::prelude::*;
use support::dimensions::*;
use support::*;

fn currency() -> impl Strategy<Value = Currency> {
    select(Currency::ALL)
}

fn two_currencies() -> impl Strategy<Value = (Currency, Currency)> {
    (currency(), currency()).prop_filter("same currency", |(a, b)| a != b)
}

fn length() -> impl Strategy<Value = Length> {
    quantity_of::<LengthDimension>(nonzero())
}

fn same_money(a: Money, b: Money) -> bool {
    a.currency() == b.currency() && same_value(a.to_amount(), b.to_amount())
}

proptest! {
    #![proptest_config(config(512))]

    /// Money of one currency behaves like its amount.
    #[test]
    fn money_acts_like_its_amount(x in everyday(), y in everyday(), k in nonzero(), c in currency()) {
        let (a, b) = (Money::new(x, c), Money::new(y, c));
        prop_assert_eq!((a.to_amount(), a.currency()), (x, c));
        prop_assert!(same_money((a + b).unwrap(), Money::new(x + y, c)));
        prop_assert!(same_money((a - b).unwrap(), Money::new(x - y, c)));
        prop_assert!(same_money(a.checked_add(b).unwrap(), Money::new(x + y, c)));
        prop_assert!(same_money(a.checked_sub(b).unwrap(), Money::new(x - y, c)));
        prop_assert!(same_value((a / b).unwrap(), x / y));
        prop_assert!(same_value(a.checked_ratio(b).unwrap(), x / y));
        prop_assert!(same_money(a * k, Money::new(x * k, c)));
        prop_assert!(same_money(k * a, a * k));
        prop_assert!(same_money(a / k, Money::new(x / k, c)));
        prop_assert!(same_money(-a, Money::new(-x, c)));
        prop_assert_eq!(a.partial_cmp(&b), x.partial_cmp(&y));
        prop_assert_eq!(a == b, x == y);
        prop_assert_eq!(a.to_string(), format!("{x} {}", c.code()));
    }

    /// Mixing currencies is always an error, never a wrong amount.
    #[test]
    fn mixed_currencies_are_rejected(x in everyday(), y in everyday(), (c, d) in two_currencies()) {
        let (a, b) = (Money::new(x, c), Money::new(y, d));
        for error in [(a + b).unwrap_err(), (a - b).unwrap_err(), (a / b).unwrap_err()] {
            let message = error.to_string();
            prop_assert!(message.contains(c.code()) && message.contains(d.code()));
        }
        prop_assert!(a != b);
        prop_assert_eq!(a.partial_cmp(&b), None);
    }

    /// The formatted amount is the symbol, then the amount rounded to the
    /// currency's decimals.
    #[test]
    fn formatted_money_rounds_to_the_currency_decimals(x in -1e6..1e6f64, c in currency()) {
        let text = Money::new(x, c).to_formatted_string();
        let digits = text.strip_prefix(c.symbol()).unwrap();
        let decimals = c.format_decimals() as usize;
        prop_assert_eq!(digits.split_once('.').map_or(0, |(_, d)| d.len()), decimals);
        let rounded: f64 = digits.parse().unwrap();
        // Half a unit in the last decimal, plus the spacing of `f64`s near `x`.
        let tolerance = 0.5 * 10f64.powi(-(decimals as i32)) + 2.0 * f64::EPSILON * x.abs();
        prop_assert!((rounded - x).abs() <= tolerance);
    }

    /// A rate is valid when it is positive and both it and its inverse are
    /// normal numbers, for every `f64`.
    #[test]
    fn exchange_rate_validation(rate in prop_oneof![any_f64(), nonzero()], (base, counter) in two_currencies()) {
        let result = CurrencyExchangeRate::try_new(base, counter, rate);
        let valid = rate > 0.0 && rate.is_normal() && (1.0 / rate).is_normal();
        prop_assert_eq!(result.is_ok(), valid);
        if let Ok(result) = result {
            prop_assert_eq!((result.base(), result.counter(), result.rate()), (base, counter, rate));
            prop_assert_eq!(result.to_string(), format!("{base}/{counter} {rate}"));
            let inverse = result.inverse();
            prop_assert!(CurrencyExchangeRate::try_new(counter, base, inverse.rate()).is_ok());
            prop_assert_eq!((inverse.base(), inverse.counter()), (counter, base));
            prop_assert!(close(inverse.inverse().rate(), rate));
        }
        prop_assert!(CurrencyExchangeRate::try_new(base, base, rate).is_err());
    }

    #[test]
    fn exchange_converts_both_ways(
        rate in nonzero().prop_map(f64::abs),
        amount in everyday(),
        (base, counter) in two_currencies(),
        other in currency(),
    ) {
        let rate = CurrencyExchangeRate::new(base, counter, rate);
        let money = Money::new(amount, base);
        let converted = rate.convert(money).unwrap();
        prop_assert!(same_money(converted, Money::new(amount * rate.rate(), counter)));
        for back in [rate.convert(converted), rate.inverse().convert(converted)] {
            let back = back.unwrap();
            prop_assert_eq!(back.currency(), base);
            prop_assert!(close(back.to_amount(), amount));
        }
        prop_assert_eq!(
            rate.convert(Money::new(amount, other)).is_ok(),
            other == base || other == counter
        );
    }

    #[test]
    fn price_converts_between_money_and_quantity(
        amount in nonzero(),
        budget in nonzero(),
        c in currency(),
        per in length(),
        quantity in length(),
        k in nonzero(),
    ) {
        let price = Money::new(amount, c) / per;
        prop_assert!(same_money(price.money(), Money::new(amount, c)));
        prop_assert!(identical(price.quantity(), per));
        prop_assert!(close(price.per_unit_amount(), amount / per.to_meters()));
        prop_assert_eq!(price.to_string(), format!("{}/{per}", price.money()));

        let cost = price * quantity;
        prop_assert_eq!(cost.currency(), c);
        prop_assert!(close(cost.to_amount(), amount * (quantity / per)));
        prop_assert!(close((cost / price).to_meters(), quantity.to_meters()));

        let budget = Money::new(budget, c);
        prop_assert!(identical(price.in_currency(budget), budget / price));
        prop_assert!(close((price * (budget / price)).to_amount(), budget.to_amount()));

        prop_assert!(close(((price * k) * quantity).to_amount(), cost.to_amount() * k));
        prop_assert!(same_money((k * price).money(), (price * k).money()));
        prop_assert!(close(((price / k) * quantity).to_amount(), cost.to_amount() / k));

        // A price is a rate: scaling money and quantity by 2 leaves it equal.
        prop_assert_eq!(price, Price::new(price.money() * 2.0, per * 2.0));
        prop_assert!(price != price * 2.0);
        for &other in Currency::ALL.iter().filter(|&&other| other != c) {
            prop_assert!(price != Price::new(Money::new(amount, other), per));
        }
    }
}

#[test]
fn currency_table() {
    use Currency::*;
    let expected = [
        (USD, "USD", "US Dollar", "$", 2),
        (EUR, "EUR", "Euro", "€", 2),
        (GBP, "GBP", "British Pound Sterling", "£", 2),
        (JPY, "JPY", "Japanese Yen", "¥", 0),
        (CHF, "CHF", "Swiss Franc", "CHF", 2),
        (CAD, "CAD", "Canadian Dollar", "C$", 2),
        (AUD, "AUD", "Australian Dollar", "A$", 2),
        (CNY, "CNY", "Chinese Yuan Renminbi", "¥", 2),
        (INR, "INR", "Indian Rupee", "₹", 2),
        (BTC, "BTC", "Bitcoin", "₿", 8),
    ];
    assert_eq!(Currency::ALL.len(), expected.len());
    for (&currency, (variant, code, name, symbol, decimals)) in Currency::ALL.iter().zip(expected) {
        assert_eq!(currency, variant);
        assert_eq!((currency.code(), currency.name()), (code, name));
        assert_eq!(
            (currency.symbol(), currency.format_decimals()),
            (symbol, decimals)
        );
        assert_eq!(currency.to_string(), code);
        assert_eq!(Currency::from_code(code), Some(currency));
        assert_eq!(Currency::from_code(&code.to_lowercase()), None);
    }
}

#[test]
fn money_constructors_use_their_currency() {
    macro_rules! check {
        ($($ctor:ident => $currency:ident),+) => {$(
            assert!(same_money(Money::$ctor(2.5), Money::new(2.5, Currency::$currency)));
            assert!(same_money(2.5.$ctor(), Money::$ctor(2.5)));
        )+};
    }
    check!(usd => USD, eur => EUR, gbp => GBP, jpy => JPY, chf => CHF,
           cad => CAD, aud => AUD, cny => CNY, inr => INR, btc => BTC);
}

#[test]
#[should_panic(expected = "Invalid exchange rate: Unsupported operation")]
fn exchange_rate_new_panics_on_invalid_input() {
    CurrencyExchangeRate::new(Currency::USD, Currency::USD, 1.0);
}
