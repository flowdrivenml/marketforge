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
3. Choose `read_native` for one native page or `run_budgeted` for a script.
   Supply a literal loopback address, an independent REST cursor, a
   dedicated ordered source of subsequent typed inputs and a shared budget.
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

## Native history on loopback

After an interruption, `read_native` reads one Binance spot BTCUSDT page.
It binds the caller's instrument revision and current generation to a new
attempt before I/O. The [request](src/acquisition.rs) fixes the historical
feed, method and path. The symbol comes from this binding even when REST
rows omit it. Supply the REST `fromId` separately. A WebSocket ID cannot
establish that cursor. Keep recent trades and aggregates separate.

A successful `NativePage` contains the request, exact individual executions
in wire order and the original suspension. The reader samples `received_ns`
when B02 returns the response. The page retains this receipt even when
empty. All rows share it. `Pagination::Unproven` means there is
no established continuation or end rule. `Coverage::Unknown` means the
page cannot establish which executions were missed. The method has no
delivery callback and leaves the gate suspended, even on exact overlap.
It ignores the script marker, regardless of page length or ID spacing.

### Evidence for this selection

The [fixture inventory](../../fixtures/ROUTES.md#public-trade-history)
and [Binance profile](../connectivity/exchanges/src/binance.rs) describe
the public candidates reviewed on 2026-12-14. The following limits apply
to the offline selection.

| Question | Evidence and consequence |
|---|---|
| What was captured? | The BTCUSDT spot `@trade` sample and HTTP 200 response to `GET https://api.binance.com/api/v3/historicalTrades?symbol=BTCUSDT&fromId=1&limit=20` came from separate connections. The [normalizer](../parsing/trades/README.md#normalization) uses base quantity and millisecond execution times for these JSON inputs. The fixture revision used by the test is local. |
| Can this endpoint be selected publicly? | The inventory records a public lookup candidate. One observed response cannot establish current entitlement, instrument eligibility, page limits, per-request weight or shared quota and cooldown rules. The exchange catalogue still omits this lookup. |
| Does the cursor establish coverage? | The full page began at ID `4271859527`. The reason for the jump from the requested cursor is unknown. Inclusivity, direction, order, retention, lag, overlap and termination remain unverified. |
| Can admission resume? | The WebSocket sample began at ID `7028094634`. Its IDs do not overlap this page. Shared identity scope, filters, ordering and complete history through the trigger remain unproven. Consecutive ID allocation would need independent evidence. |

### Shared request budget

Implement `Budget` once for all attempts sharing a quota. Each GET calls
`reserve` with the request binding and effective limit before transmission.
Refuse requests during cooldown. B02 reports the HTTP status through
`status` as soon as the head arrives, including when a body later fails.
Use `response` for headers on complete responses. Callbacks run inline and
must not block. No venue weight is assumed.

Reservations survive cancellation. Inspect `failed_transmission()` after
the attempt, before starting another. B02 distinguishes `NotSent` from
`Uncertain`. A complete HTTP response clears that transport indication,
even when the status, framing or payload prevents use of the page.

## Loopback protocol and bounds

For each scripted page, serve a GET on the [existing fixture path](../../fixtures/ROUTES.md)
`/api/v3/historicalTrades?symbol=BTCUSDT&fromId=101&limit=4` with the
selected symbol, cursor and limit. Use an HTTP 200 response with explicit
body framing and an unencoded JSON array. Supply one **fixture-only**
`X-MarketForge-More` header. Use `1` for another page or `0` for the
last page. Only the scripted path interprets this marker. The original
`run` entry point uses a local page allowance for scripts without a shared
budget.

The next cursor is one past the previous page's last ID. Overlap is allowed
when the page advances. Short pages can continue and a promised follow-up
must advance even if the trigger has already appeared.

Both paths use the [B02 client](../connectivity/http/README.md) to bound
response bytes per page. [C03](../parsing/trades/README.md#normalization)
validates the entire page before it enters history. The remaining record
budget caps the request size. All rows, including overlaps, count. The
history vector may allocate at most `records` observation slots. Event and byte
limits charge the fixed-size trigger and decoded tail slots, including
spare capacity. HTTP buffers, single-message decoder scratch, admission
history and candidate staging are separate. One monotonic deadline covers
a call through the last check before returning a native page or attempting
synchronous delivery.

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

## Verification

Run the portable checks from the repository root.

~~~sh
cargo test --frozen -p marketforge-trade-recovery
cargo test --frozen -p marketforge-live --features trade-recovery --test trade_recovery
~~~

Run the [pinned replay](tests/native_replay.rs) separately with an existing
local B04 archive. It checks the original receipt clocks independently of
fresh loopback receipts. The interruption is synthetic. The test never
contacts the exchange.

~~~sh
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
cargo test --frozen -p marketforge-trade-recovery --test native_replay -- --ignored
~~~
