# Batch 06 — Normalization, integrity and evaluation

## Objective and context

Normalize trades and additional public observations, establish depth validity policies and evaluate equivalent L2 stores. This plan awaits execution approval.

Planning baseline `d25a7c17`. [Batch 05 results](../05-decoding-and-order-books/RESULT.md) and [independent review](../05-decoding-and-order-books/REVIEW.md) identify tested implementation `563b7d59`, corrections, fixture pins and benchmark artifacts. [Batch 04](../04-fixtures-registry-and-depth/RESULT.md) supplies the raw capture inventory.

## References

[Roadmap](../ROADMAP.md) §§3–7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5, [SDK](../../design/workshop/sdk/IMPLEMENTATION.md) §§1–8, [canonical representations](../../design/live/normalization/canonical-representations.md) §§1–6, [numerics](../../design/live/numerical/numerical-representation.md) §§1–6 and [conformance](../../design/workshop/conformance/DESIGN.md) §§3–12.

## Skills

`tasks` for planning only.

## Tasks and dependencies

All four can start concurrently in isolated worktrees. No new assignment is a start prerequisite for another.

| Task | Completed roadmap inputs | Independent start and handoff |
|---|---|---|
| [C03 Trade normalization](01-trade-normalization.md) | C02 | Map native semantics and establish exact oracles. Coordinate selected quantity conversions with D12 |
| [D08 Depth integrity](02-depth-integrity.md) | D02 | Implement policies against decoded batches. Exercise existing D01 capabilities and stores |
| [D11 Comparative evaluation](03-book-evaluation.md) | D03–D07 | Audit prior artifacts and define comparison groups immediately. Reserve isolated measurement windows |
| [D12 Additional observations](04-additional-observations.md) | B06, C01 | Start inventory, acquisition, native decoding and family cases immediately. Integrate common conversions as available |

## Shared constraints

- The integrator owns SDK exports, shared manifests, dependency versions, lockfile, Live feature wiring and combined checks. Workers own separate modules, focused tests and guides. Coordinate edits to B04, D02, declarations and evidence helpers before touching shared files. Recheck affected cases after integration.
- C03 owns common conversion changes. Inspect D02's [private ratio and field code](../../../workshop/components/parsing/depth/src/normalize.rs) first. Extract only demonstrated common arithmetic into a neutral Workshop component. Agree on instrument revision, denomination, multiplier, price source, scale, time units and errors early. Keep D12 independently usable without a trade decoder. D08 owns any required depth metadata changes.
- Place reusable production code in `workshop/components/`, narrow contracts in SDK and canonical definitions in `engine/src/shared/`. Preserve Shared and historical behavior. Old design paths under `engine/src/live/integrity/` refer to archived `engine/src/live_legacy/`. Use permitted behavioral references only. Keep the prototype outside builds.
- For C03, D08 and D12 use [A04](../01-stage-a-foundation/04-exchange-research-results.md), [catalog](../../../workshop/components/connectivity/exchanges/README.md), [B06 route pins](../../../workshop/fixtures/ROUTES.md) and [record format](../../../workshop/fixtures/FORMAT.md). Recheck applicable official specifications at execution. Verify local matrices, manifests, ordinals, application bytes and XML digests under `~/.local/share/marketforge/fixtures/`. Preserve missing, rejected and truncated evidence. D12 coordinates supplemental public capture by venue. Ordinary tests stay offline.
- Use static selection, borrowed frame metadata and independent field representations. Avoid forced JSON trees, floating-point intermediates, Decimal conversion, universal records or runtime orchestration. Keep production independent of capture, Registry, conformance and measurement tools. Use guarded testing resources only.

## Combined acceptance criteria

- [ ] Run isolated feature and combined offline Live consumers, default startup, SDK compile probes, normal/build dependency checks and affected C01, B04, C02, D01–D07 and historical regressions. Confirm default Live and SDK remain dependency-free.
- [ ] Demonstrate shared financial transformations without cross-family coupling. Show a failed reconstruction cannot publish authoritative state or affect another stream. Validate D11 results against the actual tested revision and rerun affected measurements after changes.
- [ ] Record case, configuration, source/build and artifact identities. Separate documented, attempted, observed, financially verified and measured scopes. Report unavailable native coverage explicitly as unverified. Validate updated guidance and evidence links.

## Out of scope

C04 and C07 pipelines or integrity work, D09 recovery execution, D10 end-to-end reconstruction, D13 Builder, E02 causal reference selection, production rollout and all other roadmap assignments.
