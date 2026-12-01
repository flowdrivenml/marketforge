# 09 — Bootstrap Verification

## 1. Status

Status: Architectural reference — deferred implementation.

Bootstrap development must begin after Live PostgreSQL recording
has been implemented, verified and exercised using actual
financial market data.

This document establishes the verification requirements for
the standalone Bootstrap executable and its integration contracts.

Detailed Live runtime integration verification belongs to the
corresponding Live development milestones.

---

## 2. Objective

Establish that Bootstrap can reliably prepare financial
initialization history using:

- Existing Historical Pipeline publications.
- Recent PostgreSQL recordings.
- Committed Live-generated financial segments.

Verify that Bootstrap:

- Invokes the existing Pipeline correctly.
- Exports recorded financial observations accurately.
- Reconciles compatible financial histories.
- Identifies financial gaps and conflicts.
- Preserves existing financial integrity evidence.
- Organizes committed artifact references.
- Reports exact preparation boundaries.
- Communicates structured results to Live.
- Respects externally granted resource constraints.

Bootstrap verification must not become a replacement for
existing Historical or Live financial verification.

Reuse established test infrastructure wherever appropriate.

---

## 3. Development Prerequisites

Before beginning Bootstrap implementation, verify the
availability of:

| Prerequisite | Required |
|---|---|
| Historical acquisition | Yes |
| Historical normalization | Yes |
| Historical Merge | Yes |
| Historical Convert | Yes |
| Historical Pipeline | Yes |
| Live Source integrity | Yes |
| Live financial processing | Yes |
| PostgreSQL recording | Yes |
| Durable recording positions | Yes |
| Recording continuity evidence | Yes |
| Recorded depth reconstruction | Yes |
| Actual recorded market data | Yes |

Inspect the actual repository before defining executable
verification requirements.

Do not assume that the earlier architectural inspection
remains authoritative.

Spectra, feature engineering and machine learning are not
prerequisites for initial Bootstrap development.

---

## 4. Verification Boundaries

Distinguish four verification levels.

### Level 1 — Deterministic Bootstrap verification

Exercise individual export, reconciliation, publication and
communication behaviors using controlled inputs.

### Level 2 — Actual recorded-data verification

Exercise Bootstrap using real PostgreSQL recordings and
verified Historical publications.

### Level 3 — Standalone process integration

Exercise the actual Bootstrap executable, existing Forge
Pipeline and NDJSON communication using a controlled
parent-process test harness.

### Level 4 — Live integration verification

Exercise the actual Live Bootstrap Manager, Segment Manager,
resource allocation and continuous handoff.

Level 4 belongs primarily to Live development.

The standalone Bootstrap executable must not depend on the
complete Live integration implementation to be independently
verified.

---

## 5. Existing Infrastructure Reuse

Inspect and reuse applicable:

- Rust test infrastructure.
- Historical job fixtures.
- Recorded Historical publications.
- PostgreSQL integration fixtures.
- Financial reference calculations.
- Canonical publication readers.
- Publication verification mechanisms.
- Pipeline execution tests.
- Bounded test execution utilities.

Do not introduce another generic testing framework.

Existing tests should continue to establish correctness
within their respective financial subsystems.

Bootstrap tests should concentrate on the integration
boundaries that Bootstrap introduces.

---

## 6. Financial Test Data

Use both deterministic fixtures and actual financial recordings.

### 6.1 Deterministic Fixtures

Controlled fixtures should exercise:

- Exact overlapping trades.
- Conflicting trade identities.
- Missing observations.
- Missing recording positions.
- Depth initialization.
- Depth invalidation.
- Recording epoch changes.
- Duplicate segment notifications.
- Incompatible financial representations.

These fixtures establish reproducible correctness behavior.

### 6.2 Actual Financial Data

Recorded-data verification must use actual:

- Historical exchange publications.
- Live PostgreSQL recordings.
- Financial instrument specifications.
- Applicable Source integrity evidence.

Prefer representative financial workloads containing:

