# Batch 11 implementation review

## Corrective revision 11.8

Four concurrent reviewers examined G04 terms, G04 ledger retirement,
decision consistency and G08 oracles. The coordinator integrated the
corrections, serialized builds and measurements and drafted the
[source proposal](../12-bybit-testnet-integration/SOURCE-MANIFEST.md)
for independent review.

### Amendment authority

A quantity veto whose price agrees with the current witness can be
later than both that witness and an intervening challenge. Testing
against only the maximum contested revision allowed the challenge to
disappear. Preserve the maximum, but revoke settlement for a challenge
at or after the effective revision. Earlier agreement cannot erase an
unresolved competing value.

The added [combined control](../../../workshop/components/execution/tests/lifecycle/recovery.rs)
starts with four filled, a denied dual-field amendment and a disputed
positive. Deliver the agreeing veto either side of that positive and
replace price and total in both orders. Replaying disputed, stale and
accepted observations cannot authorize the first replacement alone.
After both, price is 12 and unfilled and executable are three. All
four cases passed. The eight sweeps establish consistency only for
their enumerated histories. They do not prove general confluence.

### Retirement and replay

Review confirmed the need to check either conflicting quantity, count
a committed ID only once and evaluate staged excess before retirement
even on missing membership, later client binding or failed insertion.
A stale restart must leave the existing walk available.

The candidate missed a decoded A9 rejected for capacity after staging
B2 under total ten. After raising the total and reconciling bare B,
the previously rejected B fee could enrich the ledger. Cover both
staging capacity one and live overlap zero. Keep Capacity as the visible
refusal and retain the independent quantity veto. Follow-up reproduced
a same-revision history restart despite that veto. Preserve a strict
financial floor through the rejected revision. A8 plus B2 is compatible.
Same-revision restart and later fee enrichment must remain available
there. Assertions cover the original membership boundary, fee and gap.
The calculation uses the existing checked arithmetic, bounded staging,
keyed ledger and rejection budget. Undecoded rows supply no evidence.

