# Batch 21 — H03.1 dedicated trade connections in Builder

**Proposed assignment** against local `main` at
`4e8ca505a3926bf031c183109659435d3d458579`. Execution requires separate
authorization. Verification below is prospective.

## Objective

Let a caller generate one diagnostic executable with two independent
Bitget spot trade subscriptions on separate loopback connections.
Give each symbol its own confirmation, protocol state and frame allowance.
Compare the delivered frames with handwritten Live sessions and with
the existing shared connection where their contracts agree.

## Why leave E04 open

**E04 has exhausted its useful standalone offline scope under the current
contract.** The [collector verification sequence](../../design/live/infrastructure/collector-implementation.md#5-verify-in-order)
identifies two offline steps and one real capture. The following evidence
accounts for the offline steps and the local preparation for step 3.

| Evidence on main | What it establishes |
|---|---|
| [Batch 14](../14-trade-collector/RESULT.md#replay-and-retention) and [Batch 17](../17-collector-restart/RESULT.md#process-observations) | Rolling publication, separate readers, pins and retention across restart. Interruption exposed five of six admissions. |
| [Batch 18](../18-collector-source-evidence/RESULT.md#process-observations) and [Batch 19](../19-collector-session-evidence/RESULT.md#observed-runs) | The v2 fixture binds identity and terms. Confirmation, delivery, suppression, admission and the independently read committed prefix remain distinguishable on failed seal. |
| [Batch 20](../20-collector-acquisition-limits/RESULT.md#combined-runs) | Both profiles exercised time, message and byte cutoffs, writer drain, missing evidence and replay of the published prefix. The ninth payload fit at 913 bytes. A 912-byte limit excluded it entirely. |

The [source resolver](../../../engine/src/collector/src/evidence.rs) requires
fixture evidence. [Local limits](../../../engine/src/collector/src/loopback/limits.rs)
cannot establish venue quotas. Another synthetic run cannot supply trusted
current instrument identity, applicable terms and revision, current route
and shared limit evidence or the [specific public authorization](../../design/live/infrastructure/collector-implementation.md#51-public-capture-prerequisites).
No concrete defect or new reader requirement calls for another E04 task.
Coverage remains unknown and durability false.

## Why H03 is next

The [execution model](../ROADMAP.md#3-execution-model) allows independent
tracks. [H03](../ROADMAP.md#stage-h--advanced-builder-and-optimization)
advances the [Live reliability priority](../../../ROADMAP.md#current-development-priorities)
and has both prerequisites. [Batch 03](../03-protocols-and-verification/RESULT.md#task-outcomes)
verified B04 for dedicated and multiplexed subscriptions. [Batch 08](../08-builder-market-state-and-observability/RESULT.md#acceptance)
bound C05 to typed preparation. [Batch 09](../09-generation-analytics-and-execution/RESULT.md#generated-trade-evidence)
verified C06 on eight Bitget spot selections. [Batch 20](../20-collector-acquisition-limits/RESULT.md#verification)
reran the single-symbol JSON Decimal differential after the C04 changes.

The [plan](../../../workshop/builder/plan.py) and [generator](../../../workshop/builder/generate.py)
still put both symbols in one C04 session. After both confirm, two frames
for BTCUSDT alone can end a two-frame run before ETHUSDT delivers any.
Conversely, an outstanding ETHUSDT acknowledgment can make that finish
incomplete. Two single-symbol sessions in the same artifact let each
connection finish independently. This is a concrete allocation requirement.
It needs no global solver, optimizer or [additional computational worker](../10-market-state-topologies-and-orders/E07.md#decision).

| Other candidate | Dependency decision |
|---|---|
| [E05](../ROADMAP.md#stage-e--analytics-persistence-and-observability) | Batch 08 verified D10. E05 still requires E04. Trade replay supplies no depth reconstruction evidence. |
| [F01–F03](../ROADMAP.md#stage-f--bootstrap-and-lifecycle) | F01 requires E04. The [v2 reader](../../../engine/src/collector/src/loopback/variable/reader.rs) could supply offline observations today. A consumer's required interval and validity rules must drive [historical selection](../../design/live/infrastructure/bootstrap-lifecycle.md#2-bootstrap-inputs). Repeating pinned readback alone would add no such consumer. F02 needs F01 and F03 needs both F02 and C08. |
| C08 | [Batch 15](../15-historical-trade-recovery/RESULT.md#implementation-and-evidence) proved a synthetic join only. [Batch 16](../16-native-trade-history/RESULT.md#contract-decisions) found disjoint native samples. Common identity scope, continuation and completeness remain unproven. |
| H01 | C05 and D13 exist. As in [Batch 11](../11-order-lifecycle-and-composition-benchmarks/README.md#readiness-and-selection), require a concrete global constraint problem before generalizing the resolver. An explicit two-way allocation can reuse C05. |
| [R01](../ROADMAP.md#workspace-and-lab) | Independently eligible via [Forge paths](../../../forge/shared/paths.py) and [CLI](../../../forge/cli/main.py). H03 directly serves the current Live priority and has a working consumer and reference executable path. |

## References

- [Builder](../../design/workshop/builder/DESIGN.md) §§1.6–1.7, 6.2–6.2.1,
  8.4–8.5 and [dispatch](../../design/workshop/builder/dispatch-specialization.md#1-trade-diagnostics)
  §§1–1.2. The two-connection policy is proposed.
- [Transport](../../design/live/networking/websocket-transport.md) §§4–5,
  [subscription](../../design/live/networking/subscription-protocol.md)
  §§3–6.1 and [heartbeat](../../design/live/networking/heartbeat.md) §§1–4.

## Skills

Planning used `tasks` with architecture and planning, Development
`documentation` with authoring, `testing` for acceptance design only
and local `git` with branching and commits. For execution use `tasks`,
standard `testing`, Development `documentation` and local `git`. Apply
the testing references indicated in each task.

## Tasks and dependencies

| Task | Specification | Prerequisites |
|---|---|---|
| 01 | [Resolve the allocation](01-allocation.md) | C05, typed C04 preflight and B04 |
| 02 | [Generate and run the pair](02-generation.md) | C06 and the mapping agreed with 01. Integration needs 01. |
| 03 | [Compare real executables on loopback](03-differential.md) | C04 and C06 fixtures for independent expectations. Integrated runs need 01 and 02. |

Recheck the baseline before execution. Agree on the plan shape, diagnostic
identity, result and error formats first. Then planner, generator and peer
work can proceed in parallel in separate files. One integrator owns the
guide, design status, combined verification and execution evidence.

## Shared constraints and exclusions

Use the existing Workshop Builder, Linux release path, locked local
inputs and synthetic loopback peers. Keep the two-connection mode opt-in.
Preserve existing single-socket trade and depth behavior, ordinary Live
and disabled-feature boundaries. Keep C04, SDK, protocols, catalogue,
Registry storage, dependencies and lockfiles unchanged.

Exclude other venues or feed families for the new mode, hybrid layouts,
automatic allocation, dynamic subscriptions, cross-stream merging,
reconnection, performance work, external requests, credentials, database
access, collector and bootstrap changes, orchestration tooling, deployment
and publication. Full H03 remains open beyond this representative case.

## Combined acceptance criteria

- [ ] One explicit selection produces two correctly bound concurrent
  sockets in a single standalone executable. Each has its own frame
  limit. The default still produces one socket.
- [ ] Exact per-symbol traces, local failures, cancellation, writer
  shutdown, artifact identity and isolation satisfy all three tasks.
- [ ] Record the [integrated verification](03-differential.md#integrated-verification)
  and limitations. Preserve experimental status and existing evidence.
