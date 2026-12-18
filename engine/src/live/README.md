# Live public trades

Default startup stays offline and dependency-free. The `live-trades`
feature adds a handwritten, single-connection [composition](live_trades.rs).
It needs neither an admission policy nor a reference-price service.
Select [Live depth](DEPTH.md) independently with `live-depth` for current
order books and bounded recovery.

A subscription reply must complete from input read after dispatch of
its own request. Replies already buffered at upgrade or during an earlier
write fail correlation. A reply received during the matching flush is
eligible. This check is independent of application heartbeat timing.

## Offline bootstrap

The optional `bootstrap-fixture` feature adds `bootstrap-fixture DIRECTORY`
to the Live executable. Follow the [collector walkthrough](../collector/README.md#run-the-offline-handover)
to create its input. Default and ordinary trade and depth builds keep the
collector and its Parquet startup reader out of their dependency graph.

The command verifies a finite synthetic feed. It starts admission on
generation 19 before the temporary worker loads the three-row historical
prefix, pins collector publications, and restores depth. Overlapping
sequence evidence and canonical financial values must agree. The peer sends
the initialization suffix independently of storage. The same executor
accepts replay completion before or after those arrivals. Handover requires
both complete publisher coverage through trade 71 and a joined worker.
The financial cut is trade 13. Trades 60 and 13 are verified duplicates.
The peer sends trade 91 after activation on the same connection.

The command applies individual trades to four-tick Spectra bars with exact
cent prices and milli-BTC quantities. A partial bar carries across activation.
Trade 91 closes it. Both completed bars must match uninterrupted computation
from the publisher's ticks. The JSON fields `price_scale` and `base_scale`
describe decimal places. Divide each bar's `notional` by 100,000 to obtain
quote units.

Inspect the JSON result. The ordered trade IDs must be
`[11,7,100,23,60,13,71,91]`, with four buys and a high price of `100.7`.
The separate synthetic depth stream must reach sequence 4. The result
reports the depth fingerprint and peak startup charges. The recorder begins
at ID 7 and spans one epoch. Of three buffered trades, two overlap and one
advances the recovered state (`catch_up_events`). Compare all fields except
`timing` on repeat runs. Its monotonic nanoseconds cover trade startup
through activation preparation and the nested buffer drain, including
duplicate checks. These are operational diagnostics. `activated=true`
records a successful transition. `connected=false` reflects the subsequent
shutdown. An invalid recording yields a nonzero exit and no success
record. No strategy, order or venue operation occurs.

## Selecting a session

Supply the following arguments to the feature-enabled `marketforge-live` binary.

```text
trades PEER FEED MARKET ENCODING FRAME_LIMIT SYMBOL@REVISION [SYMBOL@REVISION]
```

- `PEER` is a loopback socket address such as `127.0.0.1:8080`. The client
  keeps the catalog path. The explicit value `catalog` contacts an external
  exchange over WSS. Use only with separate network authorization, verified
  instrument eligibility and available [venue budgets](../../../workshop/components/connectivity/exchanges/README.md).
- Select `binance-trade`, `binance-aggregate`, `bybit`, `bitget`,
  `bitget-usdc`, `okx`, `okx-all` or `gate`. Use the applicable `spot`,
  `linear` or `inverse` market. Use `json` or eligible `sbe` (Bitget 1/v5
  or Gate linear USDT 1/v1). Controls remain text.
- Supply a positive frame limit and one or two native symbols with their
  unsigned revision IDs. The command selects exact Decimal prices and
  native quantities. It reports row counts and the first execution per
  selection. It ends on peer Close or the frame limit, which bounds delivered
  frames only. Silence and blocked I/O use separate transport deadlines.
- The typed `run` call accepts one [C03 configuration](../../../workshop/components/parsing/trades/README.md#normalization)
  per selection. Decoder types are static across the connection. Scales,
  ticks, instrument revisions and compatible conversion settings may differ.
  Each complete frame is delivered inline with its generation, selection
  index, original bytes, header, normalized rows and receipt time sampled
  when B01 returns the message. This time can include read-ahead delay.

## Offline historical trades

Enable `trade-recovery` to connect one [loopback Binance spot subscription](trade_recovery.rs)
to the [Workshop recovery owner](../../../workshop/components/trade-recovery/README.md).
Report loss independently of ID spacing. Keep polling `individual_trades`
while the recovery owner awaits HTTP. Route subsequent observations to
that owner in source order and signal interruption if the source retires
or a row cannot be retained.

The [two-peer checks](tests/trade_recovery.rs) acknowledge the subscription,
receive another trade and answer a Ping while the history response is
pending. `read_native` uses a caller-owned request budget and reads one
BTCUSDT page without a pagination marker. Even an exact match with the
trigger leaves admission suspended. Reconnecting and acknowledging a new
subscription cannot restore the missing coverage.

This selection adds no command or background queue. Default Live and
`live-trades` alone exclude the recovery owner and HTTP client.

## Selecting diagnostics

The command and `run` select early and delivered counts plus cumulative
local processing duration. The command now copies the first price,
quantity, side and event nanoseconds for each symbol and revision.
It prints these fields with the native denomination at shutdown, omitting
borrowed debug metadata. The synchronous consumer still receives full
typed executions.

Use `run_with(config, settings, &mut (), consume)` with explicit venue
and field types to omit diagnostics. The optional `diagnostics` feature
makes [Workshop collectors](../../../workshop/components/observability/README.md)
available. Select `observability` for the trade path with histogram support.
Pass an instance of `Metrics` in place of the unit policy to choose
individual points. Protocol deadlines, generation checks, receipt wall
times and the delivery limit apply with every selection.

With `observability`, use `trades --reports NEW_DIRECTORY` followed by
the usual arguments for one local session. The destination must be
new and its parent must exist. For a self-contained loopback example
with no venue connection, run the focused integration test.

```bash
cargo test --frozen -p marketforge-live --features observability --test live_trades operational_reports_are_independent_of_trade_delivery
```

[Operational reporting](operational.rs) publishes a one-second snapshot
and a final observation to `metrics.jsonl`, lifecycle events to
`events.jsonl`, and replaces `health.json` atomically. Check PID and
sample freshness before interpreting a health record. A connected
process becomes ready here only after a committed trade frame.
Readiness is local to this trade observer. It confers no authority to
trade, activate a service or infer depth validity. `shutdown.json`
summarizes the retired session, including failures of other outputs.

Each owner chooses component, interval (1 ms to one day), destination,
terminal, metrics, health, shutdown and severity filters for connectivity
and integrity at creation. The writer copies the latest state before
performing I/O. It can drop diagnostics when the 64-event channel is
full and reports that count. Each JSONL file stops at 16 MiB. A failed
sink is retired independently and drain errors surface after the
financial session. If both fail, the session error precedes the reporting error. Shutdown waits up to two seconds for reporting.
Use a fresh directory after any failure. Missing final output leaves
shutdown unconfirmed. Plain `trades` starts no reporter.

To observe subscription acceptance even when no trades arrive, call
`run_observed(config, settings, metrics, confirmed, consume)` with the
same explicit types. The synchronous `confirmed` callback receives each
newly accepted zero-based settings index once per connection. Keep its
state outside the future if a stop can cancel a pending read. Start with
fresh state on every connection, even if the generation is unchanged.
An outstanding or rejected binding contributes no confirmation. The
ordinary entry points disable this observation.

## Limiting inbound work

The [typed loop](live_trades.rs) exposes
`run_controlled(config, settings, metrics, confirmed, &mut policy, consume)`.
Use an `InputPolicy` to check the deadline before connection, subscription
send and dispatch, charge whole messages before classification and stop
before the next receive. A false result returns `Error::Retired`. Keep
the policy's reason outside the future to distinguish this from generation
loss. Race pending I/O against the same deadline in the calling composition.

The [bounded collector](../collector/README.md#limiting-one-v2-acquisition)
counts complete non-Close messages returned by the transport, including
controls and data received before confirmation. A control notification
before an automatic reply can repeat across cancellation. Charging on
successful receive counts that input once. The existing `frame_limit`
counts successful consumer calls. Ordinary entry points select `()`
and skip input accounting. See the [policy cases](tests/support/input.rs).

## Delivery and failure

[Subscriptions](../../../workshop/components/connectivity/subscription/README.md)
and [heartbeat](../../../workshop/components/connectivity/heartbeat/README.md)
use the same monotonic origin. Acknowledgment expiry and probe deadlines
interrupt reads and writes independently. A deadline wins ties with incoming
data. Transport Ping/Pong stays in B01. Gate and Binance use transport
controls only. Bitget, OKX and Bybit use B05 application probes.
Only a response received after dispatch can complete a probe. Live
excludes complete messages already read by B01, including codec-buffered
frames and the frame being processed at dispatch. A response read while
the probe flush is blocked remains eligible through its original deadline.
A Close observed before a scheduled probe expires cancels its dispatch and
missed-send deadline through completion of the bounded automatic reply.
Retirement and expired acknowledgment or response deadlines still apply.
Close before confirmation fails the subscription.

Drop valid rows received before their own acknowledgment and count them when selected. Admit
the first eligible frame of each accepted selection immediately. A partial
rejection terminates the connection. Previously published frames from
accepted siblings remain delivered. Reaching the limit or closing with an
outstanding confirmation fails the session. Envelopes, subscription arguments
and native trade rows require JSON objects. A malformed tail or a Gate
frame mixing contracts fails the entire frame. Gate futures JSON requires
the negotiated [decimal string size](https://www.gate.com/docs/developers/futures/ws/en/).
Integer pushes can lose fractional contracts.

Keep the synchronous consumer bounded. Return false before side effects if
it cannot accept the complete frame. This retires the socket without a
queue or automatic retry. An optional generation receiver fences the
session. An initial mismatch, sender loss or any notification retires it.
The last generation check precedes the synchronous delivery. Cancelled
polled writes have uncertain transmission. Never replay them blindly.
Dropping the future releases its socket. Normal local shutdown uses B01's
bounded closing handshake.

## Verification

Run the deterministic [peers](tests/live_trades.rs) offline. The optional
second pair uses existing B06 files and the trade replay's digest pins.

```sh
cargo run --locked -p marketforge-live
cargo test --locked -p marketforge-live --features live-trades --test live_trades
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
cargo run --locked --release -p marketforge-trades --features normalize --example replay -- "$MARKETFORGE_B04_FIXTURES"
cargo test --locked --release -p marketforge-live --features live-trades --test live_trades -- --nocapture
```

The optional executable check plays original acknowledgments and trades
in order, omitting unrelated heartbeat exchanges. Of 23 recorded WebSocket
selections, 21 yield 159 delivered frames and 224 rows. Four early OKX
rows are excluded. Both Gate futures JSON selections fail on the first
integer size as intended. Their original wire values remain checked by C03.
Negotiated fractional sizes are verified with a scripted peer only.
The diagnostic duration sums decoding and inline consumption of delivered
frames, including the first-row copy. It excludes socket waits, control
processing, protocol scheduling and printing. These local runs establish
no exchange availability or production latency guarantees.

## Collector projection

The optional `collector-projection` feature enables the
[offline test](tests/collector_projection.rs) for the first
[E04 boundary](../../../.agents/tasks/14-trade-collector/README.md).
It uses Engine's canonical trade and validation code without enabling
Parquet, Lab or database features. Default Live and `live-trades` alone
retain their original dependency graphs. The normal executable has no
collector command.

The [projection](collector/projection.rs) accepts one individual
Binance spot JSON trade per frame with a matching instrument revision.
It preserves the numeric trade ID as text, event and receive times in
nanoseconds, aggressor side, exact price and base size. It refuses
aggregates, extra unsupported metadata and unrepresentable timestamps.
A caller must provide resolved catalogue identities, keep the revision
with the segment and reserve capacity before changing admission state.
The [offline checks](../../../scripts/engine/testing/README.md#offline-component-checks)
use synthetic bindings. A loopback WebSocket also delivers an early
trade, a confirmed trade, its duplicate and a lower distinct ID through
the typed callback. Only the two accepted rows survive as owned trades.
This test stops before storage and establishes no financial coverage.

The [offline spot resolver](collector/spot.rs) checks the exact Binance
spot instrument, BTC/USDT units and trade stream before typed delivery.
The synthetic declaration supplies canonical ID 4 and terms revision 23.
The metadata file uses version 1 and the loopback uses generation 7.
These values exercise distinct contracts. A second fixture reverses the
currencies and another contains only a perpetual contract. Both fail
before acquisition. This resolver has no native authority.

The separate [collector loopback tests](../collector/README.md#optional-loopback-handoff)
exercise the same typed delivery through a bounded writer and pinned Lab
readback. Ordinary Live does not depend on the collector.
