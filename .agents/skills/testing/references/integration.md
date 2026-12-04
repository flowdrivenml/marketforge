# Integration & System Testing

## 1. Purpose

Verify interactions between components, processes, applications,
and external infrastructure.

Establish guarantees that cannot be verified through isolated
unit, component, or conformance tests.

Keep integration boundaries explicit and verification proportional
to the affected functionality.

## 2. Testing Scope

| Scope | Responsibility |
|---|---|
| Component integration | Interactions between selected components |
| Process integration | Communication between independent processes |
| Infrastructure integration | Database, filesystem, and service interactions |
| System | Complete application or executable behavior |
| End-to-end | Complete operational workflow |

Select the smallest integration boundary that establishes
the required guarantee.

Do not execute the entire platform merely to verify an interaction
between two components.

## 3. Integration Boundaries

Potential MarketForge integration boundaries include:

- Exchange transport and parser.
- Parser and canonical event representation.
- Parser and order-book component.
- Order book and financial feature component.
- Feature component and inference component.
- Historical bootstrap and streaming execution.
- Forge and Rust Engine executables.
- Workshop registry and component definitions.
- Builder and generated Rust pipelines.
- Runner and deployment executables.
- Processing components and persistent storage.

Test actual interactions rather than assuming that independently
passing component tests establish integration correctness.

## 4. Integration Contracts

Identify the authoritative contract at each affected boundary.

| Dimension | Verification |
|---|---|
| Data | Schema, representation, precision, and units |
| Identity | Instrument, stream, component, and event identities |
| Temporal | Ordering, timestamps, freshness, and causality |
| State | Initialization, readiness, validity, and ownership |
| Errors | Failure propagation and classification |
| Configuration | Parameter and compatibility requirements |
| Resources | Capacity, ownership, and cleanup |
| Lifecycle | Startup, execution, recovery, and shutdown |

Verify both sides of the boundary through their actual
production interfaces wherever practical.

Do not introduce a separate integration interface merely
to simplify testing.

## 5. Component Integration

Compose the smallest necessary set of real components.

Illustrative pipeline:

~~~text
Exchange message
       |
       v
Exchange parser
       |
       v
Canonical event
       |
       v
Order book
       |
       v
Observable reconstructed state
~~~

Verify applicable:

- Correct interpretation of source messages.
- Compatible event representations.
- Preserved numerical values and identities.
- Correct event delivery.
- Correct state transitions.
- Appropriate error propagation.

Do not repeat every parser and order-book unit test
through the integrated pipeline.

Select cases that expose defects arising specifically
from component interaction.

## 6. Pipeline Integration

For processing pipelines, verify the relationships between
inputs, component outputs, and downstream observations.

Illustrative pipeline:

~~~text
Parser -> Order Book -> Imbalance -> Strategy
~~~

Potential guarantees include:

- Each accepted event reaches the intended components.
- Components execute at their declared triggering boundaries.
- Downstream observations use valid upstream state.
- Event ordering is preserved where required.
- Warm-up and unavailable values are handled correctly.
- Failures do not silently produce valid-looking outputs.
- Outputs retain their required provenance.

Verify intermediate boundaries when useful for identifying
the source of incorrect final behavior.

Do not require every production component to expose its
internal state solely for integration testing.

## 7. Static Pipeline Builder

Verify generated pipelines through actual compilation
and execution where applicable.

The integration boundary includes:

~~~text
Component definitions
         |
Pipeline specification
         |
Graph validation
         |
Rust source generation
         |
Compilation
         |
Executable pipeline
~~~

Verify applicable:

- Component compatibility.
- Valid dependency ordering.
- Configuration binding.
- Concrete implementation selection.
- Generated source correctness.
- Successful compilation.
- Runtime initialization.
- Event propagation.
- Observable output correctness.

A successful source-generation test does not establish that
the generated pipeline compiles.

A successful compilation test does not establish that
the executable behaves correctly.

Use small representative component graphs.

Do not compile a separate executable for every trivial
graph-validation case.

## 8. Invalid Pipeline Integration

Verify meaningful failures at architectural boundaries.

Examples:

- Incompatible component inputs and outputs.
- Missing required dependencies.
- Cyclic dependencies where prohibited.
- Unsupported lifecycle combinations.
- Invalid parameter bindings.
- Unsupported execution topology.
- Missing implementation.
- Failed compilation.
- Incomplete deployment bundle.

Reject invalid configurations at the earliest authoritative
validation boundary.

Verify that failed generation or compilation does not produce
a deployment artifact presented as valid.

## 9. Cross-Language Integration

When Python coordinates Rust execution, verify the actual
cross-language contract.

Potential boundaries include:

