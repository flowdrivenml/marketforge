# 12 — Verification and Acceptance

## 1. Status

Status: Architectural reference — deferred implementation.

This milestone establishes the final integrated verification and
acceptance requirements for MarketForge Static.

Static implementation must follow the completion and verification of
Dynamic Live, Resource Management, Bootstrap and the preceding Forge
integration milestones.

The preceding Static milestones establish the architectural and
implementation foundations.

```text
00 — Architecture and Design Principles
01 — Reusable Component Contracts
02 — Pipeline Configuration and Compilation
03 — Native Acquisition
04 — Financial Processing Pipeline
05 — Static Processing Graph
05.1 — Dedicated Static TUI
06 — Publication and Recording
07 — Instance Lifecycle and Process Isolation
08 — Resource and Exchange Quota Management
09 — Bootstrap Integration
10 — Performance and Observability
11 — Control API and Forge Integration
```

The objective is to verify the complete execution environment rather
than repeat every individual subsystem test.

Acceptance must be based on the actual implemented architecture,
supported capabilities and reproducible execution evidence.

Do not claim production readiness solely because implementation
milestones have been completed.

---

## 2. Verification Objectives

Static verification must establish:

- Independent executable operation.
- Correct construction of user-selected building blocks.
- Authoritative configuration and component resolution.
- Immutable execution topology.
- Financial correctness equivalent to existing implementations.
- Correct fixed communication relationships.
- Explicit resource and quota ownership.
- Independent execution of multiple instances.
- Compatible Bootstrap initialization.
- Correct publication and recording.
- Effective performance configurability.
- Minimal unnecessary runtime overhead.
- Functional dedicated Ratatui construction and inspection.
- Preservation of existing Dynamic Live and Historical behavior.

The verification framework must distinguish implementation existence,
demonstrated correctness and demonstrated performance.

These are separate acceptance conditions.

---

## 3. Verification Layers

| Layer | Responsibility |
|---|---|
| Component | Independent correctness of reusable building blocks |
| Contract | Configuration, input, output and financial compatibility |
| Compiler | Deterministic execution-plan construction |
| Integration | Actual component communication and execution |
| Executable | Standalone process behavior |
| Financial equivalence | Comparison with existing authoritative implementations |
| Operational | Lifecycle, ownership, failure and resource behavior |
| Public network | Actual supported exchange acquisition |
| Performance | Reproducible latency, throughput and resource measurements |
| Interface | Forge CLI and dedicated Ratatui usability |
| Regression | Preservation of existing MarketForge functionality |

Successful component tests do not independently establish complete
pipeline correctness.

Successful public exchange acquisition does not independently establish
financial correctness.

Successful performance benchmarks do not independently establish
delivery completeness.

All relevant verification layers must remain distinguishable.

---

## 4. Reuse Existing Verification Infrastructure

Static must reuse the completed MarketForge verification resources.

Applicable resources include:

- Native WebSocket captures.
- Native feed variant fixtures.
- REST recovery fixtures.
- Exchange protocol contract tests.
- Financial normalization regression tests.
- Trade and depth integrity tests.
- Recovery integration tests.
- Historical financial publications.
- Merge and Convert verification datasets.
- Recording and reconstruction tests.
- Streaming protocol tests.
- Bootstrap verification resources.
- Existing process lifecycle tests.
- Existing performance benchmarks.
- Ratatui and PTY verification infrastructure.

Do not duplicate native captures or financial datasets merely because
the same reusable components execute through Static.

Introduce Static-specific fixtures only where required to verify
different composition, execution, communication or lifecycle behavior.

Preserve authoritative fixture inventories and provenance.

Deterministic verification must remain executable without public
exchange access.

---

## 5. Component Reuse and Regression

Verify that Static uses the authoritative MarketForge implementations
rather than independent copies of financial algorithms.

Particular attention is required where existing components have been
extracted from Dynamic Live-specific construction dependencies.

Verify applicable:

- Independent component construction.
- Equivalent financial behavior.
- Explicit dependencies.
- Configuration compatibility.
- State ownership.
- Lifecycle behavior.
- Resource accounting.
- Failure handling.
- Optional functionality elimination.

