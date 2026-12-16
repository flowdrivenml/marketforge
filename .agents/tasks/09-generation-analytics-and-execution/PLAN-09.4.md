# Batch 09.4 · Proposed corrective revision

## Objective and status

Restore eight existing guarantees across Builder, parsing, Live and simulated connectivity. **For external review only.** Execution requires separate authorization. Skill used for planning: `tasks` (automatic architectural and planning references).

The audit reports eight independent reproductions on implementation `dfcd9f5eb1fc40b9ebe56a9aa1ed38652ac74ae8`. Its Engine and Workshop trees match audited baseline `1950d556b3371dcdc3544048f0fa7df4c965ad20`. Source comparison against `batch10/integration` at `a5a984f4982a8d27508c65c62a6c26feab54a927` leaves **all eight applicable**. No finding is demonstrably obsolete or fixed. This assessment did not rerun the reproductions. All line references below use that Batch 10 revision.

Preserve [original scope](README.md), [09.2](REMEDIATION-09.2.md), [09.3](REMEDIATION-09.3.md) and [Batch 10](../10-market-state-topologies-and-orders/RESULT.md). These are corrections. New protocols, routes, worker topologies, storage or SDK redesign, schema migrations and changes to evidence policy require separate amendments. Use only synthetic identities, local peers and existing fixtures. No credential or secrets access, authenticated exchange requests, production resources, native acquisition or replay of uncertain orders.

## Ownership and dependencies

| Owner | Findings | Boundary and downstream checks |
|---|---|---|
| Builder and Registry | 01, 07 | One owner for plan assessment, staging and shared Builder tests. C05/C06 and [D13](../10-market-state-topologies-and-orders/D13.md). |
| Depth parsing | 02 | Decoder, D08 and structural fixtures. Coordinate Live assertions with the Live owner. D10/D13. |
| Live sessions | 03, 08 | One owner for B01 observation, session timing, both Live paths and their shared tests. D09/D10/D13, C04/C06 and [E07](../10-market-state-topologies-and-orders/E07.md). |
| Trade parsing | 04 | Native and socket projections, C07 admission fixtures. C04/C06 and E07 regression scope. |
| Authenticated WebSocket | 05 | G01 Session, Client and private/Trade peers including [G03](../10-market-state-topologies-and-orders/G03.md). |
| HTTP and REST | 06 | B02 driver and G01 REST observer. G03 cooldowns and D09 HTTP regression coverage. |

Owners can prepare regressions independently. For 03/08 agree the receipt, Close and deadline ordering first. Exercise Close during a probe write as well as an ordinary read. Serialize edits to `live_depth.rs`, `session.rs`, `live_trades.rs` and Live fixtures through that owner. Keep public heartbeat and authenticated controls separate. Coordinate any common auth fixtures between 05/06. One future integrator owns shared manifests, lockfile, combined tests and evidence refresh. Regenerate after all relevant sources settle. No other sequencing dependency.

## Corrective specifications

For each item retain a bounded failing regression on the uncorrected execution base and repeat it unchanged after correction. Use explicit barriers, controlled polls or virtual clocks. Record the observed failure, positive controls and terminal state. If intervening work changes applicability, document the source revision and passing counterexample before retiring a finding.

### REV-01 · Evidence integrity

