# Live depth

Enable `live-depth` independently of trades. Default startup stays offline.
The [executable](depth_command.rs) accepts loopback sockets only.

```text
depth WS VENUE MARKET FEED DEPTH INTERVAL ENCODING SYMBOL@REVISION PRICE_SCALE SIZE_SCALE CAPACITY PUBLICATIONS [HTTP LIMIT WEIGHT]
```

- Supply literal loopback socket addresses for WS and optional HTTP.
  Use `binance`, `bitget`, `bitget-usdc`, `bybit`, `gate` or `okx` with
  `spot`, `linear` or `inverse`. Use the exact [catalog](../../../workshop/components/connectivity/exchanges/README.md)
  feed name, depth and millisecond interval. Write `-` for an absent field.
- Select `json` or eligible `sbe` (Bitget 1/v5 or Gate linear 1/v1).
  Confirmations remain text. Gate futures JSON requires decimal sizes on
  both transports. Use an unsigned instrument revision, independent exact
  fixed scales, positive BTree capacity per side and positive publication
  limit. The quantity is native. The summary describes the last delivery.
- A [REST bridge](../../../workshop/components/recovery/README.md) takes
  a compatible HTTP address, request depth and total weight allowance.
  Each executable acquisition allows one attempt, 128 frames, 8 MiB
  retention and 10 seconds. Silence uses separate B01 deadlines.

For a scripted Binance peer on ports 8080 and 8081, run

```sh
cargo run --locked -p marketforge-live --features live-depth -- \
  depth 127.0.0.1:8080 binance spot depth - 100 json X@7 2 2 50 2 127.0.0.1:8081 50 5
```

A subscription reply must complete from input read after dispatch of
its own request. Replies already buffered at upgrade or during an earlier
write fail correlation. A reply received during the matching flush is
eligible. This check is independent of application heartbeat timing.

## Binding and delivery

The [typed path](live_depth.rs) owns one connection per subscription.
Assign distinct stream IDs and owners to ordinary and RPI feeds. Resolve
the [decoder](../../../workshop/components/parsing/depth/README.md) route
including product defaults with `Decoder::route`. Bind its instrument
revision and units to an empty [bounded store](../../../workshop/components/books/README.md).
Choose fixed units or tick grids independently. The typed catalog option
requires separate authorization and shared venue budgets. Loopback and
catalog endpoints cannot be mixed.

- `Observation` supplies independent rows, position and receipt time.
  It establishes no reconstruction. An image or linked update accepted
  by [D08](../../../workshop/components/integrity/README.md) yields
  `Published` with committed levels, sequence, timestamps and coverage.
  Unknown liquidity remains unknown outside the header edges.
- When enabled, differences accompany continuous authoritative edits only.
  Images and complete recoveries replace the view. Tentative replay
  differences stay private. Monotonic-only deltas revoke authority and
  report `Unverified`. The current checksum policy rejects unexpected
  nonzero OKX checksums.
- Consume inline and return false before effects on backpressure.
  Handle `Invalidated` synchronously and idempotently even when full.
  Every session exit, including cancellation after subscription and normal
  limit retirement, revokes the view and releases the socket. The limit
  counts observations and publications, excluding discarded duplicates,
  protocol controls and replay steps.

## Progress and limits

A dedicated pinned input stream drives [B01](../../../workshop/components/connectivity/websocket/README.md),
B04 and B05 while D09 polls HTTP and backoff. The acknowledgment and
probe clocks remain independent. One complete early message can wait
for confirmation. A second fails the session. To bound control-only
work, each read allows 64 iterations including timer wakeups. Exhaustion
ends the generation. A suspended heartbeat write or automatic control
reply prevents recovery publication until the input can be drained. If
reconciliation completes in that condition, retire the socket.
Observing Close during a read or a probe write immediately invalidates
the generation, including downstream query indexes. The automatic reply
can still be pending. Cancellation and terminal cleanup do not repeat
this Close invalidation. Transport Ping does not revoke a published book.
Depth shares the [probe response ordering](README.md#delivery-and-failure)
used for trades.

B01 bounds framing, writes and read-ahead. Receipt time is sampled on
delivery from B01 and may include read-ahead delay. Detached frames are
charged at vector capacity plus D09 slot storage. A working message,
the pre-confirmation slot, the D08 duplicate record, decoded rows and
book validation scratch are separate from replay retention. The first
three are bounded by the B01 message limit. Rows and scratch scale with
the maximum decoded frame or B02 body and retained book capacity.
Physical store limits reject overflow without clipping. There is no
inter-task queue.

Binance differential and Bybit full require a compatible REST owner.
Gate V1 can use REST or wait for a full push. Other routes use WebSocket
admission. On a gap or reset, revoke authority before another acquisition.
D09 owns attempt limits, same-generation freshness and ready-tail checks.
A replacement must reach the position that revealed the discontinuity.
Bybit full compares cross-sequence before update ID across a service reset.
Budget refusal, exhausted attempts, malformed input or retention overflow
fail closed. Recovery restores a current view only.

With no REST owner, no HTTP request or replay buffer is created.
Reconnects default to zero. A positive count with nonzero backoff permits
fresh subscriptions after socket loss, heartbeat failure or specified
integrity failures. Each replacement advances generation and resets
protocol state. Alternatively supply a generation watch and let its owner
reconnect. Any notification or sender loss retires that session.
Interrupted writes can have uncertain transmission. Never refund a
reservation or retry solely on cancellation.

## Offline verification

```sh
cargo test --locked -p marketforge-live --features live-depth --test live_depth
root="$HOME/.local/share/marketforge/fixtures"
python3 workshop/components/parsing/depth/oracle.py "$root" >/dev/null &&
  MARKETFORGE_B04_DEPTH_RUN="$root/b04-19d8a39d" \
  cargo test --locked -p marketforge-live --features live-depth --test live_depth -- --nocapture
```

The [peers](tests/live_depth.rs) script JSON on five venue families,
REST acquisition, interruption, retirement, resubscription, bounded
storage and five interchangeable store policies. Optional replay checks
eight original confirmation/image pairs, including Gate ordinary and RPI
SBE images received before confirmation. This establishes local decoding
and admission only. The REST bridges are scripted. Existing missing RPI
coverage and Gate integer-mode limitations remain unverified.

## Generated selections

The [Builder](../../../workshop/builder/README.md#depth-selections)
can also specialize the typed path for one loopback generation.
The `live-depth-ws` feature compiles the WebSocket path without D09 or
the HTTP client. The handwritten CLI still requires `live-depth`.
The generated observation entry point uses D08 native validation and
the same socket, subscription, timers and retirement guard as a book
session. It has no store parameter. See the [differential checks](../../../workshop/builder/test_depth.py).
