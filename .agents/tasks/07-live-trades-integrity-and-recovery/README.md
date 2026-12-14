# Batch 07 — Live trades, integrity and recovery

## Objective and context

Deliver the first handwritten typed Live trade path, selectable trade and liquidation integrity, current depth recovery and causal financial conversion. Planning baseline `494aeb3c`. Execution awaits approval.

Use [Batch 06 results](../06-normalization-integrity-and-evaluation/RESULT.md) and [review](../06-normalization-integrity-and-evaluation/REVIEW.md), including the Bybit correction at `56cc6aaf`. The D11 measurements belong to `439ab472` and establish no performance guarantees for these compositions.

## References

[Roadmap](../ROADMAP.md) §§3–7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5, [SDK](../../design/workshop/sdk/IMPLEMENTATION.md) §§1–8 and [conformance](../../design/workshop/conformance/DESIGN.md) §§3–12. For venue behavior use [A04](../01-stage-a-foundation/04-exchange-research-results.md), the [catalog](../../../workshop/components/connectivity/exchanges/README.md), [fixture pins](../../../workshop/fixtures/ROUTES.md) and current official specifications at execution.

## Skills

`tasks` for planning only.

## Tasks and dependencies

All four assignments can start concurrently in isolated worktrees. Every roadmap prerequisite is complete. There are no implementation-order edges within this batch.

| Task | Roadmap inputs | Independent work and ownership |
|---|---|---|
| [C04 Typed Live trades](01-live-trades.md) | A03, B04, B05, C03 | Own the Live composition and transport tests using B01 and existing C03 outputs |
| [C07 Observation integrity](02-trade-liquidation-integrity.md) | C03 | Own domain policies and tests against C03 and D12 samples |
| [D09 Depth recovery](03-depth-recovery.md) | B02, D03, D08 | Own snapshot acquisition, recovery and D08 bridge tests using B03 and D02 |
| [E02 Causal conversion](04-causal-conversion.md) | C03 | Own exact arithmetic extensions, selection and tests using D12 references and Shared examples |

## Shared constraints

- Agree early on existing stream, instrument revision, generation, timestamp, ordinal and unit semantics. Coordinate any missing C03 or D12 projections. C04 owns trade routing changes, C07 specifies required identity evidence and E02 specifies price provenance. Avoid parallel edits to the same decoder.
- The integrator coordinates SDK exports, shared manifests, Live features, dependency versions, lockfile and combined checks. Keep reusable logic in `workshop/components/`, narrow contracts in SDK and concrete composition in Live. Preserve Shared, historical behavior and archived prototype isolation. No legacy runtime reuse.
- Use deterministic local peers and pinned external samples for verification. Keep ordinary tests offline. Distinguish specification support, scripted cases and native evidence. Live network checks require separate authorization. Carry forward [observation gaps](../../../workshop/components/parsing/observations/COVERAGE.md) and missing authentic REST bridges.

## Out of scope

Historical initialization or acquisition, Recorder integration, bootstrap orchestration, ownership handover, indicator warm-up or initialization and **all F-stage work**. Do not define future Recorder or Bootstrap interfaces, persistence formats or lifecycle contracts. Exclude Builder, multi-stream merge, full Live book composition and other roadmap assignments.

## Combined acceptance criteria

- [ ] Verify each optional Live consumer alone and together. Run default startup, affected component and regression tests, SDK probes and normal/build dependency checks. Keep default Live and SDK dependency-free and development tools outside production.
- [ ] After the relevant pairs land, exercise C04 output with optional C07 admission and separately with E02 conversion. Verify the original typed path still runs without either. Exercise D09 independently with D08 and a real store.
- [ ] Record tested configurations, fixture and build identities, outcomes, native gaps and bounded workload measurements. Verify updated component guidance and links. Keep Batch 06 evidence intact.