- Prepared job documents.
- Component metadata.
- Configuration files.
- CLI arguments.
- Process exit statuses.
- Structured error responses.
- Publication manifests.
- Binary and columnar data formats.

Use actual Rust executables when executable behavior is
the intended guarantee.

A mocked subprocess invocation can establish that Forge
constructs the expected command.

It cannot establish that the Rust executable accepts the
command or produces correct results.

## 10. Process Integration

When testing independent processes, verify applicable:

- Executable selection.
- Arguments and environment.
- Initialization.
- Communication protocol.
- Input and output handling.
- Process exit status.
- Failure propagation.
- Cancellation.
- Resource cleanup.

Use an executable built from the intended implementation revision.

Do not silently substitute an older installed binary.

Keep process execution bounded and isolated.

Ensure that failed or cancelled tests terminate test-owned
child processes where required.

Do not terminate unrelated processes.

## 11. Data Contract Integration

Verify that data retains its meaning when crossing
component and storage boundaries.

Potential guarantees include:

- Timestamp units and precision.
- Decimal representation.
- Financial quantity denominations.
- Instrument and stream identity.
- Event ordering.
- Missing-value semantics.
- Sequence information.
- Schema compatibility.
- Source provenance.

Illustrative verification:

~~~text
Source record
    |
Canonical representation
    |
Persistent serialization
    |
Independent reader
    |
Compare authoritative values
~~~

Do not rely exclusively on successful serialization,
deserialization, or file creation.

Verify independently established expected values.

A successful round trip may preserve a defect shared by
both the writer and reader.

## 12. Filesystem Integration

Use isolated temporary directories for ordinary filesystem tests.

Verify applicable:

- File and directory creation.
- Output ownership.
- Path validation.
- Serialization.
- File rotation.
- Atomic publication.
- Failure cleanup.
- Existing-output protection.
- Manifest consistency.

Never modify production datasets or unrelated repository files.

Treat recorded source data as read-only.

Use automatically cleaned temporary resources by default.

Retain generated artifacts only when explicitly required or
useful for diagnosing a failure.

## 13. Publication Integrity

Persistent publication requires verification beyond file creation.

Illustrative publication lifecycle:

~~~text
Prepare staging area
         |
Write data
         |
Validate output
         |
Commit publication
         |
Register availability
~~~

Verify applicable:

- Expected records are present.
- Required files are complete.
- Manifest metadata matches physical output.
- Source provenance is preserved.
- Failed validation prevents publication.
- Existing committed publications remain protected.
- Partial output is not presented as complete.
- Registry visibility follows the declared publication contract.

Do not assume that filesystem publication and database
registration form one atomic transaction.

Verify the actual consistency and recovery guarantees
established by the implementation.

## 14. Database Integration

Use explicitly configured testing databases and test-owned schemas.

Follow existing MarketForge database safety mechanisms.

Never substitute the production database when testing
resources are unavailable.

Verify applicable:

- Schema constraints.
- Migrations.
- Transactions.
- Referential integrity.
- Registry consistency.
- Idempotence.
- Concurrent access.
- Failure recovery.
- Cleanup.

Prefer real database integration when database semantics
are themselves under verification.

Do not use mocks to establish transaction isolation,
constraint enforcement, or migration correctness.

## 15. Database Isolation

Select an isolation mechanism appropriate to the test.

| Mechanism | Appropriate Use |
|---|---|
| Transaction rollback | Operations using the isolated transaction |
| Test-owned schema | Integration involving multiple connections |
| Dedicated database | Database-wide operations or isolated infrastructure |

Transaction rollback only isolates operations that participate
in the relevant transaction.

Independent processes and pooled connections may commit changes
outside a test's transaction.

Use test-owned schemas or another appropriate isolation mechanism
when the workflow crosses process or connection boundaries.

Verify resource ownership before performing destructive cleanup.

If database prerequisites are unavailable, report the affected
verification as blocked or skipped according to the test contract.

## 16. External Services

Prefer controlled local services for ordinary integration tests.

Examples:

- Local HTTP servers.
- Local WebSocket servers.
- Controlled message producers.
- Test-owned transports.
- Explicit failure-producing service implementations.

Controlled services can establish local protocol behavior,
message handling, reconnection, and error propagation.

They cannot establish current compatibility with a real
exchange or external production service.

Real external-network verification requires the separately
authorized network testing scope.

## 17. Execution Topology Integration

When multiple supported execution topologies exist, verify
that the selected topology preserves the required contracts.

Potential topologies:

~~~text
Single-threaded:
    A -> B -> C

Statically connected worker groups:
    A -> B -> bounded queue -> C

Dedicated inference worker:
    A -> B -> inference boundary -> C
~~~

Verify applicable:

- Event ordering.
- State ownership.
- Triggering behavior.
- Data completeness.
- Queue and backpressure guarantees.
- Failure propagation.
- Lifecycle coordination.
- Equivalent logical outputs.

