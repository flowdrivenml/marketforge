# Batch 17 — E04.7 variable trade collector restart and replay

**Proposed assignment** against local `main` at
`fcf6dda70a31235a8c139222c579c96b05f75582`. Execution requires separate
authorization. All verification below is prospective.

## Objective

Restart a stopped or interrupted variable trade collector on its private
spool. Let a fresh process pin and read the surviving segments across
writer epochs through Lab, preserving each run's provenance and gaps.

## Why E04 is eligible

[Live reliability and historical-to-live bootstrap](../../../ROADMAP.md#current-development-priorities)
are the first two public priorities. The [implementation roadmap](../ROADMAP.md#3-execution-model)
allows independent work. E04 advances both priorities without relying
on an unverified recovery contract.

| Dependency or alternative | Evidence on the planning baseline |
|---|---|
| [E04](../ROADMAP.md#stage-e--analytics-persistence-and-observability) needs C04 and C07 | [Batch 07](../07-live-trades-integrity-and-recovery/RESULT.md#acceptance) verified the typed trade loop and financial gate. The [collector](../../../engine/src/collector/src/loopback.rs) uses both today. |
| [Batch 14](../14-trade-collector/RESULT.md#replay-and-retention) through E04.6 | The [fixed fixture](../../../engine/src/collector/src/lib.rs) can restart. Variable acquisition always opens fresh and its [inventory](../../../engine/src/collector/src/replay.rs) requires epoch 1. Lab read the 5/3/2 trace and surviving ranges after retention. Interruption exposed five of six admitted rows. [Variable restart remains open](../14-trade-collector/RESULT.md#scope-and-local-attachments). |
| C08 after [Batch 15](../15-historical-trade-recovery/RESULT.md#limits-and-attachment) and [Batch 16](../16-native-trade-history/RESULT.md#contract-decisions) | The common consecutive domain is test-only. The [native reader](../../../workshop/components/trade-recovery/src/acquisition.rs) reads one page on loopback and leaves admission suspended. The disjoint archive samples cannot establish cursor behavior, shared identity or completeness. Native recovery needs additional contracts and separately authorized correlated evidence. |
| E05 and [F01–F03](../ROADMAP.md#stage-f--bootstrap-and-lifecycle) | E05 and F01 each require E04. F02 needs F01. C08 joins that chain at F03. E04.7 addresses collector §5 step 2. Public capture under step 3 remains outstanding, so E04 stays open. |

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1–5, especially the proposed extensions in §§3.1 and 4.1.
- [Recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§2–4.1, 7–8 and [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md)
  §2 for the limits of replay evidence.

## Skills

Planning used `tasks` (architecture and planning), `documentation`
(authoring, Development), local `git` and `testing` for acceptance design.
For execution use `tasks`, standard `testing`, `documentation` for changed
contracts and local `git`. Each assignment identifies its verification focus.

## Tasks and sequencing

| Task | Specification | Dependencies |
|---|---|---|
| 01 | [Explicit variable writer restart](01-writer-restart.md) | E04.2 spool and E04.4 acquisition with E04.5 startup handling |
| 02 | [Pinned replay and retention across epochs](02-epoch-replay.md) | E04.2 inventory and E04.6 reader |
| 03 | [Process integration and Lab verification](03-process-verification.md) | 01 and 02 for integrated runs |

Agree on how callers opt in, identify the reserved epoch and associate
selected intervals with pinned files. Keep the existing on-disk contract.
Tasks 01 and 02 can proceed in parallel. Task 03 can prepare independent
expectations immediately. Coordinate shared exports and test helpers with
one integrator. Recheck dependencies on the execution baseline.

## Shared constraints and exclusions

Limit changes to the [collector package](../../../engine/src/collector/Cargo.toml),
its tests, affected guidance and task evidence. Use cached dependencies,
literal loopback peers and disposable private local Linux spools. Read
existing fixtures without modifying them. Preserve the offline CLI,
optional feature boundaries and unchanged ordinary Live dependency graphs.

Exclude external acquisition, credentials, database access, user spools,
automatic reconnect, scheduled retention, native identity selection,
schema migrations, financial recovery, depth, bootstrap, performance
work, deployment and publication. Public capture needs both the
[unresolved authority](../../design/live/infrastructure/collector-implementation.md#11-offline-source-authority)
and explicit approval of the route, limits, duration and storage.

## Combined acceptance criteria

- [ ] Controlled restart after shutdown and process loss preserves every
  committed prefix. No pending tail or retired segment reappears.
- [ ] An independent reader reproduces the selected physical rows under
  pins. Each interval remains attributable to its epoch after retention.
  Repeated IDs across runs confer no continuity or recovery authority.
- [ ] Existing fixture and single-epoch contracts remain intact. Coverage
  stays unknown and durability false. Task 03 records integrated checks,
  limits and any missing evidence against the actual local revision.