Run existing regression suites after each material reusable component
refactoring.

Do not replace established Dynamic Live tests with Static-specific
tests.

The introduction of Static must not destabilize the infrastructure
on which Dynamic Live depends.

---

## 6. Recipe and Compiler Verification

The execution-plan compiler must be verified independently of
continuous execution.

Verify:

- Recipe schema validation.
- Deterministic configuration precedence.
- Authoritative native capability resolution.
- Component identity and version resolution.
- Registered artifact availability.
- Executable compatibility.
- Component configuration validation.
- Input and output contract compatibility.
- Financial semantic compatibility.
- Fixed connection topology.
- Required internal dependencies.
- Optional component exclusion.
- Logical and physical graph construction.
- Resource and quota requirement calculation.
- Bootstrap requirement resolution.
- Reproducible execution-plan identity.

Equivalent resolved construction inputs should produce equivalent
compiled plans.

Validation and plan inspection must not establish unnecessary
market-data connections, consume exchange quotas or start financial
recording.

Operational conditions requiring actual admission or execution must
remain explicitly identified.

---

## 7. Negative Construction Matrix

The compiler must reject representative invalid constructions.

| Invalid construction | Expected result |
|---|---|
| Unknown component | Explicit resolution failure |
| Missing registered implementation | Build or availability diagnostic |
| Incompatible executable | Construction rejected |
| Missing required input | Component-specific diagnostic |
| Incompatible financial representation | Explicit compatibility rejection |
| Unsupported native feed | Capability rejection |
| Ambiguous native identity | Topology rejection |
| Unsupported dependency cycle | Graph validation failure |
| Invalid resource configuration | Admission or configuration failure |
| Incompatible output schema | Output contract rejection |
| Missing required historical initialization | Initialization requirement failure |
| Conflicting recording ownership | Startup admission failure |

Diagnostics must identify the actual incompatible component, field or
relationship.

Do not silently substitute alternative components, native feeds or
financial representations.

---

## 8. Representative Pipeline Matrix

Integrated verification must exercise meaningful constructions rather
than only isolated subsystem capabilities.

### A. Minimal native acquisition

```text
WebSocket → Native consumer
```

Verify direct native delivery without normalization, integrity,
financial recovery, recording or Bootstrap.

### B. Normalized-only processing

```text
WebSocket → Normalization → Publication
```

Verify canonical interpretation with explicitly unverified financial
continuity.

### C. Integrity-validated trades

```text
WebSocket → Trade normalization → Trade integrity → Output
```

Verify applicable trade identity, continuity, deduplication and
recovery behavior.

### D. Authoritative depth processing

```text
WebSocket → Depth normalization → Depth integrity → Book consumer
```

Verify snapshot initialization, sequence handling, reconstruction,
invalidation and recovery.

### E. Fixed multi-input processing

```text
Trades ─────────┐
Depth ──────────┼── Financial processor
Open interest ──┤
Funding rates ──┘
```

Verify compatible auxiliary financial observations, independent
arrival cadences, reference freshness and multi-input semantics.

### F. Financial transformation

```text
Several acquisitions → Merge → Convert → Output
```

Verify ordering, valuation, reference relationships and financial
provenance.

### G. Fixed fan-out

```text
Financial processor
        ├── Required recorder
        ├── Required computational consumer
        └── Optional publisher
```

Verify actual delivery outcomes, partial failures and backpressure
isolation.

### H. Stateful initialization

```text
Acquisition → Integrity → Bootstrap-initialized processor → Output
```

Verify historical reconciliation, catch-up and explicit handoff.

### I. Registered custom processing

```text
Compatible financial input → Registered custom component → Output
```

Verify component resolution, executable compatibility, input and
output contracts, resource requirements and lifecycle integration.

### J. Multiple independent branches

```text
Acquisition A → Processing A → Output A

Acquisition B → Processing B → Output B
```

Verify independent readiness and failure propagation.

These constructions are representative.

The actual matrix must follow the completed component population.

Unsupported or deferred capabilities must not be reported as tested
successful constructions.

---

## 9. Native Acquisition Acceptance

Exercise the actual Static acquisition construction path.

Verify supported arrangements including:

