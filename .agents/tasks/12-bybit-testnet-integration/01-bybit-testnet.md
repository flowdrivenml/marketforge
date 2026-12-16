# G05 — Bybit Testnet native evidence and reconciliation

Apply the [batch boundaries](README.md). Work starts only after approval.
No external stage follows automatically from approval of offline work.

## A. Establish the evidence contract

1. Recheck the execution checkout, locked features and retained G01–G04
   results. Inventory existing lawful, sanitized fixtures. Record synthetic
   origins explicitly. Never relabel generated data as native.
2. Before native acceptance, pin dated official V5 references and revisions
   for environment, clock, metadata, account mode, signing, quotas, Trade,
   private topics and each read/write route. Resolve actual field meanings,
   cursor encoding, inclusive limits, retention, visibility delay and
   category exceptions. Use the existing [operation matrix](../../../workshop/components/connectivity/auth/README.md#simulated-orders)
   as hypotheses. Resolve differences against observed evidence.
3. Define a versioned manifest per capture with environment, pseudonymous
   account scope, instrument and metadata revision, category, transport,
   operation/topic, product mode, source sequence or boundary, monotonic
   receipt order, native times with units, page chain, capture tool and
   build identities, sanitization version and artifact hashes. Preserve
   equality between related identifiers by consistent substitution.
   Remove credentials, signatures, auth frames, account identifiers,
   unrelated activity and reusable cursors before storage or logging.
   Preserve decimal strings, omission, nulls, duplicates, ordering and
   envelope errors. Review sanitized replay parity before admitting fixtures.
   Keep restricted evidence outside Git. Separate observations, derived
   expectations and synthetic mutations. Record unavailable evidence.

## B. Scoped connectivity and decoding

- Extend [auth](../../../workshop/components/connectivity/auth/src/) with
  typed, sealed Testnet reads for exact order lookup, open orders,
  order history and executions. Resolve required metadata, account,
  position and wallet observations separately. Keep query construction,
  signing of the exact encoded bytes, budget, cancellation disposition,
  status cooldowns and bounded body handling under G01. No arbitrary
  signed URL, generic transport changes or environment fallback.
- Reuse G03 for create, amend and cancel, including supported batch forms.
  Keep REST, Trade WS and private WS independently selectable. Preserve
  control and push separation, readiness, receipt causality, heartbeat
  deadlines, blocked writes and retirement. Treat topic readiness as
  subscription evidence only.
- Decode native order, execution, position and wallet updates and matching
  REST rows through concrete adapters. Validate complete envelopes, status,
  named object boundaries, selector, category, symbol and account before
  effects. Test malformed tails and mixed rows. Borrow where safe and
  retain bounded validated facts before the next receive. Handle unknown
  status, unsupported execution type and missing required ID explicitly.
  Keep sparse account fields separate from execution evidence.
- Validate price, base or quote size, spot market unit, contract multiplier,
  settlement, quantity steps, tick, signed fee and asset with G02. Cover
  expiry, option identity, reduce-only constraints and specification change.
  Never derive base fills from quote totals, a fee from a balance change or
  an incremental execution from a cumulative delta. Keep venue logic out
  of the SDK, generic transports and G04. Require evidence and review for
  any incompatible contract extension.

## C. Authority and recovery

| Question | Required evidence | Insufficient alone |
| --- | --- | --- |
| Was an action attempted? | Reserved tracker, attempt and batch slot, actual transmission disposition, returned request ID if available scoped to physical owner, namespace and generation | Predicted serial, new connection or local timeout |
| What did the operation acknowledge? | Correlated envelope and per-item decision with codes, selector and timing | HTTP success or an unrelated private push |
| Which order and effective terms? | Independently bound venue ID and exact submission, authoritative action-specific proof and ordered absolute reports or complete point record | Reused client ID, matching price, missing open order, amend or cancel acknowledgment |
| Which fills and fees? | Bound execution IDs with exact economic facts, compatible enrichment and certified history through a proven cutover | Filled status, aggregate fee, wallet, position or a page count |

Reserve every item before dispatch. Preserve uncertain attempts through
replacement even when no serial returns. Reject stale generations.
Keep financial keys stable across reconnects and client-ID enrichment.
Never replay uncertain writes. Require a proven negative decision before
refusal. Track unresolved actions separately from order and execution gaps.

Document native ordering and comparability **per fact and source pair**.
Distinguish economic order from receipt, wall time and pagination order.
Prove any mapping to G04 revisions and snapshot authority, including ties,
scope resets and cross-channel comparability. Do not assign a larger
revision just because a REST response arrived later. Quarantine incomparable
evidence. If a stable cutover cannot be proved, retain a gap and withhold
derived authority. Escalate a required model change separately.

1. On disconnect, overflow or missing continuity, fence callbacks and
   scans immediately. Reauthenticate and establish private subscriptions
   under a fresh generation. Bound concurrent observations during recovery.
   Resolve exact outstanding actions by point and historical evidence.
   Absence from open or recent history cannot prove refusal.
2. Plan each history walk from the proven origin to a fixed inclusive
   boundary. Scope windows by account, category, instrument and order.
   Prove coverage across retention and maximum query spans. Exercise
   ascending and descending results, equal-time rows and adjacent window
   boundaries. Deduplicate overlap by identity, never timestamp. An
   inaccessible origin leaves coverage incomplete.
3. Preserve opaque continuation tokens with exact encoding and immutable
   filters. Bound pages, token bytes, visited tokens, rows, elapsed time,
   retry budget, staging and live overlap. Reject loops, missing or invalid
   continuation, truncation, changed scope and failed envelopes. Test empty
   intermediate pages with continuation, short pages and exact-limit final
   pages. Follow documented continuation semantics. Adapt empty pages
   without inventing a financial page or declaring premature completion.
4. Use one G04 scan token per proven cutover with contiguous logical pages.
   Certify last only after all windows and the concurrent join are proven.
   On interruption discard staging, preserve committed facts and restart
   with a fresh token. Test delayed visibility, concurrent late enrichment,
   contradictory fees requiring explicit proof, prior absence, repeated
   Filled, partial fill then cancel, fill/cancel races, amendment totals,
   terminal contradictions and adjudicated replays. Preserve exact sums,
   zero double counting, and unresolved state on any missing proof.
5. On process loss, admit no continuity claim from the former in-memory
   owner. Require independent re-association and coverage before further
   authority. No durable journal or autonomous order management.

## D. Verification and capability decisions

Use deterministic loopback HTTP and WS peers, controlled time, known
wire counts and independent financial oracles. Cover both order transports,
singles, homogeneous batches, mixed item outcomes, transport cancellation
before and after dispatch, withheld bodies, blocked flush, late responses,
rate limits, conflicting controls, duplicate pages and exhaustion at each
bound. Assert no unintended transmissions, no partial invalid publication,
no stale-owner effects and convergence across permissible permutations.
Run retained regressions and sanitized fixtures in locked debug and release.
Exercise SDK probes, orders alone, HTTP and WS separately and together,
query and decoder isolation, market-data-only graphs and optimized symbols.
Run scoped formatting, lint, documentation, links, whitespace and affected
guarded persistence checks. Keep secrets and private payloads out of CI.

Before timing, fix workloads, hardware and limits. Compare G03/G04 controls
with integrated decoding at low and near-full occupancy. Use three or more
isolated release processes, identical consumer work and a common monotonic
clock. Report throughput, p50/p99/max, allocation counts, requested bytes,
peak and retained storage, recovery cost per page and overlap high water.
Require bounded failure, zero retained growth on warmed identical replays,
keyed ordinary transitions and no disabled-path execution dependency,
allocation or synchronization. Investigate material regressions.

Maintain one result per environment, account mode, category, instrument
revision, route, operation, batch form and topic. Include spot, linear and
inverse perpetual and expiry products, and options. Distinguish documented,
synthetic pass, native replay, observed Testnet pass, denied, unavailable,
inconclusive and failed. Attach evidence IDs, dates, native limits, actual
quotas, permissions, observed exceptions and outstanding gaps. No inference
across modes, products, transports or environments.

**Future native gates** require explicit separate authorization for each
stage. First verify Testnet destination, region, listings and current terms.
Then verify restricted read-only scope, permissions, clock, snapshots,
private readiness and pagination. Only after independent review and a
separate write authorization may an operator exercise approved Testnet
actions with simulated balances, instrument and size limits, outbound
caps, abort conditions and a cleanup plan scoped to that run. Stop on
identity drift, uncertain exposure, lost continuity or exhausted budget.
Reconcile before any further action. Verify final open orders and exposure
independently, report residuals and never cancel unrelated orders.
No production, Demo, real funds or fallback. Missing permission, native
evidence or provable coverage leaves that cell unaccepted.
