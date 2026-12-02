# Coding and Engineering Standard

## 1. Purpose

This standard defines mandatory software engineering requirements for
MarketForge.

The objectives are:

- Maintain architectural consistency.
- Preserve correctness and existing contracts.
- Produce reliable, maintainable code.
- Encourage reuse and modularity.
- Minimize unnecessary complexity.
- Support efficient historical and live processing.
- Prevent performance regressions.
- Maintain clear component responsibilities.
- Support future extensibility without premature abstraction.

All implementations must follow established project conventions unless
a deliberate architectural change is explicitly required.

Correctness, maintainability, and architectural consistency take
precedence over implementation convenience.

Performance is a primary concern for processing-intensive components,
but optimizations must preserve correctness.

---

## 2. General Engineering Principles

### 2.1 Understand Before Modifying

Before implementing changes:

1. Inspect the relevant existing implementation.
2. Identify component responsibilities.
3. Review existing interfaces and contracts.
4. Identify reusable functionality.
5. Review relevant tests.
6. Review relevant architectural documentation.
7. Determine the smallest coherent implementation.

Do not introduce a new implementation before checking whether
equivalent functionality already exists.

Avoid making assumptions about undocumented behavior.

### 2.2 Preserve Established Architecture

Prefer extending established components over introducing parallel
implementations.

Requirements:

- Respect existing component boundaries.
- Preserve established naming conventions.
- Reuse shared infrastructure.
- Avoid duplicating state ownership.
- Avoid creating multiple sources of truth.
- Preserve existing interfaces unless changes are justified.
- Keep dependencies consistent with the architecture.

Do not introduce architectural changes merely because an alternative
design appears cleaner.

Architectural changes must solve a concrete problem.

### 2.3 Prefer Simplicity

Choose the simplest design that correctly satisfies the requirements.

Avoid:

- Unnecessary abstraction layers.
- Excessive inheritance.
- Overly generic interfaces.
- Duplicated orchestration.
- Unnecessary dependency injection.
- Premature optimization.
- Speculative extensibility.
- Unnecessary configuration options.

Do not sacrifice clear ownership or correctness merely to reduce
the number of lines of code.

### 2.4 Maintainability

Code must be understandable without requiring extensive knowledge
of unrelated components.

Prefer:

- Small, cohesive modules.
- Clear responsibilities.
- Explicit dependencies.
- Meaningful names.
- Well-defined interfaces.
- Predictable control flow.
- Localized error handling.
- Reusable components where justified.

Avoid large functions with unrelated responsibilities.

Do not split cohesive functionality into excessive micro-components.

---

## 3. Architectural Responsibilities

MarketForge contains Python application infrastructure and
Rust processing infrastructure.

### 3.1 Forge — Python

Forge primarily manages application-level concerns.

Examples include:

- CLI and TUI.
- Configuration management.
- Workflow orchestration.
- Catalogue operations.
- Metadata and registry access.
- Historical acquisition.
- Dataset discovery and inspection.
- Process supervision.
- User-facing validation and reporting.

Preserve established Forge responsibilities.

Do not introduce redundant Python implementations of existing
Rust processing functionality without a justified requirement.

### 3.2 Engine — Rust

The Rust Engine provides processing-oriented infrastructure.

Examples include:

- Historical data processing.
- Canonical data transformations.
- Market-data normalization.
- Merge and conversion.
- Live acquisition and processing.
- Streaming protocols.
- Performance-sensitive transformations.
- Publication and processing contracts.

Preserve the distinction between application orchestration and
processing execution.

Do not introduce unnecessary dependencies from shared processing
components to application-specific infrastructure.

### 3.3 Shared Infrastructure

Shared components must have clear ownership and contracts.

When functionality is required by multiple subsystems:

1. Identify existing shared implementations.
2. Determine whether the behavior is genuinely reusable.
3. Define the common contract.
4. Preserve subsystem-specific behavior where necessary.
5. Avoid introducing circular dependencies.
6. Verify all affected consumers.

Do not move functionality into shared infrastructure solely because
two implementations appear superficially similar.

Reuse must preserve semantic correctness.

---

## 4. Component Design and Reusability

MarketForge increasingly relies on reusable processing and
infrastructure components.

