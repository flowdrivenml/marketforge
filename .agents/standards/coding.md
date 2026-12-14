# MarketForge — Coding Standard

## 1. Engineering Principles

- Prioritize correctness, architectural consistency, maintainability, and performance.
- Inspect existing implementations, interfaces, configurations, and tests before modifying code.
- Reuse existing functionality rather than introducing parallel implementations.
- Choose the smallest coherent solution satisfying the requirements.
- Preserve established conventions and contracts unless changes are authorized.
- Avoid speculative abstractions, unnecessary dependencies, excessive configuration, and unrelated refactoring.
- Introduce complexity only when justified by concrete requirements.
- Read explicitly assigned or directly relevant architectural materials; activate specialized skills only when explicitly selected.

## 2. Architecture & Components

- Preserve established subsystem responsibilities and dependency boundaries.
- Forge manages application orchestration, configuration, CLI/TUI, and user-facing operations.
- Engine provides Rust computation and performance-sensitive processing.
- Shared infrastructure must have authoritative ownership and reusable contracts.
- Components must expose clear interfaces, inputs, outputs, dependencies, and applicable guarantees.
- Prefer composition over duplication.
- Avoid circular dependencies, duplicated state ownership, and multiple sources of truth.
- Define extension points around actual requirements.
- Stateful components must explicitly handle initialization, cancellation, failure, recovery, shutdown, and resource cleanup where applicable.
- Do not introduce frameworks for isolated requirements.

## 3. Python

Follow `forge/pyproject.toml` and established Forge conventions.

- Use consistent type annotations and preserve strict Pyright compatibility.
- Follow Ruff formatting and linting requirements.
- Prefer explicit data structures and cohesive modules.
- Use validated models at configuration, public-interface, and external-input boundaries.
- Use Pydantic where established; avoid unnecessary model abstractions.
- Preserve meaningful exception types and error context.
- Use asynchronous execution where justified by I/O or concurrency requirements.
- Handle cancellation, timeouts, resource cleanup, and concurrent state consistently.
- Keep CLI/TUI presentation separate from application logic.
- Preserve command semantics, structured outputs, configuration resolution, and exit behavior.

## 4. Rust

Follow established Cargo configuration, Rust formatting, and Clippy requirements.

- Prefer explicit types, narrow interfaces, cohesive modules, and clear ownership.
- Prefer borrowing over unnecessary cloning and shared ownership.
- Avoid unnecessary allocations, dependencies, synchronization, and dynamic dispatch in performance-sensitive paths.
- Use structured errors; do not panic on recoverable runtime failures.
- Do not use `unwrap()` or `expect()` on potentially invalid external inputs.
- Assertions are appropriate for established internal invariants and controlled tests.
- Unsafe code requires demonstrated necessity, documented safety invariants, and focused verification.
- Preserve Cargo feature boundaries and optional dependency behavior.
- Verify affected feature combinations, including builds without the modified optional functionality.

## 5. Financial Data Correctness

- Preserve established numerical precision, units, and financial semantics.
- Do not introduce floating-point conversions where exact arithmetic is required.
- Avoid silent rounding, truncation, overflow, or lossy representation changes.
- Preserve distinctions between base, quote, and contract quantities.
- Use explicit timestamp units and preserve interval boundaries and precision.
- Distinguish exchange event time, reception time, and processing time.
- Preserve source ordering, sequence relationships, stream boundaries, and reconstruction semantics.
- Do not assume global ordering or temporal equivalence across independent sources.
- Preserve provenance, source identity, processing configuration, input membership, and output identity.
- Do not claim stronger integrity or completeness guarantees than the implementation establishes.
- Schema changes must account for producers, consumers, serializers, stored data, and migration requirements.
- Never silently reinterpret existing fields or financial contracts.

## 6. Historical Processing

- Preserve deterministic behavior for equivalent inputs and configurations where required.
- Respect established acquisition, normalization, merge, conversion, and publication responsibilities.
- Validate external and persisted inputs at appropriate boundaries.
- Reject invalid data unless an explicit recovery or normalization policy permits correction.
- Preserve publication atomicity, manifest consistency, integrity evidence, and registry synchronization.
- Never expose incomplete output as a successfully committed publication.
- Preserve reproducibility and avoid hidden environment-dependent transformations.
- Do not restructure working historical infrastructure without a concrete requirement.

