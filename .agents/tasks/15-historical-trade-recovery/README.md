# Batch 15 — C08.1 historical trade recovery

## Objective

Implement bounded historical trade acquisition and reconciliation through
one typed Live consumer. Preserve the last accepted C07 baseline until
the complete candidate is valid and downstream delivery can succeed.
Start at `be4b2185d4570e6110a79c954a09eefb9ae1ab76` or a verified descendant.
[Roadmap C08](../ROADMAP.md#stage-c--trade-processing-and-initial-builder)
can proceed while E04 awaits public capture.

## Dependencies

B02, C07

## Design and existing components

Follow [financial recovery](../../design/live/recovery/recovery.md) §§1–4, 6–8,
[trade integrity](../../design/live/integrity/trade-liquidation-integrity.md) §§3–5, 7–10,
[REST acquisition](../../design/live/networking/rest-acquisition.md) §§2–6
and the evidence rules in [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md) §2.
Inspect [HTTP](../../../workshop/components/connectivity/http/README.md),
[C03](../../../workshop/components/parsing/trades/README.md),
[C07](../../../workshop/components/admission/README.md) and
[depth recovery](../../../workshop/components/recovery/README.md) before choosing boundaries.

Use tasks for planning and execution, testing for Rust, integration,
lifecycle and replay, git locally and documentation for changed contracts.
Use a focused blocking-issue check. Defer the comprehensive audit.

## Implementation

1. Preserve disabled recovery and the default Live graph. Keep reusable
   policy and implementation in Workshop. Keep Live responsible for
   static composition. Avoid pulling depth and book dependencies into
   the trade-only path. Reuse SDK contracts where applicable. No dynamic
   router, boxed futures or steady-state recovery queue.
2. Drive a bounded local HTTP peer and a typed live source. Use existing
   raw individual trade REST and WS decoders and exact normalization.
   Keep transport status, venue success, page completeness, financial
   coverage and admission distinct. Fence attempts and generations.
   Bound pages, records, buffered events and bytes, and elapsed time.
   Enforce cursor progress and preserve original receipt timestamps.
3. Exercise two evidence regimes. For existing Binance spot routes,
   preserve the separate REST and WS identity domains. Keep native
   recovery disabled absent explicit proof. For the synthetic contract
   in [cases.json](cases.json), model consecutive IDs in one common
   domain solely in tests. No production switch may confer that authority.
4. Retain the trigger and subsequent live rows. Independently validate
   history from the first uncommitted identity through the trigger.
   Reconcile exact overlaps and validate the suffix. Keep financial
   admission authoritative. On failure expose no partial candidate or
   baseline advance. Preserve discontinuity evidence and suspension.

## Acceptance

- Consume [cases.json](cases.json) in a Rust test. Tokens identify rows
  in one synthetic instrument revision. Pages and live arrays preserve
  source order. The first live token is the trigger. Compare ID, side,
  execution time, exact price and base quantity. Assign distinct receipt
  clocks to source observations. Equal values with different decimal
  scales or receipts must agree financially. The expected list names the
  ordered unique candidate. An empty list requires refusal and no mutation.
- Prove first, interior and trigger holes cannot be repaired by buffered
  observations. Cover conflicting IDs across pages and sources, wrong
  revision or granularity, nonprogressing pagination, stale completions,
  overflow, cancellation, deadline, malformed final page and downstream
  refusal. Verify retry from the preserved baseline without double delivery.
- Exercise B02 and C03 through a loopback integration with actual typed
  inputs in addition to the synthetic vectors. Check that unproven native
  routes never restore authority. Do not infer native continuity from the
  fixture, matching overlap, adjacent IDs, timestamps or HTTP success.
- Run affected frozen debug and release tests, scoped Clippy, formatting
  and enabled/disabled dependency checks. Preserve existing depth recovery
  and C07 behavior. Record implementation revisions, commands, results,
  evidence limits and task-only diffs. State separately what remains for
  native C08. Keep E04 and F-stage status unchanged.

Local fixtures and loopback only. No exchange access, credentials, database,
deployment, remote publication or changes to orchestration tooling.
