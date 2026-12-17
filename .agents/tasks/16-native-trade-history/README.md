# Batch 16 — C08.2 historical trade acquisition and recovery evidence

**Proposed assignment.** Planning baseline `08829c9ab9f899b034cb720f46bfd466668a1c74`
on local `main`. Execution requires approval. The implementation and checks
below use local fixtures and loopback only.

## Objective

Read a Binance spot individual trade history response through the existing
typed Live recovery path without the scripted pagination header. Establish
what the response proves about a reported interruption. Deliver a bounded
reader, reproducible replay and a decision on the missing evidence for
native recovery. **Keep native admission suspended when coverage is unproven.**

## Context and dependencies

[Live reliability](../../../ROADMAP.md#current-development-priorities) is the
first public priority. [C08](../ROADMAP.md#stage-c--trade-processing-and-initial-builder)
is the next step on that track. The roadmap permits parallel work elsewhere.
Both prerequisites are present on the planning baseline.

| Dependency | Verified starting point |
|---|---|
| [B02](../02-connectivity-and-numerics/RESULT.md#outcomes) | [HTTP client](../../../workshop/components/connectivity/http/src/lib.rs) implements the [single-attempt SDK contract](../../../workshop/sdk/src/http.rs), bounded reception and response-head observation. |
| [C07](../07-live-trades-integrity-and-recovery/RESULT.md#acceptance) | [Gate](../../../workshop/components/admission/src/lib.rs) fences generations, suspends and stages batches. [Trade bindings](../../../workshop/components/admission/src/trades.rs) give Binance numeric IDs, separate REST and WebSocket domains, no ordering guarantee and no recovery authority. |

[C08.1](../15-historical-trade-recovery/RESULT.md) landed at `931a4479`.
Reuse its [owner](../../../workshop/components/trade-recovery/src/lib.rs),
[acquisition loop](../../../workshop/components/trade-recovery/src/acquisition.rs),
[reconciliation](../../../workshop/components/trade-recovery/src/reconcile.rs)
and [C04 adapter](../../../engine/src/live/trade_recovery.rs). Today only
tests can join a common consecutive domain. The loopback peer supplies
`X-MarketForge-More`. Neither convention describes a native guarantee.

[E04.6](../14-trade-collector/RESULT.md#scope-and-local-attachments) still
lacks [public capture evidence](../../design/live/infrastructure/collector-implementation.md)
§5 step 3. C08 can proceed independently. [F01](../ROADMAP.md#stage-f--bootstrap-and-lifecycle)
depends on E04, F02 on F01 and F03 on both F02 and C08. This assignment
closes none of those milestones.

## References

- [Financial recovery](../../design/live/recovery/recovery.md) §§1–4, 6–8,
  [trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§3–5, 7–10 and [bootstrap evidence](../../design/live/infrastructure/bootstrap-lifecycle.md) §2.
- [REST acquisition](../../design/live/networking/rest-acquisition.md) §§1–6,
  [HTTP](../../design/live/networking/http-transport.md) §§2–4 and
  [endpoint selection](../../design/live/networking/exchange-endpoints.md) §§2–5, 7.
- [Native decoding](../../design/live/parsing/native-decoding.md) §§2–6, 8,
  [trade normalization](../../design/live/normalization/trade-normalization.md) §§2–3, 5–6,
  [subscriptions](../../design/live/networking/subscription-protocol.md) §§3–6
  and [heartbeat](../../design/live/networking/heartbeat.md) §§3–5.
- [Workshop ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5,
  [SDK lifecycle and failures](../../design/workshop/sdk/DESIGN.md) §§7–8,
  [conformance](../../design/workshop/conformance/DESIGN.md) §§7–10 and
  [static recovery selection](../../design/workshop/builder/DESIGN.md) §7.8.

## Skills

Planning used `tasks` (architecture and planning), `testing` for evidence
and test design, `documentation` (authoring and development) and local `git`.
For execution use `tasks` with independent review of financial authority,
`testing` standard with Rust, integration, lifecycle, replay and network
references, `documentation` for changed contracts and `git` locally.

## Requirements and sequence

### 1. Establish the acquisition contract

Start with one BTCUSDT spot instrument revision, raw JSON `@trade` and
`GET /api/v3/historicalTrades`. Recheck [A04](../01-stage-a-foundation/04-exchange-research-results.md#binance),
the [B03 profile](../../../workshop/components/connectivity/exchanges/src/binance.rs)
and [B06 route notes](../../../workshop/fixtures/ROUTES.md#public-trade-history).
Record dated sources and classify each claim as documented, observed,
unknown or conflicting. Preserve unresolved claims if current official
specifications are unavailable.

| Decision | Required evidence | Safe outcome if missing |
|---|---|---|
| May the route be selected for public acquisition? | Exact host, method, access, instrument eligibility and revision, units, time precision, page limits, weight, shared quota and cooldown rules | Keep external selection unavailable. Replay captured requests locally. |
| Can another page be requested? | Cursor domain, inclusivity, direction, order, overlap, retention, lag and termination rules | Stop at the last substantiated page with coverage unknown. |
| Can C07 resume? | Same individual executions and ID scope across sources, compatible filters, proven ordering and independent completeness through the trigger | Preserve suspension. Consecutive allocation needs its own proof before using the current arithmetic. |

### 2. Prepare independent replay and implement acquisition in parallel

Agree on request provenance, receipt clocks and observable outcomes first.
The replay owner can start from the archive immediately. The acquisition
owner implements only substantiated protocol rules. One integrator owns
shared manifests, catalogue changes, Live wiring and combined verification.

**Replay.** Use the [Batch 04 index pin](../04-fixtures-registry-and-depth/RESULT.md#native-evidence),
[fixture format](../../../workshop/fixtures/FORMAT.md) and
[C03 reference checks](../../../workshop/components/parsing/trades/examples/replay.rs).
Verify matrix, manifest, ordinal and payload digests before decoding.
Preserve original bytes, order, request bindings and capture receipts.
Distinguish fresh loopback receipts from recorded clocks. Establish expected
fields independently of the recovery implementation.

The following observations were checked against the pinned local
`b04-trades.json` and run `b04-19d8a39d` during planning.

| Connection | BTCUSDT input | Rows | First and last IDs |
|---|---|---:|---|
| `0005` | Raw WebSocket trades | 10 | 7028094634–7028094643 |
| `0025` | Historical GET, `fromId=1&limit=20`, HTTP 200 | 20 | 4271859527–4271859546 |
| `0023` | Recent GET, HTTP 200 | 20 | 7028095611–7028095630 |

Use the full historical page that starts far beyond the requested cursor
as a regression case. The reason for the jump is unknown. The samples
are disjoint. They establish neither a missing count nor a valid splice.
Keep recent trades and aggregates ineligible as substitutes.

**Acquisition.** Keep request construction and page interpretation in
Workshop, independent of B02 transport and C07 admission. Retain the
loopback address check. Bind symbol, market, instrument revision, feed, generation,
attempt and cursor before I/O. REST rows can omit the symbol. Select the
scripted and native response rules statically. A peer header must never
select the policy. Feed complete bytes directly to [C03](../../../workshop/components/parsing/trades/README.md#normalization).
Separate transport failure, HTTP status, incomplete framing, venue error,
invalid data, usable page, interval coverage and admission.

For each GET reserve against one caller-owned budget. Use B02 status
observation even if the body later fails. Preserve transmission uncertainty
on cancellation. Honor refusal and cooldown without implicit retries.
Reuse [D09 budget semantics](../../../workshop/components/recovery/src/lib.rs)
without importing depth. Bound pages, all returned records including
overlaps, response bytes, retained events and allocated bytes, and total
elapsed time. Check cursor progress and overflow. Never derive a REST
cursor from an unverified WebSocket ID. The script's `last_id + 1` rule
needs separate protocol evidence for native use. Neither a short nor a
full page proves that history is complete.

**Catalogue compatibility.** B03 lists recent and aggregate routes.
[B06](../../../workshop/fixtures/src/routes.rs) adds individual history
separately and [permits its exact target](../../../workshop/fixtures/src/http.rs).
If supported by the evidence, declare the experimental spot route once
in B03 and coordinate both consumers. Preserve request URLs, variant
identities and ordinals for formats 1–5. [Replay](../../../workshop/fixtures/src/inspect.rs)
checks catalogue revision and [declarations](../../../workshop/components/declarations/src/exchanges.rs)
include it in identity. If the catalogue changes, assign a new revision,
retain verified older inventory mappings and reject unknown revisions.
Never rewrite pinned data or relax validation to make replay pass.

### 3. Integrate and verify through Live

Extend the [two-peer check](../../../engine/src/live/tests/trade_recovery.rs)
after agreeing on the replay inputs. Start from a reported interruption.
A C07 financial conflict must remain a refusal. Exercise the real typed
subscription during delayed HTTP reads. Keep acknowledgments, heartbeat,
cancellation and retirement responsive. Preserve the accepted gate, loss
evidence, trigger and subsequent observations. A lost tail prevents retry.
Keep the common consecutive domain test-only.

## Acceptance criteria

- [ ] Record each contract decision with its source and limits. Replay the
  pinned inputs with independent field and receipt checks. A changed
  manifest, request binding or payload must fail verification.
- [ ] Original historical bytes decode without a script header. An injected
  marker cannot cause another request or confer authority. Wrong route,
  revision, granularity or request provenance fails closed.
- [ ] Loopback peers verify exact targets, request counts and budget charges.
  Exercise refusal before send, quota status with truncated body, venue
  error, malformed final row, expired deadline, stalled or overflowing
  cursor, capacity exhaustion, cancellation and stale completions.
- [ ] Disjoint captures, sparse IDs and even exact matched native overlap
  produce zero downstream deliveries and no baseline advance. Preserve
  uncertainty across reconnects. A successful subscription cannot resume C07.
- [ ] The [C08.1 vectors](../15-historical-trade-recovery/cases.json) still
  require independent history from the first uncommitted ID through the
  trigger. Compare ID, side, execution time, exact price and base size.
  Preserve receipts, reject conflicts and validate the ordered suffix.
  Only a complete staged C07 batch accepted atomically downstream can
  commit. A refused batch can retry on an intact source without duplicates.
- [ ] Report acquisition, pagination, coverage and recovery separately.
  A verified refusal can complete C08.2 while native C08 remains open.
  Missing fixtures or skipped checks remain unverified.
- [ ] Pass the affected debug and release checks below. Show unchanged
  disabled behavior and verify that the trade-only build excludes depth.

## Verification strategy

At the planning baseline, 46 selected debug tests passed across B02,
C07, C08.1, Live, B03 and B06. These checks cover existing behavior only.

Run the [C08.1 frozen debug and release matrix](../15-historical-trade-recovery/RESULT.md#verification)
on the integrated revision. Add the new reader and replay cases to the
affected targets. Run B02 conformance and check catalogue and fixture
consumers, including the binary route tests. Use the existing local archive
read-only and compare replay with its saved audit.

~~~sh
cargo test --frozen -p marketforge-http --test conformance
cargo test --frozen -p marketforge-exchanges --test inventory
cargo test --frozen -p marketforge-fixtures --bin marketforge-fixtures routes::tests
cargo test --frozen -p marketforge-live --features trade-recovery --test trade_recovery
~~~

Repeat affected regressions after integration. Check formatting, scoped
Clippy with warnings denied, offline startup and Cargo normal/build trees
for default, plain trades, trade recovery and depth recovery. Keep the
default graph dependency-free and depth, books and verification tooling
out of trade recovery. Update component and Live guidance, validate changed
documentation and record exact revisions, commands, outcomes, fixture pins,
limits and independent review with the task evidence.

## Out of scope and remaining decisions

No external requests, credentials, authenticated endpoints, database,
deployment, publication, collector changes, bootstrap, Builder changes or
performance claims. Preserve static composition and the disabled path.
No mandatory router, boxed futures, worker or steady-state recovery queue.

Any later public verification needs explicit authorization for the exact
route, instrument, shared limits, duration and bounded storage. It would
need correlated WebSocket observations and cursor-dependent pages spanning
the same interval, with original request and receipt evidence. A matching
sample alone cannot prove completeness. Native enablement requires a
separate implementation decision backed by the guarantees above. If the
feed cannot support them, document the gap and leave recovery disabled.
