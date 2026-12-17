# G05 §A and public verification review

## Timing review — 2026-12-17

Baseline `a0935140`. Rechecked the original four hashes against the Git
anchors, independently decoded both bodies and replayed schema 1 with
its original executable. Report matched. No phase reconstruction.
Checked and applied marketforge-g05-clock-timing.patch, SHA-256
`67876050ceb70a67eb73bc2d59599dd2fbc1a13ff714a5e6bc744bf44e6a4278`.

Two read-only reviews covered B02 callbacks and failure/replay integrity.
Readiness follows sender readiness immediately before submission. Status
precedes bounded body completion. Transport failure preserves available
status and transmission. Invalid marks prevent body publication and an
unverified time response suppresses the listing. Valid slow clocks allow
metadata only. No native failure was induced.

A duplicate qualified key passed candidate decoding. The regression
failed before typed assessment decoding and passed afterward. Both
assessments require named objects and explicit nullable uncertainty.
Offline copies with changed headers, setup, request sum, duplicate
qualification or insufficient spacing all failed replay. Whole-report
anchors remain necessary against consistent rewrites.

Locked debug and release HTTP example 10/10 each including 500 ms and
one nanosecond over, late body, missing/reversed marks and checked sums.
Auth library and integration counts each profile for none, HTTP, WS,
orders, HTTP+WS, orders+HTTP, orders+WS and all were 3/18/37/10/51/42/69/89,
zero ignored. HTTP-disabled example rejection, disabled dependency
checks, HTTP-only release build, workspace rustfmt and scoped Clippy
with warnings denied (HTTP example and auth all features/targets) passed.

