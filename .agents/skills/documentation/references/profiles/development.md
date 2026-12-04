# Development — Documentation Profile

## Purpose

Explain MarketForge's software architecture, implementation responsibilities,
internal contracts, execution models, and extension mechanisms.

Development documentation should enable contributors to understand,
maintain, extend, and verify the system without reconstructing its
architecture directly from source code.

## Default Authoring Parameters

~~~yaml
document_kind: architecture
audience: developer

density: compact
mathematical_depth: standard
implementation_detail: deep

prose_style: continuous
section_policy: adaptive

visual_density: moderate
collapsible_depth: moderate

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Use `reference` for exact internal interfaces and `workflow` for
contributor procedures. Increase mathematical depth where required.

Infer operation mode and documentation status from available evidence.

## Document Categories

| Category | Purpose |
|---|---|
| System architecture | Explain subsystem boundaries and interactions |
| Component architecture | Explain component responsibilities and composition |
| Internal contracts | Define interfaces, ownership, and behavioral guarantees |
| Execution architecture | Explain scheduling, concurrency, and processing |
| Infrastructure | Explain networking, storage, resources, and lifecycle |
| Extension guide | Explain supported extension mechanisms |
| Build architecture | Explain compilation, dependency resolution, and artifacts |
| Engineering methodology | Explain testing, debugging, and performance verification |

## Recommended Structure

1. Purpose and architectural boundaries.
2. Responsibilities and dependencies.
3. Structural overview.
4. Interfaces and contracts.
5. Execution and dataflow.
6. State, ownership, and lifecycle.
7. Design decisions and trade-offs.
8. Failure handling and resource constraints.
9. Extension and verification.
10. Implementation references.

Adapt the structure to the subsystem.

Do not create empty sections or describe irrelevant architectural concerns.

## Composition

Prefer continuous technical prose supported by precise diagrams,
interface definitions, and implementation references.

Use the reasoning sequence:

**Responsibility → Contract → Mechanism → Consequence**

- Establish why the subsystem exists.
- Define what it owns and what belongs elsewhere.
- Explain interactions through explicit interfaces.
- Describe execution in its actual operational order.
- Explain significant architectural decisions and their consequences.
- Identify important invariants, constraints, and failure boundaries.
- Include implementation details that assist maintenance or extension.
- Reference existing contracts rather than redefining them.
- Distinguish intentional design from incidental implementation behavior.

Assume familiarity with software engineering and the relevant
programming languages.

Avoid teaching standard programming concepts unnecessarily.

## Architectural Boundaries

For each significant subsystem or component, establish applicable:

| Concern | Required Explanation |
|---|---|
| Responsibility | What the subsystem owns |
| Inputs and outputs | Information exchanged across its boundaries |
| Dependencies | Required components and infrastructure |
| State | Authoritative ownership and mutation |
| Interfaces | Supported interaction mechanisms |
| Guarantees | Behavioral and operational contracts |
| Constraints | Conditions limiting valid operation |
| Failure boundaries | How errors and invalid state propagate |
| Extension | How functionality can be introduced safely |

Explain dependency direction and ownership rather than merely listing modules.

Distinguish logical architecture from repository layout and physical
execution topology.

## Contracts & Interfaces

Document relevant:

- Public and internal interfaces.
- Input and output representations.
- Semantic and execution guarantees.
- Preconditions and invariants.
- State ownership and mutation authority.
- Ordering and compatibility requirements.
- Error and invalidation behavior.
- Versioning and extension requirements.

Use exact types, signatures, schemas, and examples when they clarify
the contract.

Do not confuse an implementation detail with a contractual requirement.

Where multiple implementations satisfy the same contract, explain their
shared guarantees and meaningful differences.

## Execution Architecture

Explain the actual execution model where relevant.

Distinguish:

- Logical processing stages.
- Concrete execution order.
- Static composition and runtime selection.
- Synchronous computation and asynchronous I/O.
- Thread ownership and scheduling boundaries.
- Direct calls and communication mechanisms.
- Buffering, batching, and backpressure.
- Initialization, readiness, and shutdown.
- Resource allocation and cleanup.

Do not imply concurrency, parallelism, or asynchronous execution merely
because the implementation uses an asynchronous runtime.

Document where state changes, where execution can block, and where
ownership transfers between components.

## State & Lifecycle

For stateful infrastructure, explain applicable:

- State initialization and restoration.
- Authoritative state ownership.
- Valid and invalid transitions.
- Readiness and warmup conditions.
- Cancellation and interruption.
- Failure propagation and invalidation.
- Recovery and reconciliation.
- Shutdown and resource release.

Use lifecycle diagrams when they communicate transitions more clearly
than prose.

Distinguish process availability from valid subsystem state.

## Architectural Decisions

Explain significant design choices using concise technical reasoning.

A meaningful decision description should establish:

