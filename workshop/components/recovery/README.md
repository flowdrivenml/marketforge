# Public depth recovery

For disabled recovery call [D08](../integrity/README.md) `Stream::interrupt`
on the current generation or leave an already invalid stream closed. That
composition needs no recovery package, HTTP client, clock or queue.

For snapshot recovery see the [Live example](../../../engine/src/live/tests/recovery.rs).
Bind the current D08 stream, its subscription and connection generation, a
dedicated source of complete [D02](../parsing/depth/README.md) updates and
a shared budget owner. Call `Recovery::run` on a Tokio runtime. Polling the
future invalidates the old book before acquisition. An unpolled future has
no effect. The owner must use `Stream::restart` before a new connection
generation. During one connection, new attempts keep the same generation.

## Selection

Use `Endpoint::Catalog` for the public [B03 routes](../connectivity/exchanges/README.md)
or `Endpoint::Loopback` for a scripted peer. Each GET takes its market,
symbol and path from the subscription. Call `Recovery::validate` before
dialing to check the bound instrument, subscription, request size and
matching loopback or catalog selection. The [Live depth composition](../../../engine/src/live/DEPTH.md)
also checks the WebSocket profile and store. Set `Limits.depth` as follows.

| Differential stream | REST depth and request cost |
|---|---|
| [Binance Spot](https://github.com/binance/binance-spot-api-docs/blob/master/rest-api.md#order-book) | Catalog subset through 5,000. Weights 5, 25, 50 and 250 through 100, 500, 1,000 and 5,000 respectively. |
| Binance [USD-M](https://developers.binance.com/en/docs/catalog/core-trading-derivatives-trading-usd-s-m-futures/api/rest-api/market-data) and [COIN-M](https://developers.binance.com/en/docs/catalog/core-trading-derivatives-trading-coin-m-futures/api/rest-api/market-data) | Weight 2 for 5, 10, 20 and 50. Weights 5, 10 and 20 for 100, 500 and 1,000. USD-M RPI uses its own path and requires 1,000. |
| Gate V1 [spot](https://www.gate.com/docs/developers/apiv4/ws/en/) and [futures](https://www.gate.com/docs/developers/futures/ws/en/) | One request. Match the subscribed level count, unaggregated with ID. Includes USDT SBE 1/v1 template 5. |
| [Bybit full](https://bybit-exchange.github.io/docs/v5/market/full-ob) | One request. Set 10,000 as the fixed per-side ceiling. The query takes category and symbol only. |

For Gate futures use `X-Gate-Size-Decimal: 1` on the injected JSON WebSocket
connection. The [REST request](https://www.gate.com/docs/developers/apiv4/en/)
sets the same header. Both JSON decoders require string sizes so integer
mode cannot silently discard fractional contracts. Keep that setting on
the ordinary decoder after recovery. Earlier integer-mode samples establish
neither fractional completeness nor compatibility with this selection.

The budget must reserve capacity across concurrent users of the applicable
IP, venue and endpoint limits. Use the response-head status even if reading
the body fails. Inspect complete response headers for additional constraints.
A budget refusal, HTTP error, exchange error or uncertain transmission ends
the run. Backoff and a fresh reservation apply only after a proven unsent
request, a gap, a reset or an unmatched baseline. Attempt numbers start at
one. Request IDs are local to the recovery owner. Each operation exclusively
borrows its [B02 client](../connectivity/http/README.md) and D08 guard. No
detached responses can be delivered to a later attempt. After cancellation
inspect `failed_transmission()` before starting the next operation.

## Bounds and authority

- Supply ordered `Input::Frame` items with original receipt nanoseconds.
  Keep control messages outside this source. Report loss as
  `Input::Interrupt`. End of input and a newer generation also interrupt
  recovery. Obsolete frames cannot update the candidate.
- During acquisition and backoff, a ready interruption takes priority.
  Each retained or ignored input gives the pending operation a poll.
  After eight such inputs with the operation still pending, recovery yields
  to the runtime so socket I/O and cancellation can progress. These bounds
  govern polling. A slow peer can still exhaust the buffer or deadline.
- Replay, waiting for linkage and draining the ready tail also yield
  after bounded work, including ignored generations. After yielding,
  recovery polls the source again. Only a pending input poll after linkage
  permits publication.
- A single monotonic deadline covers all attempts, backoff, acquisition,
  waiting for a matching delta and replay. Each attempt starts with a fresh
  buffer. If an attempt fails with unread frames in its buffer, recovery
  stops. Retrying could silently discard a newer position or an invalid tail. The queue charges actual vector capacities for payloads and slots.
  HTTP body size is bounded separately by `Config.max_response_bytes`.
  Transport buffers, decoder scratch for one message and D08 book state are
  separate from the queue budget.
- Each queued owner lives through one synchronous decode and D08 step.
  No borrowed row crosses an await. Release the REST bytes before waiting
  for a link. D08 also limits cumulative replay count and payload bytes.
- Publish only after a compatible image and the entire buffered tail pass.
  Drain immediately ready updates and interruptions through the first pending
  poll after linking. Within a generation the final position must reach the
  last accepted update and the update that revealed a gap or reset.
  Decoded update positions during reconciliation also constrain retries.
  They do not establish valid state. An older image may catch up through replay. Bybit full uses cross-sequence first to allow a restart
  with lower update IDs. A new generation clears this comparison.
  A newer Gate full push can replace the candidate. A Bybit full reset needs
  a fresh baseline. Use `authoritative()` within the occupied edges only.
  Missing historical observations remain missing.

## Verification

Run the [scripted suite](tests/bridges.rs) and optional captured pair locally.

```sh
cargo test --locked -p marketforge-recovery -p marketforge-integrity
cargo test --locked -p marketforge-recovery bounded_loopback_workload -- --nocapture
MARKETFORGE_B04_DEPTH_RUN="$HOME/.local/share/marketforge/fixtures/b04-19d8a39d" \
  cargo test --locked -p marketforge-live --features recovery --test recovery
```

The workload times 32 loopback requests including local peer scheduling,
decoding, BTreeBook commits and assertions. All successful bridges are
scripted. The independently captured Binance Spot REST ID 105328959260
precedes the first buffered U 105328972088. The Live test rejects this
pair. No authentic bridge or new endpoint availability is established.
