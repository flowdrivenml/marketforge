# Batch 18 — E04.8 trade collector source evidence

**Proposed assignment** against local `main` at
`ec52af64bf2834c2b0151cb8aa83bb857c763d3f`. Execution requires separate
authorization. All acceptance checks below are prospective.

## Objective

Record individual BTCUSDT spot trades from a Binance loopback peer under
one independently supplied instrument identity and specification. Preserve
that binding through admission, publication, restart, pinned Lab replay
and retention. Refuse a different source even when its numeric instrument
ID and revision match.

## Why E04 is next

The [public priorities](../../../ROADMAP.md#current-development-priorities)
put Live reliability and historical-to-live bootstrap first. The
[implementation roadmap](../ROADMAP.md#3-execution-model) permits several
tracks to advance independently. E04.8 addresses a concrete prerequisite
of public capture on that path.

| Capability | Evidence and decision |
|---|---|
| [E04](../ROADMAP.md#stage-e--analytics-persistence-and-observability) requires C04 and C07 | [Batch 07](../07-live-trades-integrity-and-recovery/RESULT.md#acceptance) verified the typed trade loop and admission gate. [Batch 14](../14-trade-collector/RESULT.md#replay-and-retention) verified rolling publication, independent replay and retention. In [Batch 17](../17-collector-restart/RESULT.md#process-observations) at `bac96ed5`, Lab read five committed rows from an interrupted run and ten from its successor. The unpublished sixth row stayed invisible. |
| Remaining E04 work | The [writer](../../../engine/src/collector/src/loopback/variable.rs) accepts only the synthetic declaration. [Stored row checks](../../../engine/src/collector/src/loopback/variable/rows.rs) assume that declaration. The [v1 identity](../../../engine/src/collector/src/lib.rs) has no namespace or evidence for the terms. The proposed offline path can exercise those checks without a venue connection. |
| C08 | [Batch 15](../15-historical-trade-recovery/RESULT.md#implementation-and-evidence) joined consecutive IDs only in tests. [Batch 16](../16-native-trade-history/RESULT.md#contract-decisions) established one native page on loopback. Cursor behavior, a common identity domain and completeness remain unproven. E04 can record with unknown coverage while native recovery stays suspended. |
| E05 and [F01–F03](../ROADMAP.md#stage-f--bootstrap-and-lifecycle) | E05 needs D10 and E04. F01 needs E04. The [outstanding public capture](../17-collector-restart/RESULT.md#limits-and-attachment) keeps E04 open. F02 needs F01. F03 needs F02 and C08. Pinned rows alone prove neither financial join. |

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1–5.1 and [recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§2–4.2, 7–8. Collector §§1.2 and 3.2 and recording §4.2 describe the
  proposed extension. Existing fixture behavior remains the baseline.
- [Bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md) §2
  for the limits of evidence and [Workshop ownership](../../design/workshop/components/IMPLEMENTATION.md)
  §§1–5 for reuse and dependency direction.

## Skills

Planning used `tasks` (architecture and planning), `documentation`
(authoring, Development), `testing` for acceptance design and `git`
(local, branching and commits). For execution use `tasks`, standard
`testing`, local `git` and `documentation` for changed contracts.
Each assignment specifies its verification focus.

## Tasks and dependencies

| Task | Specification | Prerequisites |
|---|---|---|
| 01 | [Resolve and persist one source binding](01-source-binding.md) | E04.7, Shared catalogue, existing projection and spool |
| 02 | [Check terms before trade admission](02-acquisition.md) | 01, C04 and C07 |
| 03 | [Validate pinned recordings and retention](03-replay.md) | 01 and the E04.7 inventory |
| 04 | [Verify the complete process boundary](04-integration.md) | 02 and 03 for combined runs |

Recheck the baseline before execution. After 01 establishes the binding
and storage contract, 02 and 03 can proceed independently. The integration
owner can prepare independent expectations immediately and coordinates
shared exports, test helpers and final verification.

## Shared constraints and exclusions

Limit implementation to the [collector](../../../engine/src/collector/Cargo.toml),
its fixtures and tests, affected guidance and task evidence. Reuse the
existing Live, Workshop, Shared and Lab interfaces. Use literal loopback
peers, private disposable Linux spools and read-only local inputs. Preserve
the offline executable, feature isolation, all v1 entry points and the
canonical Parquet schema.

Exclude external acquisition, credentials, database access, user spools,
in-place migration, new venue support, financial recovery, depth, bootstrap,
deployment, publication and performance work. The native issuer, revision
mapping and proof of applicability remain unresolved. They block
[public capture](../../design/live/infrastructure/collector-implementation.md#51-public-capture-prerequisites),
which also requires separate authorization. They do not block these
fixture checks.

## Combined acceptance criteria

- [ ] One independently specified source survives two writer epochs and
  fresh-process replay. Reusing the same numbers with different evidence
  fails at each affected boundary. Rejected trades leave the prefix intact.
- [ ] Lab reproduces the selected physical rows and receipt clocks.
  The new and v1 formats reject each other. Existing restart, interruption,
  pinning and retention guarantees hold.
- [ ] Integrated checks and independent review cover the new contract,
  existing fixtures and disabled builds. Report unknown coverage, false
  durability and the outstanding native evidence separately.