- Dedicated connection per subscription.
- Dedicated connection per instrument.
- Fixed shared connections.
- Multiple instruments.
- Multiple compatible native channels.
- Complete connection-level native consumption.
- Compiled channel and instrument demultiplexing.
- Fixed native fan-out.

Required transport verification includes:

- Native subscription construction.
- Required handshake parameters.
- Acknowledgment correlation.
- Early-message buffering.
- Heartbeat behavior.
- Native identity validation.
- Original payload preservation.
- Native message boundaries.
- Receipt timestamp propagation.
- Connection generation fencing.
- Fixed subscription restoration.
- Explicit backpressure.
- Controlled shutdown.

The complete Dynamic Live WebSocketManager must not be required for
fixed Static acquisition.

The native delivery implementation must perform only the
classification and coordination required by the selected acquisition
contract.

---

## 10. Financial Equivalence

Equivalent Dynamic Live and Static pipelines must produce equivalent
financial results under equivalent observation populations and
execution conditions.

```text
Authoritative native fixture population
        │
        ├── Dynamic Live execution
        │
        └── Static execution
                    │
                    ▼
            Financial comparison
```

Compare applicable:

- Normalized financial fields.
- Price and quantity precision.
- Native financial identities.
- Financial timestamps.
- Accepted trade population.
- Duplicate detection.
- Financial sequence validation.
- Reconstructed order-book state.
- Financial invalidation.
- Recovery outcomes.
- Merge ordering.
- Conversion results.
- Derived computational results.
- Financial continuity evidence.

For floating-point computational components, establish appropriate
numerical equivalence tolerances.

Different live observation arrival orders may legitimately produce
different results for arrival-sensitive algorithms.

Use deterministic input ordering and compatible clock semantics when
establishing equivalence.

Do not claim financial equivalence merely because output schemas match.

---

## 11. Financial State and Temporal Correctness

Verify that the compiled execution graph preserves:

- Exclusive mutable financial state ownership.
- Compatible shared financial state.
- Borrowed state access lifetimes.
- Atomic depth update boundaries.
- Applicable financial generations.
- State invalidation.
- Component reset policies.
- Reference freshness requirements.
- Native message and financial batch boundaries.

Multi-input verification must include asynchronous observations,
different publication cadences, late inputs, missing references and
financial discontinuities.

Historical replay and Bootstrap initialization must preserve
information availability boundaries.

Particular attention is required for:

- Funding effective time versus funding observation time.
- Open interest units and observation semantics.
- Reference prices available at the time of processing.
- Later-recovered financial observations.
- Stateful feature window completion.
- Model input preparation.

Do not allow Static optimizations to introduce look-ahead bias or
financial state visibility that would be invalid under the
authoritative component contract.

---

## 12. Graph and Communication Verification

Verify that the logical construction resolves into the intended
physical execution topology.

Applicable verification includes:

- Direct component invocation.
- Fixed fan-in.
- Fixed fan-out.
- Independent execution branches.
- Shared intermediate computations.
- Shared acquisition.
- Explicitly shared financial state.
- Bounded communication.
- Execution group placement.
- Timer-driven processing where required.
- Multi-input synchronization.
- Compatible batching.
- Explicit finite replay completion.

The Dynamic Live StreamRouter must not be instantiated.

Verify the absence of unnecessary:

- Dynamic stream registration.
- Runtime consumer discovery.
- Runtime graph reconstruction.
- General-purpose publication routing.
- Per-observation configuration resolution.
- Serialization between compatible in-process components.

Absence of the StreamRouter must be established through actual
construction and execution evidence, not merely configuration labels.

Required ordering, delivery and state-transition guarantees must
remain present through the compiled communication relationships.

---

## 13. Optional Capability Elimination

Verify that unselected components and supporting services are not
instantiated.

Representative checks:

| Excluded capability | Expected absence |
|---|---|
| Normalization | No normalizer state or processing |
| Financial integrity | No integrity controller |
| Financial recovery | No unneeded REST recovery workers |
| Recording | No recording pools, queues or tasks |
| External publication | No publication server or serialization workers |
| Bootstrap | No preparation process or catch-up infrastructure |
| Detailed instrumentation | No detailed timing collectors or histograms |
| Control API | No control server or request-processing tasks |
| Accelerator support | No unnecessary accelerator runtime initialization |

