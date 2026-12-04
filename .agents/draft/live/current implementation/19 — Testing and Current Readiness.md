# 19 — Testing and Current Readiness

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Final inspection revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document concludes the MarketForge Live
implementation review.

It consolidates the findings established across
the preceding implementation-review documents.

The review examines:

- Existing testing architecture.
- Cargo feature verification.
- Unit testing.
- Integration testing.
- Financial correctness testing.
- Controlled exchange simulations.
- Public exchange verification.
- Persistent database verification.
- Financial recording verification.
- Resource enforcement verification.
- Performance measurements.
- Reproducibility limitations.
- Production readiness.
- Remaining financial correctness issues.
- Remaining operational issues.
- Missing architectural capabilities.
- Recommended development dependencies.
- Required completion gates before Bootstrap.

This review is based on source inspection.

No fresh compilation, test execution, database
mutation, public exchange connection or benchmark
execution was performed.

Earlier documents inspected several repository
revisions during the implementation audit.

Consequently, the complete review should receive
a final revision-consistency check before its
findings are converted into implementation tasks.

---

## 2. Purpose Of The Complete Implementation Review

The purpose of the preceding documents was to
establish the actual current state of MarketForge
Live before introducing additional capabilities.

The review deliberately distinguished:

```text
Implemented architecture

Implemented functionality

Available test infrastructure

Previously executed verification

Unverified production behavior

Confirmed implementation inconsistencies

Intentional limitations

Missing integration

Future architectural capabilities
```

These categories must not be confused.

For example:

```text
A recovery coordinator exists.
```

does not establish:

```text
Every exchange can automatically recover
every possible financial discontinuity.
```

Likewise:

```text
A PostgreSQL recorder exists.
```

does not establish:

```text
The running Live application continuously
records authoritative financial history.
```

The objective is to determine what can be reused,
what requires correction and what still needs
to be implemented.

---

## 3. Scope Of The Completed Audit

The implementation review consists of:

| Document | Subject |
|---|---|
| 00 | Overview |
| 01 | Live Configuration Infrastructure |
| 02 | WebSocket Infrastructure |
| 03 | REST and Rate-Limiting Infrastructure |
| 04 | Live Financial Normalization |
| 05 | Trade Integrity and Recovery |
| 06 | Depth Integrity and Recovery |
| 07 | Source Execution |
| 08 | Stream Registry and Dependencies |
| 09 | StreamRouter |
| 10 | Processing Runtime |
| 11 | Merge and Convert |
| 12 | PostgreSQL and Stream Definitions |
| 13 | Financial Recording |
| 14 | Streaming and Rust Client |
| 15 | Live Application |
| 16 | Management API |
| 17 | Management TUI |
| 18 | Metrics and Resource Management |
| 19 | Testing and Current Readiness |

These documents establish a substantial
architectural inventory.

This final document consolidates the findings
without replacing the individual technical
reviews.

Detailed implementation decisions should refer
back to their corresponding subsystem documents.

---

# Part I — Existing Verification Infrastructure

## 4. Test Architecture

MarketForge Live currently contains several
verification layers.

```text
Unit tests
    Individual data structures and algorithms.

Configuration contract tests
    Exchange and format interpretation.

Integration tests
    Cooperating runtime components.

Local exchange simulations
    Controlled WebSocket and HTTP execution.

Financial fixture tests
    Native and canonical financial observations.

Persistent database tests
    Actual PostgreSQL contracts.

Public network tests
    Explicit real-exchange verification.

Performance measurements
    Controlled throughput and resource observations.
```

This is a useful existing testing architecture.

The project does not need to establish a
completely new verification framework before
continuing Live development.

The principal requirement is to improve
reproducibility, coverage of identified failure
boundaries and verification of the actual
production composition.

---

## 5. Existing Test Organization

The principal Live test population resides within:

```text
engine/tests/live/
├── application/
├── exchanges/
├── integration/
├── management/
├── network/
├── streaming/
└── support/
```

The integration directory contains:

```text
integration/
├── config/
├── derived/
├── integrity/
├── metrics/
├── normalization/
├── processing/
├── recovery/
├── rest/
├── router/
├── source/
└── websocket/
```

The repository also contains unit tests inside
the corresponding Rust implementation modules.

At the inspected revision, the Git tree contains
160 tracked files beneath:

```text
engine/tests/live/
```

This count includes:

- Test source files.
- Test support modules.
- Fixture files.
- Fixture documentation.

It is not a count of executable test cases.

An exact test-case population must be obtained
through the compiled test harnesses.

---

## 6. Cargo Feature Architecture

The engine uses explicitly selected features.

The principal relevant features include:

```text
live

stream-client

management-api

management-client

management-tui

monitor-tui

postgres

historical
```

The default feature population is empty.

This allows independent compilation of supported
capabilities.

The management client does not need to activate
the complete Live runtime.

The financial streaming client also has an
independent feature boundary.

This architecture is useful for:

- Consumer integration.
- Dependency isolation.
- Compilation verification.
- Separating server and client responsibilities.
- Detecting accidental feature coupling.

---

## 7. Live-Related Integration Targets

The inspected Cargo manifest declares 21
Live-related integration targets.

### Core Live integration

```text
live_application

live_config

live_derived

live_exchange_contracts

live_integrity

live_metrics

live_network

live_normalization

live_processing

live_recovery

live_rest

live_router

live_source

live_websocket
```

### Financial streaming

```text
stream_client

stream_performance

stream_protocol

stream_transport
```

### Management

```text
management

management_client

management_tui
```

The existence of these targets establishes that
the corresponding test harnesses are declared.

It does not independently establish:

- Successful compilation.
- Successful execution.
- Complete financial coverage.
- Production readiness.

---

## 8. Required Feature Matrix

The following verification configurations should
remain independently executable.

| Feature selection | Primary purpose |
|---|---|
| No default features | Portable shared contracts |
| stream-client | Independent financial streaming consumer |
| management-client | Independent management HTTP consumer |
| management-tui | Standalone administrative interface |
| live | Core financial runtime |
| live,stream-client | Complete financial delivery integration |
| management-api | Managed financial daemon |
| management-api,management-tui,stream-client | Combined Live verification |
| historical | Historical engine compatibility |

The combined feature configuration is useful
for exercising integration between components.

However, it does not replace independent
feature verification.

For example, a management client should compile
without depending on Live-specific PostgreSQL
or exchange infrastructure.

---

## 9. Unit Verification

The existing implementation contains substantial
unit-level verification.

Representative areas include:

```text
Financial decimal interpretation

Native format compilation

Canonical event construction

Trade identity tracking

Sequence interpretation

Order-book mutation

Recovery request ownership

Stream graph validation

Runtime generation transitions

Demand ownership

Processor scheduling

Mailbox accounting

Latency accumulation

Metrics snapshot construction

Protocol validation

Credential validation
```

Unit tests are particularly useful for exact
financial invariants and deterministic
state-machine behavior.

However, a successful unit test does not
independently establish that the corresponding
logic is correctly connected to the production
application.

---

## 10. Integration Verification

The existing integration tests cross applicable
subsystem boundaries.

Representative execution paths include:

```text
WebSocket manager
    → Native subscription
    → Source executor

REST resolver
    → Shared limiter
    → HTTP client
    → Recovery executor

Normalizer
    → Financial integrity
    → Source publication

Source
    → StreamRouter
    → Derived processing

Derived processing
    → External Unix streaming

Management HTTP
    → Administrative operation
    → Actual runtime transition
```

This is an important existing strength.

The project already contains verification beyond
isolated financial algorithms.

The remaining development should reuse these
integration foundations.

---

## 11. Production Composition Verification

A particularly important distinction is:

```text
Testing a component directly
```

versus:

```text
Testing the component through the actual
production application construction path.
```

Several earlier findings concern differences
between test construction and production
construction.

Examples include:

- Exchange quota binding construction.
- Normalization precision.
- Source preparation.
- Native instrument resolution.
- WebSocket handshake configuration.
- Recovery policy selection.

A test can pass while manually constructing
a component using configuration that differs
from the production daemon.

Future regression tests should exercise the
actual production construction path wherever
the identified issue concerns integration.

---

## 12. Controlled HTTP Test Infrastructure

The existing test support includes:

```text
engine/tests/live/support/http_server.rs
```

The local HTTP server can provide controlled:

- Successful responses.
- HTTP error responses.
- Throttled responses.
- Retry-After behavior.
- Gated responses.
- Recorded request observations.

Gated responses are especially useful for
testing asynchronous ownership.

For example:

```text
Recovery request accepted.

HTTP response intentionally withheld.

Source retires.

Recovery request is cancelled.

Old response is subsequently released.
```

The test can verify that obsolete recovery
results do not modify the replacement runtime.

This is more deterministic than attempting to
reproduce the same race against a public
exchange.

---

## 13. Controlled WebSocket Test Infrastructure

The repository contains local WebSocket
test support and several integration-specific
exchange harnesses.

These support applicable:

```text
Native subscription requests

Subscription acknowledgments

Controlled native messages

Connection interruptions

Replacement connections

Stale messages

Subscription restoration

Concurrent logical subscriptions
```

This provides a deterministic foundation
for acquisition lifecycle verification.

A controlled exchange can deliberately
produce malformed or out-of-order
observations.

A public exchange cannot reliably be
instructed to reproduce every required
financial failure scenario.

Both forms of verification remain useful.

---

## 14. Exchange Contract Verification

The exchange contract tests reside within:

```text
engine/tests/live/exchanges/
```

The inspected organization includes:

```text
contracts/
├── configuration/
├── heartbeat/
├── integrity/
├── normalization/
├── rest/
├── rate_limits.rs
└── subscriptions.rs

cases/
├── binance/
├── bitget/
├── bybit/
├── gateio/
└── okx/
```

These tests cover applicable configuration
and exchange-specific financial contracts.

The existence of these exchange-specific
cases is important.

Exchange compatibility cannot be established
solely by testing one generic exchange
abstraction.

Native quantity, sequence, snapshot and
subscription semantics differ between
exchange families.

---

## 15. Configured Exchange Coverage

The repository contains 15 tracked Live
exchange profiles.

The configured exchange families are:

```text
Binance

Bybit

OKX

Bitget

Gate.io
```

Each has applicable:

```text
Spot

Linear derivatives

Inverse derivatives
```

The tracked format population contains:

```text
15 trade format files

15 depth format files
```

This establishes configuration coverage
for 15 exchange/market combinations.

It does not establish verified operational
compatibility for every corresponding
financial channel.

The following distinctions remain necessary:

```text
Profile exists.

Profile parses.

Native request compiles.

Exchange accepts subscription.

Financial observations normalize correctly.

Source establishes financial readiness.

Recovery operates correctly.

Sustained execution remains healthy.
```

A profile should not be considered production
ready merely because its configuration files
exist.

---

## 16. Maintained Source Fixtures

The repository contains tracked deterministic
Source fixtures within:

```text
engine/tests/live/support/data/
├── instruments/
│   └── btc_sources.json
└── source/
    ├── README.md
    ├── gateio_secondary.json
    └── trades.json
```

The instrument fixture contains 14 Source
instrument definitions used by the inspected
Source tests.

The native trade fixture is derived from
previous captured native exchange messages.

The fixture documentation explicitly explains
that native prices were changed to:

```text
80000
```

to permit finite decimal representations
under the exact production precision policy.

The native quantity representations and
applicable message structure are retained.

These are controlled financial fixtures.

They are not unmodified public exchange
captures.

---

## 17. Fixture Precision Limitations

The normalization integration fixture factory
uses:

```rust
QuantityPrecisionPolicy::Round {
    decimal_places: 18,
}
```

The production Source builder uses the
default normalization precision policy,
which is Exact at the inspected revision.

This creates an important verification
distinction.

For example:

```text
A native inverse quantity requires a
nonterminating decimal division.

Fixture normalization uses rounding.

Production normalization requires an
exact finite decimal result.
```

The fixture can successfully decode an
observation that the production policy
rejects.

The controlled Source fixtures also select
prices that avoid some of these difficult
conversion cases.

### Required correction

Test the authoritative production precision
policy against representative actual financial
quantities and prices.

Retain separate tests for explicitly supported
rounding policies.

Do not use conveniently selected finite-decimal
fixtures as proof that arbitrary valid inverse
market observations are supported.

---

## 18. Fixture Financial Metadata Limitations

Some older normalization fixture helpers
construct temporary instrument metadata.

The inspected fixture implementation contains
an explicitly documented placeholder contract
value.

For example:

```text
contract_value = 100
```

is used in applicable contract-denominated
fixture requests.

The fixture comments explain that this
primarily establishes decoding compatibility
rather than verified economic correctness.

This is acceptable for narrowly scoped
decoder tests.

It is not sufficient for establishing:

```text
Correct contract economics

Accurate base quantity

Accurate quote quantity

Accurate notional value
```

Future financial verification should use
authoritative instrument specifications
and explicit expected economic values.

The existing catalogue-derived Source
fixtures provide a useful foundation.

---

## 19. Financial Oracle Requirements

Financial verification must establish
independent expected results.

For example, a depth test should not only
assert:

```text
Three updates processed.
```

It should establish the corresponding
authoritative expected state.

Illustrative case:

```text
Initial order book:

Bid:
    100 -> 2

Ask:
    101 -> 3

Native absolute update:

Bid:
    100 -> 1

Expected final state:

Bid:
    100 -> 1

Ask:
    101 -> 3
```

The test must also account for the actual
native update semantics.

An additive update and an absolute update
are different financial operations.

The same principle applies to:

- Trade identity.
- Native sequence progression.
- Recovery completeness.
- Contract quantity conversion.
- Reference-price evaluation.
- Event-time ordering.

Test expectations should originate from
the financial contract.

They should not simply reproduce whatever
the current implementation happens to emit.

---

# Part II — Financial Subsystem Verification

## 20. Configuration Verification

Existing configuration verification includes:

- Strict TOML deserialization.
- Required section validation.
- Unknown-field rejection.
- Semantic validation.
- Exchange profile interpretation.
- Financial format interpretation.
- Processing configuration.
- Management configuration.
- Serialization round trips.

The principal remaining configuration
verification concerns actual integration.

Required regression scenarios include:

```text
Recovery declaration with no supported
executable policy.

Ephemeral management port with Prometheus
enabled.

Configured reconnect jitter.

Production quota construction.

Production-native instrument resolution.

Initial restored AlwaysOn graph with
disabled dependencies.
```

The appropriate outcome is not necessarily
to accept every proposed configuration.

Unsupported combinations should fail
explicitly and early.

---

## 21. WebSocket Verification

The existing WebSocket integration suite
contains tests for applicable:

- Connection establishment.
- Connection generation bootstrap.
- Connection-slot execution.
- Fenced ingress.
- Heartbeat handling.
- Native subscription commands.
- Subscription acknowledgments.
- Wire-send receipts.
- Subscription restoration.
- Reconnection.
- Reconnection fencing.
- Supervisor stress.

This is a substantial verification
foundation.

The principal remaining integration
requirements concern:

```text
Actual required exchange handshake headers.

Instrument-aware route selection.

Dynamic desired-subscription changes.

Production reconnect policy.

Shared physical connection failure scope.
```

The existing controlled exchange harnesses
should be extended to verify these
specific production behaviors.

---

## 22. REST And Limiter Verification

The existing REST integration suite
contains applicable:

```text
Profile capability validation

Request factory validation

Native parameter binding

Operation resolution

Historical trade pagination

HTTP service execution

Shared quota enforcement

Response limits

Request cancellation
```

The review identified several production
integration differences.

The next verification work should compare:

```text
Test quota construction

Production quota construction
```

using equivalent actual exchange
configuration.

Additional verification should establish:

- API-family quota ownership.
- Egress scope ownership.
- Verified external usage-header feedback.
- Appropriate cooldown behavior.
- Recovery retry behavior.
- Quota enforcement immediately before
  actual network transmission.

Do not duplicate exchange quota
enforcement inside future global
resource allocation.

---

## 23. Normalization Verification

The existing normalization tests cover
applicable:

- Native WebSocket trade decoding.
- Native WebSocket depth decoding.
- REST depth snapshot decoding.
- Financial format compilation.
- Canonical record construction.
- Quantity conversion.
- Depth integrity integration.

The principal missing verification
concerns equivalence between:

```text
Actual historical financial semantics

Actual Live financial semantics
```

and:

```text
Fixture precision configuration

Production precision configuration
```

The same native financial observation
should receive compatible economic
interpretation wherever the intended
contract requires it.

Required additional cases include:

- Nonterminating derived decimals.
- Native versus derived quantity precision.
- Actual inverse instrument specifications.
- Receive timestamp provenance.
- REST fallback timestamp provenance.
- Channel-specific quantity interpretation.

---

## 24. Trade Integrity Verification

Existing trade integrity verification
covers applicable:

- Numerical native identity.
- Opaque native identity.
- Duplicate detection.
- Ordering evaluation.
- Discontinuity detection.
- Coverage policies.
- Recovery hold behavior.
- Subsequent observation buffering.
- Recovery reconciliation.
- Generation fencing.
- Publication acceptance.

These tests establish valuable existing
trade integrity boundaries.

However, the current production automatic
REST trade recovery implementation is
restricted to Binance Spot.

The complete application cannot currently
claim automatic recovery of every trade
discontinuity across all configured
exchange profiles.

---

## 25. Required Trade Recovery Regression Scenarios

Before completing trade recovery, verify
the following boundaries.

### Unsupported recovery policy

```text
Enabled Source requests automatic recovery.

No compatible executable recovery strategy
exists.

Expected:

Explicit configuration rejection or
explicitly supported degraded policy.
```

### Ordinary duplicate conflict

```text
Accepted trade identity observed.

Same identity arrives with conflicting
financial contents.

Expected:

Conflict is identified and not silently
treated as an ordinary equivalent duplicate.
```

### Reconnect discontinuity

```text
Trade Source is ready.

Exchange connection is lost.

New acquisition begins after additional
market activity.

Expected:

Previous and new acquisition coverage
are explicitly reconciled or qualified.
```

### Obsolete recovery completion

```text
Recovery requested.

Source generation retires.

Old REST response arrives.

Expected:

Obsolete response cannot modify the
replacement Source authority.
```

### Recovery exhaustion

```text
Recovery cannot prove complete history.

Expected:

Explicit unresolved or unverified
coverage outcome.
```

These are financial correctness gates.

They are not merely transport availability
checks.

---

## 26. Depth Integrity Verification

Existing depth integrity verification
includes applicable:

- Snapshot synchronization.
- Native sequence interpretation.
- Buffered update handling.
- Order-book reconstruction.
- Atomic state application.
- Publication acknowledgment.
- Book invalidation.
- Recovery.
- Incident lifecycle.
- Failure injection.

The current architecture already provides
a substantial authoritative book model.

The main outstanding requirement is
production recovery integration.

The implementation review identified
incomplete automatic fresh-snapshot
restoration and publication-reset
behavior.

---

## 27. Required Depth Recovery Regression Scenarios

### Invalidated authoritative book

```text
Source is synchronized.

Native update violates the applicable
continuity contract.

Expected:

Book authority is invalidated.

Subsequent ordinary deltas cannot
silently continue the old book.
```

### REST replacement snapshot

```text
Publication reset required.

Downstream invalidation acknowledged.

Fresh REST snapshot obtained.

Expected:

Replacement authoritative book can
be established through the actual
Source execution path.
```

### WebSocket replacement snapshot

```text
WebSocket-initialized Source loses
financial continuity.

Expected:

Applicable native fresh-snapshot
mechanism restores a valid book or
reports an explicit terminal limitation.
```

### Old recovery completion

```text
Recovery belongs to a retired acquisition.

Replacement acquisition is active.

Expected:

Old recovery cannot establish book
authority for the replacement.
```

### Quiet recovery timeout

```text
Source awaits a required bridging update.

No additional native message arrives.

Expected:

Applicable recovery deadline settles
without requiring unrelated market
activity to trigger evaluation.
```

These scenarios should exercise the normal
Source executor rather than only isolated
book-controller functions.

---

## 28. Source Execution Verification

Existing Source integration tests exercise:

- Source construction.
- Financial normalization.
- Source readiness.
- WebSocket attachment.
- REST recovery.
- Local exchange simulation.
- Shared connection behavior.
- Source resource limits.
- Persistent Source restoration.

The inspected Source construction fixture
covers 14 instrument definitions and both
trade and depth channel construction.

This establishes substantial construction
coverage.

It does not independently establish that
all corresponding production Sources can
be acquired, recovered and sustained
against actual exchanges.

Required remaining verification includes:

- Readiness evidence after acquisition
  generation change.
- Recovery cancellation symmetry.
- Terminal cleanup diagnostics.
- Native subscription parameter resolution.
- Ongoing recovery liveness.
- Actual production normalization policy.

---

## 29. Stream Registry Verification

The existing registry and dependency
architecture contains verification for:

- Persistent graph restoration.
- Dependency ordering.
- Cycle rejection.
- Activation closure.
- Demand ownership.
- Runtime generations.
- Lifecycle planning.
- Stale completion fencing.
- Publication authority.

The principal remaining requirements
concern the interaction between graph
validity and financial operation validity.

A structurally valid graph can still
contain an unsupported financial
operation composition.

For example:

```text
Two Merge inputs contain overlapping
original Source populations.
```

or:

```text
A Convert operation consumes an already
converted population through a transitive
Derived dependency.
```

These require operation-specific financial
preflight.

They should not be addressed by forbidding
all ordinary shared dependencies.

---

## 30. Router Verification

The existing Router test architecture
includes:

```text
contracts.rs

contention.rs

integrity_publication.rs

pipeline.rs
```

These cover important publication
authority, consumer ownership and
financial delivery boundaries.

The principal remaining verification
concerns:

- Scoped current-book handoff.
- Existing healthy consumers during
  auxiliary baseline initialization.
- Native depth sequence compatibility.
- Generation retirement.
- Aggregate retained resources.
- Recording custody integration.

A Router acceptance result establishes
volatile publication admission.

It does not independently establish
durable financial persistence.

---

## 31. Processing Runtime Verification

The dedicated processing infrastructure
contains substantial verification of:

- Worker ownership.
- Processor registration.
- Scheduling.
- Exclusive execution ownership.
- Mailbox admission.
- Buffer accounting.
- Failure retention.
- Worker retirement.
- Dynamic worker resizing.
- Shutdown behavior.

The implementation should retain these
existing ownership properties.

The principal remaining verification
concerns:

```text
Cold dependency graph initialization.

Compatible Source and Derived deadlines.

Upstream financial recovery.

CPU work performed outside dedicated
processing turns.

Complete retained resource accounting.

Terminal diagnostic preservation.
```

These are integration and operational
completion requirements.

They do not justify replacing the
existing processing pool.

---

## 32. Merge Verification

The existing Derived integration suite
contains applicable:

```text
merge.rs

multi_input.rs

parity.rs

hardening.rs

measurement.rs
```

