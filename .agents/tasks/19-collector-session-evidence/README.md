# Batch 19 — E04.9 trade capture session evidence

**Proposed assignment** on local `main` at
`5af1f9c1531a2e475f726520fd5b835d2eb8c1a3`. Execution requires separate
authorization. All checks below are prospective.

## Objective

For one finite Binance BTCUSDT individual spot JSON capture on loopback,
show whether the subscription was accepted, why acquisition ended, what
the writer published and which committed rows Lab reproduced. Support
comparison with the original input even when the caller did not know
the trade values in advance.

## Why E04 is next

[Live reliability and historical-to-live bootstrap](../../../ROADMAP.md#current-development-priorities)
are the first public priorities. The [implementation roadmap](../ROADMAP.md#3-execution-model)
allows several eligible tracks. This assignment addresses observable
gaps in the [collector verification requirements](../../design/live/infrastructure/collector-implementation.md#51-public-capture-prerequisites).

- [C04](../../../engine/src/live/live_trades.rs) decides subscription
  acceptance but its report counts only early and delivered data and
  processing time. Stopping before confirmation and stopping after
  confirmation on a quiet stream can produce identical collector outcomes.
- The [collector](../../../engine/src/collector/src/loopback.rs) replaces
  the acquisition reason on sink failure. It retains receipt times but
  discards the original accepted messages. The
  [current oracle](../../../engine/src/collector/src/loopback/variable/oracle.rs)
  needs expected trade values supplied by the peer or archive.

| Candidate | Evidence and decision |
|---|---|
| [E04](../ROADMAP.md#stage-e--analytics-persistence-and-observability) requires C04 and C07 | [Batch 07](../07-live-trades-integrity-and-recovery/RESULT.md#acceptance) verified the typed loop and admission gate. [Batch 14](../14-trade-collector/RESULT.md#replay-and-retention) demonstrated rolling publication and pinned replay. [Batch 17](../17-collector-restart/RESULT.md#process-observations) exposed five of six admissions after interruption. [Batch 18](../18-collector-source-evidence/RESULT.md#process-observations) reproduced six and ten rows under the v2 binding at `43025d5c`. These paths can exercise session accounting now. |
| C08 | [Batch 15](../15-historical-trade-recovery/RESULT.md#implementation-and-evidence) established a synthetic join only. [Batch 16](../16-native-trade-history/RESULT.md#contract-decisions) found disjoint native samples. The [one-page reader](../../../workshop/components/trade-recovery/src/acquisition.rs) still lacks evidence for continuation, a common identity domain and completeness. Leave native recovery suspended. |
| E05 and [F01–F03](../ROADMAP.md#stage-f--bootstrap-and-lifecycle) | E05 and F01 depend on E04. Public capture under collector §5 step 3 remains open. F02 needs F01 and F03 needs both F02 and C08. A faithfully reproduced prefix supplies no proof of either financial join. |

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1–5.1 and [recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§2–4.3, 7–8. Collector §2.1, recording §4.3 and
  [subscription §6.1](../../design/live/networking/subscription-protocol.md#61-evidence-of-acceptance)
  describe the proposed behavior.
- [Bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md) §2
  for the limits of financial evidence and [Workshop ownership](../../design/workshop/components/IMPLEMENTATION.md)
  §§1–5 for dependency direction.

## Skills

Planning used `tasks` with architecture and planning, `documentation`
with authoring and the Development profile, `testing` for acceptance
design and local `git` with branching and commits. For execution use
`tasks`, standard `testing`, `documentation` for changed contracts and
local `git`. Each assignment specifies its verification focus.

## Tasks and dependencies

| Task | Specification | Prerequisites |
|---|---|---|
| 01 | [Observe confirmed subscriptions](01-confirmation.md) | C04, the subscription plan and existing input boundaries |
| 02 | [Account for acquisition and publication](02-capture.md) | E04.8, C07 and 01 for the confirmation observation |
| 03 | [Compare a run with pinned Lab rows](03-readback.md) | E04.8 for independent comparison cases, 01 and 02 for integrated runs |

Recheck the baseline before execution. Agree on the confirmation
observation, run identity, counter semantics and accepted message
representation first. The collector owner can prepare writer and
admission cases alongside 01. The verifier can start from independent
inputs immediately. One integrator coordinates shared test helpers,
documentation and final verification.

## Shared constraints and exclusions

Limit implementation to the shared C04 trade loop, collector and their
tests, affected guidance and task evidence. Keep the new capture
selection opt-in under collector `loopback`. Reuse
the v2 [source resolver](../../../engine/src/collector/src/evidence.rs)
and one literal loopback socket with a nonzero port. Preserve offline
startup, existing entry points, feature isolation, both spool formats
and the canonical Parquet schema. Use disposable private Linux spools
and read-only local fixtures.

Exclude `mf-dev`, external acquisition, credentials, database access,
user spools, persistent raw archives, reconnection, backfill, depth,
bootstrap, deployment, publication and performance work. The native
issuer, revision mapping and applicability remain unresolved. Real
capture also needs current route and limit evidence and separate
authorization under collector §5.1.

## Combined acceptance criteria

- [ ] A quiet confirmed run is distinguishable from a stop before
  confirmation. A failed seal preserves both the original refusal and
  the sink failure.
- [ ] On the same peer trace, enabling or exhausting verification storage
  leaves admission and publication decisions intact. Lab reproduces the
  entire reported committed prefix or identifies why it could not.
- [ ] Ordinary Live, generated trades and previous collector modes retain
  their contracts. Report unknown coverage, false durability and the
  remaining public capture prerequisites separately.