Component design must support composition without unnecessary coupling.

### 4.1 Component Responsibilities

Each component should:

- Have a clearly defined responsibility.
- Expose an explicit interface.
- Define its inputs and outputs.
- State its dependencies.
- Define ownership of persistent state.
- Specify relevant lifecycle behavior.
- Handle errors predictably.
- Preserve applicable data contracts.

Avoid components that independently recreate existing infrastructure.

### 4.2 Reuse

Before creating a component:

1. Search for equivalent functionality.
2. Identify existing extension points.
3. Determine whether the behavior can be composed.
4. Reuse shared contracts where applicable.
5. Introduce new interfaces only when necessary.

Prefer composition over copying implementations.

Do not create a generalized component framework for a single
specialized operation without evidence that the abstraction is useful.

### 4.3 Extensibility

Design extension points around actual requirements.

Prefer:

- Explicit interfaces.
- Narrow contracts.
- Well-defined configuration.
- Independent component responsibilities.
- Minimal coupling.
- Clear versioning where necessary.

Avoid introducing speculative extensibility for functionality
that has not been designed or implemented.

Future research, training, or processing pipelines may reuse existing
components, but planned reuse does not justify premature complexity.

### 4.4 Component Lifecycle

Stateful components must define relevant:

- Initialization.
- Ownership.
- Active operation.
- Failure handling.
- Cancellation.
- Shutdown.
- Resource cleanup.

Components must not assume that process termination is an adequate
resource management strategy.

---

## 5. Python Engineering

Python code must follow the existing Forge project configuration.

Authoritative configuration:

`forge/pyproject.toml`

### 5.1 Language and Style

Use the project's supported Python version and established conventions.

Requirements:

- Use type annotations consistently.
- Preserve strict Pyright compatibility.
- Follow Ruff formatting and linting rules.
- Prefer explicit data structures.
- Avoid unnecessary dynamic behavior.
- Maintain clear module boundaries.
- Preserve existing import conventions.

Do not introduce new formatting or linting conventions without
a deliberate project-wide decision.

### 5.2 Data Models

Use existing data-model conventions.

Prefer validated, explicit models for:

- Configuration.
- Public interfaces.
- Structured operation requests.
- Persistent contracts.
- External input.

Use Pydantic where it is already the established contract boundary.

Do not automatically introduce Pydantic models for every internal
temporary value.

Choose representations appropriate to the responsibility.

### 5.3 Error Handling

Prefer specific exceptions and structured error reporting.

Requirements:

- Preserve meaningful error information.
- Identify the failed operation.
- Avoid silently ignoring failures.
- Do not use broad exception handling without justification.
- Preserve actionable diagnostics.
- Avoid leaking sensitive information.

Do not convert programming errors into successful operation results.

### 5.4 Asynchronous Code

Use asynchronous operations where appropriate for I/O-bound work.

Avoid blocking asynchronous execution unnecessarily.

Ensure:

- Cancellation is handled correctly.
- Resources are released.
- Concurrent operations preserve state consistency.
- Exceptions remain observable.
- Timeouts are explicit where necessary.

Do not introduce asynchronous execution merely because an operation
might eventually become concurrent.

### 5.5 CLI and TUI

CLI and TUI implementations should reuse underlying application
services and contracts.

Do not implement independent business logic in the presentation layer
when equivalent functionality already exists.

Preserve:

- CLI argument semantics.
- Structured output contracts.
- Error reporting.
- Exit behavior.
- Configuration resolution.
- Existing command conventions.

TUI behavior should remain consistent with the corresponding
underlying operations.

---

## 6. Rust Engineering

Rust code must follow the existing Engine architecture.

Authoritative configuration:

`engine/Cargo.toml`

### 6.1 General Requirements

Prefer:

- Explicit types.
- Clear ownership.
- Minimal allocation.
- Predictable error handling.
- Cohesive modules.
- Well-defined public interfaces.
- Safe concurrency.
- Appropriate trait abstractions.

Follow Rust formatting and Clippy conventions.

Avoid unnecessary external dependencies.

### 6.2 Ownership

Resource ownership must be explicit.

Requirements:

