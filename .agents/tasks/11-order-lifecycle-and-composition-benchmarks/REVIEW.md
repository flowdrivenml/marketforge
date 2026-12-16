# Batch 11 implementation review

## Corrective revision 11.1

Coordinator review of baseline `0b8ee215` and settled source `2e4f18a6`.
The original independent review below applies to Batch 11. No separate
independent review was performed for 11.1. [Verification](RESULT.md#corrective-revision-111).

| Supplied reproduction | Root cause and corrected invariant |
| --- | --- |
| Delayed terminal before newer active | An early stale return skipped progression checks. Validate reverse progression and require a snapshot strictly beyond both conflicting revisions. |
| Disputed amendment size | Residuals ignored action disputes. Retain the index of the proof supplying the current total and check it and the placement in constant time. |
| Conflicting client during fill | Validation returned before loss handling. Preserve the binding and ledger, retire pending scans and fence authority until a later complete boundary. Order and action evidence handle scoped conflicts separately. |
| Earlier absence after inclusive history | Latest coverage alone discarded prior absence. Retain an exclusion bound per fill across joins and check it before fee enrichment or duplicate admission. |
| Replayed refusal after late ACK | A replay could clear a dispute with the same or older proof. Require strictly newer authority, including after refreshed confirmations. |
| Conflicting placement lookup | The error left the placement resolved. Preserve the venue ID and mark the original attempt disputed. |
| Unrepresentable residual | Converting checked arithmetic to an empty option hid the reason. Expose overflow and withhold the residual. |
| Retained failed trial | Audit ignored failure files. Check eligibility at entry and again during transactional publication. |
| Unreversed second replicate | Per-cell ordering could not prove global interleaving. Match every arm, rate and replicate against the declared forward, reverse, forward schedule and validate chronological separation. |
| Failed delay preflight | A previous successful receipt remained usable. Invalidate the declared controls before replacement and leave an exclusive failure marker until success. |
| Failed sample then retry | A recorded failure did not prevent retry. Refuse failed directories before launching any peer, including after process interruption. |

Additional tests cover historical membership learned only through snapshots,
updated proofs without repeated application of terms, failure between audit
and publication, and canonical deduplication after changing UUID, filenames
and JSON formatting. The last case failed before the archival correction.
The canonical digest uses validated timing rows in execution order.
Immutable byte checks remain separate. The transaction lock serializes
duplicate checks. Existing repeat-comparison semantics are unchanged.

No outstanding supplied assertion or known unresolved 11.1 regression.
Legacy duplicate detection and financial source authority remain limited
as described in the result. No new performance eligibility is inferred.

Baseline `37f8da1c2cc85f1ca53501c0ae9baee580aabb9c`. Reviewed working
sources, then rechecked corrections integrated on local main at
`d376f1c4bf3f3559bf93cf124bd320534150c9c7`. Two independent read-only
reviewers inspected the G04 and E08 changes against the [assignments](README.md)
and execution clarifications. They performed no builds. The coordinator
verified the settled sources and owns the measurements in [RESULT.md](RESULT.md).

## Findings and disposition

| Area | Finding and correction | Regression evidence |
| --- | --- | --- |
| G04 coverage | A second complete snapshot at one revision could introduce another fill. A local scan ordinal alone could alias another submission. Validate prior membership and bind scan tokens to the placement. | `same_version_complete_membership_and_disjoint_scan_tokens` |
| G04 terms | A newer price could suppress a delayed size proof. A compatible old action decision could clear a more recent contradiction. Apply per-field revisions and retain a conflict floor for each action. | `reordered_term_proofs_commute_without_erasing_history` |
| G04 loss | Full capacity could leave an apparently executable live residual despite a missing fill. Preserve the committed view, suppress unproven residuals and require explicit cutover even after an interrupted scan. | `limits_and_loss_fence_quantities`, `conflict_requires_strict_cutover_across_interruption` |
| G04 follow-up | Earlier duplicate observations could evade a complete history boundary. Fee enrichment could fail to move the disconnect floor. Both new tests failed on the initial correction (14 passed, 2 failed). Keep earliest membership independently from original receipt, validate covered membership in both arrival orders and carry the latest enrichment through joins. | `earlier_duplicate_is_membership_evidence_across_cutover`, `fee_enrichment_advances_disconnect_floor`, then 16/16 lifecycle cases in both profiles |
| G04 arithmetic | Hash iteration order could affect intermediate overflow during fee netting. Retain a bounded insertion-order key list for deterministic joins. | `checked_fee_join_uses_deterministic_first_seen_order` |
| E08 schema | The harness split upgrade and subscription and added accounting fields. The initial reader still expected combined timing. Align the schema and enforce zero unfinished or refused work, exact counts, chronology, and cancellation teardown. | [Matched tests](../../../workshop/benchmarking/test_matched.py) and real control records |
| E08 identity | Measuring against a newer checkout could misattribute older projections. Reconstruct the full Builder recipe before timing, check a clean revision, and reconstruct selected sources again during audit. | `test_stale_projection`, independent recipe, graph, compiler and executable checks |
| E08 controls | Correctness hashes alone allowed swapping preflight traces. Trade delay and Close even had the same diagnostic. Check control mode, exact oracle, expected errors, reset bytes, stall, schedule and invalidation. | `test_failed_controls` including swapped mode and falsified output, then fresh preflights |

Both reviewers confirmed their reported issues were addressed. No outstanding
review finding or disputed assertion. Neither review establishes native source
coverage or an exchange guarantee.

## Scope of acceptance

- G04 reserves the financial intent and item capability before dispatch.
  G03 supplies a transport identifier only when it actually returns one.
  The interrupted and expired paths retain distinct evidence after replacement.
  The test adapter is deliberately local. Its completion barrier holds the
  client after peer visibility. The transport's duplex test separately forces
  pending flush and proves stale/fresh receipt ordering.
- E08 compares the same work in two child processes, one at a time. Receipt
  and financial completion use the peer's monotonic clock domain. The normal
  Builder executable remains diagnostic. Disabled-path evidence comes from
  ordinary builds, separately from the benchmark projections.
- Remaining limits include caller-owned scope uniqueness, explicit trusted
  evidence and retention until shutdown. Process cancellation demonstrates
  OS teardown. It cannot certify graceful recovery. Three paired local runs
  support a narrow comparison. E07 worker deferral remains in force.