The [decision review](../13-hyperliquid-testnet-integration/REVIEW.md#revision-133)
covers malformed codes, conflicting response structures and item
correlation. No outstanding demonstrated regression in the tested scope.

## Corrective revision 11.7

The coordinator isolated the supplied tests, integrated the reviewed
changes and serialized Cargo and timed work. Four concurrent assignments
covered amendment authority, rejected executions, G02/G04 consistency
and G01/G03 implementation. [Venue findings](../13-hyperliquid-testnet-integration/REVIEW.md#revision-132).

### Amendment authority

A positive claim after a refusal can contradict the refusal even if no
effect has yet been admitted. A stale valid claim can bound possible
effect time without adjudicating it. An invalid client alone supplies
no such proof. Preserve challenges to every supplied field. An effective
price newer than a rejected companion may later move behind it.
Dropping the hidden veto would then publish a different actionable price.
A rejected backdate must survive an unrelated increase in total.

Independent controls in [recovery.rs](../../../workshop/components/execution/tests/lifecycle/recovery.rs)
exercise a cumulative report before fill coverage and a refused dual-field
change followed by independent replacements in both orders. Matching
the cumulative quantity with an identified fill cannot repair disputed
price precedence. Replaying a known rejected positive cannot revoke
both newer replacements. These controls passed the supplied correction.

### Rejected financial evidence

Review reproduced three additional failures across the candidate and
the first repair. The initial committed-only sum check admitted fee replay
after a failed client check on a staged set. Two further interactions
were exposed on follow-up.

- Stage B2, then disagree on the client for A9 under total 10. Cover
  one page, split pages and an overlapping live refusal. After raising
  the total and reconciling without fees, neither rejected row can
  supply a fee or backdate membership. The A8 control permits compatible
  enrichment exactly at the limit.
- Commit bare A8, stage explicit A8 and B3, then dispute A's price and
  client. Aggregate failure must retain the independent staged A conflict
  even though A already belongs to the committed ledger.
- Stage A9 and B2. A smaller conflicting A8 cannot hide the earlier
  aggregate veto on B. Check the greater prospective contribution for
  the single changing ID. Never sum two versions of one execution.

Cold rejection handling now inspects the bounded staged keys with
checked exact arithmetic and existing lookup tables. Preserve new forms
and independently disputed overlap, with the existing capacity floor
on exhaustion. No unbounded rejection list or additional normal-fill
scan. The benchmark does not isolate first refusal or interrupted scans.
The seven finite sweeps cover distinct observations across three actions
and four revisions. They cannot establish confluence for arbitrary
histories, all denial patterns, repeated events or native clocks.

## Corrective revision 11.6

Four concurrent read-only reviewers covered temporal authority, execution
identity, numerical conformance and venue design. The coordinator owned all
edits, Cargo runs and measurements. See also [G08 review](../13-hyperliquid-testnet-integration/REVIEW.md).

### Settlement decision

A positive observation can prove that a term was effective by a date.
A later confirmation supplies no second application. For example, take
A and B with different totals at 5, backdate A to 2, and confirm C
(effective 3) at 6. With A at 2 known first, B at 5 can win. Clearing
the dispute using C at 6 would instead publish C. Only a matching
unambiguous witness effective at 5 with newer confirmation, or a later
independent replacement, can authorize that field.

- In `earlier_effect_cannot_erase_or_outrun_a_field_conflict` require
  conflict after C's confirmation and a fresh total at 7.
- In `review_nested_ties_survive_supersession`, moving C to 2 exposes the
  remaining challenge at 5. A at 3 confirmed at 7 cannot settle it for
  either price or size.
- In `review_out_of_order_nested_conflicts`, moving E back as well leaves
  the same problem. Both nested controls preserve the final positive
  assertion after independent replacement at 8.

Keep the greatest contested revision per field through reconstruction.
A stale valid positive may widen uncertainty during a denial. It cannot
adjudicate it. Atomic rejection protects every supplied field. An
unrelated action cannot erase a competing revision by reconfirmation.

### Additional defects reproduced and resolved

Three controls failed against the supplied implementation. Two more
failed after the initial fixes during fresh review. All five are in
[evidence.rs](../../../workshop/components/execution/tests/lifecycle/evidence.rs).

- With four filled, a proposed total of three vetoes its companion
  price. A later total of seven arriving first can make that historical
  size irrelevant. Fence the otherwise lost price until replacement.
  Even price 10 equal to the current price must retain its revision.
  Otherwise a delayed intermediate 12 can become actionable in just one
  ordering. Retain authority only for the unchanged agreeing witness.
  The existing cancellation and terminal residual test caught an overly
  broad first attempt. Its assertions remain intact.
- A client change cannot convert an economically rejected incoming row
  to a bare-client enrichment. Cover staged disagreement, a bound
  client's history and live refusal, and conflicting fees against
  committed rows without staging. Conversely a known financial rejection
  replayed under the old client must leave recovered coverage intact.
  Pure client refusals remain scoped. Require explicit disputed fees.
- On aggregate veto retain observed forms for newly contributed history
  IDs only. Committed overlap retains its original identity. Bounded
  rejection capacity still falls back to a revision floor. No evictions,
  unbounded history, new dependencies or SDK changes.

The enumeration checks actionable pairs for distinct positive facts.
Explicit withholding is permitted. It does not prove equal availability
under permutation, arbitrary denials, duplicate histories or native clocks.

## Corrective revision 11.5

Four concurrent read-only reviewers worked against one coordinator's edits.
The SDK and numerical reviewers report separately in [Batch 13](../13-hyperliquid-testnet-integration/REVIEW.md).

- Amendment review covered superseded price and total ties, equal witnesses,
  uncertain effective dates and repeated confirmations. Reconstruction
  previously discarded the timing of a rejected backdate. A stale lower
  collision could also evade the interval. Independent follow-up exposed
  the historical variant after a newer winner. The three temporal
  extension tests now cover these paths including receipt on either side
  of reconfirmation. An earlier stale positive on an already contested
  attempt checks accepted witnesses, bounded by the attempt limit. It
  can widen uncertainty without moving the accepted action.
- Ledger review covered multiple disputes, interruption, client rejection,
  abandoned history, live refusal and exhausted capacity. Four extension
  tests cover missing membership with unequal revisions, bare financial
  claims alongside client conflicts, discarded quantity and staged
  evidence on client rejection. Preserve both observation floors and
  independent rejection identities before retirement. Explicit fees are
  required per disputed key. Exhaustion stays fail-closed. Follow-up
  found no further concrete ledger issue.
- Ordinary reads and keyed duplicate handling retain bounded storage.
  Failed joins may inspect the staged set. No SDK, transport, dependency
  or worker changes. The coordinator repeated verification after the
  historical collision correction.

Residual limitation: earliest contested observations bound possible
effect time. They cannot establish true chronology. A later confirmation
alone cannot order competing actions. Some permutations conservatively
withhold residuals where independent earlier proof in another ordering
would suffice. Independent newer field replacement can restore authority.
No universal permutation or native revision guarantee is claimed.

## Corrective revision 11.4

Baseline `dfdc2cb6`. The coordinator was the sole writer on local main.
Four concurrent subagents reviewed read-only. No concurrent writers or
new worktrees were needed. The coordinator owned reproduction, integration,
shared interfaces, builds, resource isolation and verification.

| Role | Initial assignment and fresh review |
| --- | --- |
| implementer | Amendment precedence, retrograde reconstruction, conflicts and denial isolation. Identified hidden tie loss and compatible client enrichment of an adjudicated denial. Rechecked both controls and term costs |
| reviewer | Ledger, fees, atomicity and replay saturation. Rechecked integrated changes, then reviewed the final three-way fee helper and its retained control |
| conformance | Independently derived order permutations, supersession, capacity and contradictory evidence cases. Fresh review found an earlier tie delivered underneath a later fence, exact-capacity duplicates and concurrent client loss |
| architect | Reviewed [G05-A ownership](../12-bybit-testnet-integration/SOURCE-OWNERSHIP.md) and the integrated draft. No interface adoption |

### Disposition

- A later confirmation previously determined effective precedence by
  arrival. Separate the earliest admissible proof from latest confirmation.
  Rebuild only on strict backdating. Validate both final winning fields,
  comparable totals, cumulative and identified quantities before changing
  either field. Keep the prior terms on failure. A rejected positive proof
  cannot be rescued by relabeling it a refresh.
- A tie belongs to a field. A newer matching witness can settle that tie
  without clearing another attempt's denial. Nested conflicts must survive
  supersession, including older conflicts delivered after backdating.
  Preserve sorted lower fences per field. Compatible optional client IDs
  share action rejection identity. A conflicting client stays distinct.
- Opposing staged claims were indexed inconsistently. Preserve observed
  bare, fee and explicit client forms only. Check exact rejection before
  live membership change, fee enrichment or overlap reservation. An
  earlier rejected claim must not become admissible after recovery.
- Count distinct identities before admitting a comparison group. At
  saturation, an unindexed live revision could enrich an omitted fee.
  Fence unknown rows through that revision, retain prior identities and
  require later evidence. This may also refuse unrelated older rows.
- A conflicting client, saturated index, quantity mismatch or last-page
  race could hide explicit fee disagreement. Compare staged, live and
  incoming claims of the same execution. Require explicit proof even when
  the triggering row is bare. Preserve committed accounting on failure.

All 15 additional controls failed on the candidate or intermediate
integration before correction. They pass alongside the unchanged patch.
The last independent ledger review confirmed the three-way cases. No
remaining demonstrated regression in the reviewed scope. This does not
establish native ordering or multi-source authority. See [measurements](RESULT.md#corrective-revision-114).

## Corrective revision 11.3

Local source and regression review at `83b8783c` against `265f9366`.
All three red cases now pass without modifying supplied assertions.
See [results](RESULT.md#corrective-revision-113).

| Reproduction | Cause and correction |
| --- | --- |
| Equal proofs followed by a denial | Retaining the first matching owner made residuals depend on arrival order. Keep separate price and total witness lists by effective revision and count disputed contributors. Proof refresh preserves membership. A replacement discards only the affected field's index. |
| Rejected quantity replay under full overlap | The missing fee made the input look like enrichment before checking immutable fields. Validate conflicting and duplicate facts first. Reserve overlap only for genuine changes, before mutating sums or fees. |
| History fee dispute replayed live | Only the live path indexed rejections. Index validated rejected history rows including staged collisions and late joins. For the same proven revision and financial payload, a replay still returns conflict without renewing the fence. Apply equivalent rules to reports and snapshots. |

Additional controls cover all six permutations of three mixed terms,
multiple simultaneous disputes, partial replacement, later contradictions,
changed payload at equal revision, compatible client enrichment,
conflicting client identity, earlier absence, concurrent joins, zero
overlap and both report/snapshot directions. New disputes still invalidate
active recovery. Compatible metadata cannot bypass identity validation.

Witness storage is bounded by the action limit. Ordinary transitions,
confirmation, replacement and view remain keyed. An incompatible value
visits the tied proofs of that field only. Rejection-index saturation
continues to fail closed. The adapter must prove a common revision
domain. G04 stamps history with its cutover and cannot represent a separate
native row revision in that call. See [G05 §A](../12-bybit-testnet-integration/G05-A.md).
No outstanding supplied regression. This was self-review.

## Corrective revision 11.2

Working-source review against `5a89fd53`. All seven supplied regressions
failed before correction. No supplied assertion changed. Review included
equivalent paths beyond the examples and a separate database reproduction.
This revision used local self-review.

| Evidence | Root cause and disposition |
| --- | --- |
| Equal effective sizes in both orders | Only the losing attempt was disputed. Mark both owners of inconsistent equal-revision terms. Fence residuals by placement and current price and size proofs. An equal-value third proof cannot replace the disputed owner. Added price control. |
| Omitted disputed fee | Joining committed rows could silently supply the evidence required to adjudicate them. Track affected execution IDs across interrupted scans. Require explicit staged fees before joining. Validate live, staged, cross-page and concurrent conflicts. Compatible enrichment and precise signed totals remain keyed. |
| Association after refusal | A negative outcome returned before recording contrary evidence. Retain refusal, leave venue ID absent and require a subsequent authoritative decision. A late acknowledgment also disputes refusal even without a venue ID. |
| Oversized association | Conversion could fail before the dispute handler. Check scope first, then fence placement on a failed bound lookup without overwriting the accepted identity. |
| Replayed order and effect contradictions | A conflict raised the floor again after successful adjudication. Remember rejected facts within the tracker. Match revision and financial payload independently of transient receipt ordinals. Keep error returns on replay without renewing loss. Include scoped client mismatches, receipts, association, refusal and live fills. Changed reasons, execution IDs or revisions can still dispute authority. |
| Partial E08 reuse | Run IDs and aggregate digests could differ despite a shared trial. Compare canonical trial sets across the full campaigns under the archive lock and again on repeat reads. Guarded tests changed UUID and reserialized every trace, reused one of 24 observations and compared a different cell. A disjoint control succeeded. |

Replay storage is finite. At saturation existing proofs stay indexed and
unknown contradictions continue to fence, even on repeated delivery.
Oversized evidence cannot acquire a truncated identity. A failed scan
cannot certify coverage. Unavailable native ordering or conflicting
authoritative fee amounts still require independent resolution.
Read historical measurements without manufacturing missing identities.
No supplied regression remains open. See [measurements and limitations](RESULT.md#corrective-revision-112).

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