- Avoid unnecessary shared mutable state.
- Prefer scoped ownership where practical.
- Define lifecycle responsibility.
- Avoid retaining resources beyond their required lifetime.
- Prevent accidental reference cycles.
- Preserve ownership boundaries between components.

Use shared ownership only when multiple consumers genuinely require it.

### 6.3 Error Handling

Use structured errors consistent with existing project patterns.

Avoid panics for recoverable runtime conditions.

Do not use `unwrap()` or `expect()` on potentially invalid external
input or ordinary runtime failure paths.

Explicit assertions may be appropriate for established internal
invariants and controlled tests.

Preserve error context across component boundaries.

### 6.4 Memory Management

Avoid unnecessary allocations in performance-sensitive paths.

Prefer:

- Reusing buffers where appropriate.
- Borrowing instead of cloning.
- Bounded queues.
- Explicit ownership transfer.
- Predictable allocation behavior.
- Efficient data representations.

Do not introduce unsafe Rust solely for performance.

Unsafe code requires a demonstrated need, documented invariants,
and focused verification.

### 6.5 Feature Gates

Preserve the project's Cargo feature architecture.

When modifying optional functionality:

- Use the relevant feature gates.
- Avoid introducing unnecessary unconditional dependencies.
- Verify affected feature combinations.
- Preserve builds that do not enable the changed subsystem.

Do not assume successful compilation with one feature set establishes
correctness for all feature combinations.

---

## 7. Data Correctness

MarketForge processes financial market data.

Data correctness is a fundamental engineering requirement.

### 7.1 Numerical Precision

Preserve exact numerical semantics where required.

Examples include:

- Prices.
- Quantities.
- Notional values.
- Timestamps.
- Sequence identifiers.
- Instrument specifications.

Do not introduce floating-point conversions where exact decimal
representation is required by the established contract.

Avoid unnecessary rounding or precision loss.

State numerical assumptions explicitly.

### 7.2 Time

Preserve established timestamp and interval semantics.

Requirements:

- Use explicit units.
- Preserve required precision.
- Respect interval boundaries.
- Avoid implicit timezone conversions.
- Distinguish event time from observation or processing time.
- Preserve ordering guarantees defined by the relevant contract.

Do not assume that timestamps from different sources represent
identical observation semantics.

### 7.3 Ordering

Market-data ordering must follow the relevant source and
canonical processing contracts.

Do not assume global ordering when it is not guaranteed.

Preserve relevant:

- Source order.
- Sequence relationships.
- Timestamp semantics.
- Stream boundaries.
- Reconstruction markers.
- Causal dependencies.

Changes to ordering require verification of affected consumers.

### 7.4 Provenance

Preserve source identity and processing evidence.

Do not silently discard information required to establish:

- Source origin.
- Data interpretation.
- Processing configuration.
- Input membership.
- Output identity.
- Publication integrity.

A transformation must not claim stronger provenance or integrity
guarantees than it actually establishes.

### 7.5 Schema Compatibility

Changes to data schemas must account for existing consumers.

Review:

- Producers.
- Validators.
- Serializers.
- Deserializers.
- Readers.
- Stored records.
- Publication formats.
- Relevant migration behavior.

Do not silently reinterpret existing fields.

Use explicit compatibility or versioning mechanisms when necessary.

---

## 8. Historical Processing

Historical processing must remain deterministic for equivalent
inputs and configuration, subject to the guarantees of the
specific processing contract.

### 8.1 Processing Stages

Preserve the responsibilities of existing stages:

- Acquisition.
- Normalization.
- Merge.
- Conversion.
- Publication and verification.

Do not move behavior between stages without reviewing its effect
on existing contracts and consumers.

### 8.2 Input Validation

Validate external and persisted inputs at the appropriate boundaries.

Reject unsupported or inconsistent input explicitly.

Avoid silently repairing malformed data when the contract requires
rejection.

If recovery or normalization is supported, its behavior must be
explicit and deterministic.

### 8.3 Publication

Preserve existing publication guarantees.

Where applicable, maintain:

- Input verification.
- Output validation.
- Atomic publication behavior.
- Manifest consistency.
- File membership.
- Integrity evidence.
- Registry synchronization.

Do not expose partially completed output as a successfully
committed publication.

