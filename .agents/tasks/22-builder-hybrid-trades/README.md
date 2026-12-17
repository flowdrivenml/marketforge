# Batch 22 — H03.2 hybrid trade connections in Builder

**Proposed assignment** against local `main` at
`9db12c0992325dbf3d78c6409a0669f680a1ff55`. Execution requires separate
authorization. All checks below describe future work.

## Objective

Generate one offline diagnostic for three ordered Bitget spot trade
subscriptions on two WebSocket connections. The caller chooses one
symbol for an independent frame allowance. The other two share a
connection and its allowance. Preserve logical identity through partial
confirmation, interleaved deliveries and failure.

## Readiness and selection

The [implementation roadmap](../ROADMAP.md#3-execution-model) permits
independent tracks. [H03](../ROADMAP.md#stage-h--advanced-builder-and-optimization)
serves the [Live reliability priority](../../../ROADMAP.md#current-development-priorities).
Its two prerequisites are available.

| Dependency | Evidence on main |
|---|---|
| B04 | [Batch 03](../03-protocols-and-verification/RESULT.md#task-outcomes) exercised dedicated and multiplexed subscriptions. The [plan](../../../workshop/components/connectivity/subscription/src/lib.rs) binds a fixed local set. Bitget [replies](../../../workshop/components/connectivity/subscription/src/control.rs) can confirm individual arguments of a batch. |
| C06 | [Batch 08](../08-builder-market-state-and-observability/RESULT.md#acceptance) established C05 typed preparation. [Batch 09](../09-generation-analytics-and-execution/RESULT.md#generated-trade-evidence) exercised eight generated release selections. [Batch 21](../21-builder-trade-connections/RESULT.md#release-evidence) checked those eight and five dedicated selections against the actual artifacts. |

[Batch 21's burst](../21-builder-trade-connections/RESULT.md#process-observations)
exhausted a shared cap of two with BTCUSDT alone. Dedicated connections
let ETHUSDT finish independently. For three symbols under a two-socket
budget, the missing arrangement in [Builder §6.2](../../design/workshop/builder/DESIGN.md#62-connection-allocation)
is one shared pair alongside a singleton. This also exposes a mapping
that neither existing mode exercises. With the middle symbol isolated,
the second shared binding must deliver to logical position 2.

The [planner](../../../workshop/builder/plan.py) caps the whole selection
at two. The [generator](../../../workshop/builder/generate.py) assumes
each group in a two-connection build is a singleton. The [exporter](../../../workshop/components/declarations/examples/registry/trades.rs)
already handles both required local sizes through the same [C04](../../../engine/src/live/live_trades.rs)
preflight and execution types. The allocation belongs in Builder.
No new three-binding exporter or transport is required.

| Other candidate | Decision |
|---|---|
| Paired depth | [D10](../../../engine/src/live/tests/live_depth.rs) already exercises separate ordinary and RPI authority. Generating both would also require [depth revocation](../../../engine/src/live/DEPTH.md#binding-and-delivery). Hybrid trades exercise the missing connection arrangement with the existing diagnostic writer. Keep depth separate. |
| H01, H02 and H05 | C05 and [D13](../10-market-state-topologies-and-orders/D13.md#selection-and-evidence) exist. The selected position determines the entire partition. As in [Batch 11](../11-order-lifecycle-and-composition-benchmarks/README.md#readiness-and-selection), defer global resolution until a concrete constraint exceeds the current planner's capabilities. H02 and H05 depend on H01. |
| E04, E05 and F01–F03 | [Batch 20](../20-collector-acquisition-limits/RESULT.md#local-delivery-and-limits) reached the [offline evidence boundary](../../design/live/infrastructure/collector-implementation.md#51-public-capture-prerequisites). E04 still needs separately authorized public capture. E05 and F01 depend on E04. No new [initialization requirement](../../design/live/infrastructure/bootstrap-lifecycle.md#2-bootstrap-inputs) defines a coverage interval. F02 needs F01. F03 needs F02 and C08, whose [native evidence](../16-native-trade-history/RESULT.md#contract-decisions) still lacks a verified join. |
| [R01](../ROADMAP.md#workspace-and-lab) | Independently eligible via [Forge paths](../../../forge/shared/paths.py) and [CLI](../../../forge/cli/main.py). Hybrid dispatch directly advances the current Live priority using existing executable controls. |

## References

- [Builder](../../design/workshop/builder/DESIGN.md) §§1.5–1.7, 2.3 and
  6.2–6.2.2. [Dispatch](../../design/workshop/builder/dispatch-specialization.md#1-trade-diagnostics)
  §§1–1.2 describe the existing controls. Builder §6.2.2 and dispatch
  §§1.3–1.4 propose the hybrid contract.
- [Transport](../../design/live/networking/websocket-transport.md) §§4–5,
  [subscription](../../design/live/networking/subscription-protocol.md)
  §§3–6.1 and [heartbeat](../../design/live/networking/heartbeat.md) §§1–4.

## Skills

Planning used `tasks` with architecture and planning, Development
`documentation` with authoring, `testing` for evidence and acceptance
design only and local `git` with branching and commits. For execution
use `tasks`, standard `testing` with the references indicated per task,
Development `documentation` and local `git`.

## Tasks and dependencies

| Task | Specification | Prerequisites |
|---|---|---|
| 01 | [Resolve and export the partition](01-resolution.md) | C05, B04 and the existing C04 adapter |
| 02 | [Generate and construct the hybrid executable](02-generation.md) | C06 and the agreed mapping from 01. Integration needs 01. |
| 03 | [Compare real hybrid sessions](03-differential.md) | C04, the Bitget fixtures and C06 driver. Integrated runs need 01 and 02. |

Recheck the baseline before execution. Agree on the structured allocation
value, owner mapping, diagnostic fields and peer inputs first. Resolution,
generation and handwritten peer scenarios can then proceed in parallel
with separate file ownership. One integrator owns the guide, design
status, combined checks and execution evidence.

## Shared constraints and exclusions

Use the existing locked Linux release path, synthetic loopback peers and
one current-thread runtime. Preserve current single-connection, dedicated
pair and depth behavior, ordinary Live and disabled-feature isolation.
Keep C04, SDK, protocols, catalogue, declaration schema, Registry storage,
dependencies and lockfiles unchanged.

Exclude other feeds and venues for hybrid mode, arbitrary partitions,
automatic allocation, dynamic subscriptions, cross-connection merging,
reconnection, extra workers, resource tuning, benchmarks, collector and
bootstrap changes. No external requests, credentials, database access,
orchestration work, deployment or publication. This case establishes no
native acceptance, venue capacity or general allocation policy.

## Combined acceptance criteria

- [ ] One explicit selection drives the correct two native requests,
  three logical destinations and two independent connection allowances.
- [ ] All three assignments establish identity, ordering, partial
  acceptance, cancellation, writer shutdown and artifact integrity
  against the [proposed contract](../../design/workshop/builder/dispatch-specialization.md#13-hybrid-trade-diagnostics).
- [ ] Record the [integrated verification](03-differential.md#integrated-verification)
  and limitations. Preserve prior evidence and experimental status.
