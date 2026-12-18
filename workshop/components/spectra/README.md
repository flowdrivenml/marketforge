# Spectra financial features

`marketforge-spectra` provides incremental Rust components and a bounded
JSON replay executable for individual trades. Live callers use direct Rust
calls. The executable accepts already normalized observations and performs
no acquisition, currency conversion or market operation.

## Replay v1

Build once with `cargo build --frozen -p marketforge-spectra`. Run the resulting
`target/debug/marketforge-spectra` without arguments. Send one UTF-8 JSON
object to stdin and close the input stream. Use `--help` for the invocation.

```json
{
  "version": 1,
  "stream": "example:spot:BTCUSD",
  "price_scale": 2,
  "quantity_scale": 3,
  "sampling": "ticks",
  "threshold": 2,
  "trades": [
    {"time_ns": 1, "price": 10, "quantity": 3, "side": "buy"},
    {"time_ns": 2, "price": 11, "quantity": 2, "side": "sell"}
  ]
}
```

The request is limited to 8 MiB including whitespace. All fields are
required. The request and each trade must be named objects. Duplicate
keys, unknown fields and positional arrays fail the request. Bind one nonempty stream
identity of up to 256 UTF-8 bytes with no controls or outer whitespace.
Keep the source revision, continuity evidence and fixed field settings
with that identity. The caller must establish these facts before replay.

Each trade has nondecreasing Unix event time in nanoseconds (unsigned
64-bit), positive signed 64-bit price in quote per base, positive signed
64-bit base quantity and aggressor side. Price and quantity are integers
in units of ten to the negative power of their respective scales, each
0 through 18. Input order resolves ties. Exclude grouped observations,
unknown sides and unconverted contracts. Gaps and duplicate identities
must be reconciled upstream.

A successful process exits zero and returns the request metadata without
`trades`, followed by `bars` and `partial`. In the example the only bar is

```json
{
  "first_ns": 1, "last_ns": 2, "available_ns": 2,
  "open": 10, "high": 11, "low": 10, "close": 11,
  "ticks": 2, "volume": 5, "buy_volume": 3, "sell_volume": 2,
  "delta": 1, "notional": 52
}
```

Volume and signed buy-minus-sell delta use quantity units. Notional sums
price × quantity at the combined scale, giving 0.00052 quote units here.
Use an integer-preserving reader for 128-bit sums. A nonzero exit means
discard stdout. Invalid requests emit a JSON error on stderr. A rejected
trade reports its zero-based index when financial validation fails.

### Bar boundaries

Use a positive unsigned 64-bit threshold. Event bars close on the first
trade meeting or exceeding the threshold. They include the entire trade
and start a new bar at the next input. Each input contributes exactly once.

| Sampling | Threshold units |
|---|---|
| `ticks` | Trade count |
| `volume` | Base quantity |
| `notional` | Quote amount at combined scale |
| `tick_imbalance` | Absolute difference between buy and sell counts |
| `volume_imbalance` | Absolute signed volume delta |
| `notional_imbalance` | Absolute difference between buy and sell notionals |
| `time_ns` | Width of right-closed intervals aligned to Unix epoch |

Time bars group by the ceiling of event time divided by width. An event
at the epoch ends the interval at zero. A later interval proves closure,
so a trade arriving on an exact boundary may still have peers at that
timestamp. Empty intervals emit nothing. `first_ns` and `last_ns` describe
actual members. `available_ns` is the event timestamp of the input proving
closure and supplies no local reception or latency evidence. Use the
input ordinal as well when replaying ties. At end of input `partial` is
null or the unfinished bar with null `available_ns`. No EOF flush infers
a completed sample. These imbalance modes use fixed thresholds and the
aggressor field. Adaptive tick-rule estimators are separate research ideas.

## Rust components

Bind one instance per instrument revision, stream, generation and numerical
context. A rejected update leaves state unchanged. Repair coverage before
resuming or discard the instance and initialize from verified input.

- `Tick::from_execution` accepts individual C03 fixed-point executions with
  explicit base denomination. Retain the original decoders alongside the
  stream. `Bars::push` runs the same state transitions as replay.
- `Bar::candle` reports range, signed close minus open and the lengths of
  the upper and lower wicks on completed bars. Divide by the common
  range denominator only when present. A flat candle retains zero lengths
  with undefined ratios. Bar geometry establishes no intrabar path.
- `Footprint<N>` accumulates signed base volume in fixed left-closed price
  buckets. Supply a nonnegative origin and positive width in price units.
  A trade outside the grid fails. `close` returns the profile and resets it.
- `ladder<N>` requires N occupied authoritative ranks on both sides of one
  committed SDK book. It returns both quantity ladders in the original
  units and each ask-minus-bid spread scaled by 20,000. Divide that
  numerator by the sum of the best prices to get basis points.
- `LiquidityState<N>` takes visible amounts and preceding-interval traded
  amounts in the same fixed grid and units. Each increasing snapshot
  yields prior visibility × duration and the positive and negative parts
  of the change in visibility minus traded amount. Sum exposures and
  divide by total duration for a time-weighted average under a constant
  hold. No inference of actual cancellation or hidden liquidity follows.
- `cross_market` subtracts two E02 causal prices at one decision, requiring
  matching base, quote, price kind and time basis across distinct markets.
  It returns exact signed integer units at the larger decimal scale and
  fails on alignment overflow. Keep both selections as provenance.
- `ArrivalRate` estimates irregular arrivals per second. The first event
  initializes zero state. For each gap in nanoseconds, clamp the gap to a
  positive minimum and use the gain \(1-2^{-g/h}\), with clamped gap
  \(g\) and positive half-life \(h\) in nanoseconds. Blend the previous
  estimate toward \(10^9/g\) with this gain in double precision. The
  estimate stays unavailable for five actual half-lives. This approximate
  statistic never changes the financial accumulators.

Run `cargo test --frozen -p marketforge-spectra --tests` for executable,
normalization, book, causal selection and numerical examples.
