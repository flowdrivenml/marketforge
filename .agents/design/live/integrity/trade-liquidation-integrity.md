# Trade and Liquidation Integrity

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Integrity |
| Family | Trade and liquidation integrity |
| Responsibility | Evaluate financial observation validity, uniqueness, ordering and coverage. |
| State ownership | Independent financial stream and applicable identity domain. |

Reuse equivalent integrity algorithms across trades and liquidations.

Preserve their distinct financial semantics, identity domains and native coverage guarantees.

Use the existing implementation under `engine/src/live/integrity/trades/` as an architectural and correctness reference.

Develop new implementations within Workshop without reproducing legacy runtime orchestration.

## 2. Integrity Capabilities

| Capability | Responsibility |
|---|---|
| Identity validation | Validate native identity and financial source association. |
| Deduplication | Detect previously accepted observations. |
| Conflict detection | Identify inconsistent observations sharing an identity. |
| Monotonic ordering | Detect numerical regressions. |
| Consecutive ordering | Detect discontinuities in consecutive identity domains. |
| Cross-sequence ordering | Evaluate broader sequence metadata. |
| Coverage evaluation | Establish the available evidence of financial completeness. |
| Generation fencing | Prevent obsolete acquisition or recovery results from modifying current integrity state. |

Expose independently consumable SDK contracts.

The end user selects optional integrity capabilities.

Disabling optional integrity must not disable mandatory protocol or financial validation.

## 3. Native Identity and Ordering

Support applicable identity domains:

- Numerical identifiers.
- Opaque identifiers.
- Market-scoped identifiers.
- Composite identifiers.
- Aggregate observation identifiers.
- Unidentified observations.

Preserve native identity scope and semantics.

Numerical identity does not imply consecutive allocation.

Sequence regression does not independently establish duplication.

Sequence discontinuity does not independently establish missing financial observations.

Allow equal cross-sequence values where permitted by the native protocol.

Do not infer missing-trade counts from identifier arithmetic unless explicitly supported by the native contract.

Individual and aggregated observations require distinct integrity contracts.

## 4. Deduplication Implementations

| Implementation | Applicability |
|---|---|
| `NoDeduplication` | Disabled or unsupported deduplication. |
| `HighWaterMark` | Strictly ordered unique numerical identities. |
| `BitmapWindow` | Numerical identities with bounded reordering. |
| `HashWindow` | Arbitrary and opaque identities. |
| `ContentAwareWindow` | Identity tracking with financial-content comparison. |

### 4.1 HighWaterMark

Maintain the applicable accepted numerical baseline.

Use constant-size state.

Only classify earlier identities as duplicates where the native ordering contract establishes that interpretation.

Otherwise report regression or uncertain identity status.

### 4.2 BitmapWindow

Maintain a bounded numerical identity interval and corresponding occupancy bitmap.

Parameterize window capacity.

Support repeated and out-of-order identities within the declared window.

Handle identities outside the retained interval explicitly.

### 4.3 HashWindow

Maintain bounded identity membership and eviction order.

Support numerical, opaque and composite identifiers.

Parameterize:

- Identity representation.
- Retention capacity.
- Maximum identity size.
- Eviction policy.
- Maximum batch size.

Avoid unnecessary string allocation and duplicate identity storage.

### 4.4 ContentAwareWindow

Distinguish:

- Previously accepted identical observations.
- Conflicting observations sharing the same identity.
- Previously unseen observations.
- Observations outside retained verification history.

Retain sufficient financial-content comparison evidence for the declared guarantee.

Hash collisions must not silently establish financial equivalence.

Do not use probabilistic membership alone to discard financial observations.

## 5. Coverage Evaluation

Distinguish:

- Continuity verified within the declared identity domain.
- Confirmed missing observations.
- Suspected discontinuity.
- Unverified coverage.
- Native feed coverage limitations.
- Truncated deduplication history.

Bounded deduplication does not establish global historical uniqueness.

Identity eviction does not independently establish a financial data gap.

Coverage guarantees must reflect native feed semantics and available evidence.

## 6. Liquidation-Specific Constraints

Reuse trade integrity algorithms only where compatible with liquidation feed semantics.

Liquidation feeds may provide:

- Individual liquidation observations.
- Aggregated observations.
- Sampled observations.
- Bounded reporting windows.
- Observations without stable identifiers.

Do not assume complete liquidation coverage, consecutive identities or historical recoverability.

Do not deduplicate observations solely because their timestamps, prices and quantities are identical.

Do not interpret native sampling or aggregation as transport-level data loss.

Verify capabilities against official exchange documentation and captured native messages.

## 7. Integrity Response Policies

Separate integrity detection from response selection.

| Policy | Behavior |
|---|---|
| `ReportAndContinue` | Report applicable integrity evidence without suspending admission. |
| `DiscardDuplicate` | Suppress verified duplicate observations. |
| `RejectInvalid` | Reject invalid or conflicting observations. |
| `SuspendAdmission` | Suspend acceptance pending resolution. |
| `RequestRecovery` | Request a compatible recovery operation. |

Recovery execution remains external.

Do not assume every integrity violation is recoverable.

Do not claim restored financial coverage without sufficient reconciliation evidence.

## 8. State and Lifecycle

Maintain integrity state independently for each authoritative identity domain.

Preserve applicable source ordering and acquisition-generation semantics.

Reject obsolete acquisition and recovery results.

Define identity retention and baseline behavior across reconnections according to native identity semantics.

Do not automatically discard valid deduplication history merely because a physical connection changes.

Where atomic batch admission is required, validate candidate state before committing accepted identities and ordering baselines.

Rejected observations must not advance authoritative accepted state.

## 9. Static Specialization

Resolve integrity capabilities and implementations statically.

Support zero-sized disabled policies.

Eliminate unused:

- Identity extraction.
- Sequence extraction.
- Metadata storage.
- Deduplication state.
- Ordering checks.
- Coverage calculations.

Permit integrity metadata to be discarded after its final required consumer.

Avoid mandatory allocation, synchronization, dynamic dispatch and intermediate collections.

Do not require existing canonical representations.

## 10. Verification

Establish reusable contract-specific conformance suites covering:

- Identity scope and validation.
- Duplicate recognition.
- Conflicting identities.
- Duplicates within batches.
- Identity-window eviction.
- Numerical regression and discontinuity.
- Valid equal cross-sequence values.
- Generation transitions.
- Rejected batch state preservation.
- Coverage classification.
- Disabled capability behavior.

Reuse applicable legacy test cases and independently established native protocol fixtures.

Benchmark identity lookup, insertion, eviction, batch processing, memory consumption and complete integrity processing latency.

Compare implementations only under equivalent integrity guarantees.

## 11. Implementation Priorities

1. Identity and ordering SDK contracts.
2. Statically disabled integrity policies.
3. Numerical high-water-mark implementations.
4. Bounded numerical bitmap implementations.
5. Bounded hash-based implementations.
6. Content-aware conflict detection.
7. Coverage evaluation and response policies.
8. Trade and liquidation protocol integration.
9. Shared conformance and comparative benchmarks.

Implement only policies applicable to verified native feed contracts.

Keep recovery, publication, recording and observability independent.
