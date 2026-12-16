# Independent-source manifest v2 — proposed evidence contract

Review only. This extends the [ownership proposal](SOURCE-OWNERSHIP.md)
for offline evidence. No reader, runtime, native capture or SDK change
is authorized. [G05-B entry conditions](G05-A.md#entry-decision-for-b)
remain in force.

## Compatibility and admission

Keep each [v1 session](G05-A.md#manifest-v1) immutable. A separate
`marketforge.execution.sources/2.0` index references those sessions,
the writer schedule and a separate expectation file. A v1 reader can
still replay its own session. It must not infer cross-source authority
from a shared evidence-set alias, and cannot consume the v2 index.
A v2 reader may admit v1 alone for single-source results only. Require
exact supported versions on the index, records, sessions and comparator
profile. Reject unknown versions, fields, missing keys, duplicate keys,
alias collisions, out-of-range values and dangling references before replay.
A changed schema needs explicit reader support and a new reviewed digest.
Do not invent epochs, missing dispatch events or causal order to migrate
old evidence. Incomplete historical sets remain usable within v1 scope.

Proposed encoding is bounded UTF-8 JSON. Hash the exact bytes of each
artifact with SHA-256, with independently pinned index digest outside
the bundle. Preserve v1 payload hashing, redaction, mutation parent and
origin checks. Synthetic, mutated and sanitized observations retain
their own provenance. Mixed evidence cannot promote synthetic facts.
Bind expectations to the schedule and session digests. A changed schedule
is a separate trace even when all response bytes match.

| Required index field | Contract |
| --- | --- |
| `version, evidence_set_id, scope, profile` | Exact index version, stable set alias, environment and trading account scope, instrument and terms revision, pinned comparator and resource profile versions and hashes |
| `issuer, table, writer, placements` | One issuer incarnation, table serial, writer scope serial and distinct placement serials within that scope |
| `sessions` | Session alias, v1 version and digest, lane, physical owner alias, namespace and generation. Bind every alias to exactly one source incarnation |
| `leases, grants` | Immutable tuples below, each with a unique alias. A declared grant is inactive until its recorded activation and readiness |
| `schedule, expectations` | Version, artifact digest, byte length and record count for each. The expectation header repeats the schedule digest and ordered session digests |
| `limits` | Checked upper bounds for every dimension below, within the independently approved profile |

Cross-check all v1 aliases against the index and schedule. Scope, owner,
lane, transport, namespace, generation, operation or topic and batch
positions must agree. Keep a foreign identity submitted by a negative
test in the referenced payload as inert observed data. The event itself
uses a valid local reference. Never resolve a foreign alias as authority.

Use positive unsigned 64-bit counters for serials, generations and epochs,
zero-based indices for slots and item positions, and exact integers for
ordinals. Reject floating-point, boolean or string substitutes. Financial
decimals retain the original v1 spelling. An absent optional observation
is explicit null. No implicit defaults.

## Identity and selective authority

Propose a process-lifetime issuer registry with checked monotonic allocation
and opaque handles. A single issuer allocates non-reused table and writer
serials. Never construct a live identity from a manifest number or memory
address. A fresh replay maps each declared identity to a fresh local
handle once. Artifact aliases are scoped by evidence set and issuer
incarnation. Restart ends authority, including when numeric counters match.
No durable allocator or recovery across process death is assumed.

- A lease includes issuer, table, lane, slot, slot epoch and complete
  session owner. Reject duplicate live owners in a lane. Reuse requires
  a strictly greater slot epoch and fresh readiness.
- A grant includes the exact lease, capability, scope selector and
  capability epoch. Distinguish submit, reply, association, order lookup,
  order updates, execution updates, execution history and fee evidence.
  Record negotiated readiness evidence. A narrower topic may be revoked
  without retiring the socket. Regrant uses a higher epoch.
- Every lookup, action, scan and read names its writer, placement and
  required grant tuple set. The profile fixes required dependencies per
  fact family. Reject omissions and substitute grants. A walk pins its
  lookup grant, private overlap grants, filter digest, origin, comparator
  epoch and cutover before page one. Recheck all dependencies at each
  mutation, post-suspension continuation, publication and authoritative
  read. Immutable provenance survives loss of current authority.
- Record revocation cause, target and writer step. First invalidate the
  grant or all grants on a retired lease. Within that transition interrupt
  affected walks and finalize outstanding submissions once. No external
  callback can use a retired identity. A revoked submission keeps
  NotSent only with proof of no dispatch, Written with completed-write
  proof, otherwise Uncertain. Preserve earlier replies and fills.
  No resend. Unrelated grants remain eligible. Regrant cannot clear
  interrupted coverage. On exhaustion revoke without allocating a new
  epoch, permanently disable reuse and retain gaps.
- Revoking the writer invalidates the entire table, every lease, walk
  and callback token and all active views in one transition. Finalize
  pending dispositions before exposing that loss. A new writer needs
  new identities, fresh association and independent coverage proof.
  Preserve the retired trace as history only.

## Schedule and barriers

Use a contiguous writer step starting at one. Each event supplies
`step, kind, placement, lease, grants, reference, phase, predecessors,
proof`. Reference a source record by session and ordinal, an operation
by placement and operation serial plus ordered attempt and item slots,
or a walk by placement, walk serial and cursor ordinal. Use null only
for inapplicable fields. Record physical request ID only when returned.
Without it require an exclusive direct handle or leave the item unresolved.
Forbid request ID reuse within a submitting lease even after completion.
Keep a bounded request index through lease retirement. Refuse further
dispatch on exhaustion. One pending Trade operation per owner.
Validate cardinality and unique
selectors before committing any item.

The closed event kinds are activate, ready, reserve, dispatch, peer-receipt,
write-complete, receive, cancel, revoke, finalize, begin-walk, page,
commit and read. Phase distinguishes reserved, possible-write, written
and finalized operations. Record direct predecessor step IDs and the
evidence for each edge (writer transition, same-session ordinal, byte
boundary or synthetic peer barrier). Every edge points strictly backward.
Check mandatory edges independently of the submitted list. Preserve
session receipt order even where application commits are reordered.
Reject missing, cyclic or inconsistent schedules. A valid schedule may
deliberately deliver a stale callback whose expected outcome is rejection.

1. Reserve all slots as one atomic vector before dispatch. Include shared
   quota admission in its proof and require eligibility at dispatch.
   Failure permits no item transmission. Record the dispatch boundary before
   any possible write. Peer receipt and flush completion independently
   depend on dispatch. Either can precede the other. A reply received
   during blocked flush can qualify. A previously buffered frame cannot.
2. Stamp receipt with the proven source and topic epoch at the byte
   boundary including transport, TLS and codec buffers. Processing time
   cannot relabel a frame. Without proof of separation leave a gap.
3. Link a response commit to original dispatch, eligible receipt and
   current grant checks. For cancellation after peer observation require
   an explicit peer-receipt edge to cancellation. Finalization references
   the winning cancellation, retirement or completion. Race losers
   cannot finalize again. Each page follows its walk and cursor chain.
   Commit references the last page, the live overlap barrier and a
   complete cutover proof. Earlier page dependencies are transitive
   through the contiguous cursor chain. Reservation covers the entire
   batch with one predecessor edge. If mandatory dependencies cannot be
   represented within the edge limit, refuse admission.
4. Writer order serializes decisions only. Compare financial facts within
   the same scoped domain, comparator version and reset epoch with a
   pinned proof of comparability. Reject stale effects, deduplicate equal
   facts and quarantine incompatible ties. Unknown or incomparable facts
   stay unresolved. Keep effective date, confirmation, cumulative report,
   execution identity, fee revision and coverage boundary separate.
   A watermark cannot date an individual fill.

Expectations record per step the admission or rejection reason, grants,
attempt disposition, outstanding lookups, order terms, cumulative and
identified quantities, fees by asset, gap families, published coverage
and synthetic outbound count. Distinguish structural rejection before
step one from a rejected observation within a valid trace.

## Synthetic examples

These are trace specifications for a future harness. Use issuer I1,
table 4, writer 8, placement 1 and distinct REST R, Trade T and private P
leases in slots 0, 1 and 2 at epoch 1. Each named capability starts
ready at epoch 1 after explicit activate and ready steps. Start with
a bound order of ten and a current order report at revision 11.
Each row starts independently except the explicit shared prefix below.

| Schedule or mutation | Required observation |
| --- | --- |
| Reserve amendment A, dispatch, peer observes A, receive correlated reply, commit ACK, then complete flush | Exactly one send. ACK is admissible while flush is pending. No new effective total or execution |
| Dispatch A, peer observes it, revoke T before write completion, cancel, then deliver reply and P fill F of 3 twice | Finalize once as Uncertain. Reject late reply. One fill totaling 3 and one outbound amendment |
| Begin R walk with P execution dependency, stage F, observe F live, commit with ordered cursor chain and complete boundary 2 | One F. Order report revision 11 stays independent of coverage 2 |
| Repeat the preceding walk through live F, revoke P executions before commit, regrant at epoch 2, deliver buffered epoch 1 bytes | Walk cannot publish. Preserve committed F and execution gap. Order and T grants remain eligible |
| Change issuer to I2 on a callback, or reuse slot 1 at epoch 2 with matching request number | Reject foreign or stale callback without consuming a current attempt |
| Omit a mandatory P dependency, move a peer barrier before dispatch, reuse a step or substitute an unpinned v1 session | Reject the bundle before replay |
| Commit F, then supply incomparable fee epochs or a second F with a different price | Keep original quantity. Require authoritative resolution of the affected dispute |
| Reach maximum epoch and revoke, then attempt regrant | Retirement succeeds, replacement fails closed, no extra sends |

## Bounded costs

Proposed synthetic review profile only. Permit 8 sessions and live slots,
64 lease incarnations, 128 grant incarnations, 8 dependencies per fact,
64 operations and request IDs of at most 16 items per operation, 8 walks of 64 pages, 4096 retained
facts, 8192 schedule steps and 16 predecessor edges per step. Limit aliases
to 512 of at most 64 bytes, payloads to 64 KiB each, nesting to 16,
aggregate input including expectations to 32 MiB. Preflight checked
products, lengths and aggregate counts before allocation. Include v1
records and every replay mutation in the byte budget. Refuse oversize
sets atomically. Exercise zero, exact and one-over limits separately.

With 32-bit checked indices, predecessor references cost at most 512 KiB
and fact dependencies 128 KiB. These are index arrays only. Budget
session bytes, aliases, provenance, item records, expected states,
cursor history, overlap, parser storage and allocator overhead separately
before adopting a runtime layout. A bounded pass over steps and edges
checks order. A grant check visits at most eight dependencies. Revocation
invalidates a slot directly and may inspect all bounded pending operations
and walks. Pre-reserve finalization and loss records. Never evict unresolved
facts or allocate during retirement. Actual layout, issuer construction
review and measurements remain prerequisites to implementation.