The absence of optional functionality must be verifiable through
component inventory, task ownership, resource inspection and
appropriate performance measurements.

Required financial and transport correctness mechanisms must remain
present regardless of optional capability selection.

A component compiled into the executable does not necessarily
contribute runtime overhead.

Distinguish executable availability from actual instantiation.

---

## 14. Delivery and Backpressure Verification

Exercise representative overload and delivery failure scenarios:

- Slow required consumer.
- Slow optional consumer.
- Queue capacity exhaustion.
- Retained payload-byte exhaustion.
- Computational worker saturation.
- Slow external publication.
- Recording backlog.
- Database interruption.
- Partial fixed fan-out failure.

Verify that the actual outcome follows the selected delivery contract.

Required observations must not disappear silently.

Explicitly loss-tolerant consumers must expose omissions according to
their declared contracts.

Distinguish:

- Accepted observation.
- Delivered observation.
- Processed observation.
- Externally received observation.
- Durably recorded observation.

Do not use successful queue admission as evidence of downstream
processing or durable commitment.

---

## 15. Publication and Recording Acceptance

Verify compatible output representations through the actual Static
execution path.

Applicable verification includes:

- Native publication.
- Normalized-only publication.
- Integrity-accepted publication.
- Financial state publication.
- Derived observation publication.
- Supported auxiliary financial observations.
- Compatible registered custom outputs.
- External consumer connection and disconnection.
- Publication ordering.
- Publication continuity.
- Financial lifecycle evidence.
- Recording ownership.
- Durable commitment.
- Recording continuity.
- Depth reconstruction.
- Recording catalogue discoverability.

Verify that independent Static instances cannot silently acquire
incompatible writer ownership over the same logical recording.

Actual PostgreSQL integration tests must exercise the established
recording contracts.

Successful database insertion alone is insufficient evidence of
recording correctness.

Verify compatibility with the existing historical retrieval and
Bootstrap preparation mechanisms.

---

## 16. Instance Lifecycle Acceptance

Exercise the actual standalone Static executable.

Verify:

- Direct executable launch.
- Forge-managed launch.
- Multiple simultaneous instances.
- Distinct instance and execution-generation identities.
- Independent acquisition and component state.
- Independent output endpoints.
- Partial graph readiness.
- Controlled startup failure.
- Startup resource rollback.
- Explicit instance replacement.
- Supported restart policies.
- Graceful shutdown.
- Idempotent shutdown requests.
- Forced termination.
- Unexpected process termination reconciliation.
- Stale instance metadata handling.
- Owned supporting process cleanup.

Static must remain executable without the Dynamic Live daemon.

Static must remain executable without either TUI.

One instance terminating must not directly terminate unrelated
instances.

Shared infrastructure failures and operating-system resource pressure
must remain distinguishable from isolated instance failures.

---

## 17. Resource and Exchange Quota Acceptance

Verify resource ownership across:

```text
Dynamic Live
Static instance A
Static instance B
Historical workloads
Bootstrap
```

Applicable verification includes:

- Resource requirement compilation.
- Authorized admission.
- Standalone resource allocation.
- Managed resource grants.
- Aggregate memory accounting.
- Supported CPU placement.
- Queue resource ownership.
- Database connection coordination.
- Recording resource allocation.
- Supporting process allocations.
- Resource exhaustion behavior.
- Safe permitted resource adjustments.
- Cleanup following failed initialization.
- Reconciliation following process failure.

Exchange quota verification must establish:

- Correct shared ownership domains.
- Active connection ownership.
- Atomic admission across applicable quota domains.
- Cancellation and permit release.
- Actual transmission-related admission semantics.
- Shared cooldown propagation.
- Restriction preservation across process restarts.
- No unrestricted fail-open behavior.

Use deterministic simulations before public multi-instance execution.

Independent processes must not assume independently available full
exchange quotas.

Do not introduce unnecessary per-observation inter-process quota
coordination.

---

## 18. Bootstrap Acceptance

Verify that Static can initialize compatible stateful components
through the existing Bootstrap executable without requiring Dynamic
Live supervision.