### 8.4 Reproducibility

Preserve sufficient configuration and provenance to reproduce
supported processing behavior.

Do not introduce hidden environment-dependent transformations.

Runtime optimization must not silently change the intended
financial data semantics.

---

## 9. Live Processing

Live processing requires careful handling of state, concurrency,
network behavior, and resource ownership.

### 9.1 Exchange Integration

Exchange-specific behavior belongs behind appropriate native
integration boundaries.

Preserve relevant:

- Native instrument identifiers.
- Market categories.
- Protocol requirements.
- Message interpretation.
- Subscription semantics.
- Heartbeats.
- Reconnection behavior.
- Rate-limit accounting.
- Connection ownership.

Do not assume exchange protocols are interchangeable.

Shared abstractions must preserve exchange-specific constraints.

### 9.2 Streaming

Streaming infrastructure must define:

- Stream identity.
- Message ownership.
- Delivery guarantees.
- Ordering semantics.
- Buffer boundaries.
- Backpressure behavior.
- Consumer lifecycle.
- Failure behavior.

Do not introduce unbounded buffering without a justified
resource-management policy.

Avoid unnecessary copies in high-throughput paths.

### 9.3 Lifecycle and State

State transitions must remain explicit.

Requirements:

- Preserve authoritative state ownership.
- Prevent stale operations from corrupting current state.
- Handle cancellation safely.
- Preserve generation or identity checks where applicable.
- Release resources after failure.
- Support predictable shutdown.
- Maintain defined reconciliation behavior.

Do not introduce independent state registries that duplicate
existing authoritative state.

### 9.4 Concurrency

Use synchronization appropriate to the actual ownership model.

Prefer:

- Explicit ownership.
- Bounded channels.
- Clear synchronization boundaries.
- Minimal lock scope.
- Predictable cancellation.
- Well-defined shutdown order.

Avoid:

- Unnecessary global locks.
- Hidden shared mutable state.
- Busy waiting.
- Arbitrary sleeps for synchronization.
- Unbounded task spawning.
- Holding locks across blocking operations without justification.

Do not optimize concurrency by weakening correctness guarantees.

---

## 10. Configuration Design

Configuration is part of the system's public and internal contracts.

### 10.1 General Requirements

Configuration must be:

- Explicit.
- Validated.
- Predictable.
- Consistent with existing project conventions.
- Documented.
- Testable.

Prefer existing configuration infrastructure.

Avoid introducing multiple ways to configure the same behavior
unless there is a concrete compatibility or usability requirement.

### 10.2 Defaults

Defaults must be intentional.

Requirements:

- Document important defaults.
- Preserve established precedence.
- Avoid silently changing existing defaults.
- Reject ambiguous configuration.
- Distinguish omitted values from explicitly supplied values when relevant.

Do not guess operational limits that require verified deployment data.

### 10.3 Configuration Scope

Place configuration at the layer responsible for interpreting it.

Avoid configuration parameters that expose unrelated internal
implementation details.

Do not make every internal implementation choice configurable.

Introduce options only when they provide meaningful control.

### 10.4 Compatibility

When modifying configuration schemas:

1. Identify existing configuration consumers.
2. Review supported versions.
3. Determine migration requirements.
4. Preserve or explicitly reject legacy behavior.
5. Update validation.
6. Update tests.
7. Update documentation.

Do not silently reinterpret existing configuration fields.

---

## 11. Interfaces and API Design

Interfaces must reflect clear responsibilities.

### 11.1 Public Interfaces

Public interfaces should:

- Use meaningful names.
- Accept well-defined inputs.
- Return predictable outputs.
- Express failure conditions.
- Preserve established contracts.
- Avoid exposing unnecessary implementation details.

Do not introduce public APIs without considering compatibility
and long-term maintenance.

### 11.2 Internal Interfaces

Internal interfaces should remain as small as practical.

Avoid abstractions that require consumers to understand unrelated
implementation details.

Use explicit contracts where multiple components interact.

### 11.3 Compatibility

When modifying an interface:

1. Identify all consumers.
2. Review compatibility requirements.
3. Update affected implementations.
4. Update tests.
5. Update documentation.

Do not preserve obsolete compatibility layers indefinitely without
an explicit requirement.