Use deterministic synchronization for concurrent integration tests.

Do not introduce queues, threads, or asynchronous boundaries
solely to make components easier to test.

## 18. Bootstrap Integration

Verify the transition from historical initialization
to ordinary streaming execution where supported.

Potential guarantees include:

- Correct historical input selection.
- Compatible component configuration.
- Correct restored state.
- Required warm-up completion.
- Defined historical-to-live boundary.
- Prevention of unintended duplicate observations.
- Prevention of future-data leakage.
- Correct readiness and validity reporting.

Compare against uninterrupted processing when both workflows
claim equivalent behavior.

Do not assume every component requires historical bootstrap.

## 19. System Testing

System tests verify a complete application or executable
through its supported external interfaces.

Examples:

- Generated Live executable.
- Historical normalization executable.
- Workshop component-management command.
- Forge CLI.
- Runner supervisor.
- TUI workflow.

Verify representative successful and unsuccessful operations.

Prefer a small number of meaningful system scenarios.

Do not reproduce the entire underlying unit and component
test suite through the system interface.

## 20. End-to-End Testing

Use end-to-end testing for important complete workflows.

Illustrative historical workflow:

~~~text
Acquire or import
        |
Normalize
        |
Merge
        |
Convert
        |
Inspect resulting dataset
~~~

Illustrative Workshop workflow:

~~~text
Create component
        |
Validate component
        |
Register implementation
        |
Define pipeline
        |
Build executable
        |
Execute pipeline
        |
Verify outputs
~~~

Use small controlled workloads wherever sufficient.

Large historical datasets, real exchange connections,
and extended operational workloads require appropriate
specialized verification authorization.

End-to-end tests establish complete workflow behavior.

They should not become the primary mechanism for
verifying individual algorithms.

## 21. Failure Propagation

Verify that failures cross integration boundaries according
to the authoritative execution contract.

Potential failures include:

- Invalid component output.
- Missing upstream state.
- Failed subprocess.
- Database rejection.
- Filesystem failure.
- Unsupported configuration.
- Interrupted execution.
- Unavailable external service.

Verify whether downstream processing:

- Stops.
- Continues with explicitly degraded behavior.
- Invalidates affected state.
- Retries.
- Recovers.
- Reports the failure.

Do not impose one universal failure policy.

Ensure that errors are not silently converted into apparently
successful execution.

## 22. Integration Test Selection

Select tests according to the changed boundary.

| Change | Preferred Verification |
|---|---|
| Internal algorithm | Unit and component tests |
| Canonical data representation | Affected producer and consumer integration |
| Parser output schema | Parser and downstream component integration |
| Registry persistence | Database and registry integration |
| Generated pipeline wiring | Compilation and executable integration |
| Process invocation | Cross-language process integration |
| Publication behavior | Filesystem and registry integration |
| Execution topology | Pipeline integration and equivalence |
| Complete workflow | Representative end-to-end test |

Expand verification when shared contracts or cross-component
assumptions change.

Do not repeatedly execute unrelated integration suites
without identifying the additional guarantee.

## 23. Integration Infrastructure

Prefer existing language and project testing facilities.

Useful mechanisms include:

- Ordinary component constructors.
- Temporary directories.
- Existing database fixtures.
- Local controlled servers.
- Native process execution.
- Shared representative data fixtures.

Avoid introducing:

- Universal integration-testing frameworks.
- Mandatory external infrastructure.
- Complex fixture registries.
- Separate execution-management systems.
- Persistent artifacts from every successful test.
- Production interfaces intended exclusively for testing.

Introduce additional infrastructure only when actual
repeated requirements justify it.

## 24. Verification Depth

| Profile | Appropriate Verification |
|---|---|
| Focused | Directly affected integration boundaries |
| Standard | Relevant component and process integrations |
| Full | Broad applicable portable system and integration suites |

Specialized verification may additionally include:

- Recorded historical workloads.
- Real external-network tests.
- Extended concurrency testing.
- Performance and resource measurements.

Select specialized verification explicitly when required.

Do not treat every integration test as an end-to-end test.

## 25. Reporting

Report relevant:

- Integration boundaries exercised.
- Actual components and executables used.
- Implementation revisions.
- Tested configurations.
- Infrastructure dependencies.
- Data and lifecycle guarantees established.
- Failed or unavailable prerequisites.
- Unverified behavior.

Distinguish mocked interactions from real implementation
and infrastructure verification.

Reuse existing task reports rather than introducing a
separate integration-testing reporting system.

## Core Principle

Verify the smallest meaningful interaction between real
components that establishes the required guarantee.

Expand toward system and end-to-end verification only
when correctness depends on broader execution boundaries.
