# Simulated execution connectivity

`marketforge-auth` provides independent `http` and `websocket` selections above
the [HTTP](../http/README.md) and [WebSocket](../websocket/README.md) transports.
The default build contains endpoint and clock policies only. Enable `orders` for the optional [order adapters](#simulated-orders).
No selection requires a market-data pipeline or trading application.

The [Bybit public example](examples/bybit_public.rs) checks the global
Testnet clock and one BTCUSDT spot listing with the `http` feature alone.
Its [verification procedure](../../../../.agents/tasks/12-bybit-testnet-integration/PUBLIC-SPOT.md)
separates offline replay from an explicitly requested public observation.

## Endpoint and credential boundaries

The following global endpoints are pinned to the official V5 documentation
checked on 2026-12-14. The API has no caller-supplied host, TLS roots, path,
redirect, proxy or production fallback.

| Account scope | REST origin | Private socket | Credential |
|---|---|---|---|
| Bybit Demo | `https://api-demo.bybit.com` | `wss://stream-demo.bybit.com/v5/private` | Dedicated Demo key |
| Bybit Testnet | `https://api-testnet.bybit.com` | `wss://stream-testnet.bybit.com/v5/private` | Testnet key |
| OKX Demo | `https://openapi.okx.com` | `wss://wspap.okx.com/ws/v5/private` | Dedicated Demo key and passphrase |

[Bybit Demo](https://bybit-exchange.github.io/docs/v5/demo) has its own UID
and excludes WS Trade. Only Bybit Testnet admits the separate
[Trade socket](https://bybit-exchange.github.io/docs/v5/websocket/trade/guideline)
at `wss://stream-testnet.bybit.com/v5/trade`, for login, heartbeat and optional orders.
[OKX Demo](https://www.okx.com/docs-v5/en/#overview-demo-trading-services)
requires `x-simulated-trading: 1` on its shared REST host, including our time
probe. The current guide specifies `openapi.okx.com`. This component admits
no aliases or regional variants.

Use the SDK account identity as `Scope`. Bind `Credentials` to that exact
account and environment when providing runtime key material. The binding is
an assertion by the credential provider. Only the venue can verify the key's
origin, permissions and actual UID. Keep input buffers and private responses
out of diagnostics and persistence. Credentials have redacted Debug output.
Signatures and authenticated requests stay internal. HTTP credential headers
are marked sensitive. The WebSocket selection enables the `log` crate's
`max_level_info` feature because Tungstenite traces complete frames and can
debug-log peer close reasons. This compile-time ceiling also affects other
users of that `log` version in the same Cargo build graph.
The WebSocket client fails compilation if a release override raises this
ceiling. To check the guard, expect the following negative probe to fail
with `private WebSocket sessions require log level Info or lower`.

```sh
cargo check --locked --release -p marketforge-auth --features websocket,log/release_max_level_trace
```

## Signing and time

- [Bybit REST](https://bybit-exchange.github.io/docs/v5/guide) uses the exact
  query or JSON bytes with the millisecond timestamp, key and 5,000 ms
  receive window. The [private login](https://bybit-exchange.github.io/docs/v5/ws/connect)
  signs `GET/realtime` and an expiry five seconds ahead. AWS-LC provides
  HMAC-SHA256 with lowercase hex and RSA PKCS#1 v1.5 SHA256 with Base64
  (PKCS#8 DER input). The [official HTTP client](https://github.com/bybit-exchange/pybit/blob/master/pybit/_http_manager.py)
  supplies the sign-type header and resolves the guide's conflicting header
  wording. Its [WebSocket client](https://github.com/bybit-exchange/pybit/blob/master/pybit/_websocket_stream.py)
  shares the signature implementations.
- [OKX REST](https://www.okx.com/docs-v5/en/#overview-rest-authentication)
  signs UTC ISO milliseconds, method, exact target including query and body
  with HMAC-SHA256 and Base64. [Socket login](https://www.okx.com/docs-v5/en/#overview-websocket-login)
  uses epoch seconds and `GET/users/self/verify`.
- `rest::Client::synchronize` takes one unsigned server-time sample from
  [Bybit](https://bybit-exchange.github.io/docs/v5/market/time) or
  [OKX](https://www.okx.com/docs-v5/en/#public-data-rest-api-get-system-time).
  A standalone socket can use `Clock::from_sample` with a trusted sample
  from the matching environment. The estimator extrapolates from the
  monotonic midpoint, rejects RTT over 500 ms and expires after 30 s. It
  checks the receive window against uncertainty and a four-second HTTP
  delivery allowance. Sample quality assumes the timestamp belongs to the
  supplied interval. Refresh explicitly. There is no wall-clock fallback.

## Operation

Share one long-lived `Budget` across connections and accounts on the same
egress IP for each venue. It spaces connects and REST attempts independently
by at least one second, reserves five seconds after a position simulation
and limits active sockets to 30. HTTP 403 and 429 trigger local holds of
600 and 60 seconds respectively. Other programs and independently created
budgets are outside its scope.

- [Bybit quotas](https://bybit-exchange.github.io/docs/v5/rate-limit)
  include 600 HTTP requests per five seconds per IP, 500 connections per
  five minutes and endpoint-specific UID limits. Wallet balance lists
  50/s for UNIFIED. Bybit Demo only offers default quotas.
- [OKX WebSocket](https://www.okx.com/docs-v5/en/#overview-websocket)
  documents three connects/s/IP and 30 connections/channel/subaccount.
  The client counts login and up to 479 subscription attempts over a
  connection's lifetime, conservatively below the 480/hour allowance.
  [Balance](https://www.okx.com/docs-v5/en/#trading-account-rest-api-get-balance)
  allows 10 requests/2 s per UID and [position simulation](https://www.okx.com/docs-v5/en/#trading-account-rest-api-position-builder-trend-graph)
  allows one per five seconds per UID.

`rest::Client::execute` accepts a balance query in wire order without the
leading question mark, or an opaque OKX position graph JSON body. The client
checks POST size, UTF-8 and JSON syntax before reserving quota, signing or
sending. The signature and wire body use the original bytes, including
whitespace, escapes and numerical spelling. Only the `orders` selection exposes signed order routes. A reply preserves the local per-client
request number, HTTP status, remaining Bybit quota if present and raw body.
Interpret exchange envelope codes separately. There is no automatic replay.
A 403 or 429 starts the local cooldown at receipt of the response headers.
Cancellation or body rejection cannot shorten it.

`ws::Client::connect` sends login and returns the generation. Drive
`receive` continuously to process authentication, controls, a 20 s
heartbeat and independent five-second reply deadlines. Both receive and
subscribe service a due ping. The pong deadline runs from the scheduled
ping time even when polling resumes late. Standalone adapters use
`Session::deadline()` for the next wake-up and call
`Session::heartbeat(generation)` before waiting. Send a returned ping
immediately, disconnect on interruption or failure, and pass the venue
pong to `accept`. An unsolicited pong retires the session.
Bybit private controls use `success` and `req_id`. An anonymous private
pong can omit these fields or supply true and the empty ID. Testnet Trade
pongs require `retCode` zero. When supplied, [Trade pong
data](https://bybit-exchange.github.io/docs/v5/websocket/trade/guideline#ping)
contains one string timestamp. Trade authentication replies exclude data.
An error acknowledgment carrying success retires the connection. Contradictory status fields, explicit nulls
or unrelated request IDs retire the session without granting readiness
or extending the heartbeat window.

The client records independent B01 input boundaries for the login or
subscription, heartbeat, and outstanding order. A matching reply already
complete in the transport before its own dispatch retires the connection
without settling the request. A later write does not invalidate fresh
replies to earlier requests, including replies read during blocked flush.
Standalone callers must enforce receipt order before passing raw frames
to `Session::accept` or `Prepared::classify`. These APIs have no transport
history. Private control acknowledgments exclude push data, even null,
and foreign selectors. Trade order replies use their own data schema.

A peer Close revokes readiness before the automatic reply can block.
JSON envelopes and OKX channel arguments require objects. Private data
arrays remain intact. Subscribe to one channel at a time after
`Event::Authenticated`. Login correlates by the single outstanding
operation on the physical generation. Subscription
replies require the request ID and OKX success replies also require the
exact subscription argument. Unrequested selectors such as `ccy`, `instId`
or `instFamily` invalidate a broad confirmation. The same fields can
legitimately describe individual private updates and remain in the borrowed
payload. A push carrying conflicting top-level status or request fields
retires the session. Bybit update IDs and nested order fields remain valid.
A private selector cannot double as an operation reply.
Each channel becomes ready independently. A subsequent
OKX connection-limit error revokes its readiness. Unmatched replies, early
data, invalid framing, disconnect and expiry retire the stream. Reconnect
explicitly and authenticate again. Reuse the same owner to advance the
generation. Scope generation and request numbers to that owner.

Bybit channels are `order`, `execution`, `position` and `wallet`. OKX uses
`orders` and `positions` with `ANY`, `account` and the permission-dependent
[fills channel](https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-fills-channel)
(VIP4+). Private events borrow the complete frame until the next receive.
A ready subscription establishes no initial snapshot or financial outcome.

The transports bound frames, read-ahead, requests and responses. No
additional queue exists. Inspect `failed_transmission()` immediately after
cancelling an attempted write. An interrupted WS send retires its socket.
A cancelled preflight ping leaves the requested subscription `NotSent`
even if the peer received the ping. Interrupted reads retain progress and
deadlines unless a heartbeat write was itself interrupted. Uncertain
delivery must never imply rejection or trigger an automatic replay.

## Local verification

```sh
cargo test --locked -p marketforge-auth
cargo test --locked -p marketforge-auth --features http
cargo test --locked -p marketforge-auth --features websocket
cargo test --locked -p marketforge-auth --all-features
```

Unit tests replace destinations with literal loopback peers only. Synthetic
HMAC vectors were independently computed using Python's standard library.
Ephemeral RSA keys stay in memory and ring independently verifies captured
signatures against expected preimages. These checks do not establish venue
acceptance, regional eligibility, account permissions, available instruments,
Demo-specific time and simulation endpoints, or actual rate limits. No
authenticated exchange checks or real credentials are involved.

## Simulated orders

Environment policies explicitly distinguish Demo and Testnet accounts,
supported services, clock windows and response families. OKX uses its
private connection for order operations. Bybit permits socket orders
only on Testnet Trade. Mixed time-probe families cannot establish a
clock. Foreign order envelope or item fields leave affected outcomes
unresolved. Local preflight rejects a crossed account, transport or clock
before charging order quota. Order buckets keep the environment,
account, operation, instrument family and batch class separate. The
Bybit Trade egress check counts Testnet reservations across accounts.

The [orders module](src/orders.rs) accepts one [financial binding](../../execution/README.md)
per request. Enable `orders` alone for preparation and classification. Add
`http` for `rest::Client::order` or `websocket` for `ws::Client::order`.
All three operations support both singles and explicit homogeneous batches.
The table reflects the global V5 guides checked 2026-12-16. No native
acceptance, listing, permission or rate was verified.

| Profile | Transports for create, amend and cancel | Batch maximum per request |
|---|---|---|
| [Bybit Demo](https://bybit-exchange.github.io/docs/v5/demo), Unified one-way | REST singles across spot, linear, inverse, options | Linear 20, options 5. Other batches excluded |
| [Bybit Testnet](https://bybit-exchange.github.io/docs/v5/websocket/trade/guideline), Unified one-way | REST and Trade WS | Spot 10, linear and inverse 20, options 5 |
| [OKX Demo](https://www.okx.com/docs-v5/en/#overview-demo-trading-services), Spot, Futures, multi-currency and portfolio modes | REST with simulation header and private WS, subject to G02 product constraints | 20 for each supported category |

Use trusted current terms. [Bybit](https://bybit-exchange.github.io/docs/v5/order/create-order)
and [OKX](https://www.okx.com/docs-v5/en/#order-book-trading-trade-post-place-order)
submissions require a client ID here for per-item correlation. Choose one
target type per request. Supply the venue ID when both identifiers are
available. The adapter excludes dual selectors and raw JSON. Amendments
apply to resting limits and specify a new total quantity, price or both.
Zero is invalid. OKX amendment IDs are separate from transport IDs.
OKX REST uses the instrument string. [WS](https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-place-order)
requires one positive integer code bound to the exact instrument and
revision. Refresh the binding and discard prepared orders on metadata changes.

Share one Budget across REST and WS owners. In addition to G01's conservative
five-second REST POST spacing, rolling windows apply per account and operation.

- [Bybit](https://bybit-exchange.github.io/docs/v5/rate-limit) uses separate
  single and batch pools per category. Allow ten units/s or twenty for spot
  except single amend. Charge per item except [options](https://bybit-exchange.github.io/docs/v5/order/batch-place)
  per request. A batch larger than the local window cannot be admitted.
  The WS IP guard conservatively includes all Bybit attempts.
- [OKX](https://www.okx.com/docs-v5/en/#overview-rate-limits) uses 60 single
  requests or 300 batch items per two seconds per instrument or option family.
  One-item batches share the single pool. A 1,000-item subaccount window
  covers placements and amendments together. The adapter assumes ordinary
  accounts without copy trading or enhanced limits.
- A budget holds at most 4,096 active reservations. Its scope excludes
  unrelated processes, independently created budgets and venue risk controls.

Retain `Prepared::unresolved()` with the original actions before sending.
Drive receive after sending. Each physical WS owner admits one outstanding
operation with a four-second deadline, monotonic prefixed request IDs and
a separate subscription ID space. At the deadline readiness is false
even before receive. The next mutable operation on that generation
reports timeout and retires the socket before new transmission. On interruption
or lost response treat every unconfirmed action as unresolved. Never replay
automatically. [Reports](src/orders/reply.rs) retain input positions and
available native codes and clocks. Malformed reply timestamps, extra rows
in single-order replies and missing or ambiguous matches yield
unresolved items. Bybit single responses cannot contain batch lists.
Pair each batch status with its original result position before matching
the target ID. A status with foreign fields or an identity inconsistent
with its paired result leaves that item unresolved. A misplaced decision
or operation ID cannot override a paired status. Require any instrument
identity supplied on a batch container to agree with the binding. Mixed
single and batch evidence at container level invalidates the response.
Service interruptions `10016` and `10019` require lookup at either level.
An OKX summary of "All operations failed" conflicts with a success or
mixed envelope. No item can be settled from such a reply.

An acknowledgment establishes no execution. For ambiguous
[51412](https://www.okx.com/docs-v5/en/#error-code-rest-api), only the explicit
already-triggered cancellation message with a compatible envelope establishes
a refusal. The optional [lifecycle owner](../../execution/README.md#local-order-lifecycle)
retains these outcomes separately from financial observations. The
[local adapter](src/tracked.rs) demonstrates correlation across transport loss.