- Multiple exchanges.
- Spot instruments.
- Linear derivatives.
- Inverse derivatives.
- Trade observations.
- Depth observations.
- Conversion reference trades.

Do not require every possible instrument or exchange profile
to participate in every verification scenario.

### 6.3 Data Availability

If required recordings or Historical publications are
unavailable, report the corresponding verification as blocked.

Do not fabricate financial recordings and describe them
as actual exchange observations.

---

## 7. Historical Pipeline Integration

Verify that Bootstrap obtains Historical financial history
exclusively through the existing Pipeline.

```text
Bootstrap
    │
    ▼
Minimal Pipeline recipe
    │
    ▼
Forge Pipeline
    │
    ▼
Verified financial publications
```

Required verification includes:

- Valid recipe construction.
- Correct financial instrument selection.
- Correct requested interval.
- Correct data channels.
- Correct requested financial output.
- Required initialization context.
- Existing configuration inheritance.
- Explicit financial compatibility requirements.
- Existing completed-work reuse.
- Structured Pipeline result handling.

Verify that Bootstrap does not independently orchestrate:

```text
marketforge-normalize
marketforge-merge
marketforge-convert
```

The Pipeline remains responsible for those operations.

### Configuration ownership

Verify that Bootstrap does not independently resolve
operation-specific Forge configuration.

Authorized resource overrides supplied by Live must be
passed through the supported Pipeline interface.

Persistent user configuration must remain unchanged unless
an explicitly authorized operation requires modification.

---

## 8. PostgreSQL Export Verification

Verify that Bootstrap exports the exact authorized recorded
financial population.

### Required checks

- Correct recording stream identity.
- Correct database environment.
- Correct instrument identity.
- Correct recording epoch.
- Correct committed position range.
- Deterministic recorded ordering.
- Complete logical financial events.
- Exact financial serialization.
- Preserved nullable values.
- Preserved original financial provenance.
- Preserved applicable integrity evidence.

Compare exported Parquet data against its actual PostgreSQL
input population.

Do not establish export correctness solely by comparing
physical row counts.

### 8.1 Numeric Preservation

Verify exact representation of:

- Nanosecond timestamps.
- Decimal prices.
- Decimal quantities.
- Native sequence identifiers.
- Recording positions.
- Optional financial fields.

Do not use floating-point conversions for exact financial
values.

### 8.2 Concurrent Recording

Execute export while additional recordings are being committed.

Verify that:

- The authorized export boundary remains stable.
- New inserts do not alter the selected export population.
- Required recording ranges remain protected.
- Newly committed observations remain available for catch-up.
- Export does not unnecessarily interfere with recording.

---

## 9. Trade Reconciliation Verification

Verify representative Historical and recorded trade histories.

### Exact overlap

```text
Historical:  1 2 3 4 5
Recorded:        4 5 6 7

Expected:    1 2 3 4 5 6 7
```

The identifiers are illustrative.

Actual correspondence must follow the native financial
identity contract.

### Required cases

| Case | Expected behavior |
|---|---|
| Compatible overlap | Retain one logical execution |
| Distinct trades with identical values | Preserve both |
| Conflicting native identity | Report conflict |
| Known missing observations | Report incomplete coverage |
| Unknown trade continuity | Preserve unverified classification |
| Aggregated versus individual trades | Report representation limitations |
| Different instruments sharing a symbol | Do not reconcile |
| Different receive timestamps | Apply established correspondence rules |

Verify that reconciliation preserves the original financial
population and provenance.

Do not use timestamp equality alone as a deduplication
mechanism.

---

## 10. Depth Reconciliation Verification

Verify that recorded and Historical depth observations retain
their actual financial reconstruction semantics.

Required cases include:

- Complete initial snapshots.
- Atomic incremental updates.
- Native price-level deletion.
- Compatible snapshot transitions.
- Missing updates.
- Missing initialization context.
- Native sequence discontinuity.
- Replacement snapshots.
- Book invalidations.
- Source generation changes.
- Different retained depth coverage.
- Timestamp regression with valid causal dependencies.