The existing parity scenario exercises
finite Router event-time Merge behavior
against shared ordering primitives.

That is a valuable financial oracle.

However, finite replay and continuously
running Live execution have different
completion conditions.

A finite replay can receive explicit
end-of-input.

A continuously running financial stream
cannot invent that completion boundary
merely because one input is quiet.

Required additional verification includes:

- Overlapping original Source membership.
- Source-local timestamp regression.
- Idle input behavior.
- Native depth sequence maintenance.
- Late internal current-book handoff.
- Source recovery during ordered processing.

---

## 33. Convert Verification

The existing Derived tests exercise
applicable financial conversion behavior.

The current implementation supports
declared data and reference inputs.

The principal remaining financial
verification includes:

- Exact financial reference attribution.
- Reference freshness.
- Reference financial integrity.
- Unused reference dependencies.
- Event-time frontier progression.
- Transitive already-converted input.
- Unavailable valuation behavior.
- Native depth operation valuation.
- Historical and Live financial parity.

The current Live depth conversion model
does not independently establish continuous
mark-to-market revaluation of every
retained book level.

That distinction should remain explicit
until the intended financial product is
defined.

---

## 34. Financial Streaming Verification

The existing financial streaming targets
include:

```text
stream_protocol

stream_client

stream_transport

stream_performance
```

They provide verification of applicable:

- Protocol encoding.
- Protocol validation.
- Framing.
- Subscription control.
- Financial publication delivery.
- Generation boundaries.
- Client queue admission.
- Slow-reader isolation.
- Connection termination.
- Delivery accounting.

The principal outstanding financial
streaming limitation remains:

```text
External consumers do not receive a
complete authoritative initial depth
snapshot.
```

The current protocol explicitly represents
the omitted snapshot behavior.

This is preferable to falsely advertising
an initialized external book.

However, it does not provide a complete
external stateful order-book consumer
contract.

---

## 35. External Book Initialization Verification

A future completed external initialization
contract should establish:

```text
Consumer subscribes.

Authoritative current book baseline
is established.

Applicable generation and publication
boundary are identified.

Subsequent updates are delivered without
an unrepresented gap.

Consumer can reconstruct the complete
current book.
```

Required regression cases include:

- Cold Source initialization.
- Late external subscription.
- Concurrent internal subscribers.
- Book invalidation.
- Replacement snapshot.
- Slow consumer termination.
- Large snapshot representation.
- Subscription generation replacement.

The existing internal CurrentBookHandoff
mechanism provides useful infrastructure.

However, it is not automatically equivalent
to the future external initialization
protocol.

---

# Part III — Persistence and Operational Verification

## 36. PostgreSQL Test Architecture

The repository contains actual persistent
definition verification.

One principal opt-in test is:

```text
authorized_persistence_restoration_and_cleanup
```

Relevant source:

```text
engine/tests/live/integration/source/database.rs
```

The test requires:

```text
MARKETFORGE_DATABASE_URL
```

It is explicitly ignored by default.

The test exercises applicable:

- Authoritative instrument metadata.
- Source registration.
- Definition retrieval.
- Duplicate registration.
- Desired-state revision progression.
- Revision conflict.
- Fresh runtime restoration.
- Concurrent registration.
- Transaction rollback.
- Invalid instrument metadata.
- Definition deletion.
- Registration preservation.
- Explicit database failure.
- Cleanup of test-owned identities.

This is meaningful persistent verification
infrastructure.

It must be executed only against an
appropriately authorized testing database.

---

## 37. Database Verification Safety

The inspected Live PostgreSQL integration
test obtains its database connection
directly from:

```text
MARKETFORGE_DATABASE_URL
```

It creates unique test-owned stream
identities and attempts scoped cleanup.

However, the test does not establish
the same complete testing-database
identity guard used by the existing
Forge testing registry.

This is an important safety limitation.

Unique test identities do not make arbitrary
production database execution acceptable.

Additionally, terminating a test process
through an external timeout can prevent
normal test cleanup from running.

### Required correction

Establish a dedicated Live testing database
contract.

Verify:

```text
Database identity

Testing-purpose marker

Applicable schema

Required migrations

Test-owned identities

Cleanup responsibility

Recovery after interrupted test execution
```

Never make automatic fallback to a
production connection an ordinary test
behavior.

---

## 38. Persistent Schema Provisioning

The Rust repository contains Live
migrations for the existing recording
and stream-definition tables.

However, the previous persistence audit
did not establish complete integration
of Live schema provisioning into the
normal installation and startup workflow.

Before verifying durable Live behavior,
establish a reproducible database
environment.

For example:

```text
Fresh testing database
          ↓
Catalogue schema available
          ↓
Live migrations applied
          ↓
Required instrument fixtures registered
          ↓
Persistent definition tests
          ↓
Recording tests
          ↓
Cleanup verification
```

A successful memory-backed management
test cannot replace this database
verification.

---

## 39. Actual Management Persistence Verification

The principal management integration tests
use an explicit memory-backed definition
store.

That store is useful for:

- Controlled persistence failure.
- Delayed storage completion.
- Runtime graph installation.
- Lost-response recovery.
- Administrative revision conflict.
- Application shutdown during storage.

However, these tests do not independently
verify every production PostgreSQL
constraint and transaction behavior.

The previous persistence review identified
a potential incompatibility involving
deletion of Derived definitions that
retain outgoing dependency rows.

This requires an actual database-backed
regression.

Additional required cases include:

- Concurrent persistent edits.
- Source catalogue drift.
- Definition registration mismatch.
- Durable save followed by runtime
  installation failure.
- Restoration after that failure.
- Complete dependency-row replacement.

---

## 40. Financial Recording Verification

The existing recording worker can be
tested through its abstract batch writer.

The application integration suite includes:

```text
recorder_counts_confirmed_commit_and_failed_attempt_at_writer_boundary
```

This verifies important distinctions:

```text
Pending record

In-flight record

Confirmed complete write

Failed or ambiguous write attempt
```

However, automatic financial recording
is explicitly rejected during normal
Live application startup.

The current test therefore verifies
the standalone recorder boundary.

It does not establish:

```text
Actual Source
    → Router
    → Production recorder
    → PostgreSQL
    → Durable financial coverage
```

That complete execution path remains
missing.

---

## 41. Required Financial Recording Verification

The production recording milestone
requires deterministic verification of:

### Financial representation

- Trade records.
- Logical depth snapshots.
- Logical depth deltas.
- Associated depth levels.
- Empty logical operations.
- Book invalidations.
- Native financial provenance.

### Durable identity

- Stable recording epochs.
- Stable committed positions.
- Restart behavior.
- Duplicate identity recognition.
- Conflicting identity rejection.

### Transaction behavior

- Complete logical operation commitment.
- Batch failure.
- Ambiguous commit outcome.
- Idempotent retry.
- Confirmed committed frontier.

### Runtime ownership

- Recording demand.
- Router custody transfer.
- Backpressure.
- Recording failure.
- Graceful shutdown.
- Incomplete cleanup.

### Export

- Stable committed export boundary.
- Correct Parquet representation.
- Coverage manifest.
- Exact logical event reconstruction.

These are prerequisites for using recorded
Live data as an authoritative Bootstrap
input.

---

## 42. Application Integration Verification

The repository contains substantial
application-level integration tests.

Representative scenarios include:

```text
application_drives_sources_merge_convert_metrics_and_shutdown

always_on_manual_demand_retry_and_generation_metrics_are_isolated

originating_failure_and_retry_do_not_restart_independent_source

quiet_readiness_deadline_is_a_failure_and_shutdown_commands_are_owned

cold_and_late_depth_consumers_get_current_authoritative_baselines

cancelled_retry_caller_does_not_abandon_accepted_lifecycle_work
```

These exercise actual cooperation between
existing runtime subsystems.

The principal application findings should
receive targeted tests for:

- Initial activation-graph validation.
- Typed lifecycle operation identity.
- Graph replacement during shutdown.
- Central runtime task termination.
- Complete lifecycle capacity enforcement.
- Shutdown error propagation.
- End-to-end shutdown admission.

The existing application owner should
remain the principal runtime authority.

---

## 43. Management API Verification

The existing management integration
suite verifies applicable:

- Authentication.
- Role authorization.
- Reviewed change plans.
- Idempotency.
- Revision conflicts.
- Persistent save failure.
- Definition creation.
- Derived graph construction.
- Worker resizing.
- Stream restart.
- Temporary demand ownership.
- SSE notifications.
- Configuration editing.
- Administrative shutdown.

Important existing tests include:

```text
lost_apply_response_resolves_same_owned_operation_without_duplicate_storage

accepted_storage_commit_after_shutdown_remains_saved_and_restores_without_old_leases
```

These establish valuable intended
administrative ownership behavior.

The remaining management correctness
requirements are targeted rather than
architectural replacement tasks.

---

## 44. Required Management API Regressions

Required additional cases include:

### Lease acquisition versus expiry

An accepted demand command must not create
an orphaned owner after its lease has
already been removed.

### Cancelled lease release

A cancelled release caller must not leave
a permanently unresolved releasing lease.

### Cascading restart

The operation must identify whether the
root or the complete required affected
graph has become ready.

### Unknown mutation outcome

A structured HTTP timeout must not be
misinterpreted as proof that the
administrative mutation was rejected.

### Client close

Closing a client must remain effective
even when no notification receiver exists.

### Shutdown admission

Reserved management shutdown admission
must remain meaningful at the application
command boundary.

### Configuration persistence

The operation must distinguish:

```text
File not replaced.

File replaced with uncertain durability.

File saved.

Live configuration applied.

Live application failed.
```

These are important operational correctness
boundaries.

---

## 45. Management TUI Verification

The existing TUI verification uses
Ratatui's TestBackend.

Representative tests exercise:

- Narrow terminal fallback.
- Worker resize presentation.
- Stale-state presentation.
- Stable stream selection.
- Reviewed-plan confirmation.
- Duration overflow rejection.
- Missing instrument metadata.
- Terminal control sanitation.

The management integration suite also
contains:

```text
tui_intent_uses_real_http_client_and_quit_leaves_daemon_running
```

This verifies the actual backend's
integration with the management HTTP
interface and running application.

The UI therefore has an existing
verification foundation.

The main missing coverage concerns its
asynchronous interaction and ownership
boundaries.

---

## 46. Required TUI Regressions

The TUI's principal correctness issues
should receive deterministic tests.

Required scenarios include:

```text
Detailed integrity response arrives after
stream selection changes.

Derived form is opened before another
operator modifies its definition.

Catalogue template population changes
while a Source form is open.

Daemon instance changes during a
reviewed plan.

An older overview completes after
a newer overview.

Settings changes after initial load.

A lease expires while retained by
the local backend.

Connection becomes stale while the
Actions modal remains open.

Backend update queue becomes full
during interface shutdown.
```

These tests are more important than
cosmetic verification alone.

A visually polished interface must still
operate the correct financial definition
and preserve administrative ownership.

---

## 47. Metrics Verification

The existing metrics tests establish
applicable:

- Latency accumulation.
- Interval reset.
- Concurrent observation.
- Immutable snapshots.
- Generation-aware throughput.
- Counter reset behavior.
- Multiple reader isolation.
- Publication accounting.
- Recording commit accounting.
- Prometheus response bounds.

An important existing application test is:

```text
one_native_batch_counts_ten_source_events_and_thirty_delivery_admissions
```

The intended result is:

```text
Native messages:
    1

Accepted Source events:
    10

External delivery admissions:
    30
```

This preserves the distinction between
acquisition, financial publication and
consumer fanout.