Do not remove compatibility behavior without reviewing existing use.

---

## 12. Error Handling and Observability

### 12.1 Error Handling

Errors must be actionable and preserve relevant context.

Requirements:

- Identify the failed operation.
- Preserve underlying causes where useful.
- Distinguish expected failures from programming errors.
- Avoid silent failures.
- Avoid swallowing exceptions.
- Return appropriate structured errors.

Do not use success-shaped results to represent failed operations.

### 12.2 Logging

Use established project logging infrastructure.

Logs should provide useful operational evidence.

Include relevant:

- Component identity.
- Operation.
- State transition.
- Failure reason.
- Relevant identifiers.
- Recovery action.

Avoid unnecessary per-event logging in high-throughput paths.

Never log secrets or sensitive credentials.

### 12.3 Metrics

Metrics should describe observable system behavior.

Avoid unnecessary metrics that duplicate existing information.

For performance-sensitive systems, prefer bounded and efficient
instrumentation.

Observability must not materially interfere with the system being
observed without an explicit design decision.

---

## 13. Performance Engineering

Performance is important for MarketForge, particularly in
historical processing and live market-data infrastructure.

### 13.1 Optimization Principles

Optimize measured bottlenecks.

Before introducing a performance optimization:

1. Identify the affected execution path.
2. Understand the current implementation.
3. Establish correctness requirements.
4. Measure existing performance when practical.
5. Identify the actual bottleneck.
6. Implement the optimization.
7. Verify correctness.
8. Compare performance under representative conditions.

Do not introduce complicated optimizations without evidence
that the tradeoff is justified.

### 13.2 Hot Paths

Performance-sensitive code may include:

- Event decoding.
- Market-data normalization.
- Order-book updates.
- Event routing.
- Serialization.
- Memory allocation.
- Batch processing.
- Streaming delivery.
- Queue and buffer management.

Avoid unnecessary:

- Allocations.
- Copies.
- Conversions.
- Lock contention.
- Blocking operations.
- Repeated parsing.
- Redundant validation after authoritative validation.

Do not skip required validation merely to reduce latency.

### 13.3 Resource Management

Resource usage should remain explicit and bounded where applicable.

Consider:

- CPU usage.
- Memory consumption.
- Queue capacities.
- Network connections.
- File descriptors.
- Disk I/O.
- Worker lifecycles.
- Backpressure.
- Cleanup.

Do not introduce unbounded resource growth without an explicit
and justified operational policy.

### 13.4 Benchmarking

Performance claims require measurements.

Record relevant environmental and workload information.

Do not claim performance improvements based solely on code inspection.

Follow the testing standard for benchmark verification.

---

## 14. Security and Operational Safety

### 14.1 Credentials

Never hardcode or commit:

- API keys.
- Access tokens.
- Database passwords.
- Private credentials.
- Sensitive environment variables.

Use established secret and configuration mechanisms.

### 14.2 External Inputs

Treat external input as untrusted.

Validate relevant:

- Paths.
- Identifiers.
- Configuration values.
- Network payloads.
- File formats.
- Resource bounds.
- Encoded messages.

Do not assume exchange or external provider responses are valid.

### 14.3 Persistent Data

Preserve persistent data integrity.

Avoid destructive operations without explicit authorization.

Do not modify production databases or persistent datasets
as part of ordinary tests.

Use the project's testing infrastructure.

### 14.4 Failure Safety

Failures should leave the system in a defined state.

Where applicable:

- Avoid partial publication.
- Release owned resources.
- Preserve useful failure evidence.
- Avoid silent data loss.
- Support safe retry or recovery.

---

## 15. Dependencies

New dependencies must be justified.

Before adding a dependency:

1. Check whether equivalent functionality already exists.
2. Review the dependency's maintenance status.
3. Consider compatibility.
4. Evaluate runtime and build impact.
5. Consider security implications.
6. Determine whether the abstraction is necessary.

Prefer existing project dependencies when appropriate.

Do not add large frameworks for small isolated requirements.

Preserve established dependency management and lockfiles.

---

## 16. Refactoring

Refactoring must improve maintainability without unintentionally
changing supported behavior.

### Requirements