Applicable verification includes:

- Historical source resolution.
- Financial representation compatibility.
- Historical coverage validation.
- Continuous acquisition during preparation.
- Bounded temporary segment storage.
- Historical reconciliation.
- Historical replay.
- Computational state initialization.
- Multi-input initialization.
- Incremental catch-up.
- Explicit handoff authority.
- Partial graph readiness.
- Initialization cancellation.
- Supporting process cleanup.
- Obsolete session rejection.
- Temporary resource release.

Compare initialized computational state against equivalent
deterministic replay where practical.

Successful Bootstrap process completion must not be confused with
successful computational initialization or final handoff.

Actual financial recordings and continuous market-data verification
remain required.

Do not claim uninterrupted handoff without evidence supporting
both financial and delivery continuity.

---

## 19. Registered Custom Component Acceptance

The full Research and Development framework remains a separate
development initiative.

Initial Static acceptance must remain possible using built-in
components and explicitly integrated verification components.

When registered custom component infrastructure becomes available,
verify:

- Authoritative database registration.
- Exact component version resolution.
- Artifact availability and identity.
- Compatible executable construction.
- Component descriptor discovery.
- Configuration validation.
- Financial input and output contracts.
- Multiple input and output relationships.
- Historical initialization requirements.
- Custom component performance measurement.
- Component error propagation.
- Independent component verification.

Database registration alone must not establish executable
availability, financial correctness or authorization.

Native custom components must not be advertised as sandboxed unless
an explicit isolation mechanism establishes that guarantee.

The same compatible component implementation should remain reusable
by Static and future Historical pipelines.

Architectural reference:

```text
.agents/research-and-development/README.md
```

---

## 20. Public Exchange Verification

Public network verification must exercise the actual Static
acquisition path using supported exchange capabilities.

The verification matrix should be derived from the completed
authoritative native feed definitions rather than maintain another
hardcoded exchange capability inventory.

Verify applicable combinations of:

- Exchange.
- Native market.
- Instrument classification.
- Financial channel.
- Feed variant.
- Connection topology.
- Native delivery strategy.

Distinguish verification outcomes:

| Outcome | Meaning |
|---|---|
| Passed | Required acquisition and delivery behavior demonstrated |
| Idle | Subscription established but no qualifying data observed |
| Failed | Required behavior did not succeed |
| Blocked | External restriction prevented verification |
| Deferred | Capability intentionally not implemented |
| Not executed | Verification was not performed |

Successful physical connection establishment is not sufficient
evidence of financial message delivery.

A quiet financial market must not automatically be treated as an
acquisition failure.

Authenticated and unsupported native capabilities must remain
explicitly identified.

Respect actual exchange limits and authorized quota ownership.

Reuse existing bounded public verification harnesses wherever
compatible.

---

## 21. Performance Acceptance

Static's performance objective must be demonstrated through
reproducible measurements.

Representative benchmark comparisons:

| Configuration | Investigation |
|---|---|
| Dynamic Live shared acquisition | Existing operational baseline |
| Dynamic Live dedicated acquisition | Connection isolation effects |
| Static dedicated acquisition | Direct native delivery |
| Static fixed shared acquisition | Compiled demultiplexing |
| Static direct processing | Eliminated routing and communication overhead |
| Static bounded communication | Isolation and queue trade-offs |
| Static shared financial state | Reduced state duplication |
| Instrumentation enabled and disabled | Measurement overhead |
| Control API enabled and disabled | Management overhead |
| TUI attached and disconnected | Inspection overhead |
| Multiple Static instances | Shared resource interference |

Measure applicable:

- Median processing latency.
- p95, p99 and p99.9 latency.
- Queue residence time.
- Scheduling delay.
- Sustained throughput.
- Burst handling.
- CPU consumption.
- Memory consumption.
- Allocation behavior.
- Backpressure.
- Explicit omissions.
- Initialization duration.
- Output completion latency.

Comparisons must preserve equivalent financial observation
populations, algorithms, validation guarantees, output contracts
and resource allocations.

Do not compare native-only Static execution with integrity-validated
Dynamic Live execution and describe the difference as an
equivalent-operation speedup.