---

## 48. Required Metrics Regressions

The previously identified measurement
inconsistencies should be verified
through actual production instrumentation.

Required cases include:

- Source delay for trade and depth.
- Actual socket-write latency.
- Protocol projection duration.
- Event-time buffer waiting.
- Derived input capacity failures.
- Recovery request versus job accounting.
- Final shutdown measurements.
- Generation retirement metrics.
- Process CPU availability.
- Process RSS availability.
- Stale exporter observations.

The purpose is to ensure each metric
describes the actual measured boundary.

A metric should not silently remain zero
because its production update path was
never connected.

---

# Part IV — Verification Reproducibility

## 49. Confirmed Fresh-Checkout Limitation

The inspected repository does not contain
all inputs required by its ordinary
Live verification suite.

The principal missing tracked inputs are:

```text
data/.config/live/general.toml

data/.cache/live/websocket-fixtures/

data/.cache/live/rest-fixtures/

examples/engine/live/stream-consumer.rs
```

The existing tests and Cargo manifest
reference these applicable locations.

The complete Git tree was inspected and
was not truncated.

The missing paths therefore represent
confirmed repository reproducibility
limitations at the inspected revision.

They may exist in the developer's local
environment.

Their local existence does not make the
repository independently reproducible.

---

## 50. General Configuration Test Dependency

Several ordinary integration tests
directly load:

```text
data/.config/live/general.toml
```

They assert particular configuration
values.

For example:

```text
Shutdown timeout

Unix publication path

Connection limits

Recording settings

Metrics configuration

Recovery settings
```

This means ordinary operator changes to
the local general configuration can affect
the test outcomes.

The fixture should not be the operator's
mutable deployment configuration.

### Recommended correction

Establish a tracked deterministic general
configuration fixture.

Use temporary copies where a test must
modify configuration.

Separate:

```text
Test configuration

Installation example

User deployment configuration
```

The ordinary test suite should not depend
on the developer's local daemon settings.

---

## 51. Captured Exchange Fixture Dependency

Several ordinary normalization and
exchange contract tests load captured
market messages from:

```text
data/.cache/live/
```

The inspected repository does not contain
that captured fixture population.

Some ordinary tests fail explicitly when
the referenced fixture is missing.

The local captures may contain valuable
verification evidence.

However, their absence from the tracked
repository prevents independent
fresh-checkout execution.

### Recommended correction

Establish a fixture policy distinguishing:

```text
Small sanitized deterministic fixtures

Controlled adapted financial fixtures

Larger optional recorded captures

Generated network verification outputs
```

Small deterministic fixture populations
should be tracked.

Larger optional captures should have
explicit acquisition or provisioning
requirements and should not silently
become ordinary test dependencies.

---

## 52. Missing Consumer Example

The Cargo manifest declares:

```toml
[[example]]
name = "stream-consumer"
path = "../examples/engine/live/stream-consumer.rs"
required-features = ["stream-client"]
```

The declared example source is absent
from the inspected Git tree.

The repository's ignore configuration
also excludes the root examples directory.

Consequently, the declared consumer example
cannot be reproduced from the tracked
repository alone.

This is particularly relevant when
verifying all applicable Cargo targets.

### Recommended correction

Either:

- Track the maintained consumer example.
- Move it into an appropriate tracked
  example directory.
- Or remove the obsolete manifest
  declaration.

The same architectural example should
remain available to external Rust
consumers once its intended location
is established.

---

## 53. Missing Verification Evidence

Several documentation references point
toward development and verification
material beneath:

```text
.planning/
```

The inspected repository ignores that
directory.

No corresponding tracked Live
verification reports were established
from the pinned Git tree.

Consequently, this audit cannot
independently confirm historical
executed test totals or benchmark
results referenced by local development
material.

Those results may exist locally.

They should not be reconstructed from
memory or inferred from the existence
of the current tests.

### Recommended correction

Maintain a reproducible verification
evidence contract.

Record:

```text
Repository revision

Feature configuration

Test targets

Executed test count

Passed cases

Failed cases

Ignored cases

Environmental blockers

Benchmark parameters

Applicable fixture identities
```

Do not commit private credentials or
sensitive operational logs.

---

## 54. Continuous Integration Status

The inspected repository does not
contain a tracked GitHub Actions
workflow population.

The existing testing documentation
also states that there is no checked-in
CI workflow defining an additional
required verification matrix.

The repository ignore configuration
excludes:

```text
.github/
```

This is relevant because a local
verification process does not
automatically establish reproducible
verification for future contributors.

### Recommended direction

After correcting fixture reproducibility,
introduce a small explicit CI matrix.

The initial matrix should emphasize:

- Formatting.
- Portable feature compilation.
- Independent client compilation.
- Core Live tests.
- Deterministic integration tests.
- Management tests.
- Documentation consistency.

Public exchange, real database and
performance workloads should retain
appropriate separate opt-in execution
policies.

The current absence of CI should not
be interpreted as absence of existing
local test infrastructure.

---

## 55. Existing Bounded Verification Supervisor

The repository contains:

```text
scripts/engine/testing/
├── README.md
└── bounded_tests.py
```

The supervisor consumes Cargo JSON
test-artifact output.

It discovers compiled test executables
and enumerates applicable test cases.

It can then execute individual cases
through exact libtest selections.

The supervisor is designed to prevent
one hanging test from indefinitely
blocking the complete verification
programme.

This is valuable for asynchronous
financial runtime verification.

---

## 56. Bounded Supervisor Behavior

The existing supervisor supports:

```text
--run

--targets

--cases
```

The target and case filters use full
regular-expression matching.

Without:

```text
--run
```

the supervisor only performs discovery
and records the applicable selection.

When execution is enabled, it runs
one exact test case per invocation.

The current execution deadline is:

```text
30 seconds per test case
```

including the test's setup.

On timeout, the supervisor terminates
the applicable process group.

The supervisor verifies that a successful
execution actually reports one passed
test.

This avoids treating an empty libtest
selection as successful verification.

---

## 57. Bounded Verification Results

The supervisor records applicable
statuses including:

```text
PASS

FAIL

TIMED_OUT_30S

BLOCKED_ENVIRONMENT

IGNORED_EXISTING

FILTERED

NOT_RUN
```

The retained outputs include:

```text
discovery.json

results.json

results.jsonl

Individual case logs
```

This is a useful existing verification
evidence foundation.

The supervisor also refuses to overwrite
an existing completed results directory
during ordinary execution.

Future test verification should preserve
the distinction between:

```text
Test passed.

Test failed.

Test timed out.

Test intentionally ignored.

Test prerequisites unavailable.

Test not executed.
```

---

## 58. Bounded Supervisor Limitations

The existing 30-second supervisor
deadline is appropriate for many
deterministic tests.

However, it is not a universal execution
deadline for every workload.

Examples that may legitimately require
different handling include:

- Public exchange reconnection tests.
- Large persistent database verification.
- Sustained resource measurements.
- Long-running processing stress tests.
- Large financial recovery scenarios.
- Production-like endurance workloads.

The supervisor also does not automatically
classify all fixture-related assertion
failures as environmental blockers.

A missing fixture can appear as a
normal failed test.

### Recommended remaining work

Preserve the existing deterministic
per-case supervisor.

Add explicit workload-specific execution
contracts where necessary.

Do not loosen every ordinary test deadline
merely because particular opt-in workloads
require longer execution.

---

# Part V — Recommended Verification Commands

## 59. Verification Preconditions

Before establishing the next complete
Live test baseline:

1. Confirm the intended repository revision.
2. Preserve existing local configuration.
3. Restore the required deterministic fixtures.
4. Resolve missing Cargo example targets.
5. Confirm the Rust toolchain.
6. Confirm available disk space.
7. Keep different feature configurations
   sequential when sharing Cargo target output.
8. Do not automatically enable ignored
   database or public network workloads.

The commands below are proposed
verification commands.

They were not executed during this audit.

---

## 60. Repository And Toolchain Inspection

From the MarketForge repository root:

```bash
git rev-parse HEAD | cpout

git status --short | cpout

rustc -Vv | cpout

cargo -V | cpout
```

The actual test report should retain
the corresponding revision and
toolchain observations.

A verification result associated with
one revision must not automatically
be attributed to another revision.

---

## 61. Formatting Verification

Run:

```bash
cargo fmt \
  --manifest-path engine/Cargo.toml \
  --all \
  -- \
  --check 2>&1 | cpout
```

Formatting verification does not
establish financial correctness.

It provides a reproducible source
maintenance boundary.

---

## 62. Independent Feature Compilation

The independent portable and client
feature boundaries should be checked.

```bash
set -o pipefail

for features in \
  stream-client \
  management-client \
  management-tui \
  live \
  management-api \
  historical
do
  cargo check \
    --locked \
    --manifest-path engine/Cargo.toml \
    --no-default-features \
    --features "$features" \
    2>&1 | cpout || break
done
```

These commands establish applicable
compilation behavior only.

They do not execute the financial
integration tests.

The exact feature selections may be
extended when additional supported
feature combinations are introduced.

---

## 63. Combined Live Test Compilation

The existing complete Live-related
feature population can be compiled
using:

```bash
set -o pipefail

cargo test \
  --locked \
  --manifest-path engine/Cargo.toml \
  --no-default-features \
  --features management-api,management-tui,stream-client \
  --tests \
  --no-run \
  2>&1 | cpout
```

This establishes whether the applicable
test targets compile.

It does not establish that their
runtime assertions pass.

Any missing tracked fixture or
example dependency should be
addressed according to the actual
selected target requirements.

---

## 64. Combined Live Integration Verification

The complete existing Live-related
integration target population can
be selected explicitly.

```bash
set -o pipefail

cargo test \
  --locked \
  --manifest-path engine/Cargo.toml \
  --no-default-features \
  --features management-api,management-tui,stream-client \
  --no-fail-fast \
  --test live_application \
  --test live_config \
  --test live_derived \
  --test live_exchange_contracts \
  --test live_integrity \
  --test live_metrics \
  --test live_network \
  --test live_normalization \
  --test live_processing \
  --test live_recovery \
  --test live_rest \
  --test live_router \
  --test live_source \
  --test live_websocket \
  --test management \
  --test management_client \
  --test management_tui \
  --test stream_client \
  --test stream_performance \
  --test stream_protocol \
  --test stream_transport \
  2>&1 | cpout
```

Ignored cases remain ignored.

Selecting an integration target does
not automatically authorize its
ignored public network, database
or performance workloads.

The resulting report must distinguish
executed cases from ignored cases.

---

## 65. Live Unit Verification

The combined-feature unit population
can be exercised separately.

```bash
set -o pipefail

cargo test \
  --locked \
  --manifest-path engine/Cargo.toml \
  --no-default-features \
  --features management-api,management-tui,stream-client \
  --lib \
  2>&1 | cpout
```

This is separate from the explicit
integration target selection.

Both populations should participate
in the complete baseline.

---

## 66. Bounded Test Execution

The existing supervisor can be used
to establish a per-case baseline.

```bash
set -o pipefail

run_dir=$(mktemp -d)

export CARGO_TARGET_DIR="$run_dir/target"

cargo test \
  --locked \
  --manifest-path engine/Cargo.toml \
  --no-default-features \
  --features management-api,management-tui,stream-client \
  --tests \
  --no-run \
  --message-format=json \
  > "$run_dir/artifacts.jsonl" \
  && python3 scripts/engine/testing/bounded_tests.py \
    "$run_dir/artifacts.jsonl" \
    "$run_dir/results" \
    --run \
    2>&1 | cpout
```