- The problem or constraint.
- The selected design.
- Why it satisfies the requirement.
- Relevant alternatives.
- Accepted trade-offs.
- Conditions limiting its applicability.

Do not invent historical motivations for existing code.

When the rationale cannot be established, describe the observed
implementation and identify the unresolved architectural question.

Avoid documenting every ordinary implementation decision.

## Performance & Resources

For performance-sensitive infrastructure, explain applicable:

- Computational complexity.
- Memory representation and allocation behavior.
- Data movement and copying.
- Synchronization and contention.
- Queue and buffer capacities.
- Scheduling and execution boundaries.
- Resource admission and cleanup.
- Instrumentation overhead.
- Compiler and execution configuration.

Distinguish design objectives, theoretical properties, configured limits,
and measured performance.

Do not present an optimization as beneficial without appropriate evidence.

Detailed benchmark methodology and results belong in dedicated
performance documentation when their scope warrants it.

## Source-Code Traceability

Development documentation should provide meaningful references to
authoritative implementation locations.

Prefer:

- Repository-relative paths for internal notes.
- Source links for published documentation.
- Stable module, type, trait, and function names.
- Markdown footnotes for supporting implementation references.

Example:

~~~markdown
The builder validates component compatibility before generating static
pipeline wiring.[^builder-validation]

[^builder-validation]: Link to the authoritative implementation.
~~~

This example illustrates presentation only; it does not establish
implemented functionality.

Use source references to support important architectural claims without
interrupting the principal technical narrative.

Avoid exhaustive file inventories that become obsolete as code moves.

Use revision-pinned references when describing historical implementations
or reproducible investigations.

## Extension Guidance

Where relevant, explain:

1. Which component or interface should be extended.
2. Which contracts must remain satisfied.
3. Which existing infrastructure should be reused.
4. Where implementation and configuration belong.
5. How compatibility and correctness are verified.
6. Which integration points are affected.

Do not present speculative extension mechanisms as supported functionality.

Do not duplicate complete SDK or configuration references.

## Presentation

| Element | Usage |
|---|---|
| Prose | Architectural reasoning, responsibilities, decisions |
| Mermaid | Component interactions, dependencies, execution, lifecycle |
| Tables | Module responsibilities, contracts, guarantees, ownership |
| Code blocks | Interfaces, signatures, configuration, focused examples |
| Directory trees | Meaningful repository and package organization |
| Equations | Computational or numerical contracts where necessary |
| Admonitions | Architectural constraints, invariants, failure hazards |
| Collapsible sections | Supplementary implementation details and examples |
| Footnotes | Source-code references and supporting evidence |

Introduce diagrams with their intended purpose.

Ensure dependency direction, ownership boundaries, and execution
relationships agree with the actual implementation.

Keep essential contracts, architectural decisions, and limitations visible.

## Organization & Scalability

Organize substantial subsystems into coherent documentation groups.

Prefer responsibility-specific pages over large monolithic architecture
documents when the subjects can be understood independently.

For example:

~~~text
development/<subsystem>/
├── index.md
├── architecture.md
├── contracts.md
├── execution.md
└── extension.md
~~~

This is an illustrative structure, not a mandatory directory layout.

- Provide an architectural overview before detailed subsystem pages.
- Preserve established documentation categories and navigation.
- Define shared contracts once.
- Avoid excessive fragmentation into trivial pages.
- Preserve existing source references and anchors where practical.
- Apply improved conventions to new pages and substantially rewritten sections.

Do not initiate repository-wide documentation restructuring merely
to satisfy this profile.

## Verification

Verify architectural descriptions against relevant implementations,
interfaces, configurations, and tests.

Check applicable:

- Component responsibilities and dependency direction.
- Public and internal contracts.
- Execution order and concurrency behavior.
- State ownership and lifecycle transitions.
- Error propagation and recovery guarantees.
- Resource bounds and performance claims.
- Supported extension mechanisms.
- Source-reference accuracy.

Distinguish implemented, experimental, proposed, deprecated, and
unsupported functionality.

Report discrepancies and unresolved architectural information rather
than silently inventing explanations.

## Anti-Patterns

Avoid:

- Describing architecture as a directory listing.
- Repeating source code without explaining its significance.
- Diagrams inconsistent with actual execution or dependencies.
- Inventing design motivations.
- Confusing planned architecture with implemented behavior.
- Duplicating public configuration and API references.
- Excessive detail about incidental implementation choices.
- Treating successful compilation as proof of architectural correctness.
- Claiming performance improvements without measurements.
- Creating unnecessary architecture pages for minor implementation changes.
- Hiding essential contracts or invariants inside collapsible sections.

## Core Principle

Development documentation should establish a precise, traceable mental
model of the implementation: what each subsystem owns, how components
interact, how execution proceeds, which guarantees hold, and how the
system can be maintained or extended without violating its contracts.
