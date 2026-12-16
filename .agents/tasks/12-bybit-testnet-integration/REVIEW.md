# G05 §A review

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
