# Exact quantity conversions

Bind a trusted instrument revision, wire denomination and applicable price
in the consuming component. Use `convert` for nonnegative amounts or
`Ratio::sum` for split liquidity before conversion. Contract size is the
positive amount of base or quote per contract. Crossing base and quote
requires a strictly positive price in quote per base. Specify a resolved
wire unit to request conversion. Unresolved native amounts can only pass
through.

The helper cancels common factors using checked i128 arithmetic and returns
an exact scientific token. Overflow or a recurring decimal is an error.
The selected [numeric decoder](../numerical/README.md) still checks exact
scale, tick and range. Callers can bypass this path for native quantities.
No exchange, price selection, side interpretation or instrument lookup is
embedded in the arithmetic.

## Causal selection

Enable `causal` for the [instrument-aware API](src/causal.rs). Conversion
alone has no dependency on price history or parsers. Keep the native
passthrough in the caller when conversion is unnecessary.

- Use `Instrument::execution` with the quantity, units, event time and
  price from one [normalized trade](../parsing/trades/README.md#normalization).
  Bind the trusted pair, market, instrument revision and positive contract
  multiplier. Linear lots represent base and inverse lots represent quote.
  Contract conversions require terms, even for an identity conversion.
- For a separate trade, mark or index rate, configure one bounded
  `History` per immutable `Source`. Bind the exact stream, instrument,
  price kind, timestamp basis and precision. Preserve service time when
  that is all the [observation](../parsing/observations/README.md) provides.
  Missing timestamps cannot be used. Skip unchanged patches. Record explicit
  unavailability with `price: None` to supersede the prior quote.
- `observe` accepts late event times with strictly increasing information
  availability. Supply the actual time the consumer learned the observation
  in a common monotonic clock domain and an ordinal for same-instant ties.
  `Decision` carries a separate Unix event time and inclusive knowledge
  cutoff. Selection seals that cutoff even on a missing price. Further
  arrivals at or below the greatest sealed or observed availability fail.
- `Before` requires an earlier reported timestamp. `Through` allows equality.
  Compare exact reported nanoseconds without inferring order within a
  coarse timestamp. The newest eligible event wins, then latest eligible
  availability. Maximum event age is inclusive. A stale or unavailable
  winner fails without searching for another source.
- Retention keeps the greatest event and availability keys in a preallocated
  vector. Insertion and an out-of-order search cost at most linear work in
  the chosen limit. `observe` returns the discarded row on eviction. Repeat
  or out-of-order queries recover the same visible predecessor while retained.
  If discarded data could be needed, return `Evicted` conservatively. Separate
  minima of lost event and availability times can overestimate that window.
- At consumption supply the **active** source and policy independently of
  the retained `Selected` proof. `Instrument::reference` and every `path` leg
  recheck both and the exact decision, including availability. Changing
  revision, contract terms, source or policy requires fresh selection. Use
  a distinct stream identity for a replacement source. There is no implicit
  ratio cache. Paths are explicit simple chains with direct or inverse
  directions and preserved per-leg provenance. No graph search occurs.

Currency codes follow [Shared](../../../engine/src/shared/domain/instrument/currency.rs)
and require one or more uppercase ASCII letters or digits, even for an
identity path. Arithmetic accepts exact Decimal amounts and rates. It reduces rational
factors across a path before requiring an exact final value. Checked i128
intermediates can overflow even for a representable final answer. Choose
a Decimal, fixed-point or tick decoder for the result. The ordinary i64
mantissa path avoids text conversion. The broader coefficient case uses
the same scientific token contract as `convert`. Rounding is disabled.

## Offline verification

~~~sh
cargo test --locked -p marketforge-conversion --features causal
cargo test --locked -p marketforge-live --features causal --test causal
cargo test --locked -p marketforge-live --features causal,observations,normalize --test causal
cargo run --locked --release -p marketforge-conversion --features causal --example evaluate
~~~

[Contract cases](tests/causal.rs) cover E02 arithmetic and binding, time
and retention, and the direct, reciprocal and ETH–BTC–USDT examples from
[Shared](../../../engine/tests/shared/conversion/reference_evaluation.rs).
The [Live test](../../../engine/src/live/tests/causal.rs) uses synthetic
messages or, with `MARKETFORGE_B04_FIXTURES` set, previously verified
Bybit linear files `b04-19d8a39d/0012/2.bin` and `0235/1.bin`. The two
messages are independent. Decision availability is scripted. The later
ticker cannot price the earlier execution and can price a subsequent
valuation. The [bounded workload](examples/evaluate.rs) times selection,
validated arithmetic and combined consumption separately with 64 preloaded
observations. It does not evaluate network or parser performance.