### Independent book reconstruction

Where applicable, independently reconstruct the book from
the prepared observations.

Compare:

- Native bid levels.
- Native ask levels.
- Exact quantities.
- Level identity.
- Snapshot replacement.
- Level deletion.
- Book generation.
- Applicable sequence evidence.

A matching final book does not independently establish
complete intermediate financial history.

Verify that reconstruction resets remain distinguishable
from uninterrupted financial continuity.

---

## 11. Integrity Policy Verification

Bootstrap must support preparation policies with different
tolerance for financial coverage limitations.

Conceptual policies include:

```text
report_only
stop_on_gap
stop_on_conflict
strict
```

The final policy representation must follow the implemented
Bootstrap configuration contract.

### 11.1 Report-Only Preparation

Verify that usable financial history can be prepared despite
reported coverage limitations where safe processing remains
possible.

The result may legitimately contain:

```text
Execution: completed
Integrity: incomplete
Continuation: pending
```

Do not classify this as an execution failure solely because
the available financial history is incomplete.

### 11.2 Configured Stop Conditions

Verify that preparation stops when a configured integrity
condition is violated.

The result must identify:

- Affected financial Source.
- Detected problem.
- Applicable policy.
- Reason preparation stopped.
- Available committed artifacts.

### 11.3 Unknown Coverage

Verify that unknown quantities remain unknown.

For example:

```json
{
  "missing_event_count": null
}
```

Do not substitute zero for an unknown missing-event count.

### 11.4 Non-Negotiable Correctness

A permissive integrity policy must not authorize:

- Fabricated financial observations.
- Silent numeric corruption.
- Invalid publication references.
- Concealed financial conflicts.
- Misrepresentation of incomplete data as verified.
- Unsafe depth reconstruction.

Bootstrap reports the actual quality of the available data.

Live determines whether the result is acceptable for the
requesting component.

---

## 12. Reconciled Publication Verification

Verify that Bootstrap produces compatible canonical inputs
that can participate in the existing Pipeline.

Required verification includes:

- Complete committed file inventory.
- Compatible financial schema.
- Preserved original Historical provenance.
- Preserved recording provenance.
- Correct logical event membership.
- Applicable ordering.
- Required reconstruction context.
- Coverage evidence.
- Reconciliation evidence.
- Exact preparation boundaries.

Verify that the Pipeline can consume the resulting
publication through its supported input contract.

Do not fabricate Historical archive provenance to make
recorded data satisfy an existing validator.

---

## 13. Financial Processing Compatibility

Exercise the existing supported financial operations through
the Pipeline using reconciled input histories.

Initial verification should cover:

- Canonical Source history.
- Trade Merge.
- Depth Merge.
- Combined trade and depth Merge.
- Currency conversion.

Compare representative outputs against equivalent reference
workloads.

Verify:

- Financial event membership.
- Native instrument identity.
- Exact prices and quantities.
- Financial ordering.
- Depth reconstruction.
- Conversion reference selection.
- Conversion values.
- Original financial provenance.

Reuse existing Historical and Live parity verification.

Do not implement another financial processing engine
inside the Bootstrap test framework.

---

## 14. Segment Reference Verification

Live owns temporary financial segment production.

Standalone Bootstrap verification may use committed segment
fixtures or a controlled parent-process harness representing
the applicable Live communication contract.

Verify that Bootstrap can receive and organize references to
committed segments.

```text
Bootstrap preparation result
├── Historical publication
├── PostgreSQL export
├── Reconciled publication
├── Live segment 001
├── Live segment 002
└── Live segment 003
```

### Required cases

- Compatible committed segment.
- Duplicate segment notification.
- Delayed segment notification.
- Out-of-order notification.
- Missing inventory revision.
- Missing committed artifact.
- Incorrect position range.
- Duplicate position range.
- Incompatible runtime generation.
- Incompatible financial schema.
- Segment reference outside the authorized workspace.

Bootstrap must not independently move, rename or delete
Live-owned segments.

