# Batch 10 independent review

## Revision 10.3

Independent review of the [B01 implementation](../../../workshop/components/connectivity/websocket/src/lib.rs)
against `81a3d508`, the supplied patch, locked TLS sources and the preserved
10.2 receipt contract. Tested main source `4610e0015ff00a9d95fd580841a0b0981254da48`. The read-only reviewer
inspected implementation and test changes, including the follow-up and
WSS example. The coordinator ran the verification in [RESULT.md](RESULT.md).

| Finding | Evidence and disposition |
|---|---|
| Buffered complete frame receives a later read identity | Reproduced on baseline in both profiles. tokio-rustls 0.26.6 client.rs poll_read loops over poll_fill_buf while space remains. The read count under TLS can advance after copying old plaintext. The corrected adapter caps a read at the existing plaintext chunk before the WebSocket protocol consumes it. |
| Candidate bypasses a deferred error | The candidate used poll_fill_buf for pending plaintext. The reviewer identified that the ordinary read first checks a saved error. A controlled test observed Ok(5) from the candidate when the expected next result was InvalidData. The final adapter uses bounded poll_read and the regression passes. Follow-up review found no outstanding blocker. |
| Ownership and dispatch | InputBoundary remains specific to one physical connection. No new marker, payload copy queue, shared state or protocol routing. Plaintext delegates to the original stream. Overlapping snapshots survive write-side reads and cancelled fragmented receive. Cancelling an in-progress send drops the owner. |
| Performance scope | The example measures real loopback WSS with deliberately flushed record shapes. It measures steady-state delivery. The deterministic duplex cases separately establish pending plaintext, deferred errors and write backpressure. No packet capture, venue behavior or general performance improvement inferred. |

The tests rely on the current upgrade reader size and TLS 1.3 record
overhead. They check those prerequisites directly. Reassess the read
adapter and fixtures when the pinned TLS stack or WebSocket codec changes.

## Revision 10.2

[Approved scope](PLAN-10.2.md) at `24e0409320b7b75ec406b1ff6d273ff37bcb91fa`.
Reviewed local main working changes against that baseline. Two independent
read-only reviewers inspected source and tests after implementation, then
rechecked the follow-ups. They ran no builds. The coordinator ran combined
verification on the settled inputs in [RESULT.md](RESULT.md).
Tested source `fdde1315c4e34ded56e85dc6ac18629d3012d883`.

### Findings and disposition

