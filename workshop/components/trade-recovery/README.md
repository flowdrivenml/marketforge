# Offline historical trade recovery

`marketforge-trade-recovery` binds one Binance spot instrument revision to
individual WebSocket trades and a loopback historical page reader. The
[Live adapter](../../../engine/src/live/trade_recovery.rs) selects the raw
trade feed and exact Decimal fields. The [integration test](../../../engine/src/live/tests/trade_recovery.rs)
runs both sockets locally.

**Native recovery remains disabled.** Existing REST and WebSocket identity
domains are separate. A completed request, adjacent IDs, equal times and
matching executions cannot authorize a join. No peer setting or Cargo
feature can establish that guarantee. There is no exchange endpoint,
authentication, background worker or automatic retry in this component.

## One owner per stream

1. Construct `Recovery::new` with the bound C03 instrument, generation
   and positive limits. Call `observe` with `Live::from_batch` outputs.
   Only `Outcome::Accepted` advances the financial baseline. The
   [C07 gate](../admission/README.md) retains exact content in a FIFO
   window sized to the maximum candidate, `records + events`. A miss after
   eviction leaves historical membership unknown.
2. On independently reported loss, call `interrupt` with the first affected
   row. Suspension retains the trigger and the last accepted baseline.
   A C07 conflict also suspends admission and cannot initiate recovery.
3. Call `run` with a literal loopback address, a separately supplied REST
   cursor and a dedicated ordered source of subsequent typed inputs.
   Keep the source alive through the attempt. End of input, an error, a
   binding mismatch or lost input invalidates the splice. During a pause
   between attempts, use `retain` for newly consumed rows.
4. An exclusive borrow serializes attempts. Dropping the future drops
   the HTTP exchange and private history. The trigger and retained tail
   stay with the suspended owner. Retry explicitly from the original
   cursor with the same uninterrupted source. `reconnect` advances the
   generation and preserves the baseline. A pending splice cannot cross
   that boundary. After a lost tail or generation change, re-establish
   authority independently.

## Loopback protocol and bounds

For each page, serve a GET on the [existing fixture path](../../fixtures/ROUTES.md)
`/api/v3/historicalTrades?symbol=BTCUSDT&fromId=101&limit=4` with the
selected symbol, cursor and limit. Use an HTTP 200 response with explicit
body framing and an unencoded JSON array. Supply one **fixture-only**
`X-MarketForge-More` header. Use `1` for another page or `0` for the
last page. This marker describes the script and conveys no venue guarantee.
The next cursor is one past the previous page's last ID. Overlap is allowed
when the page advances. Short pages can continue and a promised follow-up
must advance even if the trigger has already appeared.

The [B02 client](../connectivity/http/README.md) bounds response bytes per
page. [C03](../parsing/trades/README.md#normalization) validates the entire
page before it enters history. The page size is capped by the remaining
record budget. All rows, including overlaps, count. The event and byte
limits charge the fixed-size trigger and decoded tail slots, including
spare capacity. HTTP buffers, single-message decoder scratch, admission
history and candidate staging are separate. One monotonic deadline covers
a call through the last check before synchronous delivery.

## Evidence for reconciliation

Only the [unit tests](src/tests.rs) bind one shared, consecutive identity
domain. History must independently span the first uncommitted position
through the trigger. Reconciliation checks every overlap using the ID,
aggressor side, execution nanoseconds, exact price and base quantity.
It keeps the first observation's feed and receipt, then appends the
continuous live suffix. The owner drains ready inputs through a pending poll.

The candidate must pass the complete C07 batch on a staged gate. The
downstream callback must accept all rows atomically or return false with
no visible effects. It must run synchronously without blocking. After
acceptance, the owner installs the staged gate and resumes admission in
the same poll. Failures leave the accepted state and suspension intact.
This in-process contract provides no durable delivery across process failure.

Run from the repository root.

~~~sh
cargo test --frozen -p marketforge-trade-recovery
cargo test --frozen -p marketforge-live --features trade-recovery --test trade_recovery
~~~