The retained test results are located
within the corresponding generated
run directory.

The existing supervisor should be
used according to its documented
artifact requirements.

Do not reuse an old artifact
population after changing the
compiled feature configuration.

---

## 67. Inspecting Verification Results

The retained bounded verification
report can be inspected with:

```bash
jq '
  group_by(.status)
  | map({
      status: .[0].status,
      count: length
    })
' "$run_dir/results/results.json" | cpout
```

Individual failing or blocked cases:

```bash
jq '
  .[]
  | select(
      .status == "FAIL"
      or .status == "TIMED_OUT_30S"
      or .status == "BLOCKED_ENVIRONMENT"
    )
  | {
      target,
      name,
      status,
      detail,
      log
    }
' "$run_dir/results/results.json" | cpout
```

The exact failing financial boundary
should be investigated before
modifying expectations.

Do not update financial fixtures
merely to make an unexplained
regression pass.

---

# Part VI — Public Exchange Verification

## 68. Public Network Test Architecture

The repository contains a separate:

```text
live_network
```

integration target.

Its source organization includes:

```text
network/
├── rest/
│   ├── bulk.rs
│   ├── service.rs
│   └── smoke.rs
└── websocket/
    ├── bulk.rs
    ├── manager.rs
    └── slot.rs
```

The applicable public network tests
are explicitly ignored where they
require actual exchange connectivity.

This is appropriate.

Ordinary deterministic verification
should not depend on the immediate
availability of public exchanges.

Public network execution remains a
separate compatibility milestone.

---

## 69. Bulk WebSocket Verification

The existing bulk WebSocket test
contains:

```text
all_exchange_profiles_live
```

It is intended to exercise applicable:

```text
15 exchange profiles

2 financial channels per profile

30 profile/channel combinations
```

The test can restrict its profile
population using:

```text
MF_LIVE_FILTER
```

The test records individual outcomes
and produces a final failure summary.

### Existing reporting limitation

The printed success denominator is
fixed at 30.

When a filter is used, that denominator
does not represent the actual selected
population.

A filtered successful execution should
not be interpreted as 30 verified
profile/channel combinations.

The test report should retain the
actual selected and executed population.

---

## 70. Bulk REST Verification

The existing public REST test contains:

```text
verifies_public_rest_endpoints_in_bulk
```

It supports applicable:

```text
LIVE_REST_PROFILE

LIVE_REST_MAX
```

These controls permit progressive
verification rather than immediately
probing every configured endpoint.

The test retains generated fixture
outputs beneath:

```text
engine/target/live-rest-fixtures/
```

This is distinct from the older
normalization fixture dependency:

```text
data/.cache/live/rest-fixtures/
```

A complete fixture provisioning contract
must therefore explicitly connect any
intended capture-generation and test
consumption workflows.

Do not assume that executing one network
test automatically provisions every
ordinary normalization fixture.

---

## 71. Public Network Verification Procedure

The recommended public verification
sequence is:

```text
Select one exchange profile.

Verify native subscription construction.

Verify connection establishment.

Verify subscription acknowledgment.

Verify native observations.

Verify financial normalization.

Verify integrity readiness.

Verify bounded continued execution.

Verify reconnect behavior.

Verify recovery behavior.

Verify orderly shutdown.
```

Only after the selected profile is
understood should the verification
population expand.

For example:

```text
Binance Spot

Then Binance Linear

Then Binance Inverse

Then another exchange family
```

This allows failures to remain
attributable to their actual exchange
and financial configuration.

A complete public network test should
not be treated as a substitute for
deterministic financial failure
injection.

---

## 72. Public Network Verification Limitations

Public exchange verification depends
on applicable:

- Network availability.
- Exchange maintenance.
- Geographic restrictions.
- Endpoint availability.
- Market activity.
- Instrument availability.
- Rate limits.
- Exchange policy changes.

A failed network test can indicate:

```text
MarketForge implementation defect

Incorrect local configuration

Unsupported financial profile

External service limitation

Network environment problem
```

The result must preserve that
distinction.

Similarly, a successful subscription
lasting a few seconds does not establish
sustained production reliability.

---

## 73. Profile-Level Readiness Matrix

A future readiness matrix should track
each exchange/market/channel combination
independently.

Suggested columns:

| Capability | Required evidence |
|---|---|
| Configuration | Profile and formats validate |
| Instrument | Authoritative catalogue metadata |
| Connection | Actual production connection |
| Subscription | Correct native request and acknowledgment |
| Normalization | Verified financial interpretation |
| Integrity | Applicable readiness and continuity |
| Reconnection | Replacement acquisition correctly fenced |
| Recovery | Supported financial recovery behavior |
| Recording | Durable accepted financial representation |
| Streaming | Correct consumer delivery |
| Endurance | Sustained representative execution |

Each field should distinguish:

```text
Verified

Failed

Unsupported

Blocked

Not tested
```

The matrix should not use a single
exchange-wide Boolean to describe
all financial capabilities.

For example, an exchange can support
verified trades while its inverse
depth quantity semantics remain
unresolved.

---

# Part VII — Performance and Resource Verification

## 74. Existing Performance Infrastructure

The repository contains several opt-in
Live performance measurements.

Representative examples include:

```text
application_sampling_measurement

real_router_merge_throughput

selector_cpu_benchmark

local_streaming_measurement

unix_delivery_and_slow_reader_measurement
```

These exercise applicable:

- Application sampling overhead.
- Merge processing throughput.
- Ordering-selection cost.
- Financial publication throughput.
- Consumer delivery isolation.

The existing benchmarks are valuable
investigation tools.

They are not complete production
capacity measurements.

---

## 75. Required Benchmark Evidence

A useful performance result must retain:

```text
Repository revision

Rust toolchain

Build profile

Enabled features

Machine CPU

Available memory

Operating system

Effective runtime configuration

Exchange or synthetic workload

Native message population

Canonical event population

Active streams

Active Derived processors

Active external consumers

Measurement duration

Warmup behavior

Financial correctness outcome
```

A throughput number without this
context is difficult to interpret.

For example:

```text
500,000 events per second
```

could refer to:

- Decoder output.
- Accepted Source events.
- Processor input.
- Calculated Derived events.
- Router publications.
- External consumer fanout.

These measurements are not
interchangeable.

---

## 76. Performance Measurement Boundaries

The future benchmark programme should
distinguish:

```text
Native messages per second

Trade records per second

Depth operations per second

Depth levels per second

Accepted Source events per second

Derived input events per second

Derived calculated events per second

Derived accepted events per second

Router publications per second

External delivery admissions per second

Completed socket bytes per second

Confirmed database records per second
```

Performance measurements should also
preserve:

```text
Wall-clock duration

CPU duration

Peak resident memory

Retained payload bytes

Resource reservation

Queue occupancy

Failure counts
```

Do not measure only the fastest isolated
financial processing path and present
that result as complete server capacity.

---

## 77. Proposed Resource Measurement Programme

The following measurements should
precede final global resource policy
design.

| Scenario | Principal observation |
|---|---|
| Idle daemon | Baseline process CPU and RSS |
| Trade Source | Normalization and integrity cost |
| Depth Source | Book state and reconstruction memory |
| Shared WebSocket slot | Subscription and dispatch cost |
| Concurrent recovery | REST and retained-response cost |
| Merge | Ordering and retained-input cost |
| Convert | Reference and valuation cost |
| Unix consumers | Encoding and fanout cost |
| Recording | Queue, commit and database throughput |
| Management | Administrative response and view cost |
| Prometheus | Collection and exposition overhead |
| Managed external workload | Cross-process resources |

These measurements should be obtained
using representative financial workload
sizes.

The resulting evidence should determine
which existing local limits require
global coordination.

---

## 78. Sustained Runtime Verification

The current deterministic integration
suite cannot independently establish
long-running resource stability.

A future endurance verification
programme should include:

```text
Continuous acquisition

Periodic reconnects

Recovery requests

Consumer connection churn

Repeated Derived activation

Worker resize operations

Management observations

Recording batches

Resource-pressure observations
```

The test should observe:

- Resource growth over time.
- Retained stream ownership.
- Orphaned tasks.
- Retired generation cleanup.
- Financial discontinuities.
- Unreleased resource reservations.
- Queue saturation.
- Persistent recording progress.

The appropriate test duration and
workload should be determined from
the deployment requirements.

No endurance measurement was performed
during this audit.

---

## 79. Failure Injection

Existing controlled transport and
processing harnesses provide useful
failure-injection foundations.

Future application-level fault
scenarios should include:

```text
Exchange disconnect

Malformed native message

Conflicting duplicate trade

Invalid depth sequence

REST throttling

REST timeout

Recovery completion after retirement

Processor failure

Consumer queue exhaustion

Socket write timeout

Database unavailability

Ambiguous database commit

Management request cancellation

Application shutdown during graph edit

Worker retirement during resource pressure
```

The principal verification requirement
is not merely that the daemon remains
alive.

The correct outcome may involve explicit
financial invalidation or controlled
runtime failure.

Financial correctness must not be
sacrificed to preserve superficial
application availability.

---

# Part VIII — Consolidated Current Readiness

## 80. Overall Architecture Status

The existing MarketForge Live architecture
can be summarized as:

```text
Persistent instrument catalogue
          ↓
Persistent stream definitions
          ↓
Configuration-driven acquisition
          ↓
Native financial normalization
          ↓
Trade and depth integrity
          ↓
Source execution
          ↓
StreamRouter
          ↓
Derived processing
          ↓
External financial streaming
```

The application also includes:

```text
Demand-based runtime activation

Dependency-aware lifecycle

Runtime generation authority

Shared exchange quotas

Recovery coordination

Dedicated CPU processing workers

Management HTTP

Standalone management TUI

Metrics

Prometheus

Coordinated shutdown
```

This is already a substantial financial
infrastructure implementation.

It is not an empty architectural
prototype.

However, several important financial
and operational integrations remain
incomplete.

---

## 81. Readiness Classification

The following classifications describe
the inspected source implementation.

They are not release certification.

| Subsystem | Current implementation assessment |
|---|---|
| Configuration | Substantial; reproducibility and wiring issues remain |
| WebSocket | Substantial; exchange-specific production integration requires completion |
| REST and limiters | Substantial; production quota and feedback consistency requires work |
| Normalization | Substantial; precision and native economics require verification |
| Trade integrity | Substantial; recovery coverage incomplete |
| Depth integrity | Substantial; production reset and recovery paths incomplete |
| Source execution | Substantial; readiness and recovery integration require correction |
| Stream registry | Substantial; financial graph compatibility requires completion |
| Router | Substantial; initialization and recording boundaries incomplete |
| Processing runtime | Substantial; scheduling and resource coordination require verification |
| Merge | Implemented; financial composition and continuous ordering issues remain |
| Convert | Implemented; reference and composition semantics require completion |
| PostgreSQL definitions | Implemented; provisioning and durable verification require completion |
| Financial recording | Standalone foundation implemented; production integration missing |
| Financial streaming | Implemented; external book initialization incomplete |
| Live application | Substantial; lifecycle and shutdown corrections remain |
| Management API | Substantial; ownership and operation completion issues remain |
| Management TUI | Functional early frontend; state consistency and usability require work |
| Metrics | Substantial; measurement wiring and resource coverage incomplete |
| Global Resource Manager | Not implemented |
| Bootstrap integration | Not implemented |

No numerical implementation-completion
percentage is assigned to these
subsystems.

Such a percentage would require an
explicit agreed capability inventory,
weighting and verification method.

The 20-document audit completion
percentage describes documentation
progress only.