[Builder _findings](../../../workshop/builder/plan.py#L269) catches `ValueError` at lines 313–318 across both assessment modes. [Registry _evaluate](../../../workshop/registry/evidence.py#L121) validates each scope at line 186 before checking its digest. D13 shares this path.

- **Reproduce** in guarded rollback storage. Compile a clean selection, then add an exact current FAILED result and a malformed historical scope sharing implementation, contract, revision and requirement. Vary insertion order. Show the downgrade to unresolved and optional admission. Include a malformed-only control.
- [ ] Fail closed on invalid evidence with an actionable diagnostic. A current failure veto survives corruption, including its UUID and case identity when available. Preserve explicit `AmbiguousBinding` handling, adverse evaluation and the 09.3 association race protection.
- [ ] Cross registered/unregistered, optional/mandatory proof and fresh/cached artifacts for trades and depth. No invalid selection returns an executable or new admission receipt. Prior bytes and assessments remain immutable. Valid unrelated failures do not veto. Missing, stale or unlinked passes cannot verify.

### REV-07 · Staging lifetime

[build](../../../workshop/builder/artifact.py#L196) shields the first await but cancellation cleanup awaits the wrapper through an interruptible gather. [Existing barrier](../../../workshop/builder/test_artifact.py#L316) exercises one cancellation.

- **Reproduce** by holding the actual executor worker inside staging, cancelling once, waiting for cleanup entry and cancelling again. Attempt an independent nonblocking writer lock and inspect staging before releasing the barrier. Separately initiate event-loop shutdown with the worker held, using an external controller that can always release it.
- [ ] Staging and exclusion survive wrapper cancellation until the worker actually exits, including late writes and worker failure. A competing writer cannot enter early. Cleanup then removes pending work, releases the lock and propagates cancellation. No cancelled artifact or receipt, late recreation or leaked worker. A subsequent build succeeds. Preserve commit interruption and concurrent reuse tests.

### REV-02 · Named depth objects

[Depth JSON](../../../workshop/components/parsing/depth/src/json.rs#L39) still derives Arg, Envelope, Body and Obj at lines 39–83 and 171–172. Check level handling at 195–223, REST/WS and nested books at 252–332 and Binance at 491–496. Follow the [09.3 borrowed trade map precedent](../../../workshop/components/parsing/trades/src/json.rs#L12).

- **Reproduce** by replacing one valid object at a time with its positional equivalent. Include OKX arg `[null,null,null,"books","BTC"]`, Bitget arg `["books50","BTC","spot",null,null]` and Gate futures level `["10","2.75"]`. Include a bad final row after valid edits.
- [ ] Require named maps at every object boundary, including outer and nested bodies. Preserve native book arrays, positional price levels, borrowed tokens, decimal precision and omission/null distinctions.
- [ ] Native decode and direct normalization reject before effects. D08 and handwritten and generated Live peers must show no book or sequence advancement, partial changes, publication or analytics from malformed input. Check existing invalidation policy, ordinary/RPI isolation, valid JSON and SBE controls.

### REV-04 · Binance instrument identity

[Binance](../../../workshop/components/parsing/trades/src/json.rs#L195) omits `symbol`. Lines 580–652 check pair, type, stream and `s` differently from recent/historical rows. [Socket projection](../../../workshop/components/parsing/trades/src/json/socket.rs#L256) constructs the same incomplete record.

- **Reproduce** with a valid BTCUSD_PERP aggregate carrying `"symbol":"ETHUSD_PERP"` as the last REST row and in applicable direct, combined and socket messages with otherwise matching identities.
- [ ] Validate every supplied applicable identity against the bound route, including conflicting aliases, pair, market type and combined stream. Preserve required fields, legitimate omissions and matching variants. Keep control frames distinct.
- [ ] Native, separated, fused and socket outcomes agree. Reject the entire affected page or message with zero partial callbacks, admission/history changes or publication. Preserve borrowing, exact values and unrelated valid duplicates.

### REV-03 · Immediate Close revocation

[Socket::read](../../../engine/src/live/live_depth.rs#L273) marks Closing while [Delivery drop](../../../engine/src/live/live_depth.rs#L171) can occur later. [B01](../../../workshop/components/connectivity/websocket/src/lib.rs#L232) observes controls before flushing. Check write-side read-ahead at 195–224 and [pinned recovery input](../../../engine/src/live/live_depth.rs#L462).

- **Reproduce** by publishing a known book and prefix answer, filling the duplex write side and delivering Close. Stop after observation with the automatic reply still pending. Inspect downstream authority before unblocking or dropping the future.
- [ ] In that same observation poll revoke the affected generation, published view, query access, prefix and any cached answers. No later frame or recovery completion may republish it. Preserve mandatory idempotent terminal invalidation, bounded reply progress and cancellation safety. Ping alone must not revoke.
- [ ] Repeat for ordinary reads, pending recovery, cancellation and reconnect. Verify the replacement generation can publish independently and stale cleanup cannot revoke it. Compare handwritten and generated consumers.

### REV-08 · Public heartbeat causality

[Protocol::due](../../../engine/src/live/session.rs#L155) can complete a new probe between receive and observation in [trades](../../../engine/src/live/live_trades.rs#L330) at 335 and 358, and [depth](../../../engine/src/live/live_depth.rs#L273) at 277. [Heartbeat](../../../workshop/components/connectivity/heartbeat/src/lib.rs#L268) matches against the current waiting phase.

- **Reproduce** using [LocalOkx](../../../engine/src/live/tests/live_trades.rs#L630). Receive unsolicited pong just before dispatch, hold processing across the deadline and ignore every outgoing ping. Capture the second probe before timeout. Repeat with JSON controls and a separate barrier across normalization.
- [ ] Only a probe already dispatched at receipt can be acknowledged. The unanswered first probe expires without another probe on that connection. Cover read-ahead, both dispatch windows, valid timely responses, late responses, ACK and expiry precedence, normal activity rescheduling, generation retirement and transport Ping/Pong/Close.
- [ ] Compare handwritten and generated trade/depth traces including probe counts, timeout and publications. Keep static no-probe paths and original receipt metadata. No extra allocation, synchronization, repeated parsing or general routing.

### REV-05 · Authenticated control consistency

[Session::classify](../../../workshop/components/connectivity/auth/src/ws/mod.rs#L333) accepts permissive pong and subscription predicates at 371–397 before [pong](../../../workshop/components/connectivity/auth/src/ws/mod.rs#L423) consumes the deadline. [Client receive](../../../workshop/components/connectivity/auth/src/ws/client.rs#L308) now also dispatches G03 reports.

- **Reproduce** after synthetic login with a matching private subscription ID, `success=true` and `retCode=10001`. In separate sessions dispatch an anonymous ping and supply a negative pong or unrelated request ID. Compare readiness, pending state and deadlines before and after each frame.
- [ ] Validate service-specific control shape, all supplied statuses and applicable identifiers before transitions. Contradictions never grant readiness, complete another request or extend liveness. Preserve supported private and Trade variants, anonymous valid replies, scheduled deadlines, object-only envelopes and Close fencing.
- [ ] Run standalone Session and deterministic Client peers with unsolicited, stale, mismatched and valid controls, private pushes and interleaved order replies. No cross-service or generation completion.

### REV-06 · HTTP status observation

[B02 Session::send](../../../workshop/components/connectivity/http/src/lib.rs#L338) selects driver and exchange independently. Only the exchange calls the observer. [REST](../../../workshop/components/connectivity/auth/src/rest.rs#L251) relies on it for cooldowns, including G03.

- **Reproduce** in deterministic duplex HTTP with a constrained cooperative budget. Send a complete 403 or 429 head, withhold the body and cancel immediately after driver head consumption, before another exchange poll. Prove the head was parsed. Include driver termination in the same poll.
- [ ] Deliver an available parsed status exactly once before yielding control, even on budget exhaustion or termination. Keep cooldown policy in auth. Assert 600 s for 403 and 60 s for 429 on the shared budget, zero peer requests during cooldown and eligibility at expiry with other limits clear.
- [ ] Check cancellation before any head, normal success, oversized and truncated bodies, connection close and reuse. Preserve bounded reads, transmission certainty and no automatic retry. A status alone establishes no order outcome.

## References

- [Registry](../../design/workshop/registry/DESIGN.md) §§8–9, [Builder](../../design/workshop/builder/DESIGN.md) §§10–11 and [conformance](../../design/workshop/conformance/DESIGN.md) §§8–14 for 01/07 and integrated evidence.
- [Parsing](../../design/workshop/builder/parsing-composition.md) §§1–4 and [book semantics](../../design/live/market-state/order-book.md) §§7–11 for 02–04.
- [WebSocket](../../design/live/networking/websocket-transport.md) §§5–6, 9 and [heartbeat](../../design/live/networking/heartbeat.md) §§4–5 for 03/05/08. [HTTP](../../design/live/networking/http-transport.md) §§2–4 and [execution connectivity](../../design/live/networking/execution-connectivity.md) §§2–4 for 05/06.

## Combined acceptance matrix

| Scope | Required verification after authorization |
|---|---|
| 01/07 | Forge pytest Builder, Registry, conformance and benchmarking, including separate database and non-database selections. Guard migrated disposable `marketforge_test` by name and testing purpose, isolate transactions and roll back. Repeat both Registry races. Ruff format/lint and strict Pyright. |
| 02/03/04/08 | Locked debug and release depth decoding, integrity, recovery, books, analytics, trades native and normalize, admission, WebSocket, heartbeat, subscription and Live. Exercise `live-depth-ws`, `live-depth`, `live-trades` and combined features. Check Gate null sides, Bitget sequence rules, cooperative drain, named rows and malformed tails. |
| 05/06 | Locked debug and release HTTP, WebSocket, auth with neither transport, each and both, repeated with orders off/on. Run execution contracts, SDK compile probes and combined Workshop conformance including execution. Verify redaction, blocked writes, cooldowns and no ambiguous replay. |
| Integrated | Repeat affected suites on settled inputs, Rustfmt, scoped Clippy, Rustdoc, documentation and whitespace checks. Verify offline startup and normal/build graphs for default, individual, combined and generated paths. Preserve dependency-free SDK/default Live, WS-only depth isolation and separation from orders and development tools. |
| Generated and measured | Run Builder release peers including the explicitly ignored C06 driver, D13 storage/analytics and observation controls. Compare ordering, authority, exact data and control timing. Inspect optimized and allocation controls for disabled work. Repeat affected E07 direct JSON/SBE runs in isolation under its existing decision criteria. No worker authorization. |

Refresh implementation, configuration, feature graph, dependency lock, fixture, suite, toolchain, build, executable and assessment identities from actual inputs. Retain historical UUIDs and distinguish exact current evidence from stale, missing and unrelated records. Reassess fresh and cached selections. Report commands, revisions, counts, failures, skips, measurement uncertainty and remaining gaps. No catalog-only promotion or native acceptance claim.
