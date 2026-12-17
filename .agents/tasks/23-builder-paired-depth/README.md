# Batch 23 — H03.3 paired depth diagnostics in Builder

**Proposed assignment** against local `main` at
`91a2c4fcb39634cc6634f88c1c59a240f3375a0a`. Execution requires separate
authorization. Verification below describes future work.

## Objective

Generate one offline diagnostic for ordinary and retail price improvement
(RPI) OKX spot depth on two loopback connections. Demonstrate independent
book lifetimes even when both streams share a symbol, sequence, runtime
and output writer. Preserve synchronous revocation on every exit.

## Readiness and selection

The [execution model](../ROADMAP.md#3-execution-model) allows independent
tracks. [H03](../ROADMAP.md#stage-h--advanced-builder-and-optimization)
advances the [Live reliability priority](../../../ROADMAP.md#current-development-priorities).
Both prerequisites and the depth-specific controls are available.

| Input | Evidence on main |
|---|---|
| B04 | [Batch 03](../03-protocols-and-verification/RESULT.md) and the [D13 adapter](../../../workshop/components/declarations/examples/registry/depth.rs) supply a typed single-binding subscription plan per route. |
| C06 | [Batch 21](../21-builder-trade-connections/RESULT.md#release-evidence) and [Batch 22](../22-builder-hybrid-trades/RESULT.md#release-evidence) exercised assessed releases. The [construction path](../../../workshop/builder/compile.py) already builds WebSocket-only depth. |
| D10 and D13 | The [handwritten pair](../../../engine/src/live/tests/live_depth.rs) separates stream authority even through ordinary resubscription. [D13](../10-market-state-topologies-and-orders/D13.md#selection-and-evidence) generated individual selections. Its [current cases](../../../workshop/builder/test_depth.py) cover OKX ordinary depth and separate Gate RPI observations. |

[Batch 22](../22-builder-hybrid-trades/RESULT.md#process-observations)
completed the shared, dedicated and hybrid trade examples. Another
symbol arrangement offers little new evidence. The [depth generator](../../../workshop/builder/generate_depth.py)
still drives one session with synchronous stdout. A second book exposes
a different failure boundary. D10 must revoke query authority even if
the shared writer cannot accept its final diagnostic.

| Alternative | Decision |
|---|---|
| H01, H02 and H05 | C05 and D13 are available. Both routes follow directly from the requested pair. No competing assignment requires global search here. H02 and H05 depend on H01. |
| E04, E05 and F01–F03 | [Batch 20](../20-collector-acquisition-limits/RESULT.md#local-delivery-and-limits) left E04 awaiting separately authorized public capture. E05 and F01 depend on E04. F02 needs F01 and F03 also needs the [native join](../16-native-trade-history/RESULT.md#limits-and-attachment). |
| [R01](../ROADMAP.md#workspace-and-lab) | Independently eligible through [Forge paths](../../../forge/shared/paths.py) and [CLI](../../../forge/cli/main.py). The missing depth lifetime directly serves the current Live priority. |

## References

- [Builder](../../design/workshop/builder/DESIGN.md) §§6.2, 6.7, 7.9–7.11
  and [depth integrity composition](../../design/workshop/builder/depth-integrity-composition.md#6-paired-ordinary-and-rpi-authority)
  §§1–4 and proposed §6.
- [Live integrity](../../design/live/integrity/depth-integrity.md) §§4,
  7–9 and [D10 delivery](../../../engine/src/live/DEPTH.md#binding-and-delivery).

## Skills

Planning used `tasks` with architecture and planning, Development
`documentation` with authoring, `testing` for prior evidence and acceptance
design only and local `git` with branching and commits. Execution uses
`tasks`, standard `testing` with the guidance in each assignment, Development
`documentation` and local `git`.

## Tasks and dependencies

| Task | Assignment | Prerequisites |
|---|---|---|
| 01 | [Resolve the pair](01-resolution.md) | C05, B04 and D13 adapter |
| 02 | [Generate and construct](02-generation.md) | C06, D10 and the selection contract from 01 |
| 03 | [Exercise both books](03-lifecycle.md) | D10 controls and agreed diagnostic fields. Integrated comparisons need 01 and 02. |

Recheck main before execution. Agree on the typed wrapper, role names,
runtime arguments and output fields first. Planner work, generation and
independent peer preparation can then proceed in parallel. One integrator
owns the guide, design status, combined verification and result.

## Shared constraints and exclusions

Use synthetic loopback traffic only. Preserve existing depth and trade
selections, ordinary Live, disabled features, D10, SDK, protocols,
catalog, declaration schema, Registry storage, dependencies and lockfiles.
Exclude other paired routes, merging, REST, reconnects, automatic
allocation, optimization, benchmarks, recording, bootstrap, execution
connectivity, external requests, credentials, database access,
orchestration changes, deployment and publication.

## Combined acceptance criteria

- [ ] One assessed release maintains two separate books, query histories
  and publication allowances. Retirement and failure follow §6.
- [ ] Independent process evidence covers both retirement orders, integrity
  failures, cancellation and writer refusal. Prior generated modes remain compatible.
- [ ] Record the [integrated checks](03-lifecycle.md#integrated-verification)
  and limitations. Retain experimental status and existing evidence.