Verify that compatible segments can be incorporated through
references without unnecessary financial payload copying.

---

## 15. Segment Continuity Verification

Previously accepted Live observations retain their
existing financial integrity evidence.

Bootstrap should primarily verify the storage and delivery
properties of compatible committed segments.

Example:

```text
Segment 001: positions 1–1000
Segment 002: positions 1001–2000
Segment 003: positions 2005–3000
```

Where the applicable position contract requires consecutive
positions, the preparation result must identify the missing
range:

```text
2001–2004
```

Do not conceal discontinuities by renumbering segments.

Verify that segment continuity checks do not incorrectly
claim complete exchange coverage.

These are different integrity conclusions:

```text
Complete delivery of accepted Live publications

Complete upstream exchange financial history
```

---

## 16. Finite Preparation Boundary

Bootstrap must be able to finish while Live continues
producing financial observations.

Simulate a long-running preparation during which additional
committed segment references continuously become available.

```text
Preparation starts
        │
        ├── Segment 001
        ├── Segment 002
        ├── Segment 003
        │
        ├── Finite preparation boundary
        │
        ├── Segment 004
        ├── Segment 005
        └── Additional segments continue arriving
```

Verify that:

- Bootstrap establishes a finite preparation result.
- New segments do not indefinitely extend preparation.
- Incorporated segment references remain exact.
- Subsequent segments remain distinguishable.
- The result reports the actual included positions.
- Bootstrap can terminate independently of consumer catch-up.

Do not require Bootstrap to catch up with continuous Live
production before returning its preparation result.

Live owns the remaining session.

---

## 17. Communication Protocol Verification

The proposed Bootstrap control protocol is NDJSON over
standard process input and output pipes.

```text
Live or test harness
        │
        ├── stdin
        ├── stdout
        └── stderr
        │
        ▼
marketforge-bootstrap
```

Exercise the actual standalone Bootstrap executable.

Verify:

- Protocol version compatibility.
- Preparation request handling.
- Structured progress messages.
- Segment reference reception.
- Inventory updates.
- Preparation boundary reporting.
- Structured terminal results.
- Cancellation.
- Process termination.
- Diagnostic output separation.

### 17.1 Message Framing

Verify:

- Complete NDJSON messages.
- Multiple messages received together.
- Messages received across partial pipe reads.
- Invalid JSON.
- Unsupported protocol versions.
- Oversized messages.
- Unexpected end of input.

Do not assume that one operating-system read returns
one complete JSON message.

### 17.2 Concurrent Communication

Verify that Bootstrap remains responsive while the
Historical Pipeline is executing.

Exercise:

- Progress reporting during processing.
- Segment notifications during processing.
- Status requests during processing.
- Cancellation during processing.

A long-running Pipeline subprocess must not block the
Bootstrap control interface indefinitely.

### 17.3 Communication Bounds

Verify bounded handling of:

- Pending commands.
- Progress messages.
- Segment notifications.
- Diagnostic logs.
- Maximum message size.

Progress traffic must not indefinitely prevent delivery
of cancellation or terminal results.

---

## 18. Structured Result Verification

Verify that Bootstrap returns a machine-readable result
whenever controlled execution permits.

The result must distinguish:

```text
Execution outcome

Financial integrity outcome

Continuation requirements
```

Required artifact references must point to actual
committed outputs.

Verify:

- Session identity.
- Preparation attempt identity.
- Execution status.
- Applicable integrity policy.
- Financial limitations.
- Publication manifest references.
- Coverage report references.
- Reconciliation report references.
- Incorporated segment references.
- Required preparation boundaries.
- Remaining continuation requirements.

### 18.1 Result Persistence

Verify that the committed preparation report remains
accessible after Bootstrap exits.

A terminal IPC message may reference a retained report.

Do not require Live to reconstruct the complete preparation
result from transient progress messages.

### 18.2 Failed and Partial Results

Verify structured outcomes for:

- Successful preparation.
- Completed preparation with incomplete coverage.
- Preparation stopped by integrity policy.
- Pipeline failure.
- PostgreSQL export failure.
- Reconciliation failure.
- Resource exhaustion.
- Cancellation.

An abnormal process exit without a valid terminal result
must not be interpreted as successful preparation.

---

## 19. Resource Constraint Verification

Resource allocation belongs to Live.

Bootstrap must respect its authorized execution budget.

The standalone executable should be independently testable
under externally supplied resource constraints.

Verify applicable:

- Memory budget handling.
- Bounded PostgreSQL export batches.
- Bounded reconciliation buffers.
- Bounded Parquet writing.
- Database connection limits.
- Temporary disk limits.
- Execution cancellation.
- Authorized Pipeline resource override propagation.

### Resource ownership

Bootstrap must not independently:

- Allocate server-wide resources.
- Resize Live processing workers.
- Modify unrelated workload priorities.
- Change persistent global Pipeline configuration.

Hard operating-system resource enforcement, global workload
admission and dynamic allocation belong to Live verification.

Do not assume that a requested resource limit is enforced
unless the applicable enforcement mechanism has been verified.

---

## 20. Performance Verification

Bootstrap may process very large financial datasets.

Measure representative workloads using the actual
PostgreSQL and Historical publication representations.

Relevant measurements include:

| Measurement | Purpose |
|---|---|
| PostgreSQL export throughput | Identify recording read bottlenecks |
| Parquet serialization throughput | Establish materialization cost |
| Reconciliation throughput | Establish financial preparation cost |
| Peak memory | Verify bounded processing |
| Temporary disk consumption | Establish storage requirements |
| Pipeline execution duration | Measure delegated processing cost |
| Preparation duration | Establish complete execution cost |
| Segment reference handling | Confirm low-overhead coordination |

Distinguish logical financial events from physical rows
and stored bytes.

Do not establish arbitrary production throughput targets
before obtaining representative measurements.

### Avoid unnecessary work

Verify that Bootstrap does not unnecessarily:

- Re-normalize canonical PostgreSQL observations.
- Re-run completed Historical work.
- Repeatedly concatenate growing Parquet datasets.
- Decode compatible committed segments merely to organize
  their references.
- Execute financial operations not required by the workload.

Performance optimization must preserve financial correctness.

---

## 21. Failure and Cancellation Verification

Exercise failures at representative preparation boundaries.

```text
Historical preparation
        ↓
PostgreSQL export
        ↓
Reconciliation
        ↓
Pipeline processing
        ↓
Publication commitment
        ↓
Result delivery
```

Verify that failures:

- Produce structured diagnostic evidence.
- Preserve valid committed artifacts.
- Do not advertise unfinished outputs as committed.
- Release applicable Bootstrap-owned resources.
- Do not delete Live-owned segments.
- Do not delete reusable Historical publications.
- Propagate cancellation to owned Pipeline work.

Test cancellation while the Pipeline is running.

Verify that termination of the standalone Bootstrap process
does not leave uncontrolled Historical subprocesses running.

The actual parent-process supervision and forced termination
policy belongs to Live development.

---

## 22. Initial Standalone Integration Scenario

Establish at least one complete verification scenario using
the actual Bootstrap executable.

```text
Controlled parent-process harness
                 │
                 ▼
          Bootstrap executable
                 │
                 ├── Existing Forge Pipeline
                 ├── Actual Historical publications
                 ├── Actual PostgreSQL recordings
                 └── Committed segment references
                 │
                 ▼
          Reconciled financial inputs
                 │
                 ▼
            Forge Pipeline
                 │
                 ▼
          Committed initialization result
                 │
                 ▼
          Structured NDJSON result
```

The parent-process harness represents the required Bootstrap
control contract.

It must not become a second production Live manager.

Verify that the result contains sufficient information for
Live to continue the initialization session.

The complete Live runtime is not required to participate
in this standalone verification scenario.

---

## 23. Future Live Integration Verification

After the actual Live Bootstrap integration has been
implemented, verify the complete execution path.