Before refactoring:

1. Identify the existing behavior.
2. Review current tests.
3. Determine affected contracts.
4. Define the intended structural improvement.
5. Preserve compatibility where required.

After refactoring:

1. Verify existing behavior.
2. Run relevant regression tests.
3. Check affected interfaces.
4. Review performance-sensitive paths.
5. Update architectural documentation where necessary.

Avoid unrelated refactoring during focused implementation tasks.

Do not introduce broad architectural rewrites without a clear
requirement.

---

## 17. Testing and Documentation

Every implementation must follow the applicable testing and
documentation standards.

### Testing

Follow:

`.agents/standards/testing.md`

Requirements include:

- Appropriate test coverage.
- Regression verification.
- Formatting.
- Linting.
- Type checking.
- Compilation.
- Integration testing where applicable.

### Documentation

Follow:

`.agents/standards/documentation.md`

Required documentation updates must accompany implementation.

Agents must verify whether the change affects:

- User-facing behavior.
- Configuration.
- Interfaces.
- Architecture.
- Data contracts.
- Operational procedures.

Documentation must reflect actual implemented behavior.

Do not postpone necessary documentation changes.

---

## 18. Prohibited Practices

Do not:

- Duplicate existing implementations unnecessarily.
- Introduce parallel state ownership without justification.
- Bypass established component boundaries.
- Add speculative abstractions without concrete requirements.
- Introduce hidden configuration behavior.
- Silently change public contracts.
- Ignore recoverable errors.
- Suppress important validation failures.
- Introduce unbounded resource consumption without justification.
- Sacrifice correctness for performance.
- Add dependencies without evaluating existing alternatives.
- Perform unrelated refactoring during focused tasks.
- Leave obsolete documentation after changing behavior.
- Claim unsupported performance guarantees.
- Treat experimental designs as implemented architecture.

---

## 19. Implementation Review

Before completing an implementation, review the following.

### Architecture

- [ ] Existing components were inspected.
- [ ] Established responsibilities were preserved.
- [ ] No unnecessary duplicated functionality was introduced.
- [ ] Component ownership is clear.
- [ ] Dependencies follow established architectural boundaries.

### Correctness

- [ ] Implemented behavior matches requirements.
- [ ] Relevant contracts are preserved.
- [ ] Inputs are validated appropriately.
- [ ] Error handling is explicit.
- [ ] Important edge cases are addressed.
- [ ] State and resource lifecycles are correct.

### Maintainability

- [ ] Code follows established conventions.
- [ ] Interfaces are clear.
- [ ] Modules have cohesive responsibilities.
- [ ] Unnecessary abstractions were avoided.
- [ ] Important assumptions are explicit.

### Performance

- [ ] Performance-sensitive paths were considered.
- [ ] Unnecessary allocations and copies were avoided.
- [ ] Resource usage is appropriately bounded.
- [ ] Optimizations preserve correctness.
- [ ] Performance claims are supported by measurements.

### Verification

- [ ] Relevant tests pass.
- [ ] Formatting and static checks pass.
- [ ] Integration boundaries are verified where applicable.
- [ ] Documentation is synchronized.
- [ ] Final changes were reviewed.

---

## 20. Completion Requirements

An implementation is complete only when:

1. The requested functionality is implemented.
2. Architectural consistency is preserved.
3. Relevant correctness requirements are satisfied.
4. Appropriate tests and static verification pass.
5. Required documentation is updated.
6. The final implementation has been reviewed.
7. Git requirements are satisfied.

Follow:

`.agents/standards/git.md`

Do not push known regressions to `main` merely to satisfy the
automatic integration requirement.

If requirements cannot be satisfied, report the actual state
and outstanding limitations.

---

## 21. Related Standards

This standard operates alongside:

- `.agents/standards/testing.md`
- `.agents/standards/git.md`
- `.agents/standards/documentation.md`
- `.agents/standards/documentation-style.md`
- `.agents/standards/documentation-structure.md`
- `.agents/standards/documentation-publishing.md`

Consult existing architecture and development documentation for
subsystem-specific requirements.

This standard defines project-wide engineering expectations.

Existing implementation contracts and subsystem documentation
remain authoritative for their respective behavior.
