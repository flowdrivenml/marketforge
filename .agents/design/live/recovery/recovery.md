# Financial Recovery

## 1. Component Model

| Family | Responsibility |
|---|---|
| Trade recovery | Recover missing financial observations and reconcile history. |
| Depth recovery | Restore valid market state through authoritative synchronization. |

Reuse applicable algorithms and test cases from legacy Live.

Reference implementations:

- `engine/src/live/recovery/`
- `engine/src/live/stream/source/trade_*.rs`
- `engine/src/live/stream/source/depth_recovery.rs`
- `engine/src/live/integrity/depth/`

Develop new implementations within Workshop and reusable contracts within SDK.

Do not reproduce legacy runtime orchestration.

## 2. Recovery Policies

| Policy | Responsibility |
|---|---|
| `NoRecovery` | Disable automatic financial recovery. |
| `HistoricalTradeRecovery` | Acquire and reconcile missing historical trades. |
| `RestSnapshotRecovery` | Restore depth through REST snapshot synchronization. |
| `WebSocketSnapshotRecovery` | Restore depth through authoritative WebSocket snapshots. |

The end user selects compatible recovery policies.

Disabling recovery must not cause invalid financial state to be reported as authoritative.

## 3. Shared Recovery Capabilities

Reuse applicable implementations for:

- Recovery request construction.
- Historical pagination.
- Bounded live-message buffering.
- Request correlation.
- Acquisition-generation and attempt fencing.
- Reconciliation.
- Timeout and failure handling.

Parameterize applicable:

- Maximum pages and records.
- Buffer message and byte capacity.
- Recovery deadline.
- Retry limits and backoff.
- Native or decoded buffer representation.

Reuse existing HTTP, WebSocket, decoding and normalization components.

Equivalent acquisition requests may share results where compatible. Financial reconciliation and recovery authority remain independent.

## 4. Trade Recovery

Support recovery only where historical endpoint semantics permit reliable reconciliation.

Recovery procedure:

1. Preserve the accepted integrity baseline and discontinuity evidence.
2. Retain triggering observations and buffer subsequent live observations.
3. Acquire applicable historical records using native pagination.
4. Validate historical coverage against the recovery interval.
5. Reconcile historical, triggering and buffered observations.
6. Detect duplicates and conflicting identities.
7. Validate the complete candidate against integrity requirements.
8. Commit accepted observations and resume ordinary admission.

### Consecutive Numerical Identity Recovery

Reuse the legacy numerical reconciliation pattern where applicable.

Historical acquisition must independently cover the interval from the first uncommitted identity through the triggering boundary.

Buffered live observations may extend the reconciled history but must not conceal insufficient historical coverage.

Do not assume consecutive numerical identifiers, equivalent REST/WebSocket semantics or historical completeness without native protocol guarantees.

Individual and aggregated trade recovery require separate compatibility guarantees.

## 5. Depth Recovery

### REST Snapshot Recovery

1. Invalidate affected authoritative state.
2. Begin a bounded buffer of incoming incremental updates.
3. Acquire an authoritative REST snapshot.
4. Validate the snapshot and applicable sequence baseline.
5. Establish the protocol-specific snapshot bridge.
6. Apply compatible buffered updates in required order.
7. Commit reconstructed state and resume ordinary processing.

Reuse the synchronization policies defined in depth integrity.

### WebSocket Snapshot Recovery

Obtain a new authoritative WebSocket snapshot through the applicable native mechanism.

Resubscribe or reconnect only where required.

Stage the snapshot until required bridging and validation are complete.

### Constraints

- Never expose partially reconstructed state as authoritative.
- Reject obsolete snapshots and recovery results.
- Preserve declared depth coverage.
- Do not silently discard required buffered updates.
- Failed bridging or buffer exhaustion invalidates the recovery attempt.

Restoring valid current book state does not restore missing historical depth observations.

## 6. Recovery Authority

Integrity detects financial discontinuities and determines applicable admission restrictions.

Recovery acquires and prepares replacement or reconciled observations.

Integrity and market-state components retain authority over committed financial state.

Where downstream delivery guarantees are required, coordinate recovery completion with successful delivery.

Do not interpret successful HTTP acquisition as successful financial recovery.

## 7. Static Specialization

- Resolve compatible recovery policies statically.
- Exclude disabled recovery machinery.
- Allocate recovery buffers only where required.
- Avoid recovery-specific overhead during ordinary processing.
- Avoid mandatory intermediate canonical representations.
- Avoid parsing and reserializing REST responses.
- Preserve original reception timestamps where required.
- Avoid mandatory tasks, queues and synchronization.

## 8. Verification

Establish reusable conformance cases covering applicable:

- Pagination progression and termination.
- Incomplete historical coverage.
- Duplicate and conflicting observations.
- Historical/live reconciliation.
- Snapshot bridging and buffered replay.
- Obsolete generations and attempts.
- Capacity exhaustion and timeouts.
- Failed recovery and state preservation.
- Successful restoration of declared financial guarantees.

Verify endpoint availability, authentication requirements and recovery semantics against official exchange documentation and native fixtures.

Do not enable unsupported recovery paths.

Compare equivalent recovery implementations through Workshop benchmarks.