| Area | Evidence and resolution |
|---|---|
| A · Request correlation | Independent login/subscription, operation and probe snapshots on the active socket survive intervening writes. The original diagnostic mark is no longer needed for correctness. Unmarked cases cover stale login, replies and anonymous pongs, a fresh buffered subscription followed by a stale pong, and both order/subscription send orders. |
| A · Public consumers | Baseline Bybit 11-binding C04 accepted request 2 then 1 from the upgrade and completed on Close. D10 published one observation. The separate B01 upgrade diagnostic confirmed a complete buffered response. The production paths now return Correlation and publish nothing. Duplex read-ahead and a separate two-send integration case check that receipt can be fresh for one request only. This evidence justified extending the correction to both consumers. |
| B · Frame separation | Null data previously bypassed OKX presence checks. A Bybit action could contain a private selector. The new guards separate actions, selectors and statuses while preserving valid push metadata, operation rows and genuine refusals. |
| B · Review follow-up | Two matching error acknowledgments carrying success were initially delivered as Rejected, and a valid Trade pong was over-rejected. All three failed focused tests before correction. Error plus OKX code zero or Bybit success true now retires the owner. Bybit Trade pong permits the [documented timestamp array](https://bybit-exchange.github.io/docs/v5/websocket/trade/guideline#ping) and preserves omission. Trade auth rejects data. Session and loopback Client tests cover both directions. |
| C · Close | Observation before the scheduled probe expires prevents a later Missed from interrupting the reply. Existing ACK and sent-probe obligations survive. No SDK change. Follow-up review confirmed the new stalled automatic reply timeout test and generated upgrade acknowledgment checks. |

No unresolved review finding or disputed supplied assertion. The delayed
Close case uses a handwritten profile and a forced cooperative yield.
The generated comparisons use production policy intervals, real local
processes and observable peer traffic. TCP segmentation can differ between
runs. Scripted duplex controls establish buffering independently. No claim
about kernel arrival time, venue acceptance or untested service variants.

## Revision 10.1

Tested implementation `57ba6dd9cb0c7f7b16479540e3913936952ded9b`
includes `2c0d1429` (02 and 03), `270233eb` (04) and `57ba6dd9` (01 and 05).

Reviewed the [approved plan](PLAN-10.1.md) at
`b91c4afc0be3b8f4f78ad55101effaaab49900d2` and the additional blocked
flush, contaminated reply and Close requirements. Three parallel read-only
reviewers inspected the working changes by ownership. One modifying agent
ran the tests and measurements in [RESULT.md](RESULT.md). Reviewers did
not run builds. No branch or worktree integration was involved.

| Area | Finding and disposition |
|---|---|
| 01 · B01 and Live | Counting queued messages missed complete frames inside the codec. The first read-counter fix moved its mark on every write, which could exclude a legitimate reply queued during a probe flush. The final explicit mark survives an intervening subscription write. Reviewed the one-read and blocked-flush duplex evidence and shared trade/depth receipt handling. |
| 05 · C04 | The first Close flag made the trade future lose Send. A compile probe reproduced the failure. A stack-local relaxed flag now shares observation between select branches without a lock or cross-task synchronization. Reviewed zero attempted probes, ACK and response expiry at equality, pending confirmation and cancellation controls. |
| 02 · G03 | Readiness omitted operation expiry. Review requested coverage before receive at exactly four seconds, just before expiry, wrong generation, queued Bybit success and entry through order, subscribe, heartbeat, receive and connect. The tests check serial, quota and transmission state separately from unresolved prior work. |
| 03 · G01/G03 | Private pushes could smuggle status or correlation fields. Existing Prepared validation already excludes arg. A matching contaminated OKX reply now has a Client regression alongside matching and mismatched push IDs. Added the channel-only case and limited that guard to sockets. Rechecked valid metadata, nulls and standalone Session cases. |
| 04 · D02 | The wrapper was replaced before its identities were checked. Review added derivative pair and market checks, conflicting aliases, required inner fields, partial and REST controls. Handwritten recovery and generated peers now check the publication sequence through invalidation and a fresh valid run. |

**Outcome.** No outstanding required code correction after follow-up review.
The direct compile-time Send guard and precise handwritten decode-error
assertion supplement the reviewers' source checks. Native venue behavior,
kernel packet arrival time and unmeasured traffic patterns remain outside
the evidence. No architecture amendment or new worker authorization.

## Historical Batch 10 review

Reviewed the [assignments](README.md) and [AMD-01](AMENDMENTS.md) against
the integrated implementation starting at `8e5608db`. Three independent
read-only reviewers examined the implementation, tests and prior evidence
by subsystem. They revisited findings after correction. The integrator ran
the [combined checks](RESULT.md) on `3daa4b18` and repeated them on local main.

## D13

The integrator reproduced selection of two scale-28 fields at quote
scale 2 in both direct and indexed modes. The runtime cannot represent
the resulting power of ten. `f6f616eb` now calls the same E03 binding
constructor in the development adapter. The analytics dependency stays
development-only there. `a2d9466b` and `3b61152a` exercise an OKX linear
contract with non-unit ticks and exact bid and ask values of 500 and 1200
at scale 2. `e12def72` adds receipt-set and executable digest assertions
on failed evidence. Review found no additional defect in specialization,
selection, recovery, prefix validity, storage or cancellation. Keep
compositions experimental pending exact session proof.

## E07

The reviewer checked absolute arrival scheduling, direct local ownership,
commit accounting, refusal and generation boundaries, fixture equivalence
and the recorded decision criteria. No required implementation correction.
Only a reproducible operating miss attributable to the consumer can justify
worker transfer. Worker-specific saturation, cancellation, retained backing
and shutdown checks remain conditional. See the [repeated runs](RESULT.md).

## G03

The reviewer checked scoped operations, denomination and financial metadata,
REST and socket field choices, owner and generation correlation, shared
quotas, cancellation and uncertain outcomes against the [support matrix](G03.md).
Mixed OKX controls could authenticate or acknowledge a subscription. The
HTTP regression did not prove driver shutdown. Both were corrected and
independently rechecked in `4cd42d95` and `d5d33882`. No additional
required changes identified. Local fixtures cannot certify native behavior.

See [09.4](../09-generation-analytics-and-execution/REMEDIATION-09.4.md)
for dependency findings, reproductions and limits. Independent review was
static. Measured and executed results belong to the verification record.
