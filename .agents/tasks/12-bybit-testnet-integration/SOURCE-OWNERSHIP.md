# G04 amendment draft — Independent execution sources

**Review only. No implementation approved.** This proposal addresses the [ownership gap](G05-A.md#ownership-decision) at `dfdc2cb6`. It grants no implementation or exchange access. [G05 §B entry conditions](G05-A.md#entry-decision-for-b) remain separate.

## Proposed interface

Keep [Scope::tracker](../../../workshop/components/execution/src/lifecycle/mod.rs) and its single-owner API unchanged. Add an opt-in `ScopedTracker` over the same private financial state transitions. One writer owns each placement. One bounded `SourceTable` belongs to the account and environment. The writer serializes table changes and financial mutations. Never expose mutable access to the underlying tracker.

| Proposed operation | Contract |
| --- | --- |
| `SourceTable::activate(lane, owner) -> Result<Lease>` | Allocate a free slot for REST, Trade WS or private WS. The opaque lease binds a non-reusable table identity, slot, checked slot epoch, lane and exact `Owner`. Permit several physical connections per lane. Reject duplicate active owners within a lane. |
| `ready(lease, capabilities)` and `retire(lease, cause)` | Validate the original lease. Grant only negotiated capabilities. Retirement revokes them atomically. Replacement starts unready with a fresh epoch. Reject exhausted counters without wrapping. |
| `Scope::scoped_tracker(terms, sources, limits)` | Bind an independent placement lifetime to the table identity and matching account. Supply the same table by reference to every subsequent operation, including authoritative reads. |
| `reserve_from(lease, slot, intent) -> Result<Attempt>` | Check order capability. Store the submitting lease on the action and its original owner in `ActionState.owner`. Reserve every slot before dispatch. |
| `bind_from`, `transmit_from`, `record_from` | Require the reserved attempt and submitting lease. Match actual request ID, operation and slot. Allow absent ID only for independent direct correlation. Never infer a serial. |
| `report_from`, `fill_from`, `resolve_from`, `snapshot_from` | Require the emitting lease, authorized fact family, independently bound order or action and comparable revision. Preserve that lease alongside the original source owner on report, execution, fee and resolution stamps. |
| `begin_from(rest, dependencies, boundary) -> Result<ScanToken>` and `page_from(rest, token, cursor, rows, last)` | Bind the walk to the placement, REST lease, scan serial and exact private continuity dependencies. Validate again before publishing the last page. |
| `associate_from`, `refused_from` | Require an independently proven exact submission, current lookup lease and bound account and instrument. Preserve the original submission lease even if retired. A lost placement may have no venue ID. Never synthesize one from a client ID or an empty result |
| `interrupt_from`, `gap_from` | Invalidate the exact walk or affected capability and dependent continuity. Validate placement, table, lease, dependency epochs and token before changing state |
| `view_from`, action and execution lookups | Require a live writer and the matching source table for every authoritative read. Mark retained historical facts and unresolved outcomes explicitly. A stale dependency cannot confer authority through an accessor |

### Identity and retention

Each table has a process-unique checked issuer identity. Bind each
placement, attempt and scan token to that issuer, a unique writer scope
and a non-reused placement serial. Never accept a token from a second
scope with the same numeric counters. The complete lease identity includes
table, lane, slot **and** slot epoch in addition to the complete physical
owner. Slot reuse cannot change a retained stamp. Keep immutable source
identity for association, refusal, earliest effect, latest confirmation,
order report, original execution, fee enrichment, coverage and rejection.
Keep the financial rejection key independent of receipt provenance when
the comparator proves equivalence. Bound provenance at admission, including
the rejected fact index. Never retain a borrowed pointer to a recycled slot.

One outbound operation owns one pre-reserved record and a bounded vector
of attempts in wire order. Bind its actual wire ID when available. Resolve
a reply by the exact submitting lease and unique request identity first,
then validate operation, item cardinality, selectors and slot mapping.
A peer need not echo local attempt IDs. Reject ambiguous reuse within a
lease, including delayed replies. Never use a guessed serial. ID-free
direct correlation requires an exclusive retained operation handle.
On a reservation failure unwind only demonstrably unused reservations.
A shared operation reply can have independently unresolved items.

Provision bounds for source slots, dependency sets, pending requests,
scans and retained provenance before activation. Charge shared quotas
before dispatch and keep one outstanding operation per Trade owner.
Use the complete lease and the two-stage lookup above. The attempt
vector and local item positions are retained by the writer.
Keep the SDK request unchanged. Do not assign new owners to old callbacks.

Recheck active lease, scope, capability and operation binding at mutation after every suspension. Keep original provenance after slot reuse. Consume local cancellation disposition once at retirement. Before dispatch record `NotSent` only with proof. After possible dispatch retain `Uncertain` unless a completed write is known. Late callbacks cannot upgrade either outcome. No transport retry.

### Retirement linearization

Retain the dispatch phase and cancellation disposition on the operation
record independently of the awaiting future. Serialize dispatch and
retirement with the same writer. Retirement first makes the lease
ineligible for external callbacks. Within that transition, use an internal
one-shot finalizer on each pending operation, then expose the retired state.
This finalizer needs neither an active lease nor fresh capacity. It cannot
run a second time via cancellation, late completion or slot replacement.
Never downgrade a known written item. Preserve a recorded reply and leave
uncertain effects unresolved. Fail closed on epoch exhaustion while still
revoking old capabilities. A retired slot with no successor is valid.

## Selective loss and recovery

Track dependencies per fact family. On retirement invalidate the source entry first. Check dependencies before any authoritative read or mutation, so even a placement with no new messages observes the gap immediately. Keep a lost dependency unresolved until independent coverage restores it. A new ready lease alone cannot clear it.

- Private loss fences affected order or execution continuity and interrupts dependent scans. Keep independent Trade replies admissible. Withhold unproven residuals and preserve terminal executable zero.
- Trade loss retires its outstanding replies. A separately bound private fill remains admissible. Preserve action uncertainty until exact effect evidence.
- REST loss invalidates that client's requests and walks. Discard incomplete staging. Keep committed evidence, live observations and unrelated walks.
- Whole-writer loss fences every lease and token. Require fresh association and coverage before re-establishing financial authority.

Treat topic loss, overflow and lost sequence continuity as revocation
even when the socket survives. Fence the affected family with a checked
capability epoch and bind that epoch into every dependency. A new
subscription starts a new epoch without restoring prior coverage. At
each authoritative read, mutation and final join validate all required
epochs against the table under the writer's serialization boundary.
Bind callbacks to the epoch at proven receipt, including bytes buffered
by TLS, the WebSocket codec and application queues. Never tag an old
frame with a new epoch on delivery. If separation is unprovable, keep
the gap until a new connection or independent cutover establishes it.
Disjoint topic and lane dependencies remain valid. Preserve the loss
until an independent point proof or complete joined scan restores that
specific family. Withdrawal of an unrelated capability cannot discard a
valid pending reply.

Fix the origin, filters, instrument revision, private dependencies and
inclusive cutover before each walk. Validate contiguous pages with
bounded overlap and cursor history. An empty page with a continuation
cursor cannot end the walk. Close only the gaps supported by the join.

Separate slot epoch, financial comparator epoch, row revision and inclusive coverage boundary. A scan boundary alone cannot date a row. If the current [page contract](../../../workshop/components/execution/src/lifecycle/ledger.rs) cannot represent both revisions, leave a gap and review the row interface separately.

## Proposed synthetic trace oracles

T, P and R denote Trade, private and REST leases. Start with one bound placement of 10 base units unless the trace tests dispatch. Record decisions, distinct fills, gap reasons, coverage, active scan and outbound count after each step. Count outbound order operations at a synthetic peer, excluding the initial placement. Use a barrier after peer receipt of the single amendment in each of the first two traces. Require exactly one amendment and no orders during recovery.

| Trace | Expected state |
| --- | --- |
| Retire P1 during a T1 amendment, then deliver P1 push, T1 ACK and P2 readiness | Stale P1 has no effect. T1 ACK is correlated once. The amendment effect and private coverage remain unresolved. |
| Retire T1 after peer receipt but before the local write completes, deliver late ACK then valid P1 fill A of 3 twice | No ACK accepted. One identified fill of 3. No inferred amendment or second send. |
| Stage R1 page, receive P1 fill B, retire R1, complete stale walk, restart on R2 with B | Stale token cannot publish. B remains counted once. Only a complete proven R2 join restores coverage. |
| Reuse request ID and generation on distinct physical owners, then recycle a slot | Crossed replies and old leases fail without touching the matching attempt. Only the exact live origin advances it. |
| Exhaust source slots or batch reservations, then race cancellation with retirement | Zero sends on failed reservation. One final disposition per dispatched item. No automatic resend. |
| Lose a placement reply before association, then replace the submitting owner | Retain the original attempt, no resend. Independently prove association or refusal on a current read lease. Admit no unbound fill. Repeat both original [placement traces](G05-A.md#offline-acceptance-traces) |
| Cancel before dispatch, interrupt an unknown write, then race both with retirement | Zero sends before dispatch. Zero or one peer receipt in the unknown case, always Uncertain without stronger proof. One finalization per slot including mixed batches |
| Lose only execution continuity while a final page awaits publication | Reject that join and stale updates. Preserve order and Trade continuity. New topic readiness alone leaves the execution gap |
| Buffer a P1 push, revoke its topic, resubscribe on the same socket, then dequeue | Old bytes cannot cross into the new topic epoch. Without a proven boundary keep the gap and require fresh authority |
| Exhaust epochs, reuse slot numbers across tables and cross tokens from two scopes | No counter wrap, alias or accidental authority. Retirement still completes without allocation |

For a future offline harness, bind every trace to the [manifest](G05-A.md#manifest-v1) using one evidence-set alias, separate source records and distinct expected outcomes. Verify byte hashes, redaction, ordering and mutation provenance before replay. Test zero, exact and excess capacities, stale callbacks after suspension, independent retirements in both orders and the unchanged single-owner suite. Account for bounded table entries, dependencies and retained provenance. Review the API and resource costs before integration.


Extend the manifest proposal before implementing that harness. Record
issuer and table aliases, slot and capability epochs, dependencies,
dispatch phases, revocations and the writer's cross-lane event order.
Include explicit causal barriers linking receipt, dispatch, cancellation
and commit across sessions. Per-session ordinals do not establish that
schedule. The writer order is never a financial revision. Review the
schema version, bounded costs, issuer construction and compatibility
before adoption. No change to SDK, G04 code or native access is implied.