## 7. Live Processing

- Preserve exchange-specific protocol, instrument, subscription, heartbeat, and rate-limit semantics.
- Define stream identity, ordering, delivery guarantees, ownership, and backpressure.
- Keep state transitions and authoritative state ownership explicit.
- Prevent obsolete connection generations and recovery operations from modifying current state.
- Propagate invalidation to affected consumers according to their contracts.
- Preserve readiness and recovery guarantees.
- Prefer bounded channels, minimal lock scope, and explicit synchronization.
- Avoid unbounded task spawning, arbitrary synchronization sleeps, and unjustified busy waiting.
- Introduce thread boundaries and communication mechanisms only when necessary.
- Never sacrifice financial correctness for latency improvements.

## 8. Configuration & Interfaces

- Keep configuration explicit, validated, predictable, and appropriately scoped.
- Preserve established defaults, precedence, naming, and compatibility.
- Reject ambiguous or unsupported configurations.
- Introduce parameters only when they provide meaningful control.
- Do not guess operational limits requiring verified deployment information.
- Keep interfaces narrow and avoid exposing unnecessary implementation details.
- Review affected consumers before changing public contracts.
- Introduce explicit compatibility or migration mechanisms where necessary.
- Do not retain obsolete compatibility layers indefinitely without justification.

## 9. Errors & Observability

- Return actionable, structured errors with relevant context.
- Distinguish expected failures from programming errors.
- Never represent failed operations as successful results.
- Avoid silently swallowing exceptions or validation failures.
- Reuse established logging and metrics infrastructure.
- Avoid unnecessary per-event logging and redundant instrumentation.
- Keep observability overhead appropriate to the execution path.
- Never log credentials or sensitive configuration.

## 10. Performance & Resources

- Optimize measured bottlenecks rather than assumptions.
- Establish correctness requirements before optimization.
- Minimize unnecessary allocations, copies, conversions, locking, blocking, and repeated parsing.
- Reuse buffers and prefer efficient representations where justified.
- Prefer static composition and direct calls where appropriate.
- Avoid redundant validation without removing required correctness checks.
- Bound resource consumption where applicable, including memory, queues, workers, connections, and file descriptors.
- Preserve explicit backpressure and resource-cleanup behavior.
- Benchmark representative workloads before claiming performance improvements.
- Evaluate optimization trade-offs rather than assuming complexity improves performance.

## 11. Security & Failure Safety

- Treat external inputs as untrusted.
- Validate paths, identifiers, configurations, network payloads, and resource bounds.
- Never hardcode, commit, or expose secrets.
- Use established credential-management mechanisms.
- Do not modify production databases or persistent datasets during ordinary tests.
- Destructive operations require explicit authorization.
- Failures must leave resources and persistent state in a defined condition.
- Prevent silent data loss, partial publication, and unsafe retries.

## 12. Dependencies & Refactoring

- Check existing functionality and dependencies before introducing new ones.
- Evaluate maintenance, compatibility, security, runtime cost, and build impact.
- Preserve established dependency management and lockfiles.
- Avoid introducing large frameworks for small requirements.
- Refactoring must preserve supported behavior unless changes are authorized.
- Verify affected contracts, consumers, and performance-sensitive paths.
- Keep unrelated restructuring outside the assigned scope.

## 13. Verification & Completion

- Follow `.agents/standards/testing.md` and `.agents/standards/git.md`.
- Add or update tests appropriate to the affected functionality.
- Verify relevant regressions, interfaces, feature configurations, and failure scenarios.
- Review the final implementation and diff.
- Report significant architectural decisions, blockers, limitations, and unverified behavior.
- Review documentation impact and complete necessary task-related updates under `AGENTS.md`.
- Activate the specialized documentation skill only when explicitly selected; unrelated documentation work requires separate authorization.
- Do not push or publish without explicit authorization.

## Fundamental Principle

Implement only what is required. Reuse what already works. Preserve correctness and established contracts. Introduce abstractions and optimizations only when their benefits justify their complexity.