Independent Python recomputed both phase sums per route, spacing,
timestamp units, delta and both 500 ms decisions from the [repeat](RESULT.md#timing-repeat--2026-12-17-utc).
No threshold or G01 authority changed. Replay cannot remeasure timing.

## Public observation review

Three concurrent read-only reviewers covered transport and response
validation, numerical metadata and evidence replay. The coordinator
owned edits, all Cargo work and the single [observation](RESULT.md#public-testnet-observation--2026-12-17).

- **Transport.** The pinned B02 requests have empty bodies and no
  authentication. Fresh connections, bounded responses, no redirect
  following, one-second spacing and stop-on-clock-failure match the
  procedure. Preserve transmission and bounded I/O diagnostics on
  transport failure. That path was not exercised against the venue.
- **Structure and arithmetic.** The candidate accepted positional arrays
  in place of named objects. The new negative control failed before
  correction. Require objects at every named boundary, reject crossed
  control fields and decode the original bytes for duplicate typed fields.
  Decode positive precision and limits exactly and retain decimal spelling.
  Verify nested time units independently of the clock RTT threshold.
- **Replay.** Require the original executable hash, monotonic timing and
  derived clock decision. Preserve nanosecond duration and allow a
  separate 136 KiB report bound. Replaying the original captures succeeded.
  Offline copies with changed build digest, qualification, elapsed time,
  response bytes or spacing each failed. Hashes establish byte identity
  against the recorded anchors. They cannot authenticate the venue on
  their own, prove wall-clock accuracy or measure a past interval anew.

The current guide, server-time and instrument source files on the
Bybit documentation master branch were byte-identical to the three
[reference inputs](PUBLIC-SPOT.md#reference-inputs) at `97c75d6e`.
The listing's legacy minOrderQty `0.000001`, maxOrderQty `10` and
maxOrderAmt `1999999999` are deprecated. Do not treat them as independent
current constraints. postOnlyMaxLimitOrderSize `50` supplies no
post-only acceptance. The independent current maxima are both 10.
No base-denominated minimum was derived from the amount threshold.

The [synthetic helper](../../../workshop/components/connectivity/auth/src/sample.rs)
uses tick 0.01, lot 0.001 and quote step 0.01. The observed tick and
precisions differ. Preserve those fixtures as synthetic and never
substitute their assumptions for the observed listing or vice versa.
The public response did not establish a stable instrument revision,
fee rules, market sizing semantics, private readiness or permissions.

Treat the observation as historical immediately for admission purposes.
Review expired at capture completion (2026-12-17 00:16:21 UTC, local
clock to seconds). Require a new authorized observation before any
future reliance on current terms. Quantity ceilings can change and this
is a single sample. No additional read was attempted.

## Manifest review alongside 11.8

Independent review identified missing writer-loss semantics, incomplete
v1 scope checks, possible request ID reuse and an edge budget smaller
than the maximum walk. The [proposal](SOURCE-MANIFEST.md) now fences the
whole writer, binds aliases and scopes, requires per-lease request
uniqueness and quota proof, and uses a contiguous transitive page chain.
Examples distinguish foreign payload identities from invalid references
and specify the shared walk prefix. Bounds are proposed index costs,
not measured runtime allocations. Independent schema approval, issuer
construction review, a harness and measured storage remain outstanding.

## Independent ownership review alongside 11.4

**Disposition — retain for architectural approval only.** The architect
and coordinator reviewed the [draft](SOURCE-OWNERSHIP.md) against the
[offline contract](G05-A.md), the SDK request and the implemented
single-owner tracker. The fresh review confirmed the opt-in boundary and
identified two final clarifications on reply lookup and buffered frames.
Both are incorporated in the proposal.

| Issue | Proposed rule |
| --- | --- |
| Identity and provenance | A unique writer scope and table, complete lease including slot epoch, immutable source stamps and separate comparator epoch. Preserve original attempts, earliest effect, latest confirmation, fee and coverage provenance |
| Batch ownership | One retained operation with multiple local slots. Match the wire reply to its exact lease and request first, then validate item membership. Keep missing IDs absent |
| Retirement race | Invalidate callbacks and finalize retained dispatch evidence exactly once under the writer. Revocation must work at exhaustion. Distinguish cancellation before dispatch, unknown delivery and a proven peer receipt |
| Selective authority | Validate dependencies on authoritative reads and before publication. Preserve disjoint lanes. Retire topic continuity independently and fence buffered frames at receipt across resubscription |
| Lost placement | Require scoped association or refusal independent of the retired sender. Preserve original placement traces alongside the new amendment and recovery cases |
| Native evidence | Extend future manifests with causal schedules, aliases, dependencies, epochs and revocations. Independent session ordinals do not establish financial order |

Still open are implementation approval, issuer construction, bounds and
measured overhead, evidence schema version, native comparability and a
possible separate row revision interface. Existing environment gates
stand. No new venue or durable recovery decision follows from this review.

Local contract review against the supplied draft, actual G01–G04
interfaces, [capability register](CAPABILITIES.md) and
[assignment](01-bybit-testnet.md). Independent architectural approval
remains outstanding.

## Findings and disposition

| Draft gap | Reviewed decision |
| --- | --- |
| Synthetic operations described at venue level | Distinguish spot singles and linear perpetual batches at revision 1 from revision 7 preparation and typed products. Do not extend coverage to expiry, options or native effects by analogy |
| One owner for independently retiring transports | Keep one financial writer. Require independently fenced source leases, original attempt provenance, selective gaps and bounded correlation. The current G04 public interface cannot safely express this fully |
| Source pairs without revision rules | Require fact-specific comparability, distinguish row age from cutover and preserve gaps where ordering is unknown. Sequence and time ties cannot certify scope or completeness |
| Environment checks scheduled after implementation | Apply the stricter prerequisite before §B. Obtain separately authorized verification evidence or approve an explicit amendment before implementation. Keep later write approval distinct |
| Conflicting batch documentation | Retain the conservative option cap and test actual venue behavior separately by transport and operation |

## Offline trace review

1. Retiring P1 must close private continuity and dependent joins only.
   Current source_gap makes T1 offline too. Reconnecting to P2 changes the
   accepted owner and cannot restore T1. Preserve the outstanding slot.
2. On T1 expiry reject its late response and keep the attempt unresolved.
   A valid P1 fill still needs its own accepted owner and financial proof.
   A second placement would be a failure.
3. Interrupt the REST walk and invalidate its token. Retain committed
   facts and continue independently validated live observations. Verify
   the replacement walk through a fresh contiguous join. Current scan
   tokens solve stale pages within a tracker, not independent lane loss.
4. Two owners may issue the same request string. Check the original
   owner and namespace even if the numeric generation matches. Reserve
   independent identities before any send. Never predict a lost serial.
5. The supplied 11.3 regressions plus permutation, capacity and source
   controls demonstrate local behavior for comparable synthetic facts.
   They cannot establish a native comparator.

## Decisions still requiring evidence or approval

Review the narrow multi-owner interface and typed source leases before
coding. Resolve the native ordering witness, reset epochs, stable history
boundary and whether per-row revisions require a separate G04 interface.
Pin verified account-specific limits, fixture handling authority, resource
caps and permission expiry before admitting a cell. Obtain independent
sanitization and replay parity review for future native evidence.
No such permissions or evidence were available in this offline scope.
OKX remains deferred. Hyperliquid remains a separate proposal.