---

## 22. Saturation and Sustained Execution

Verify behavior under workloads representative of actual financial
acquisition and computational processing.

Include:

- Ordinary operating load.
- Increasing offered observation rates.
- High-frequency bursts.
- Large native message populations.
- Expensive computational components.
- Independent multi-input arrival.
- Recording pressure.
- Slow publication consumers.
- Multiple competing instances.
- Sustained execution.

Measure offered, admitted, processed and successfully delivered
observation populations separately.

Use controlled open-loop workload generation where appropriate
to avoid hiding processing delays through coordinated omission.

Establish:

- Maximum sustainable workload.
- Tail latency near saturation.
- Resource growth behavior.
- Backpressure onset.
- Explicit overload outcomes.
- Recovery after temporary load spikes.

Do not claim stable performance from short isolated benchmarks
alone.

---

## 23. Instrumentation Acceptance

Verify that enabled measurements accurately describe actual
execution boundaries.

Required distinctions include:

- Computation versus waiting.
- Native arrival rate versus financial record rate.
- Queue residence versus processing latency.
- Exchange event time versus local receipt time.
- Publication admission versus external delivery.
- Recording admission versus durable commitment.

Verify bounded histogram aggregation, sample population reporting,
snapshot collection and graph-level correlation.

Do not derive end-to-end percentiles by adding individual component
percentiles.

Disabled, unavailable and inapplicable measurements must remain
distinguishable.

Benchmark instrumentation overhead under representative workloads.

Required financial timestamps and correctness evidence must remain
independent of optional performance diagnostics.

Opening an inspection interface must not silently activate
expensive measurement functionality.

---

## 24. Dedicated Ratatui Acceptance

The dedicated Static Ratatui is a mandatory acceptance requirement.

Static must not be considered complete solely because its executable
and declarative configuration are functional.

The interactive construction experience must support:

- Component library discovery.
- Built-in and compatible registered building blocks.
- Component configuration.
- Input and output relationship construction.
- Fixed fan-in and fan-out.
- Native feed selection.
- Resource configuration.
- Compatibility diagnostics.
- Recipe creation and editing.
- Logical graph inspection.
- Physical execution-plan inspection.
- Instance launch.
- Multiple-instance discovery.
- Runtime inspection.
- Performance and bottleneck inspection.
- Bootstrap progress.
- Publication and recording inspection.
- Graceful shutdown and instance replacement.

Verify that users can construct representative sophisticated
pipelines without manually writing the complete TOML recipe.

The TUI must preserve access to advanced configuration.

It must not conceal required financial transformations, resource
requirements or incompatible construction relationships.

The usability objective is to make the financial building block
architecture practically accessible.

---

## 25. Forge and Terminal Integration

Verify:

- Central Python Forge TUI launches the dedicated Static Ratatui.
- Direct Static TUI launch remains supported.
- Returning from the dedicated interface restores the central TUI.
- Terminal initialization and restoration are correct.
- CLI and TUI produce compatible declarative recipes.
- Supported TOML configuration survives round-trip editing.
- Expensive operations do not indefinitely block terminal interaction.
- Running instances remain operational after either TUI closes.
- Reopened interfaces can discover existing instances.
- Editing a recipe does not mutate a running instance.

Use controlled PTY verification where appropriate.

The TUI must consume authoritative compiler, catalogue and lifecycle
contracts rather than independently reproduce them.

The interface must remain usable with representative terminal
dimensions and large component populations.

Neither Python Forge nor Ratatui may become a mandatory participant
in continuous financial execution.

---

## 26. Control Interface Acceptance

Verify the applicable Static control protocol and client contracts.

Required verification includes:

- Instance identity.
- Execution-generation validation.
- Effective configuration inspection.
- Compiled topology inspection.
- Acquisition and financial readiness.
- Resource ownership.
- Bounded performance snapshots.
- Bootstrap progress.
- Publication and recording inspection.
- Graceful shutdown.
- Authorization.
- Stale control request rejection.
- Unreachable control endpoint handling.

The control interface must not provide arbitrary graph mutation.

Disabling it must not prevent independent execution.

Protected credentials must not appear in inspection responses or
diagnostics.