---

## 82. Strong Existing Architectural Foundations

The following components should be
preserved.

### Shared exchange infrastructure

REST, WebSocket and applicable quota
ownership already have reusable
infrastructure.

### Financial normalization

The existing configuration-driven
normalization architecture should remain
the financial interpretation boundary.

### Financial integrity

Trade and depth controllers already
provide important financial state and
generation semantics.

### Runtime registry

The existing registry and dependency
graph provide runtime ownership and
activation planning.

### StreamRouter

The Router already provides an
authoritative financial publication
boundary.

### Processing runtime

The dedicated processing pool already
provides worker ownership, resource
accounting and dynamic resizing.

### Management

The management service already
provides authenticated reviewed
administrative execution.

### Metrics

The existing completed snapshot
architecture supports independent
operational observation.

These components do not require
replacement merely because future
capabilities remain unfinished.

---

## 83. Consolidated Configuration And Transport Findings

The principal remaining findings are:

| Finding | Classification |
|---|---|
| Missing deterministic general configuration fixture | Confirmed reproducibility issue |
| Missing captured fixture population | Confirmed reproducibility issue |
| Missing declared stream-consumer example | Confirmed repository issue |
| Recovery jitter not connected to production reconnect | Confirmed wiring gap |
| Management port-zero cross-validation inconsistency | Confirmed validation issue |
| Required WebSocket handshake headers not propagated | Confirmed integration gap |
| Instrument-aware route selection incomplete | Integration limitation |
| Healthy connection recycling during subscription changes | Existing behavior requiring operational review |
| Production/test quota-binding differences | Confirmed integration inconsistency |
| Missing applicable production usage-header feedback bindings | Confirmed integration gap |
| Recovery retry integration | Incomplete |

These findings principally belong
to documents 01–03.

The appropriate development direction
is targeted infrastructure completion.

---

## 84. Consolidated Financial Normalization Findings

The principal remaining financial
normalization findings are:

```text
Production Exact precision versus
fixture Round precision.

Native versus derived quantity
precision.

Missing explicit rounding provenance
where applicable.

Unresolved Bitget inverse depth
quantity semantics.

Provisional exchange-specific native
mappings.

Incomplete transport receive timestamp
preservation.

REST completion-time fallback semantics.

Historical and Live economic parity.
```

These should be addressed before
claiming complete financial support
across every configured profile.

Correct financial interpretation is
more important than increasing the
number of advertised supported
exchanges.

---

## 85. Consolidated Trade Integrity Findings

The principal trade integrity findings
include:

- Automatic REST recovery is currently
  restricted to Binance Spot.
- Other configured automatic recovery
  declarations can lack executable
  strategies.
- Cross-acquisition recovery remains
  incomplete.
- Ordinary duplicate identities do not
  always establish financial-content
  equivalence.
- Recovery provenance requires further
  completion.
- Coverage persistence requires further
  verification.

The next implementation milestone
should prioritize the actual supported
trade recovery contract.

Not every exchange necessarily exposes
sufficient evidence for complete
automatic recovery.

Where complete recovery cannot be
proved, the application must preserve
explicit unverified coverage.

---

## 86. Consolidated Depth Integrity Findings

The principal depth integrity findings
include:

- Automatic fresh-snapshot recovery
  remains incomplete for applicable
  WebSocket-initialized Sources.
- REST publication-reset conditions
  require correction.
- Processor-level reset support is
  not fully connected to production
  Source execution.
- Initial bridge behavior requires
  verification.
- Pending recovery expiration requires
  idle-path verification.
- Exchange-specific sequence and
  quantity interpretation require
  completion.
- Current authoritative state and
  historical native coverage remain
  distinct.

These issues should be resolved
through the existing depth integrity
architecture.

Do not create another independent
order-book reconstruction engine.

---

## 87. Consolidated Source And Registry Findings

The principal remaining findings
include:

```text
Generation-specific readiness evidence.

Unsupported recovery policy handling.

Native instrument resolution consistency.

Depth/trade cancellation asymmetry.

Ongoing recovery deadlines.

Terminal failure diagnostics.

Operation-specific graph compatibility.

Processing demand ownership.

Graph transition correctness.
```

These findings concern the boundary
between individually implemented
financial components and their actual
continuous runtime composition.

The existing SourceRuntimeBuilder,
SourceRuntimeSupervisor, StreamGraph
and runtime registry remain valuable
architectural foundations.

---

## 88. Consolidated Router And Processing Findings

The principal remaining findings
include:

```text
Internal baseline delivery scope.

Compatibility with native sequence
maintenance transitions.

Aggregate Router resource accounting.

Cooperative processing-turn limits.

Compatible cold startup deadlines.

Upstream recovery behavior.

Terminal processing report retention.

Processor-owned memory accounting.

Processing observation contention.
```

Several of these concerns require
representative runtime measurements.

Others originate from specific
source-level integration inconsistencies.

They should receive targeted regression
verification before a broad resource
or performance redesign.

---

## 89. Consolidated Derived Financial Findings

The principal remaining Merge and
Convert findings include:

```text
Overlapping original Source membership.

Transitive unsupported operation
composition.

Native depth progression semantics.

Untimed baseline fanout.

Source-local timestamp regression.

Quiet input progression.

Unused conversion reference dependencies.

Unavailable valuation policy.

Reference financial integrity.

Continuous depth valuation semantics.
```

These findings concern the actual
financial meaning of Derived output.

They should not be addressed solely
through scheduler modifications.

The financial operation contract must
first establish the intended behavior.

The processing runtime should then
implement that contract.

---

## 90. Consolidated Persistence Findings

The principal persistence findings
include:

```text
Incomplete Live migration provisioning.

Database environment inconsistency.

Testing database identity safeguards.

Derived definition deletion behavior.

Restored Source metadata compatibility.

Instrument specification provenance.

Persistent/runtime divergence handling.

Missing complete real PostgreSQL
management verification.
```

Persistent definitions are already
implemented.

The remaining work should establish
their reproducible and verified
production lifecycle.

Do not introduce a replacement
persistent definition repository.

---

## 91. Consolidated Recording Findings

Financial recording is one of the
principal incomplete architectural
capabilities.

The existing implementation provides:

```text
Database schema foundation.

Recording event representation.

Bounded recording control.

Asynchronous recording worker.

Batch writer.

Confirmed recording metrics.
```

However, the following remain missing
or incomplete:

```text
Durable recording identity allocation.

Recording epoch lifecycle.

Logical depth operation representation.

Snapshot and invalidation persistence.

Per-stream committed frontier.

Complete financial provenance.

Idempotent recording retry.

Ambiguous commitment resolution.

Operational coverage maintenance.

Recording work disposition accounting.

Production Router recording adapter.

Automatic recording demand.

Bounded production recording lifecycle.

Recording retention.

Committed PostgreSQL-to-Parquet export.
```

The application explicitly rejects
automatic recording.

This rejection should remain until
the actual required recording contracts
are established.

---

## 92. Consolidated Streaming Findings

The current financial streaming
architecture is substantial.

The principal outstanding findings
include:

- External authoritative book
  initialization.
- Complete consumer continuity
  contract.
- Protocol representation compatibility
  for all canonical values.
- Accurate frame failure classification.
- Client communication-progress
  supervision.
- Explicit external recovery and
  reconnection semantics where required.

The current Rust streaming client
does not provide durable delivery
or automatic financial replay.

These should remain explicit limitations.

Future Bootstrap integration may
provide additional initialization
mechanisms.

However, the current consumer
protocol should not pretend those
mechanisms already exist.

---

## 93. Consolidated Application Findings

The principal application findings
include:

```text
Initial required activation closure
not completely validated.

Graph-operation identity collision.

Feature-dependent profile-selection
documentation inconsistency.

Incomplete reconciliation error reporting.

Incomplete shutdown error propagation.

Unsettled graph transition outcomes
during shutdown.

Central task failure supervision.

Hard daemon shutdown duration not
established.
```

The current LiveApplication already
provides substantial runtime ownership.

The next development should correct
these particular operational
inconsistencies.

Do not replace the application with
another independent orchestration
framework.

---

## 94. Consolidated Management Findings

The principal management findings
include:

```text
Lease acquisition and expiration
ownership races.

Cancelled release reconciliation.

Cascade restart completion scope.

Unknown mutation outcome handling.

Idempotency resolution during shutdown.

Client close-state persistence.

Configuration save outcome distinction.

Reserved shutdown admission across
service boundaries.

Management wrapper completion versus
underlying runtime cleanup.
```

These affect the reliability of
administrative execution.

They should be corrected before
depending on the management interface
for unattended production orchestration.

The existing reviewed-plan and
accepted-operation architecture
should remain.

---

## 95. Consolidated TUI Findings

The principal TUI correctness findings
include:

```text
Incorrect detailed integrity attribution.

Derived edit revision capture.

Mutable instrument-template selection.

Stale Settings and Clients observations.

Unordered asynchronous overview responses.

Incomplete daemon-instance invalidation.

Stale lease mutation admission.

Obsolete lease retention.

Unknown mutation resolution.

Potential blocked backend shutdown.
```

The TUI also requires substantial
usability improvements.

However, the financial observation and
administrative correctness issues
should precede cosmetic redesign.

A complete visual redesign is not a
prerequisite for completing the core
financial runtime.

---

## 96. Consolidated Metrics Findings

The principal remaining metrics
requirements include:

```text
Accurate publication latency semantics.

Channel-specific Source delay.

Complete Derived wait and overflow
instrumentation.

Recovery scheduler measurements.

Detailed resource observations.

Per-connection publication measurements.

Linux and macOS process observation parity.

Final shutdown observation boundaries.
```

The existing immutable snapshot
architecture should remain the
principal metrics collection boundary.

Do not introduce a second independent
collector merely to support a new
dashboard.

---

## 97. Consolidated Resource Management Findings

MarketForge currently has substantial
local resource enforcement.

However, it does not yet establish:

```text
Global resource inventory.

Global CPU allocation.

Global memory allocation.

Cross-workload resource reservation.

Managed workload admission.

Resource grant lifecycle.

Resource-pressure policy.

Cross-process resource accounting.

Bootstrap resource grants.
```

These capabilities belong to the
future central Resource Manager.

That manager should coordinate the
existing resource owners.

It should not replace their local
enforcement mechanisms.

---

# Part IX — Recommended Development Sequence

## 98. Development Sequencing Principle

The remaining implementation should
be organized according to dependency
relationships.

For example:

```text
Bootstrap requires reliable recorded
financial history.

Reliable recorded financial history
requires an appropriate recording
representation.

The recording representation requires
clear financial integrity and
publication semantics.
```

Implementing these components in the
opposite order would risk constructing
Bootstrap against an unstable or
incomplete financial foundation.

The recommended sequence should
therefore prioritize underlying
financial correctness and operational
ownership.

Not every outstanding usability issue
must be completed before Bootstrap.

The development scope should distinguish
actual prerequisites from independent
improvements.

---

## 99. Milestone 0 — Establish Reproducible Baseline

Before further substantial implementation:

1. Confirm the current repository revision.
2. Reconcile findings from earlier audited
   revisions with the selected development
   baseline.
3. Establish deterministic tracked fixtures.
4. Resolve missing declared examples.
5. Compile the independent feature matrix.
6. Compile the combined Live test population.
7. Execute the deterministic test baseline.
8. Record actual failures and ignored cases.
9. Establish database verification safeguards.
10. Retain the verification evidence.

### Completion condition

A developer can reproduce the ordinary
Live verification population without
depending on unspecified local captures,
private configuration or production
database access.

