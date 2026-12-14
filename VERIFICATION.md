# Verification

rquants uses [Kani](https://github.com/model-checker/kani), a bounded model
checker for Rust, to prove properties for **every** input in a domain, not a
random sample of it. The proof harnesses are in
[`src/verification.rs`](src/verification.rs). They compile only under
`cfg(kani)`, so normal builds don't include them. CI runs them in the `Kani
proofs` job.

```bash
cargo install --locked kani-verifier
cargo kani setup
cargo kani                                   # all harnesses
cargo kani --harness range_new_enforces_invariant   # one harness
```

## What this adds over the other tests

The proptest suite (`tests/quantity_properties.rs`) samples 64 finite values
in `[-1e6, 1e6]` per dimension and compares results to a relative tolerance
of `1e-8`. That's a good check of everyday arithmetic, but it never reaches:

- NaN, ±infinity, ±0, subnormals, or magnitudes near `f64::MAX`;
- exact results, since it compares approximately;
- every unit pair, because it picks units by random index;
- invariants of the types, such as "a `QuantityRange` always has
  `lower < upper`" or "the inverse of an exchange rate is a valid exchange
  rate".

The harnesses target those gaps. Each one checks a contract that the docs
already promise, or that callers rely on, for all inputs of its type.

### Kani harnesses

| Harness | Property | Inputs |
| --- | --- | --- |
| `range_new_enforces_invariant` | `QuantityRange::new` returns `Ok` only when `lower < upper` | every `f64` × every length unit, for both bounds |
| `range_contract_preserves_invariant` | `contract` returns `Some` only for a valid range | every valid range × every amount |
| `range_divide_partitions_exactly` | `divide(n)` returns `n` contiguous, ordered, NaN-free parts that start at `lower` and end at `upper` | every valid range, `n` from 1 to 3 |
| `{length,energy,information}_max_min_return_an_input` | `max`/`min` return one of their inputs, bit for bit, and it's ≥ (or ≤) both | every `f64` × every unit, for both inputs |
| `{length,energy,information}_conversion_no_spurious_overflow` | a conversion whose true result fits in an `f64` never returns ±inf | every finite `f64` × every unit pair |
| `{length,energy,information}_conversion_is_monotone` | converting never reorders two values, when both results are normal numbers | every pair of `f64` × every unit pair |
| `temperature_conversion_is_monotone` | converting scales never reorders two temperatures | every pair of `f64` × every scale pair |
| `exchange_rate_inverse_is_valid` | `inverse()` of a valid rate is a valid rate | every `f64` rate × every currency pair |
| `parse_split_never_panics` | splitting a string into value and unit never panics, and a successful split is well formed | every UTF-8 string up to 6 bytes |

The generic harnesses run for length (factors from `1e-10` to `3e16`), energy
(`1.6e-19` for electron volts) and information (powers of 2 and 10), which
together cover the widest range of conversion factors.

### Exhaustive tests

Some properties are over a finite domain small enough to enumerate, so plain
tests check them on every `cargo test` run:

- `display_parse_round_trip_is_exact_for_every_unit`
  (`tests/quantity_properties.rs`): for every unit of every dimension, and for
  values including `±0`, subnormals, `±f64::MAX`, `±inf` and `NaN`, `Display`
  output parses back to the same unit and the same bits, with and without
  the space before the unit.
- `test_numeric_prefix_matches_f64_grammar` (`src/core/dimension.rs`): for
  every string of up to 5 characters over the float-literal alphabet (about
  830,000 strings), the number scanner consumes the whole string exactly when
  `f64::from_str` accepts it.

`tests/verification_regressions.rs` pins the counterexample for each bug
below, so every fix stays covered by `cargo test`.

## Bugs found

Each entry lists the counterexample, the harness or test that catches it, and
the fix. Every harness and regression test listed here fails on the code
before the fix.

### 1. `QuantityRange::new` accepted NaN bounds

`QuantityRange::new(Length::meters(f64::NAN), Length::meters(1.0))` returned
`Ok`. The guard was `lower >= upper`, and every comparison with NaN is false.
The type documents `lower < upper`.

- Caught by: `range_new_enforces_invariant`
- Fix: anything but `lower < upper` is an error, including NaN on either
  side.

### 2. `QuantityRange::divide` didn't cover the range exactly

The first part's lower bound and the last part's upper bound went through
`lower + step * i` and a unit round-trip, so they could miss the original
bounds by an ulp, leaving a sliver of the range in no part, or adding one
outside it. In a sweep of 7,000 simple ranges in feet and inches, 1,002 had
mismatched endpoints. Infinite ranges produced NaN parts
(`-inf + inf * 0`), and `[-f64::MAX, f64::MAX)` overflowed its step size.

- Caught by: `range_divide_partitions_exactly`
- Fix: the first and last parts reuse the original bounds. Each interior
  boundary is computed once and shared by the parts on either side, and is
  clamped so rounding can't put it out of order. The step falls back to
  `upper / n - lower / n` when `upper - lower` overflows.

### 3. `Quantity::max` and `min` could return a value smaller than an input

`max` returned `other.in_unit(self.unit())`, and that conversion rounds. For
`a = 4.1 ft` and `b` one ulp above `a`, in meters, `a.max(b)` came back equal
to `a`, so `a.max(b) < b`. In 100,000 samples, 7,705 broke "max is at least
both inputs". The conversion could also overflow:
`Length::nanometers(1.0).max(Length::meters(2e300))` returned `inf nm`.

- Caught by: `*_max_min_return_an_input`
- Fix: `max` and `min` return the winning input unchanged, the same contract
  as `Ord::max`. **Behavior change:** the result keeps the winner's unit
  instead of taking `self`'s unit. It compares the same as before.

### 4. Unit conversion overflowed when the result fit in an `f64`

Conversions go through the primary unit, so
`Length::kilometers(1e308).to(LengthUnit::AstronomicalUnits)` computed
`1e308 * 1000 = inf` first, and returned `inf` instead of about `6.7e299`.
At the other end, `1e-300 eV` in MeV went through a subnormal number of
joules and lost most of its precision.

- Caught by: `*_conversion_no_spurious_overflow`
- Fix: when the value in the primary unit would overflow or be subnormal,
  `convert_to` runs the same two steps on the value scaled by `2^±600`, then
  scales back. Scaling by a power of two is exact, so the result is the one
  the usual path would give with unlimited exponent range. Conversions that
  stay in the normal range take the usual path and give bit-identical results
  to before (`conversion_results_unchanged_in_normal_range`).
  `*_conversion_is_monotone` checks the fix doesn't reorder values where the
  two paths meet.

### 5. `CurrencyExchangeRate::inverse()` could return an infinite rate

`try_new` accepted any finite positive rate, including subnormals such as
`1e-310`. The inverse is `1 / 1e-310 = inf`, which `try_new` itself rejects.

- Caught by: `exchange_rate_inverse_is_valid`
- Fix: `try_new` requires the rate and its reciprocal to both be normal
  numbers. That rules out rates below about `2.2e-308` or above about
  `4.5e307`. The harness proves this set of rates is closed under
  `inverse()`.

### 6. `Display` output for non-finite quantities didn't parse

`Length::meters(f64::INFINITY)` displays as `"inf m"`, but `"inf m"`,
`"-inf m"` and `"NaN m"` all failed to parse. The number scanner accepted
only digits and `+-.eE`. With the `serde` feature, serializing such a
quantity worked, and deserializing the result failed.

- Caught by: `display_parse_round_trip_is_exact_for_every_unit`
- Fix: the scanner accepts `inf`, `infinity` and `nan` in any case, with an
  optional sign, as `f64::from_str` does.

### 7. `"10eV"`, `"5EB"`, `"3ea"` and `"2erg"` didn't parse

The docs say `"10 m"` and `"10m"` both parse, but the scanner took every `e`
and `E`, so in `"10eV"` it read the number as `"10e"`. Seven units start with
`e` or `E`: `ea`, `eV`, `erg`, `erg/s`, `erg/g`, `EB` and `EiB`.

- Caught by: `display_parse_round_trip_is_exact_for_every_unit`
- Fix: the scanner follows the float grammar. It takes an exponent marker
  only when digits follow, so `"1e3eV"` is `1000 eV`.
  `test_numeric_prefix_matches_f64_grammar` checks the scanner against
  `f64::from_str`.

### 8. `QuantityRange::contract` could return a NaN range

`contract(Length::meters(f64::NAN))` returned `Some` with NaN bounds,
because its check was `new_lower >= new_upper`. It also checked the bounds
before converting them back to their units, so rounding could still leave an
empty range.

- Caught by: `range_contract_preserves_invariant`
- Fix: `contract` checks `lower < upper` on the bounds as stored, after the
  conversion.

### 9. Range operations can break the `lower < upper` invariant (open)

`QuantityRange` documents `lower < upper`, but these methods return `Self`
and have no way to report failure:

- `expand(Length::meters(-6.0))` on `[0 m, 10 m)` returns `[6 m, 4 m)`.
- `shift(Length::meters(1e17))` on `[0 m, 1 m)` returns `[1e17 m, 1e17 m)`,
  because both bounds round to the same float. `increment` and `decrement`
  have the same problem.
- `divide(n)` on a range narrower than `n` representable steps returns empty
  parts, for example `[0, 0)`. This also happens for infinite ranges.

**Not fixed here.** The fix is to make these methods return `Option` or
`Result`, which changes the public API, so it needs a maintainer decision.
Until then, `range_divide_partitions_exactly` checks `lower <= upper` for
each part rather than `<`, and there's no harness for `shift` or `expand`.
The README lists this under Limitations.

## Limits of these proofs

- Kani proves each harness for the inputs it covers, up to the loop bounds in
  `#[kani::unwind]`. `parse_split_never_panics` covers strings up to 6 bytes,
  and `range_divide_partitions_exactly` covers `n` up to 3. The logic doesn't
  depend on length beyond those sizes, but the proof doesn't cover them.
- The generic harnesses run for three dimensions. The other dimensions come
  from the same macro and differ only in their conversion factors.
- Floating-point results are checked for ordering, finiteness and exact
  identity, not for accuracy to the nearest ulp. The proptest suite still
  checks accuracy.