Financial streaming and management communication must remain separate
interfaces.

---

## 27. Security and Ownership Verification

Verify applicable:

- Control endpoint authorization.
- Output endpoint ownership.
- Process identity validation.
- Stale PID and execution-generation handling.
- Protected configuration handling.
- Recording writer ownership.
- Artifact identity verification.
- Registered component authorization.
- Supporting process ownership.
- Runtime artifact cleanup.

Custom component discovery must not automatically execute arbitrary
registered code.

Do not assume component registration establishes trust or isolation.

Resource cleanup must not terminate unrelated processes or delete
durable financial artifacts still referenced by other workloads.

Security and ownership guarantees must reflect actual implemented
mechanisms.

---

## 28. Regression Requirements

Before final acceptance, execute the relevant existing MarketForge
regression suites.

Cover applicable:

- Historical acquisition.
- Historical normalization.
- Historical Merge and Convert.
- Live configuration.
- WebSocket infrastructure.
- REST and rate limiting.
- Financial normalization.
- Trade and depth integrity.
- Recovery.
- Dynamic Source execution.
- Dynamic StreamRouter.
- Processing runtime.
- Recording.
- Streaming.
- Management.
- Resource Management.
- Bootstrap.
- Forge CLI.
- Existing Python and Ratatui interfaces.

Static-specific reusable component extraction must preserve the
behavior of existing execution environments.

Do not introduce separate financial implementations to avoid
regression testing.

Document intentional compatibility changes explicitly.

---

## 29. Acceptance Evidence

Maintain an inspectable verification record for each completed
milestone and the final integrated Static acceptance.

The record should include applicable:

```text
Implementation revision

Executable build identity

Configuration and component versions

Verification environment

Test commands

Selected test population

Executed test population

Passed tests

Failed tests

Ignored tests

Blocked verification

Deferred capabilities

Public exchange verification

Financial equivalence evidence

Performance benchmark results

Known limitations

Remaining implementation requirements
```

Distinguish tests that exist from tests that have actually executed.

A filtered verification run must not report success against an
unexecuted full test population.

An empty selected test population must not establish successful
verification.

Performance evidence must preserve the relevant hardware, software,
workload and configuration conditions.

Do not conceal blockers behind aggregate pass counts.

---

## 30. Acceptance Gates

Static acceptance should be evaluated through explicit gates.

| Gate | Required evidence |
|---|---|
| G1 — Component reuse | Independent construction and regression equivalence |
| G2 — Compiler | Valid, deterministic and inspectable execution plans |
| G3 — Acquisition | Verified native delivery and transport correctness |
| G4 — Financial processing | Equivalent financial semantics and state guarantees |
| G5 — Graph execution | Correct fixed communication without Dynamic StreamRouter |
| G6 — Output | Publication, recording and durability contracts |
| G7 — Lifecycle | Independent multi-instance execution and cleanup |
| G8 — Resources | Authorized resource and shared quota ownership |
| G9 — Bootstrap | Correct initialization, catch-up and handoff |
| G10 — Performance | Reproducible measurements and controllable overhead |
| G11 — Interface | Functional dedicated Ratatui and Forge integration |
| G12 — Integrated acceptance | Complete representative workflows and existing regressions |

Each gate must distinguish:

- Accepted.
- Accepted with documented limitations.
- Blocked.
- Failed.
- Not yet verified.

A documented limitation must not be used to waive a correctness
guarantee required by an advertised capability.

Deferred optional capabilities may remain outside the initial
supported implementation scope.

Mandatory architectural requirements must remain mandatory.

---

## 31. Implementation Completion Versus Production Readiness

Distinguish three completion levels.

### Implementation complete

The intended supported functionality exists and the relevant
implementation tasks are complete.

### Verification complete

The supported functionality has been exercised through the required
deterministic, integration, financial and operational verification.

### Production-ready

The supported execution environments have demonstrated appropriate:

- Actual market-data operation.
- Financial correctness.
- Resource ownership.
- Sustained stability.
- Failure recovery.
- Operational manageability.
- Performance characteristics.
- Explicitly documented limitations.

Production readiness must be assessed against declared workload
requirements.