Existing test failures are explicitly
recorded and understood.

This milestone does not require every
future financial feature to be complete.

---

## 100. Milestone 1 — Financial Acquisition Correctness

Complete the principal acquisition
and normalization integration findings.

### Configuration

- Correct incompatible recovery
  declarations.
- Align production validation paths.
- Complete the required reconnect
  configuration wiring.

### WebSocket

- Propagate required native headers.
- Resolve applicable native market routes.
- Verify production subscription behavior.
- Establish the intended reconnect
  and subscription-change policy.

### REST

- Correct production quota ownership.
- Connect verified exchange feedback.
- Establish applicable recovery retry
  behavior.
- Verify actual native request parameters.

### Normalization

- Establish authoritative precision
  semantics.
- Resolve unsupported quantity
  interpretation.
- Preserve timestamp provenance.
- Verify actual instrument economics.

### Completion condition

Each selected supported Source profile
has a reproducible and verified
production acquisition contract.

Unsupported profiles or behaviors
remain explicitly unavailable.

---

## 101. Milestone 2 — Trade And Depth Continuity

Complete financial continuity behavior
through the actual Source execution
architecture.

### Trade

- Supported automatic recovery.
- Cross-acquisition continuity handling.
- Conflicting duplicate recognition.
- Explicit unresolved coverage.
- Recovery ownership.
- Bounded recovery execution.

### Depth

- Correct publication reset.
- Fresh-snapshot recovery.
- Applicable native sequence semantics.
- Idle recovery deadlines.
- Authoritative state reconstruction.
- Explicit invalidation.
- Correct initialization handoff.

### Source

- Generation-specific readiness.
- Recovery cancellation.
- Ongoing recovery liveness.
- Terminal ownership and diagnostics.

### Completion condition

Acquisition interruptions cannot
silently produce incorrectly
continuous financial state.

Supported recoveries establish the
required authoritative evidence.

Unsupported or incomplete recoveries
remain explicitly qualified.

---

## 102. Milestone 3 — Internal Financial Processing Completion

Complete the principal graph, Router
and Derived financial correctness
issues.

### Registry

- Financially compatible graph
  composition.
- Correct dependency closure.
- Appropriate demand ownership.

### Router

- Scoped current-book handoff.
- Compatible native sequence
  progression.
- Correct publication and consumer
  authority.

### Processing

- Compatible startup deadlines.
- Upstream recovery behavior.
- Explicit terminal diagnostics.
- Verified scheduling and retained
  ownership.

### Merge and Convert

- Original Source overlap validation.
- Supported operation composition.
- Ordering behavior.
- Idle-input policy.
- Reference integrity.
- Unavailable valuation semantics.
- Historical/Live financial parity.

### Completion condition

The supported internal financial
processing graph behaves according
to its declared financial semantics.

A Source interruption or invalid
financial input cannot silently
produce misleading Derived continuity.

---

## 103. Milestone 4 — Persistent Definitions And Recording Contract

Complete the persistent operational
foundation.

### Persistent definitions

- Reproducible Live migrations.
- Compatible database configuration.
- Testing database safeguards.
- Correct definition mutation.
- Correct dependency persistence.
- Catalogue compatibility.
- Persistent/runtime divergence policy.

### Recording contract

Determine the intended durable
financial product.

Resolve:

```text
Accepted financial state history

Native observation history

Recovered observations

Snapshot boundaries

Delta boundaries

Invalidation

Financial provenance

Recording identity

Committed coverage
```

### Completion condition

The actual durable financial
representation is explicitly defined.

Required schema changes and migration
contracts are established.

No future Bootstrap component needs
to guess the meaning of recorded
financial observations.

---

## 104. Milestone 5 — Production Financial Recording

Complete the existing recording
implementation.

The required architecture includes:

```text
Authoritative recording identity
          ↓
Router recording custody
          ↓
Bounded recording work
          ↓
Complete financial batch
          ↓
Transactional persistence
          ↓
Confirmed committed frontier
          ↓
Recording coverage
          ↓
Committed export
```

Principal requirements:

- Recording epoch allocation.
- Logical depth operations.
- Complete financial provenance.
- Idempotent persistence.
- Ambiguous commit handling.
- Recording failure ownership.
- Bounded resource retention.
- Automatic recording demand.
- Application lifecycle integration.
- Coverage reporting.
- Shutdown commitment.

### Completion condition

The running Live application can
automatically record its supported
financial streams into PostgreSQL.

The durable recorded output preserves
the agreed financial contract.

Recording completeness is based on
confirmed commitment and coverage,
not volatile publication admission.

Only after this condition is established
should normal application startup
permit automatic recording.

---

## 105. Milestone 6 — Resource Observation And Global Allocation

Begin representative resource
measurement earlier in development.

Complete the resource allocation
implementation once the principal
runtime workloads are sufficiently
defined.

The Resource Manager should establish:

```text
Resource inventory

Configured budgets

Actual reservations

Effective grants

Workload admission

Allocation transitions

Resource release

Resource pressure policy

Cross-process ownership
```

Reuse:

```text
Processing worker resizing

Processing BufferBudget

Source resource limits

Router queue limits

Recovery scheduler limits

REST response limits

Publication queue budgets
```

### Completion condition

Live can authoritatively determine
which applicable workloads are
permitted to execute and which
resources remain reserved.

An accepted resource grant cannot
be silently released before the
actual workload relinquishes its
ownership.

The future Bootstrap workload can
receive an explicit enforceable
resource contract.

---

## 106. Milestone 7 — Operational Hardening

Complete the application and
management issues necessary for
reliable daemon operation.

Principal requirements include:

- Correct initial activation validation.
- Typed lifecycle operation ownership.
- Failure supervision.
- Complete cleanup reporting.
- Bounded administrative admission.
- Reliable shutdown handoff.
- Lease ownership reconciliation.
- Explicit unknown mutation outcomes.
- Persistent/runtime divergence
  handling.
- Recording-aware shutdown.
- Resource allocation observability.

These requirements should be developed
alongside the preceding milestones.

They do not need to wait until every
financial capability has been
implemented.

### Completion condition

The application can be started,
observed, modified and shut down
through a reliable operational
contract.

Unfinished work remains explicitly
owned.

Financial and administrative
failures remain truthfully
represented.

---

## 107. Milestone 8 — External Consumers And Forge Integration

Complete the required external
integration surfaces.

### Financial streaming

- Correct protocol representation.
- Required depth initialization.
- Explicit continuity boundaries.
- Consumer lifecycle ownership.

### Forge

- Live executable build.
- Managed binary installation.
- Static configuration validation.
- Daemon startup.
- Status inspection.
- Graceful shutdown.
- Log inspection.
- Management TUI launch.

### TUI

Correct the administrative and
observation consistency defects.

Complete the minimum interface
required for ordinary operational
management.

### Completion condition

The existing Rust financial
application can be operated
reproducibly from the MarketForge
workspace.

External consumers can identify
the actual financial initialization
and continuity guarantees available
to them.

The TUI remains an independent
administrative process.

A complete cosmetic redesign is
not required to satisfy this
milestone.

---

## 108. Milestone 9 — Live Verification Gate

After the applicable implementation
milestones:

1. Execute the deterministic test population.
2. Execute the required database-backed
   verification.
3. Verify supported public exchange profiles.
4. Verify production recording.
5. Verify financial continuity interruptions.
6. Verify operational shutdown.
7. Verify resource enforcement.
8. Execute representative sustained workloads.
9. Record actual performance evidence.
10. Update the profile readiness matrix.

### Completion condition

The intended initial supported Live
deployment can operate reliably under
its declared financial and resource
contracts.

Every remaining unsupported capability
is explicitly identified.

This is the recommended readiness
boundary before beginning complete
Bootstrap integration.

---

# Part X — Bootstrap Prerequisites

## 109. Bootstrap Is A Separate Future Workload

The completed audit confirms that
Bootstrap is not yet integrated into
the existing Live application.

The intended relationship remains:

```text
Historical Pipeline
    Prepare historical financial data.

Live
    Own continuous financial execution.

Bootstrap
    Coordinate historical preparation
    and historical-to-live initialization.

Resource Manager
    Coordinate workload resources.
```

Bootstrap should not replace the
historical engines.

It should not independently replace
Live acquisition.

It should not introduce another
financial normalization architecture.

It should coordinate the required
initialization and reconciliation
contract.

---

## 110. Bootstrap Requires Durable Financial Boundaries

Bootstrap is expected to use
applicable:

```text
Historical pipeline publications

Committed Live database recordings

Recent Live in-memory observations
```

These inputs have different ownership
boundaries.

For example:

```text
Historical publication:
    Committed finite financial interval.

Live recording:
    Confirmed durable continuous history.

Live in-memory tail:
    Current retained financial observations.
```

The Bootstrap workload must reconcile
these inputs.

That is not possible reliably if the
underlying inputs do not establish
their applicable identity, coverage
and ordering semantics.

---

## 111. Recording Prerequisite

Before using Live database data as
an authoritative Bootstrap input,
the recorder must provide:

```text
Stable recording epoch.

Confirmed committed position.

Logical financial event boundaries.

Native financial provenance.

Recording coverage.

Applicable integrity evidence.

Explicit discontinuities.

Consistent export cut.
```

The current standalone recording
foundation does not yet establish
the complete contract.

Therefore, production recording
completion is a principal Bootstrap
prerequisite.

---

## 112. Live Tail Prerequisite

Bootstrap also requires access to the
appropriate recent Live financial
population.

The current Router retains applicable
runtime state and bounded queues.

However, these do not automatically
establish a dedicated historical
catch-up segment.

The future Live-tail contract should
define:

```text
Retained interval

Applicable financial identities

Recording frontier relationship

Source acquisition generation

Book generation

Publication ordering

Coverage limitations

Retention ownership

Resource budget
```

Do not assume that an arbitrary
Router consumer queue is equivalent
to an authoritative Bootstrap tail.

The exact retained-tail mechanism
remains future development.

---

## 113. Export Prerequisite

Bootstrap requires an appropriate
committed PostgreSQL-to-Parquet
financial export boundary.

The exporter must establish:

```text
Which stream?

Which recording epoch?

Which committed frontier?

Which financial interval?

Which logical events?

Which integrity observations?

Which specification provenance?
```

The export must remain stable while
the Live recorder continues processing
subsequent financial work.

The current repository contains
shared PostgreSQL and Parquet
infrastructure.

However, the inspected Live recording
architecture does not establish the
complete committed export workflow.

---

## 114. Resource Prerequisite

The future Bootstrap executable
should receive its workload and
resource requirements from Live.

Conceptually:

```text
Live
    Resolve initialization requirement.

Resource Manager
    Establish applicable resource grant.

Bootstrap
    Execute granted preparation workload.

Historical engines
    Execute applicable jobs.

Live
    Validate result and coordinate handoff.
```

Bootstrap should not independently
decide how many workers or how much
memory belong to its workload.

Resource reservation, execution
completion and actual release must
remain explicit.

---

## 115. Continuous Handoff Prerequisite

Bootstrap completion does not merely
mean that historical Parquet files
were produced.

The intended final result must
establish a compatible transition
into continuous Live execution.

Conceptually:

```text
Historical boundary
          ↓
Committed Live history
          ↓
Recent Live retained tail
          ↓
Reconciliation
          ↓
Verified initialization boundary
          ↓
Continuous Live execution
```

Applicable requirements include:

- Duplicate handling.
- Sequence compatibility.
- Financial ordering.
- Gap identification.
- Source identity compatibility.
- Book initialization.
- Coverage attribution.
- Generation ownership.
- Resource release.

