# G04 — Order lifecycle tracking and uncertain-outcome reconciliation

## Objective

Given a validated action and a sequence of local observations, expose the
last substantiated order state, what happened to each requested action,
which executions are known and what still requires evidence. Demonstrate
a lost reply followed by reconnect and explicit reconciliation through
a real typed consumer. Keep this component usable without a network runtime.

## Dependencies and references

Skill `tasks` for planning. Apply [shared constraints](README.md),
[execution connectivity](../../design/live/networking/execution-connectivity.md)
§§2–4 and [financial representations](../../design/live/numerical/numerical-representation.md)
§§1–3, 5–6. Preserve [G02](../09-generation-analytics-and-execution/04-execution-contracts.md),
[G03](../10-market-state-topologies-and-orders/03-order-operations.md)
and the [simulated matrix](../../../workshop/components/connectivity/auth/README.md#simulated-orders).

[Testing environments](../../design/live/execution/testing-environments.md)
§§1–5 reserve exchange acceptance for actual venue verification. This
assignment establishes local correctness only. Its synthetic results
cannot establish permissions, native coverage or exchange acceptance.

## Ownership and entry conditions

- Own state and typed evidence in [execution](../../../workshop/components/execution/).
  Reuse [SDK identities and events](../../../workshop/sdk/src/execution.rs)
  and [Binding validators](../../../workshop/components/execution/src/lib.rs).
  Preserve separate account, category, instrument revision and order
  identity. Propose a narrow SDK change only for a demonstrated consumer
  gap. No reverse dependency from execution to auth.
- [Prepared and Report](../../../workshop/components/connectivity/auth/src/orders/reply.rs)
  preserve item position, available order IDs, codes and clocks. They do
  not retain all intent context. Keep that context before dispatch.
  G03 places, amends and cancels are the only operation sources. Exercise
  both supported REST and WS consumers with synthetic local inputs.
- [Private WS](../../../workshop/components/connectivity/auth/src/ws/mod.rs)
  identifies channels and supplies borrowed payloads. [REST probes](../../../workshop/components/connectivity/auth/src/rest.rs)
  lack order-status and fill-history queries. Use explicit typed local
  order, execution and reconciliation inputs. Demonstrate the boundary
  from G03 results and independently validated G02 events in a local
  adapter or example. Never treat a raw push, readiness or balance as
  authoritative order evidence. Venue parsers and query transports stay
  outside the tracker.

## Required state and transition rules

Maintain four independently observable facts. Each change must cite its
input, local receipt ordinal and applicable scope. Preserve the difference
between an absent observation and an observed zero.

| Fact | Authority | Forbidden inference |
|---|---|---|
| Transmission | G01/G03 transport result, including NotSent, possible transmission and completed local write | A disconnect, timeout or successful write supplies no operation decision |
| Operation | Exact correlated G03 item or explicit authoritative evidence of that specific action | Order existence alone cannot confirm an amend or cancel |
| Financial order | Validated G02 Report or equivalently scoped authoritative order record | A request receipt cannot set Live, Filled or Cancelled |
| Executions | Validated identified G02 Fill or equivalent scoped execution history | Cumulative size, status, a balance change or an unidentifiable last fill cannot create executions |

An operation can remain historically unacknowledged while its financial
effect is independently established. Keep the original result immutable
and record the later resolution separately. Track continuity, conflicts
and completeness per fact, including a reason when unresolved.

Use [G03 Action and Target](../../../workshop/components/connectivity/auth/src/orders.rs)
with the original item slots. Carry an explicit physical owner alongside
[SDK Request](../../../workshop/sdk/src/execution.rs), whose generation
and ID alone can coincide across sockets. Include account, environment,
operation kind, request namespace and item identity. Keep amendment ID,
client order ID, venue order ID and execution ID distinct. Preserve a
provisional submission identity until a unique binding is proved. Reject
conflicting associations. Do not merge unrelated submissions on reused
client IDs. Preserve the venue order key across reconnects and late
client-ID enrichment. Validate category, symbol and specification revision
before applying any financial observation.

| Evidence or event | Required effect |
|---|---|
| Validated place, amend or cancel | Reserve bounded tracking capacity before send. Record the request separately from confirmed order terms. NotSent closes only the transmission attempt. |
| Acknowledged, refused or indeterminate item | Update only that item. An explicit placement refusal does not fabricate a G02 Rejected report. A refused amendment preserves confirmed terms. A refused cancel leaves financial status unchanged. |
| First authoritative report | Permit a proven intermediate or terminal state without inventing skipped transitions. A fill arriving first enters the execution ledger independently. |
| Live or PartiallyFilled update | Accept compatible progression or an identical repeat. Require consistent cumulative units and nondecreasing quantity. Preserve partial progress through later amendment. |
| Effective amendment | Apply only proven fields of a uniquely bound change. Distinguish total from remaining size. Reject an effective total below known comparable fills. An acknowledgment, coincidental price match or cancel-on-fail flag alone cannot prove changed terms or cancellation. |
| Filled, Cancelled, PartiallyFilledCancelled or Rejected report | Preserve the exact supported status and cumulative evidence. Do not reopen on older active reports. A cancel race cannot erase fills. A terminal report does not imply a complete execution ledger. |
| New identified execution after terminal status | Admit previously unseen compatible evidence exactly once, including fees. Keep the terminal fact. Flag inconsistent totals or identity for reconciliation without silently rewriting history. |
| Duplicate, stale or incompatible evidence | Identical repeats have no new financial effect. Ignore provably superseded state changes while preserving distinct fills. Quarantine incompatible same-ID payloads, conflicting terminal outcomes and incomparable versions. Retain the last consistent view marked disputed. |

## Financial accounting

Preserve native codes, clocks, input order and item multiplicity. For each
mixed batch, resolve only the uniquely matched items. A missing item,
ambiguous timeout or malformed mapping remains unresolved. Separate
invalid atomic input from a valid envelope containing independent item
failures. Neither local clock time nor a request ID orders financial events.

Use checked exact arithmetic for all prices, quantities and fees.
Deduplicate fills by scoped execution identity across private and history
sources, including reconnects. Compare same-ID content before applying it.
Never derive incremental executions or fees from cumulative differences.
Keep absent fees distinct from zero and native signed fees separated by
asset. A quote-sized spot request can have base-denominated fills.
Compute residuals only for compatible units, confirmed terms and adequate
coverage. Preserve partial-cancelled cumulative quantities separately
from remaining executable quantity. Check precision, limits and overflow
before publishing any change.

## Authority and recovery

- Accept synthetic evidence only through an explicitly bound source
  adapter. Specify each source's account, instrument, order or action,
  snapshot versus delta semantics, coverage interval, provenance, ordered
  cursor if available and completeness guarantee. Validate bindings
  independently of untrusted row fields. No generic arbitrary JSON API.
- Compare evidence only within the same fact and scope. A proven newer
  authoritative revision supersedes a compatible older revision. Identical
  versions must agree. Neither arrival order, wall time nor a transport
  label gives universal priority. Resolve disputed state only with explicit
  authoritative coverage of the disputed fact and a demonstrable cutover.
  Preserve incompatible evidence if that proof is missing.
- On disconnect or source gap immediately fence old request owners,
  mark affected continuity unknown, retain committed facts and outstanding
  work and expose required point, order-history and execution-history
  lookups separately with scope, gap and reason. Reconnection or a new subscription restores no
  financial authority by itself. Ignore old-generation callbacks. A new
  authorized lookup may legitimately describe a pre-disconnect execution.
- Reconcile against a scoped snapshot or complete ordered pages through
  a declared boundary. Stage or otherwise isolate incomplete results.
  Retain concurrent later updates within bounds, prove the join and apply
  post-boundary facts once. A missing page, cursor loop, stale epoch,
  interrupted scan, buffer overflow or absent join leaves a visible gap.
  Reject stale scan completion after restart. Never treat absence from
  open orders as proof of a fill, refusal or cancellation.
- A complete order record can resolve the order while fill detail remains
  missing. A complete execution scan can establish identified fills
  without proving the current order status. A specific amendment or
  cancellation needs its own unambiguous effect evidence. No implicit
  second request, fallback transport, auto-retry or recovery trade.

## Resource and performance contract

Select a concrete owner and exact numerical policies at composition time.
Use existing independent capabilities and compile-time selection. No
mandatory runtime routing, locks, task, queue, dynamic dispatch, Send or
Sync bound on the local path. Keep transport-specific adaptation optional.
Public market data and G02-only users must retain their current graphs.

Declare count and byte limits before admission, including copied IDs,
variable payloads, backing capacity, deduplication history, outstanding
items, staging and overlapping recovery updates. For each limit exercise
empty, last available slot and one beyond capacity. Refuse before send
when reservations fail. For inbound excess preserve committed facts,
signal loss and require reconciliation. Never evict unresolved work
silently. Release terminal state only under an explicit retention rule
that prevents replay or alias reuse from creating a second order or fill.
After proof expires, fence ambiguous observations until re-established.
Expose high-water marks and reasons for refusal and release.

Before timing, fix workload sizes, key lengths, capacities, warmup,
measurement boundaries and target consumer. Use repeated isolated
release runs at low and near-full occupancy. Measure accepted transitions,
duplicate fills, conflicts, capacity refusal and paged recovery separately.
Report operations/s, p50/p99/max, allocation count, allocated bytes,
peak and retained bytes and recovery work per page. Compare matched
G03-only and enabled paths. Require zero retained growth on repeated
identical evidence after warmup, bounded saturation and recovery, no
per-event full-history scan on the normal keyed path and no extra
allocation, synchronization or tracking symbols on disabled paths.
Inspect generated code and graph evidence. Explain regressions and
measurement uncertainty. No latency SLA is established by the roadmap.

## Deterministic conformance fixtures

Use synthetic exact units with a valid G02 binding. Compare every prefix
against an independent expected ledger and action table. Keep native
report cumulative and identified fill totals in separate columns.

| Trace | Required observations |
|---|---|
| Place 10, lost reply, fill A of 3, duplicate A, report cumulative 3, reconnect, history A and B of 7, Filled cumulative 10 | Identified total 3 then 10, two executions and each fee once. Cumulative unknown before its first report. No fabricated ACK or resend. |
| Live 10, fill A of 3, partial report 3, amend total to 8, ACK, fill B of 2 while awaiting proof, effective amend, cancel ACK, partial-cancel terminal cumulative 5 | Confirmed total remains 10 until amendment evidence. Identified total 5, final unfilled 3 only in compatible units, zero further live quantity. |
| Cancel races with final fill, repeated Filled, late cancel refusal, delayed Live | One terminal fill outcome, refusal attached only to cancel, no reopening or repeated fees. |
| Terminal cumulative 10 with identified fills of 3, incomplete history then missing 7 supplied | Order terminal throughout. Execution coverage stays incomplete until a verified join. No synthetic fill of 7. |
| Same execution ID with different size, conflicting terminal reports, equal timestamps, stale snapshot | Disputed facts remain visible and cannot become authoritative from the last arrival. No double-counting or silent rollback. |
| Two owners both at generation 1 and request o1, same symbol in different accounts or categories, replacement owner and old replies | Only exact correlations advance. Financial identities survive replacement. Duplicate request numbers remain isolated. |

## Synthetic integration boundary

Use deterministic in-process fixtures for state transitions and real local
loopback G01/G03 clients for transmission, readiness and cancellation.
Use test-only synthetic signing material already supplied by the repository.
No user credentials or external endpoints. Drive the adapter through both
REST and WS where supported, with clock control, explicit dispatch and
receipt barriers, bounded waits and a peer-side count of outbound actions.
Deliver independently validated G02 observations and recovery pages through
the same state owner. Include a lost reply after peer visibility, a stale
buffered ACK before dispatch, and a valid reply during blocked flush.
Assert post-disconnect authority, unresolved items and exact outbound
counts. Keep native payload interpretation and history requests deferred.

## Acceptance criteria

- [ ] Publish a transition and reconciliation table. Test each edge and
  prohibited transition against independent expected traces, with status,
  quantities, known executions, pending actions and reasons after each
  step. Include fill before ACK, ACK after terminal report, missing ACK,
  mixed batches, partial fills, fill versus cancel, amend versus fill,
  cancel refusal after fill and repeated terminal messages.
- [ ] Feed G03 prepared, classified and lost outcomes through the adapter.
  Exercise applicable Bybit Demo/Testnet and OKX Demo combinations, including
  Bybit repeated Filled, OKX missing execution ID, ambiguous 51412 and
  native timeouts. Cover spot, linear, inverse and option units where
  supported. Preserve unavailable combinations as explicit limitations.
- [ ] Interrupt before dispatch, after possible transmission, during
  receive and mid-reconciliation. At the G03 four-second WS deadline prove
  retirement, no extra sends and retained uncertainty. Reconnect with
  fresh generation and same financial identity. Reject stale controls.
  Repeated reconciliation over the same evidence converges without new
  fills, fees or state changes. Verify unresolved outcomes when proof is
  unavailable and zero automatic order submissions.
- [ ] Test malformed rows, scope and revision mismatch, equal timestamps,
  reordered and overlapping evidence, stale snapshots, overflow and every
  capacity boundary. Show atomic failure, bounded memory and deterministic
  replay, including an independently enumerated small race matrix.
- [ ] Run locked debug/release execution, SDK and auth selections with
  orders and transports independently enabled and disabled. Confirm
  opt-out and no runtime or transport dependency in the tracker. Measure
  ordinary, duplicate and reconciliation workloads including retained
  bytes and saturation behavior. No unmeasured speed claims.

## Out of scope

G05–G07, live queries, wallet or position reconstruction, balance-derived
fills, robot decisions, risk policy, simulator, automatic retries and a
durable execution journal. Durable recovery architecture and source-specific
history guarantees remain TBD. No claim of restart continuity without proof.