```text
Actual Live request
        ↓
Resource admission
        ↓
Bootstrap child process
        ↓
Historical preparation
        ↓
Continuous temporary segmentation
        ↓
Bootstrap preparation result
        ↓
Component initialization
        ↓
Incremental catch-up
        ↓
Verified handoff
        ↓
Continuous execution
```

The corresponding Live development milestone must verify:

- Resource ownership.
- Process supervision.
- Session management.
- Segment capture.
- Segment retention.
- Consumer progress.
- Catch-up convergence.
- Processing-state continuation.
- Final delivery boundary.
- Consumer acknowledgment.
- Existing consumer isolation.
- Permanent recording independence.

Do not claim that standalone Bootstrap verification
establishes complete Live handoff correctness.

---

## 24. Acceptance Matrix

Maintain a consolidated verification matrix.

| Capability | Verification result | Evidence | Limitations |
|---|---|---|---|
| Pipeline recipe generation | | | |
| Exclusive Pipeline integration | | | |
| Configuration inheritance | | | |
| Historical publication reuse | | | |
| PostgreSQL export | | | |
| Exact financial serialization | | | |
| Committed recording boundary | | | |
| Concurrent recording | | | |
| Trade reconciliation | | | |
| Depth reconciliation | | | |
| Financial coverage reporting | | | |
| Configurable integrity policies | | | |
| Canonical publication compatibility | | | |
| Merge compatibility | | | |
| Convert compatibility | | | |
| Segment reference organization | | | |
| Segment continuity | | | |
| Finite preparation boundary | | | |
| NDJSON communication | | | |
| Structured preparation results | | | |
| Cancellation | | | |
| Resource constraint handling | | | |
| Recorded-data performance | | | |
| Standalone process integration | | | |
| Complete Live integration | | | |

Use explicit result classifications:

```text
Passed
Failed
Blocked
Not executed
Unsupported
Deferred
```

Do not count unavailable prerequisites or deferred integration
tests as passing verification.

---

## 25. Final Verification Report

Store implementation and verification evidence under:

```text
.planning/engine/bootstrap/evidence/
```

Suggested filename:

```text
bootstrap-v1-verification.md
```

The report should contain:

- Repository revision.
- Implemented Bootstrap capabilities.
- Recording infrastructure prerequisites.
- Existing infrastructure reused.
- Actual Historical publications used.
- Actual PostgreSQL recordings used.
- Executed verification commands.
- Financial reconciliation results.
- Publication compatibility results.
- Detected financial limitations.
- Communication verification.
- Resource measurements.
- Performance measurements.
- Failures discovered.
- Corrections applied.
- Passed, failed and blocked verification.
- Deferred Live integration requirements.

Do not present source inspection as executed verification.

Do not declare complete Bootstrap production readiness when
required Live integration remains unverified.

---

## 26. Scope Restrictions

Initial Bootstrap verification must not require implementing:

- Spectra.
- Financial indicators.
- Feature engineering.
- ML inference.
- Trading strategies.
- A new Historical Pipeline.
- A new financial processing engine.
- A competing resource manager.
- A competing Live runtime.
- Speculative future processing interfaces.

Use the existing implemented financial operations.

Verify extensibility through appropriate architectural
boundaries rather than introducing unused functionality.

---

## 27. Final Architectural Principle

Bootstrap must be independently verifiable as a standalone
financial preparation executable.

The Historical Pipeline remains responsible for financial
processing and its established verification contracts.

PostgreSQL recording remains responsible for durable
recent financial history.

Bootstrap verifies export, reconciliation, preparation
boundaries and artifact organization.

Already accepted Live observations retain their financial
integrity evidence.

Live remains responsible for runtime integration,
resource allocation, catch-up and continuous handoff.

Verify actual financial observations.

Verify actual committed artifacts.

Verify exact financial boundaries.

Report limitations truthfully.

Do not duplicate existing verification infrastructure.

Do not claim continuous execution correctness before the
actual Live integration has been verified.