These requirements depend on the
completed Live financial contracts.

---

## 116. Minimum Bootstrap Readiness Checklist

Before beginning full Bootstrap
integration, the following principal
conditions should be established.

### Acquisition

- [ ] Supported Source profiles are explicitly identified.
- [ ] Production acquisition paths are verified.
- [ ] Native instrument metadata is authoritative.
- [ ] Financial quantity precision is established.

### Financial integrity

- [ ] Trade discontinuities are explicitly represented.
- [ ] Supported trade recovery is verified.
- [ ] Depth invalidation and restoration are verified.
- [ ] Source generation boundaries are reliable.
- [ ] Unverified coverage remains explicitly represented.

### Publication

- [ ] Authoritative accepted financial events are identifiable.
- [ ] Logical depth operations remain distinguishable.
- [ ] Initialization boundaries are explicit.
- [ ] Obsolete publication authority is fenced.

### Recording

- [ ] Automatic recording is operational.
- [ ] Durable recording identities are established.
- [ ] Confirmed committed frontiers are available.
- [ ] Logical depth event history is preserved.
- [ ] Recording and financial coverage are available.
- [ ] Recording failure behavior is verified.

### Export and retained tail

- [ ] Stable committed database export is available.
- [ ] Parquet output is financially compatible.
- [ ] Recent Live-tail ownership is defined.
- [ ] The committed-history-to-tail boundary is identifiable.

### Resource management

- [ ] Applicable workload grants are defined.
- [ ] CPU and memory allocation are coordinated.
- [ ] External workload ownership is explicit.
- [ ] Resource release follows actual cleanup.

### Operations

- [ ] Live startup is reproducible.
- [ ] Runtime lifecycle and failure supervision are reliable.
- [ ] Shutdown ownership is verified.
- [ ] Managed workload integration has an authoritative owner.

These conditions are proposed readiness
gates.

Their exact implementation scope should
be agreed before the corresponding
development milestones begin.

---

## 117. What Does Not Need To Block Bootstrap

Not every improvement identified in
the implementation audit is a
mandatory Bootstrap prerequisite.

Examples of potentially independent
or deferred improvements include:

- Complete management TUI visual
  redesign.
- Advanced terminal interaction
  features.
- Extensive Grafana dashboards.
- Remote administrative deployment.
- Custom management permission systems.
- Durable administrative notification
  archives.
- Every possible public exchange
  integration.
- Every possible Derived operation.
- Advanced automatic scaling.
- Future analytical workloads.

The principal requirement is that the
initial supported Live scope is
financially reliable and operationally
manageable.

Bootstrap does not need to wait until
MarketForge supports every conceivable
future capability.

---

# Part XI — Final Implementation Assessment

## 118. Mandatory Versus Optional Work

The remaining findings should be
classified into three implementation
groups.

### Mandatory financial correctness

These affect the truthfulness of
financial observations:

```text
Normalization economics

Trade coverage

Depth synchronization

Generation authority

Financial publication

Derived financial semantics

Durable recording
```

### Mandatory operational correctness

These affect reliable execution:

```text
Resource ownership

Application supervision

Administrative ownership

Persistent state consistency

Failure reporting

Coordinated shutdown

Reproducible verification
```

### Optional or scope-dependent improvements

These affect usability, additional
coverage or broader deployment:

```text
Additional exchange profiles

Advanced TUI widgets

Advanced metrics exposition

Remote administration

Additional financial operations

Automatic optimization
```

The implementation plan should not
assign equal priority to every finding.

---

## 119. Proposed Workstream Dependencies

The principal dependency structure is:

```mermaid
flowchart TD
    A[Reproducible verification baseline]
    B[Acquisition and normalization correctness]
    C[Trade and depth continuity]
    D[Source execution and runtime authority]
    E[Router and Derived financial correctness]
    F[Persistent definition and recording contracts]
    G[Production financial recording]
    H[Committed export and Live tail]
    I[Resource observations]
    J[Global Resource Manager]
    K[Operational hardening]
    L[Live readiness gate]
    M[Bootstrap integration]

    A --> B
    B --> C
    C --> D
    D --> E

    A --> F
    C --> F
    E --> F
    F --> G
    G --> H

    A --> I
    D --> I
    E --> I
    I --> J
    G --> J

    A --> K
    D --> K
    E --> K
    G --> K
    J --> K

    H --> L
    J --> L
    K --> L
    L --> M
```

This is a proposed dependency model.

It does not require strictly sequential
execution of every workstream.

For example, resource observations and
operational hardening can be developed
alongside financial correctness work.

The diagram principally identifies
completion dependencies for the
Bootstrap readiness boundary.

---

## 120. Recommended Immediate Development Task

The first implementation task following
this audit should establish the
reproducible verification baseline.

It should not immediately introduce
Bootstrap or a new financial subsystem.

The task should:

```text
Inspect the current repository revision.

Resolve missing deterministic fixtures.

Resolve missing example targets.

Compile independent features.

Compile combined Live features.

Execute deterministic verification.

Record actual failures.

Reconcile existing audit findings
against the current source.
```

This will convert the implementation
audit into an executable engineering
baseline.

Subsequent development tasks can then
refer to:

```text
Confirmed existing defect

Failing regression test

Missing capability

Verified implementation boundary
```

rather than relying exclusively on
source-derived concerns.

---

## 121. Recommended First Financial Development Milestone

After establishing the baseline, the
first substantial financial development
milestone should focus on:

```text
Trade and depth recovery completion.
```

The work should begin with applicable
acquisition and normalization
prerequisites.

The existing trade and depth integrity
architectures should remain.

The principal goal is:

```text
A Source can lose financial continuity,
identify the resulting limitation,
recover through a supported authoritative
mechanism or explicitly remain unverified,
and establish correct replacement
financial authority.
```

This capability is fundamental to:

- Continuous financial processing.
- Reliable downstream calculations.
- Durable recording.
- Accurate historical reconstruction.
- Bootstrap initialization.

---

## 122. Criteria For Marking An Issue Completed

A development issue should be classified
as completed only when the applicable
requirements are satisfied.

Recommended completion evidence:

```text
Implementation exists.

Production integration is connected.

Applicable configuration is validated.

Relevant regression test exists.

Regression test executes successfully.

Failure behavior is explicit.

Documentation matches the implementation.
```

For database or exchange-specific
capabilities, additional applicable
verification is required.

A type declaration, placeholder method
or successful compile alone should not
be treated as completed production
functionality.

---

## 123. Criteria For Marking A Subsystem Operational

A subsystem can be considered operational
within a declared supported scope when:

1. Its intended execution contract is
   established.
2. It is connected to the production
   application.
3. Its configuration requirements are
   reproducible.
4. Applicable financial invariants have
   deterministic verification.
5. Expected operational failures are
   explicitly represented.
6. Its resource ownership is bounded
   according to the applicable contract.
7. Shutdown and retirement behavior
   are verified.
8. Remaining unsupported behavior is
   documented.

This definition deliberately permits
limited supported scope.

A subsystem does not need to implement
every possible future capability to
be useful.

However, its current guarantees must
remain truthful.

---

## 124. Overall Readiness Conclusion

At the inspected revision, MarketForge
Live should be classified as:

```text
Substantial implemented financial
runtime infrastructure.

Advanced integration foundation.

Incomplete production financial
continuity and persistence.

Not yet verified as a complete
production-ready continuous financial
server.
```

The architecture is already much more
developed than a simple exchange
WebSocket application.

The current implementation provides:

- Shared exchange infrastructure.
- Configuration-driven financial
  normalization.
- Trade and depth integrity.
- Source runtime management.
- Recovery coordination.
- Persistent stream definitions.
- Dependency-aware activation.
- Generation-specific financial
  authority.
- Central financial routing.
- Dedicated CPU processing.
- Merge and Convert.
- External Unix streaming.
- Independent Rust clients.
- Authenticated management.
- Dynamic worker resizing.
- Standalone management TUI.
- Metrics and Prometheus.
- Coordinated shutdown.

The principal remaining architectural
capabilities are:

```text
Complete production financial recovery.

Complete automatic recording.

Committed recording export.

Authoritative recent Live-tail ownership.

Global Resource Manager.

Managed Bootstrap integration.
```

The remaining implementation should
build on the established architecture.

---

## 125. Inspection Limitations

This document was produced using the
specified GitHub repository revision
and the preceding implementation-review
documents.

The complete audit spans several
repository revisions.

The final source tree was inspected
for the current test and fixture
population.

The following were not performed:

- Fresh Rust compilation.
- Complete unit test execution.
- Complete integration test execution.
- Feature dependency verification
  through compilation.
- Actual PostgreSQL mutation tests.
- Public exchange execution.
- Production recording execution.
- Actual management daemon execution.
- Interactive management TUI testing.
- CPU or RSS benchmarking.
- Endurance testing.
- Resource pressure testing.
- Bootstrap execution.

No executed test totals are claimed.

No production throughput numbers are
claimed.

No precise implementation-completion
percentage is claimed.

Some identified failure scenarios
are source-derived and require
targeted executable reproduction.

The proposed milestone ordering
represents an architectural
recommendation.

It is not an already approved
implementation plan.

---

## 126. Final Architectural Conclusion

The complete Live implementation
audit establishes that MarketForge
already contains the principal
architecture of a sophisticated
financial data runtime.

The project does not need to start
again.

The existing components should
be preserved:

```text
Configuration

WebSocket infrastructure

REST infrastructure

Shared exchange limiters

Financial normalization

Trade integrity

Depth integrity

Recovery coordination

Source execution

Stream registry

Demand registry

StreamRouter

Processing runtime

Merge

Convert

Persistent definitions

Recording foundations

External streaming

Rust clients

LiveApplication

ManagementService

Management TUI

Metrics
```

The appropriate development direction
is targeted completion of the
missing financial and operational
contracts.

The next major architecture should
ultimately become:

```text
MarketForge Live
│
├── Shared acquisition infrastructure
│
├── Financial normalization
│
├── Financial integrity
│   ├── Trade continuity
│   └── Order-book continuity
│
├── Recovery coordination
│
├── Source runtime management
│
├── Stream registry and demand
│
├── StreamRouter
│
├── Financial processing
│   ├── Merge
│   └── Convert
│
├── Financial recording
│   ├── Durable identities
│   ├── Committed frontiers
│   ├── Coverage
│   └── PostgreSQL export
│
├── External financial streaming
│
├── Resource Manager
│
├── Managed Bootstrap
│   ├── Historical pipeline
│   ├── Recorded Live history
│   ├── Recent Live tail
│   ├── Reconciliation
│   └── Continuous handoff
│
├── Metrics
│
└── Administrative control
    ├── Management API
    ├── Rust management client
    ├── Management TUI
    └── Forge orchestration
```

The financial recording, Resource
Manager and managed Bootstrap
components shown above include future
capabilities.

They must not be interpreted as
already completed implementation.

The recommended next direction is:

```text
Establish reproducible verification.

Complete financial acquisition correctness.

Complete trade and depth recovery.

Complete financial processing contracts.

Complete durable recording.

Establish global resource coordination.

Complete operational hardening.

Verify the supported Live runtime.

Then integrate Bootstrap.
```

Preserve the established architecture.

Correct demonstrated financial and
operational inconsistencies.

Implement genuinely missing capabilities.

Verify actual execution.

Maintain truthful financial coverage.

Avoid unnecessary subsystem replacement.

Develop MarketForge Live into a reliable
foundation for continuous financial
engineering, Bootstrap, Spectra and
subsequent quantitative workloads.
