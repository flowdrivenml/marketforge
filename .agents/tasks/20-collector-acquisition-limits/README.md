# Batch 20 — E04.10 bounded trade acquisition

**Proposed assignment** against local `main` at
`da7f19e4ff9f7172330e38ccf8da71f159424a45`. Execution requires separate
authorization. All verification below is prospective.

## Objective

Let a caller bound one observed Binance BTCUSDT individual spot JSON
capture by elapsed time, complete inbound messages and payload bytes.
Stop even when no trade reaches admission. Return the acquisition reason
and writer outcome, then verify the published prefix independently on
loopback.

## Why E04 is next

The [implementation roadmap](../ROADMAP.md#3-execution-model) permits
several tracks. This selection follows the [public priorities](../../../ROADMAP.md#current-development-priorities)
of Live reliability and historical-to-live bootstrap. Independent work
such as [R01](../ROADMAP.md#workspace-and-lab) can use the existing
[Forge paths](../../../forge/shared/paths.py) and [CLI](../../../forge/cli/main.py)
without waiting for the collector.

| Candidate | Dependency and implementation evidence |
|---|---|
| [E04](../ROADMAP.md#stage-e--analytics-persistence-and-observability) | [Batch 07](../07-live-trades-integrity-and-recovery/RESULT.md#acceptance) verified C04 and C07. [Batch 14](../14-trade-collector/RESULT.md#replay-and-retention) established independent replay and retention. [Batch 17](../17-collector-restart/RESULT.md#process-observations) preserved five of six admissions across interruption. [Batch 18](../18-collector-source-evidence/RESULT.md#process-observations) exercised the v2 binding across epochs. |
| E04.9 at `246386a4` | [Batch 19](../19-collector-session-evidence/RESULT.md#observed-runs) distinguished quiet confirmation from pending stop. Seven deliveries produced six admissions and either six or five published rows. Exhausting the JSON copy budget left admission running. These observations can now check exactly where acquisition stops. |
| C08 | [Batch 15](../15-historical-trade-recovery/RESULT.md#implementation-and-evidence) proved a synthetic join. [Batch 16](../16-native-trade-history/RESULT.md#contract-decisions) found disjoint native samples. The [one-page path](../../../workshop/components/trade-recovery/src/acquisition.rs) lacks proof of continuation, common identity scope and completeness. Keep native recovery suspended. |
| E05 and [F01–F03](../ROADMAP.md#stage-f--bootstrap-and-lifecycle) | E05 and F01 require E04. Collector §5 step 3 remains open. F02 needs F01 and F03 needs both F02 and C08. A bounded recording proves neither financial join. |

The [collector session](../../../engine/src/collector/src/loopback.rs)
uses a caller stop signal and the [C04 defaults](../../../engine/src/live/live_trades.rs).
The optional C04 frame limit counts successful consumer calls. Early data
and transport controls bypass it. The [transport timeouts](../../../workshop/components/connectivity/websocket/README.md#configuration-and-lifetime)
cover individual operations. Traffic can keep arriving without exhausting
the 32 admissions. Wrapping the whole [capture](../../../engine/src/collector/src/loopback/capture.rs)
in a timeout can forfeit the result while the blocking writer still owns
the spool. This batch addresses that gap before any public capture.

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1.2, 2–2.3, 3.1–3.2, 4.1, 5–5.1 and
  [WebSocket transport](../../design/live/networking/websocket-transport.md)
  §§5–6. Collector §§2.2–2.3 and transport §5.1 describe the proposal.
- [Recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§2–4.3, 7–8, [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md)
  §2 and [component ownership](../../design/workshop/components/IMPLEMENTATION.md)
  §§1–5.

## Skills

Planning used `tasks` with architecture and planning, `documentation`
with authoring and the Development profile, `testing` for acceptance
design only and local `git` with branching and commits. For execution
use `tasks`, standard `testing`, Development `documentation` for changed
contracts and local `git`. Each assignment specifies its focus.

## Tasks and dependencies

| Task | Specification | Prerequisites |
|---|---|---|
| 01 | [Bound input in the typed trade loop](01-input.md) | C04, B01 receive semantics and E04.9 confirmation |
| 02 | [Retire acquisition and await publication](02-lifecycle.md) | E04.9 capture, startup and writer lifecycle. Integrate with 01. |
| 03 | [Verify the cutoff and pinned rows](03-replay.md) | E04.9 peer and Lab oracles for expected results. Integrated runs need 01 and 02. |

Recheck the baseline before execution. Agree on the clock, message
boundary, stop reasons and caller-owned counters first. The Live and
collector owners can then work in parallel while the replay owner
prepares independent vectors. One integrator coordinates shared test
helpers, guides, status updates and final verification.

## Shared constraints and exclusions

Confine changes to the typed trade loop, opt-in collector `loopback`
composition, affected tests, guidance and task evidence. Use a literal
loopback socket with a nonzero port, private temporary Linux spools
and read-only local fixtures. Reject an absent peer before startup.
The [v2 resolver](../../../engine/src/collector/src/evidence.rs) remains
fixture-only. Preserve both spool formats and the canonical schema.

Exclude external acquisition, credentials, database access, user
spools, new CLI routes, persistent raw archives, reconnection, backfill,
depth, bootstrap, development orchestration, deployment, publication
and performance work. [Public capture](../../design/live/infrastructure/collector-implementation.md#51-public-capture-prerequisites)
still requires a trusted issuer, revision and applicability, current
route and shared limit evidence and separate approval for the specific
route, duration, request and storage budgets and destination.

## Combined acceptance criteria

- [ ] An attempt can end on each configured limit without a peer Close
  or caller stop. No input past the cutoff reaches financial admission.
- [ ] A completed run accounts for processed messages and bytes, confirmation,
  admissions, suppressions, publication and unpublished tail. Lab checks
  the exact committed prefix or identifies missing evidence.
- [ ] Restart resets the limits. Ordinary Live, generated trades and
  existing collector modes retain their contracts. Coverage stays
  unknown and durability false. Record the [integrated checks](03-replay.md#integrated-verification)
  and remaining E04 prerequisites.