No universal duration, throughput or latency threshold is established
by this architectural reference.

Numerical performance targets must be defined using representative
hardware, financial workloads and measured baselines.

---

## 32. Final Integrated Acceptance Workflow

When all preceding Static milestones are complete:

1. Inspect the complete implementation and reconcile architectural
   documentation with actual behavior.
2. Inventory supported, unsupported and deferred capabilities.
3. Establish the final representative construction matrix.
4. Execute reusable component and existing regression suites.
5. Execute compiler and negative construction verification.
6. Execute deterministic acquisition and financial equivalence tests.
7. Execute graph, communication and output integration tests.
8. Execute standalone and multi-instance lifecycle verification.
9. Verify resource ownership and cross-process exchange quotas.
10. Execute Bootstrap initialization and handoff verification.
11. Execute bounded authorized public exchange verification.
12. Execute representative performance and sustained-load benchmarks.
13. Verify optional instrumentation and control overhead.
14. Execute dedicated Ratatui and central Forge PTY verification.
15. Exercise complete user workflows through the actual interfaces.
16. Record failures, limitations and unresolved implementation issues.
17. Correct blocking defects and repeat affected verification.
18. Produce the final Static implementation and acceptance report.

Do not complete acceptance using documentation review alone.

Do not report verification that has not actually been executed.

---

## 33. Documentation Review

Before finalizing implementation, review all Static architectural
references against the completed MarketForge architecture.

In particular, reconcile earlier documents with:

- Configurable fixed multi-instrument acquisition.
- Auxiliary financial channels, including supported open interest and
  funding observations.
- Registered custom components.
- Research and Development ownership boundaries.
- The authoritative component catalogue.
- Elimination of Dynamic Live StreamRouter.
- Dedicated Static Ratatui.
- Central Python Forge TUI launch integration.e dedicated Ratatui provides practical interactive construction
  and operational inspection.
- Forge CLI and declarative TOML remain independently usable.
- Existing MarketForge execution environments remain intact.
- Supported capabilities have reproducible verification evidence.
- Remaining limitations are explicitly documented.

---

## 35. Final Architectural Principle

MarketForge Static should provide the flexibility of a financial
construction framework without imposing the continuous execution
overhead of a dynamically managed financial environment.

```text
Research and Development
        ↓
Reusable and registered building blocks
        ↓
Dedicated Static Ratatui
        ↓
Declarative execution recipe
        ↓
Validated immutable execution plan
        ↓
Independent Static executable
        ↓
Specialized financial execution
        ↓
Reproducible verification and performance evidence
```

The framework must remain extensible.

The construction experience must remain intuitive.

The execution topology must remain fixed.

The financial implementations must remain reusable.

The resource ownership must remain explicit.

Optional functionality must remain genuinely optional.

Performance advantages must be demonstrated rather than assumed.

Financial correctness must not be sacrificed for benchmark results.

Static is complete only when its architectural flexibility,
execution efficiency and interactive usability have been established
through actual implementation and verification.
- Independent Static executable ownership.
- Existing `data/` directory preservation.
- Generalized Bootstrap supervision.
- Shared resource and exchange quota coordination.

Remove obsolete architectural assumptions and distinguish implemented
behavior from deferred capabilities.

Do not preserve conflicting documentation merely because it was
established in an earlier planning milestone.

---

## 34. Final Acceptance Criteria

MarketForge Static is accepted when:

- Users can construct compatible financial pipelines from reusable
  building blocks.
- The execution-plan compiler resolves component relationships before
  continuous execution.
- The resulting topology remains structurally immutable.
- Static runs as an independently executable Rust process.
- Multiple Static instances can execute simultaneously.
- Existing MarketForge financial and infrastructure implementations
  remain authoritative.
- The Dynamic Live StreamRouter is not instantiated.
- Unused capabilities remain uninstantiated.
- Financial correctness and delivery guarantees remain explicit.
- Shared resource and exchange quota ownership is enforced.
- Compatible stateful components can initialize through Bootstrap.
- Publication and recording preserve their declared contracts.
- Performance instrumentation is configurable and measurable.
- Actual bottlenecks can be identified.
- Performance advantages are demonstrated using equivalent workloads.
- Th
