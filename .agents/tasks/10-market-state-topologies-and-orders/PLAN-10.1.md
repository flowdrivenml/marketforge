# Batch 10.1 · Proposed corrective revision

**Awaiting independent approval.** Planning only using `tasks` with automatic references.
Baseline `main@c2584fa70de83694f7d33ec17a5318e01ca85ffc`. All source lines refer
to that commit. The change since `7912596e` affects branding only. Source inspection
supports all five findings. Reproductions below are proposed tests. The two-probe
observation is supplied audit evidence. No tests were run for this plan.

## Objective and ownership

Restore existing contracts under the [assignment](README.md), [AMD-01](AMENDMENTS.md)
and [09.4 corrections](../09-generation-analytics-and-execution/REMEDIATION-09.4.md).
Reopen REV-08 for codec buffering. Retain the earlier receipt and normalization
fixes, Close revocation, service-specific controls and order uncertainty rules.
These are corrections. No architecture amendment, protocol expansion or worker topology.

| Owner | Scope | Coordination |
|---|---|---|
| Public Live and B01 | 01 and 05 | Agree the receipt boundary and terminal ordering together before editing shared session, trade and depth paths. One owner for transport and timing fixtures. |
| Auth connectivity | 02 and 03 | Share Client generation checks, order dispatch and loopback fixtures. Prove expiry with a well-formed frame and separation before expiry independently. |
| Depth parsing | 04 | Own D02 and integrity fixtures. Coordinate Live and generated peer cases with the public owner. |

The three scopes can proceed independently after approval. One verification owner
coordinates shared Builder peers, generated artifacts and final measurements.
No branch creation, integration or publication in this plan. Keep existing reports
and evidence intact. Use synthetic identities, local peers and existing recordings
only. No real credentials, authenticated exchange requests, production or new acquisition.

## 01 · REV-08 reopened — pre-dispatch buffering

