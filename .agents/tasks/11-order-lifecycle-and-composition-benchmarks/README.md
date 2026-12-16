# Batch 11 — Order lifecycle and composition benchmarks

**Proposed for independent review. No implementation authorized.**
Planning input local main `f0d2b82b2cd3acff0f783ff870f34d3d5093c7f9`,
with accepted 10.3 implementation `4610e001`. Skill `tasks` in plan
mode with automatic architectural references.

## Objective and inventory

Prioritize G04. Establish what an operator can know after a lost order
reply and how later evidence can resolve it without replaying the action.
Independently compare existing public compositions under equivalent work.
The [internal roadmap](../ROADMAP.md) §§3–4, 6, 8 and
[public roadmap](../../../ROADMAP.md) establish direction. No roadmap
change or future exchange acceptance is implied.

| Priority | Assignment | Required inputs | Ownership |
|---|---|---|---|
| 1 | [G04 lifecycle and reconciliation](01-order-lifecycle.md) | G03, transitively G01/G02 | Execution state, narrow typed adapters, deterministic reconciliation traces |
| 2 | [E08 comparative composition benchmarking](02-composition-benchmarks.md) | E07 direct baseline and D13, transitively C04/C06/D10 | Workshop measurement workloads, local harnesses and evidence |

The tracks have no dependency on each other. G04 verification does not require
E08 results. Recheck all [10.3 results](../10-market-state-topologies-and-orders/RESULT.md)
and [review findings](../10-market-state-topologies-and-orders/REVIEW.md)
against the execution checkout. Record exact baselines and refresh
affected source, toolchain, graph, fixture, suite and binary identities.
Defer decisions requiring new architecture for explicit review.

## Readiness and selection

- **G04** has typed reports and fills plus scoped G03 operations, timeouts
  and transport facts. No tracker or order-history client exists. The
  assignment supplies typed local evidence to the state owner. G05/G06
  depend on G04 and own later venue integration. G07 and robot risk
  controls cannot claim lifecycle readiness from submission success.
- **E08 — ready for the defined comparison.** [E07](../10-market-state-topologies-and-orders/E07.md)
  established the direct consumer. Its conditional worker split remains
  deferred. [D13](../10-market-state-topologies-and-orders/D13.md) and
  [10.3](../10-market-state-topologies-and-orders/RESULT.md#revision-103)
  establish executable peers, release evidence and allocation controls.
  Existing generated output is diagnostic. Matching benchmark sinks are
  E08 work. Both Live loopback implementations construct plaintext URLs.
  Compare supported pairs locally and keep TLS measurements at B01.
  A new WSS endpoint mode is outside this assignment.
- **E04 — listed prerequisites present, deferred by scope.**
  [C04](../../../engine/src/live/live_trades.rs) supplies synchronous
  borrowed batches. [C07 TradeGate](../../../workshop/components/admission/src/trades.rs)
  supplies admission and reconnect. [Canonical Trade](../../../engine/src/shared/domain/canonical/trade.rs)
  and [ParquetTradeWriter](../../../engine/src/shared/persistence/parquet/trade_writer.rs)
  exist. The [Live manifest](../../../engine/src/live/Cargo.toml) has no
  collector target. No selected route has demonstrated the complete
  lossless handoff, including exact units, identity, revision and both
  clocks, through Lab readback here. Reservation before admission,
  rolling atomic publication, pinned replay and retention are
  [E04 deliverables](../../design/live/infrastructure/collector-implementation.md). E04 is independent of G04 but may
  require factoring C04 and changing the same Live build inputs E08
  measures. Keep one secondary track. E05 and F01 still require E04.
  C08 trade history cannot substitute for order evidence.
- **H01** has C05/D13 inputs but needs representative evidence of a
  global constraint problem beyond current plan resolution. E08 can
  supply examples. No new roadmap dependency is proposed. Defer H03,
  compiler exploration and unrelated workspace work to separate scopes.

## Decisions for independent review

1. Accept G04 as an in-memory owner with typed, externally supplied
   reconciliation evidence. Native source coverage, authoritative cursors,
   query semantics and entitlement remain G05/G06 questions. A missing
   proof leaves the affected fact unresolved. Durable continuity across
   process loss needs a future journal decision.
2. Keep E08 as the sole parallel assignment. Its performance claims are
   limited to matched, supported consumers. Full composition WSS would
   require a separate endpoint and trust configuration decision.
3. No new SDK trait, global runtime, storage service or mandatory
   instrumentation is assumed. A demonstrated interface gap crossing
   these boundaries requires a reviewed amendment before expansion.

## Shared constraints and combined acceptance

Follow [component ownership](../../design/workshop/components/IMPLEMENTATION.md)
§§1–5, [SDK](../../design/workshop/sdk/DESIGN.md) §§2–5, 8–9, 12 and
[conformance](../../design/workshop/conformance/DESIGN.md) §§3–5, 8–14.

- Agree boundaries first. One coordinator owns shared manifests, lock,
  exports, conformance registration and integration evidence. Parallelize
  independent work only within the authorized Git workflow. Serialize
  shared-file edits, shared-target builds and Builder runs. Isolate
  measurements from builds, database work and competing workloads.
- Synthetic local peers only. No credentials, authenticated exchange
  requests, production endpoints, funds, new acquisition, deployment,
  remote publication or automated trading. Existing pinned fixtures are
  read-only. No action based on credentials mentioned in design material.
- [ ] Both specifications pass on the same settled source. Run locked
  debug and release workspace and affected feature matrices, conformance,
  SDK negative probes, optimized exclusion checks and fresh/cached
  generated comparisons. Include 10.2/10.3 receipt, Close, cancellation,
  expiry and TLS regressions. Confirm execution adds no dependency,
  worker, instrumentation or allocation to unselected public paths.
- [ ] Exercise any persistence only on guarded `marketforge_test` with
  testing identity. Verify independent evidence ownership and rejection
  of stale, failed and mismatched results. Preserve historical records.
- [ ] Repeat applicable Rustfmt, scoped Clippy, Rustdoc, Ruff, strict
  Pyright, documentation build, links and whitespace checks. Record actual
  test counts, skips, failures, measurement uncertainty and unavailable
  cases. Independent review precedes acceptance. Resolve substantiated
  findings, rerun affected checks and produce standard task artifacts
  only during authorized execution.