**Cause and boundary.** [Protocol::due](../../../engine/src/live/session.rs#L199)
snapshots [Connection::buffered_messages](../../../workshop/components/connectivity/websocket/src/lib.rs#L273).
It counts the pending queue only. A complete pong already read into the codec
can surface after dispatch and be credited to that probe. The [queue test](../../../engine/src/live/tests/live_trades.rs#L982)
seeds the count directly. Keep generic buffering in B01 and venue matching in
the statically selected heartbeat policy shared by C04 and D10.

**Reproduce.** Use [LocalOkx](../../../engine/src/live/tests/live_trades.rs#L630)
with its one-second interval and timeout. Complete subscription acknowledgment.
In one TCP write send a valid trade frame followed by one unsolicited text pong.
Hold the synchronous consumer for 1050 ms. Ignore every outgoing probe and count
them to timeout. Capture the reported two probes. Repeat with two coalesced
unsolicited pongs. A single write does not guarantee a single read. Add a scripted
transport delivering all encoded frames in one read and prove the pong bytes were
already consumed before dispatch without populating the pending count by hand.

- [ ] Define a bounded dispatch boundary covering complete pre-dispatch messages
  in transport read-ahead and codec buffers, including both together. State how
  fragmented frames, partial bytes, write-side reads and cancellation are handled.
  Do not assume knowledge of remote send time. Preserve framing, order and original
  receipt metadata. Enforce existing buffer limits and typed failure on overflow.
  No unbounded drain, waiting for future input, silent drops or fixed stale-pong count.
- [ ] In both failing traces deliver the trade once, send exactly one probe and
  expire that probe at its original response deadline. With zero, one and two stale
  replies, a fresh matching response sent after dispatch and before expiry must
  rearm normally. Test split reads, deadline equality, continuous data, ACK expiry,
  activity rescheduling, retirement, transport Ping/Pong/Close and reconnect.
- [ ] Retain receipt and normalization barrier cases. Exercise text and JSON policies
  and corresponding handwritten/generated trade and depth peers. Compare probe
  counts, terminal reasons, deliveries and authority. Keep no-probe paths specialized.

## 02 · G03 outstanding operation expiry

**Cause and boundary.** [Client::ready](../../../workshop/components/connectivity/auth/src/ws/client.rs#L88)
consults session state only. [Order admission](../../../workshop/components/connectivity/auth/src/ws/client.rs#L163)
can return Pending before observing expiry. The [mutable check and heartbeat](../../../workshop/components/connectivity/auth/src/ws/client.rs#L215)
omit the four-second deadline enforced in [receive](../../../workshop/components/connectivity/auth/src/ws/client.rs#L286)
and writes. Keep operation lifetime with the physical Client under the orders feature.

**Reproduce.** With paused time authenticate a synthetic OKX private Client, confirm
Orders readiness, transmit one order and withhold the reply. Anchor time to the
deadline set at [submission](../../../workshop/components/connectivity/auth/src/ws/client.rs#L193).
At exactly +4 s, before any receive, sample readiness and attempt another operation.
Capture stale readiness and the pending-versus-timeout result. Repeat independently
with subscription, heartbeat-driving and receive entry paths. Include Bybit Trade
for applicable operations and a queued late success.

- [ ] Just before expiry retain the normal pending state. At equality and later,
  immutable readiness is false. The first matching mutable entry reports timeout
  and retires the generation before quota reservation, serial advancement, ping,
  new transmission or reply acceptance. Count peer frames and budget changes.
- [ ] The transmitted request stays unresolved. Preserve its transmission facts
  separately from a new unsent request. No fabricated refusal, automatic retry or
  replay. Test cancellation, deadline crossing during I/O and reconnect. Stale
  generation calls cannot retire a current owner or complete another request.
  Preserve the independent orders-disabled path.

## 03 · G01/G03 private frame separation

**Cause and boundary.** [Session::classify](../../../workshop/components/connectivity/auth/src/ws/mod.rs#L357)
checks some fields only when an action exists. The no-action data arm can emit
Private based on channel readiness despite conflicting top-level fields.
[Client](../../../workshop/components/connectivity/auth/src/ws/client.rs#L332)
also attempts order classification before Session. Cover both routes.

**Reproduce.** Authenticate and confirm the corresponding order channel first.
Feed each exact message independently to Session and a loopback Client.

~~~json
{"arg":{"channel":"orders"},"data":[],"id":"o1","code":"1"}
~~~

~~~json
{"topic":"order","data":[],"req_id":"1","success":false}
~~~

- [ ] Show the baseline misclassification. Reject incompatible control, status,
  operation and correlation fields before either dispatch can succeed. Test each
  field independently, contradictory combinations, nulls, matching and mismatched
  IDs, with and without a pending operation where supported. Include a matching
  OKX order ID so the earlier Client dispatch cannot bypass the check.
- [ ] Require protocol failure and retirement under existing rules. No private
  delivery, order completion, readiness gain or liveness extension. Outstanding
  outcomes remain unresolved. Preserve valid borrowed private metadata including
  OKX selectors, legitimate Bybit push identifiers and nested order fields.
  Verify valid controls, pushes and operation replies interleaved across owners.
  Do not impose a blanket ban on identifiers or unknown metadata.

## 04 · D02 combined Binance identity

**Cause and boundary.** [Depth JSON](../../../workshop/components/parsing/depth/src/json.rs#L521)
checks the stream then replaces the outer Body with data before validating
identity. [Body](../../../workshop/components/parsing/depth/src/json.rs#L163)
already aliases pair to ps. Keep route validation in the decoder.

**Reproduce.** Start from a valid combined BTCUSDT spot depth update with the
correct stream, inner BTCUSDT symbol and valid sequence. Add outer
`"s":"ETHUSDT"` alone. Repeat with symbol, ps and pair individually and an
incompatible st. Mirror mutations inside data and test conflicting aliases.

- [ ] Validate every applicable supplied identity on both objects against the
  bound route before metadata, normalization or callbacks. Preserve required
  inner fields, allowed omission, existing duplicate and null rules, derivative
  pair derivation and linear/inverse st semantics. Cover direct, partial, combined
  and REST controls where supported. Preserve borrowed values and exact numbers.
- [ ] Native and direct normalization must reject the entire message. Assert no
  partial edits, sequence advancement, admission to recovery, publication or
  analytics from it in D08/D09 and handwritten/generated Live. Observe existing
  invalidation policy. Include a valid prior book and a fresh valid recovery.

## 05 · C04 Close before new dispatch

**Cause and boundary.** [Trade loop](../../../engine/src/live/live_trades.rs#L333)
runs due after receipt and before matching Close. A probe becoming due during
processing can attempt a write on the closing socket. Coordinate with 01 in
[session timing](../../../engine/src/live/session.rs#L181) and preserve B01 automatic replies.

**Reproduce.** With LocalOkx acknowledge the subscription, deliver Close just
before the next probe and use the receipt barrier to cross dispatch time.
Trace attempted application sends as well as peer bytes, since a rejected write
may never reach the peer. Repeat with an unacknowledged subscription, an expired
ACK and an outstanding probe exactly at response expiry.

- [ ] After observed Close issue no new application probe. With no expired
  deadline, return normal completion for acknowledged subscriptions and
  Incomplete for pending ones. Preserve existing retirement, expired ACK and
  heartbeat timeout precedence without sending to evaluate expiry.
- [ ] Cover blocked automatic reply, cancellation, Close during read-ahead,
  transport Ping/Pong and fresh reconnect. Preserve bounded transport progress,
  no later delivery and REV-03 synchronous depth authority revocation. Compare
  generated and handwritten terminal outcomes.

## Combined acceptance after approval

1. Retain deterministic failing regressions on the pinned baseline and repeat
   unchanged after correction. Record exact inputs, clocks, outcomes, counts,
   skips and any changed applicability. Independent review precedes acceptance.
2. Run locked debug and release workspace conformance including SDK probes,
   B01, heartbeat, subscription, trades native/normalize, depth decoding,
   integrity, recovery, analytics, execution and Live. Repeat Live individually
   with live-trades, live-depth-ws, live-depth and combined with observability
   and ordering. Exercise auth with neither transport, each and both, with
   orders disabled and enabled. Check normal/build graphs and negative probes.
3. Run Builder fresh and cached C06/D13 release peers including the explicitly
   ignored differential driver, coalesced controls and malformed depth cases.
   Refresh source, feature, toolchain, lock, fixture, suite, binary and receipt
   identities. Keep historical evidence. Serialize feature-changing Cargo and
   Builder runs sharing a target directory. Replay available authentic fixtures.
4. Compare optimized output and allocation traces against this baseline for
   active and disabled policies. Require bounded storage, no added hot-path
   allocations, synchronization, repeated parsing or dynamic routing. Repeat
   [E07](E07.md) isolated JSON/SBE runs under the existing decision criteria
   and [D13](D13.md) exclusion controls. Report latency, throughput, retained
   memory and uncertainty. Investigate regressions. No worker authorization.
5. Repeat affected Rustfmt, scoped Clippy, Rustdoc, Python lint, formatting
   and strict typing, documentation build, links and whitespace checks.
   Report unavailable coverage separately from passes.

## Architectural references

- [WebSocket transport](../../design/live/networking/websocket-transport.md) §§5–6, 9 and [heartbeat](../../design/live/networking/heartbeat.md) §§4–5 for 01 and 05.
- [Execution connectivity](../../design/live/networking/execution-connectivity.md) §§3–4 and [G03](03-order-operations.md) for 02 and 03.
- [Parsing composition](../../design/workshop/builder/parsing-composition.md) §§3–5 and [D13 assignment](01-market-state.md) for 04 and generated equivalence.
