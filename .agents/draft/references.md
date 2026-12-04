# MarketForge — Workshop Implementation & Live Migration Plan

**Status:** Proposed implementation plan — Pending review  
**Baseline:** `main`, commit `4e095de20faa1363c7043b72da5dcbf4bda6419c`  
**Scope:** Repository restructuring, Workshop infrastructure, canonical data architecture, static compilation, and progressive Live migration.

## 1. Development Strategy

Workshop and the new Live implementation should evolve together.

However, the initial Workshop infrastructure should be established before making significant decisions about canonical financial representations or migrating complex Live components.

~~~text
Repository Restructuring
          |
          v
Initial Workshop Infrastructure
          |
          v
Minimal Component Development Workflow
          |
          v
Registry & Registration
          |
          v
Basic Static Compilation
          |
          v
REVIEW: Workshop Foundation
          |
          v
Canonical Data Architecture Review
          |
          v
Initial Financial Components
          |
          v
Static Live Acquisition
          |
          v
Integrity & Recovery
          |
          v
Exchange Coverage
          |
          v
Remaining Live Functionality
          |
          v
Performance Optimization
~~~

### Fundamental Principles

- Implement Workshop incrementally.
- Extend infrastructure only when actual components require it.
- Preserve existing historical functionality.
- Preserve legacy Live as a behavioral reference.
- Avoid prematurely finalizing canonical data representations.
- Separate financial semantics from physical data representations.
- Allow alternative compatible representations and implementations.
- Prioritize correctness before performance optimization.
- Avoid general-purpose frameworks without demonstrated requirements.
- Review architectural decisions between major implementation phases.

The existing architectural notes describe the intended direction, not a requirement to implement every documented capability immediately.

---

# PART I — WORKSHOP FOUNDATION

## Step 0 — Architecture Reconciliation & Baseline

### Objective

Establish the authoritative architecture and verify the current repository before restructuring.

### Tasks

- [ ] Read `AGENTS.md` and applicable development standards.
- [ ] Review `.agents/workshop/`.
- [ ] Review `.agents/workshop/references/`.
- [ ] Review existing Live implementation notes.
- [ ] Review previous static Live proposals.
- [ ] Identify conflicting and superseded architectural decisions.
- [ ] Update the Workshop architecture index to reflect the latest decisions.
- [ ] Establish the current Git baseline.
- [ ] Verify existing historical functionality.
- [ ] Verify existing Live functionality.
- [ ] Verify existing shared financial contracts.
- [ ] Inspect existing build and installation infrastructure.
- [ ] Establish the available native exchange fixture inventory.

### Existing Fixture Preparation

~~~bash
python3 scripts/engine/live/fixtures.py import --from data/.cache/live | cpout
python3 scripts/engine/live/fixtures.py check | cpout
~~~

The documented native fixture inventory contains:

| Fixture Family | Files |
|---|---:|
| WebSocket trades | 15 |
| WebSocket depth | 15 |
| REST responses | 30 |
| Production REST service responses | 35 |
| Total | 95 |

Preserve these fixtures throughout migration.

### Deliverables

- Documented architectural baseline.
- Verified test baseline.
- Known existing limitations.
- Explicit documentation precedence.
- Preserved reference implementation.

### Review Gate

Confirm that we understand the existing architecture, available tests, and current functionality before changing repository structure.

---

## Step 1 — Repository Restructuring

### Objective

Establish the agreed physical repository organization without changing financial behavior.

### Target Structure

~~~text
marketforge/
│
├── Cargo.toml
├── Cargo.lock
│
├── engine/
│   ├── Cargo.toml
│   └── src/
│       ├── lab/
│       ├── live_legacy/
│       ├── live/
│       └── shared/
│
├── workshop/
│   └── sdk/
│
├── workspace/
│   ├── components/
│   └── research/
│
├── forge/
├── data/
├── docs/
├── scripts/
└── .agents/
~~~

Create additional directories only when they acquire actual functionality.

### Tasks

- [ ] Introduce the root Cargo workspace.
- [ ] Preserve the existing Engine package.
- [ ] Introduce the independent SDK package.
- [ ] Move `research/` to `workspace/research/`.
- [ ] Establish `workspace/components/`.
- [ ] Rename the historical Engine module to Lab.
- [ ] Move the existing Live implementation to `live_legacy/`.
- [ ] Establish the new Live module.
- [ ] Introduce appropriate Cargo feature separation.
- [ ] Preserve existing historical build targets.
- [ ] Preserve existing management and streaming client compatibility.
- [ ] Update affected imports, paths, scripts, and documentation.
- [ ] Review `.gitignore` for new Workspace and Workshop content.
- [ ] Verify existing Forge workflows.

### Constraints

- No financial algorithm rewrites.
- No canonical representation redesign.
- No new execution framework.
- No unnecessary Lab restructuring.
- No removal of legacy functionality.

### Deliverables

A reorganized repository in which existing historical and legacy Live functionality remains operational.

### Review Gate

Confirm that repository restructuring is complete and has not introduced regressions.

---

## Step 2 — Minimal Workshop SDK

### Objective

Establish the smallest independently usable SDK required to develop and identify components.

Do not attempt to finalize all future contracts.

### Initial SDK Responsibilities

| Capability | Initial Scope |
|---|---|
| Identity | Definition and implementation identifiers |
| Versioning | Basic version references |
| Interfaces | Minimal capability-specific Rust traits |
| Contracts | Basic input/output requirements |
| Metadata | Implementation discovery information |
| Configuration | Parameter definitions |
| Errors | Appropriate typed error interfaces |

### Tasks

- [ ] Establish the SDK package structure.
- [ ] Define minimal component identity types.
- [ ] Define component definition and implementation relationships.
- [ ] Establish basic metadata structures.
- [ ] Establish minimal contract declaration mechanisms.
- [ ] Define the first capability-specific interface.
- [ ] Verify independent SDK compilation.
- [ ] Verify external component dependency integration.
- [ ] Prevent circular dependencies between SDK and Engine.

### Deferred SDK Capabilities

- Complex lifecycle orchestration.
- Multi-input synchronization.
- Advanced ownership adapters.
- Concurrency planning.
- Recovery coordination.
- Financial feature interfaces.
- Universal execution interfaces.

These capabilities will be introduced when real implementations require them.

### Canonical Data Constraint

At this stage, the SDK must not depend on a newly invented financial data model.

Use generic or capability-specific types where appropriate.

Do not extract or redesign the entire existing canonical domain merely to establish SDK infrastructure.

### Deliverables

A small Rust SDK that independent component packages can consume.

### Review Gate

Verify that a component developer can depend on the SDK without depending on Engine or Workshop Builder internals.

---

## Step 3 — Component Development Environment

### Objective

Establish the standardized component-development workflow inside Workspace.

### Development Location

~~~text
workspace/components/<component>/
~~~

### Illustrative Component Package

~~~text
workspace/components/example_component/
├── Cargo.toml
├── component.toml
├── src/
│   └── lib.rs
├── tests/
└── README.md
~~~

The exact structure should remain minimal.

### Tasks

- [ ] Introduce component scaffolding.
- [ ] Generate Cargo-compatible development packages.
- [ ] Generate minimal component metadata.
- [ ] Establish SDK dependency integration.
- [ ] Support independent compilation.
- [ ] Support ordinary Rust tests.
- [ ] Provide component inspection.
- [ ] Integrate editing through `nvim`.
- [ ] Reuse existing Forge path-resolution mechanisms.
- [ ] Establish consistent development error reporting.

### Proposed CLI

~~~bash
mf component new
mf component list
mf component inspect
mf component edit
mf component validate
mf component test
~~~

Commands are proposed interfaces and may be refined during implementation.

### Initial Test Component

Use a small, meaningful component that does not require redesigning canonical financial events.

A suitable candidate is an exact decimal decoder based on existing numerical parsing behavior.

~~~text
Input:
    ASCII numeric bytes

Output:
    Exact decimal value

Behavior:
    Preserve precision
    Reject unsupported or invalid representations
~~~

The purpose is to validate the Workshop development workflow, not to finalize MarketForge's numerical representation.

### Deliverables

A component can be created, edited, compiled, inspected, and tested entirely within Workspace.

### Review Gate

Verify that component development does not require manually modifying Engine or Builder internals.

---

## Step 4 — Registry, Validation & Registration

### Objective

Establish the transition from mutable Workspace source to a registered implementation.

### Workflow

~~~text
Workspace Component
         |
         v
Metadata Validation
         |
         v
Compilation & Tests
         |
         v
Registration Policy
         |
         v
Source Promotion
         |
         v
Registered Implementation
~~~

### Tasks

- [ ] Implement local component discovery.
- [ ] Implement a minimal filesystem-backed Registry.
- [ ] Resolve definition and implementation identities.
- [ ] Resolve implementation versions.
- [ ] Validate component metadata.
- [ ] Validate SDK interface compliance.
- [ ] Execute applicable component tests.
- [ ] Establish registration requirements.
- [ ] Determine valid promotion destinations.
- [ ] Implement reproducible source promotion.
- [ ] Record source digests.
- [ ] Prevent accidental overwriting of registered implementations.
- [ ] Ensure failed registration preserves existing registered state.
- [ ] Expose registered implementations for Builder resolution.

### Proposed CLI

~~~bash
mf component register
mf component inspect
mf component test
mf registry list
~~~

The final command organization should follow existing Forge conventions.

### Initial Registry Scope

The Registry should contain only information required by actual development and compilation workflows.

Do not introduce:

- Remote Registry services.
- PostgreSQL requirements.
- Automatic implementation ranking.
- Complex dependency solvers.
- Public package publishing.
- Distributed component management.

Cargo remains responsible for Rust package dependency resolution.

### Deliverables

A tested component can be registered, promoted, discovered, and resolved as an independently versioned implementation.

### Review Gate

Verify registration reproducibility, failure safety, version handling, and integration with Rust compilation.

---

## Step 5 — Minimal Static Builder

### Objective

Prove that Workshop can generate and compile concrete Rust applications from registered implementations.

This should happen before designing the complete financial component architecture.

### Initial Pipeline

~~~text
Numeric Input
      |
      v
Registered Decoder
      |
      v
Output Sink
~~~

The input source and sink may initially be ordinary generated support code.

They do not need to become independently registered components unless that abstraction is useful.

### Tasks

- [ ] Establish a minimal pipeline configuration format.
- [ ] Resolve explicitly selected registered implementations.
- [ ] Validate basic compatibility.
- [ ] Generate concrete Rust source.
- [ ] Generate necessary Cargo configuration.
- [ ] Invoke Cargo compilation.
- [ ] Capture compiler diagnostics.
- [ ] Execute the generated program.
- [ ] Verify expected output.
- [ ] Package the executable.
- [ ] Record basic build provenance and checksums.
- [ ] Reuse Cargo compilation caching.

### Constraints

- No general-purpose graph framework.
- No automatic scheduling.
- No unnecessary dynamic dispatch.
- No universal pipeline interpreter.
- No advanced optimization framework.
- No custom build system.
- No mandatory financial data model.

### Deliverables

~~~text
Registered Implementation
          |
          v
Workshop Builder
          |
          v
Generated Rust
          |
          v
Cargo
          |
          v
Executable Artifact
~~~

### Review Gate — Workshop Foundation

Before proceeding, verify that:

1. Workspace development works independently.
2. Components can be validated and tested.
3. Registration and promotion work correctly.
4. Registered implementations can be resolved.
5. The Builder generates valid Rust.
6. Generated executables run independently.
7. Artifacts have traceable provenance.
8. Existing Lab and legacy Live remain operational.

Review whether the SDK, Registry, and Builder remain sufficiently simple.

Do not expand them further until financial component requirements are understood.

---

# PART II — CANONICAL DATA ARCHITECTURE

## Step 6 — Canonical Representation & Performance Review

### Objective

Review existing canonical financial types before implementing the main new Live components.

This is a dedicated architectural investigation rather than an immediate implementation task.

### Existing Reference

~~~text
engine/src/shared/domain/canonical/
engine/src/shared/domain/book/
engine/src/shared/domain/instrument/
engine/src/shared/normalization/
~~~

Existing canonical types include:

- `Trade`
- `L2LevelUpdate`
- `EventEnvelope`
- `CanonicalEvent`
- `SequenceMetadata`
- `DepthEventBoundary`
- `DepthSourceOperation`
- `DepthProcessingOutcome`
- `Price`
- `Quantity`
- `TimestampNs`

The current implementation uses `rust_decimal::Decimal` for canonical prices and quantities and signed 64-bit nanosecond timestamps.

### Investigation Areas

| Area | Question |
|---|---|
| Numerical representation | Decimal versus integer ticks or other exact representations |
| Event envelope | Whether repeated symbol and stream strings introduce unnecessary overhead |
| Instrument identity | Whether compact identifiers can replace repeated metadata |
| Ownership | Borrowed versus owned financial observations |
| Memory layout | Structure size, alignment, locality, cache behavior |
| Event construction | Intermediate structures versus direct construction |
| Message boundaries | Preservation of complete native trade/depth batches |
| Depth representation | Snapshots, deltas, bounded observations, sequence metadata |
| Timestamp representation | Exchange timestamps, reception timestamps, provenance |
| Optional fields | Cost and necessity of optional financial metadata |
| Quantity semantics | Base, quote, contracts, and derivative conversion |
| Interoperability | Compatibility with historical storage and processing |

### Central Architectural Question

Should MarketForge maintain one universal physical canonical representation, or several compatible representations satisfying shared financial semantics?

Possible architecture:

~~~text
              CANONICAL FINANCIAL SEMANTICS
                          |
              +-----------+-----------+
              |           |           |
              v           v           v
         Standard      Compact     Fixed-Point
         Canonical     Live View   Representation
              |           |           |
              +-----------+-----------+
                          |
                Validated Compatibility
~~~

These are candidate representations, not approved designs.

### Potential Optimization Directions

- Compact instrument and stream identifiers.
- Borrowed event views.
- Shared immutable instrument metadata.
- Message-level rather than per-level metadata where appropriate.
- Reduced string allocation.
- Cache-aware event layouts.
- Exact fixed-point price and quantity representations.
- Reusable trade and depth batch buffers.
- Direct construction into selected representations.
- Representation-specific parsers.
- Incremental order-book outputs.

### Important Distinctions

| Concept | Meaning |
|---|---|
| Canonical semantics | Authoritative financial meaning |
| Data representation | Physical Rust representation |
| Component definition | Required behavior and guarantees |
| Component implementation | Concrete algorithm satisfying a definition |
| Representation adapter | Explicit conversion between compatible representations |

Alternative representations must not introduce another formal component hierarchy level.

### Compatibility Requirements

- Preserve exact financial values where required.
- Preserve quantity denomination.
- Preserve timestamp semantics and provenance.
- Preserve source ordering and message boundaries.
- Preserve snapshot and delta interpretation.
- Preserve sequence and continuity information.
- Reject unsupported or lossy conversions unless explicitly permitted.
- Preserve compatibility with existing historical datasets.
- Avoid silent financial transformations.

### Benchmarking

Compare candidate representations using representative workloads.

Measure:

- Structure sizes.
- Allocation counts.
- Memory usage.
- Cache behavior.
- Parsing latency.
- Construction cost.
- Copying and conversion cost.
- Order-book processing latency.
- End-to-end processing latency.

Do not assume that a more compact representation is automatically faster.

### Dependency Architecture

Investigate whether selected canonical types should move into an independent shared Rust package.

Avoid:

~~~text
Engine → SDK → Engine
~~~

Possible arrangement:

~~~text
Shared Financial Types
        ^
        |
   +----+----+
   |         |
  SDK      Engine
   ^
   |
Components
~~~

Extract only the types that genuinely require independent reuse.

Preserve existing Engine exports where practical.

### Deliverables

- Reviewed canonical financial semantics.
- Documented representation alternatives.
- Compatibility requirements.
- Performance measurements.
- Proposed package boundaries.
- Migration implications for historical and Live processing.

### Review Gate — Canonical Architecture

**Do not commit to a new canonical representation before this review.**

Decide:

1. Which existing canonical definitions remain unchanged.
2. Which physical representations require optimization.
3. Whether multiple representations are justified.
4. Which metadata belongs to individual events or shared context.
5. Which representations are required by the first Live components.
6. How compatibility and conversion will be verified.
7. How existing Lab functionality remains unaffected.

---

## Step 7 — Implement Selected Canonical Foundations

### Objective

Implement only the canonical architecture decisions approved during Step 6.

### Tasks

- [ ] Preserve authoritative financial semantics.
- [ ] Introduce approved representation types.
- [ ] Establish necessary shared package boundaries.
- [ ] Preserve existing public compatibility exports.
- [ ] Implement required representation adapters.
- [ ] Add semantic conformance tests.
- [ ] Add exact numerical conversion tests.
- [ ] Add memory-layout and allocation benchmarks.
- [ ] Verify historical compatibility.
- [ ] Integrate required financial types with the SDK.
- [ ] Extend Registry metadata only where representation compatibility requires it.

### Constraints

Do not rewrite historical infrastructure solely to adopt a faster Live representation.

Do not require every component to support every representation.

Select compatible representations during pipeline construction.

### Review Gate

Verify that approved representations preserve financial semantics and provide justified performance or architectural benefits.

---

# PART III — LIVE COMPONENT MIGRATION

## Step 8 — Numerical & Native Parsing Components

### Objective

Develop the first complete financial parsing components using the approved canonical architecture.

### Initial Target

Bybit Spot is the proposed first exchange profile.

### Components

- Exact numerical decoder.
- Native trade parser.
- Native depth parser.
- Required timestamp and quantity normalization capabilities.

### Tasks

- [ ] Inspect existing legacy normalization behavior.
- [ ] Extract relevant protocol rules from existing TOML definitions.
- [ ] Implement the first reference parser.
- [ ] Preserve native message validation.
- [ ] Preserve complete-message acceptance semantics.
- [ ] Preserve trade ordering.
- [ ] Preserve exact numerical values.
- [ ] Preserve snapshot/delta classification.
- [ ] Preserve timestamps and sequence metadata.
- [ ] Compare against captured native fixtures.
- [ ] Compare against legacy normalization results.
- [ ] Establish independent financial conformance expectations.
- [ ] Register validated implementations.

### Implementation Policy

Begin with correct, maintainable reference implementations.

Borrowed parsing, SIMD, specialized numeric decoding, and direct construction may be introduced as alternative implementations after establishing correctness.

### Review Gate

The new parser components produce verified financial observations without depending on the legacy normalization runtime.

---

## Step 9 — Offline Financial Pipeline

### Objective

Exercise Workshop using real financial components and recorded exchange messages.

~~~text
Captured Native Messages
           |
           v
      Native Parser
           |
           v
Canonical Representation
           |
           v
      Verification Sink
~~~

### Tasks

- [ ] Introduce a constrained financial replay pipeline.
- [ ] Extend the Builder only where required.
- [ ] Generate concrete Rust parser connections.
- [ ] Compile the selected implementations.
- [ ] Replay captured exchange messages.
- [ ] Compare financial outputs with reference expectations.
- [ ] Verify malformed-message behavior.
- [ ] Verify build reproducibility.
- [ ] Compare generated execution against equivalent handwritten Rust.

### Review Gate

Confirm that Workshop supports real financial components without unnecessary graph construction or runtime indirection.

---

## Step 10 — Order Book & Stateful Contracts

### Objective

Introduce the first stateful financial component and extend SDK lifecycle and ownership capabilities where necessary.

### Existing Reference

~~~text
engine/src/shared/domain/book/
engine/src/live_legacy/integrity/book_adapter.rs
engine/src/live_legacy/integrity/depth/
~~~

### Tasks

- [ ] Review existing book reconstruction semantics.
- [ ] Implement the initial compatible order-book implementation.
- [ ] Preserve snapshot initialization.
- [ ] Preserve absolute-level update semantics.
- [ ] Preserve zero-quantity removal.
- [ ] Preserve message atomicity.
- [ ] Introduce readiness and validity reporting.
- [ ] Introduce borrowed book views where appropriate.
- [ ] Introduce invalidation and reset capabilities.
- [ ] Validate sequence discontinuity handling.
- [ ] Compare against reference reconstructed books.
- [ ] Generate an offline parser-to-book pipeline.

### Initial Pipeline

~~~text
Native Depth Messages
          |
          v
     Depth Parser
          |
          v
      Order Book
          |
          v
      Book View
~~~

### Review Gate

Verify financial reconstruction correctness, ownership behavior, and minimal stateful SDK requirements.

---

## Step 11 — First Real Static Live Acquisition

### Objective

Compile and execute a real exchange feed through Workshop.

### Initial Target

~~~text
Bybit Spot BTCUSDT
        |
        v
Tokio WebSocket
        |
        v
Native Message Bytes
        |
        v
Selected Parser
        |
        v
Canonical Observations
        |
        v
Optional Order Book / Sink
~~~

### Tasks

- [ ] Develop the initial WebSocket acquisition component.
- [ ] Reuse proven legacy connection behavior.
- [ ] Implement native subscription construction.
- [ ] Implement acknowledgement handling.
- [ ] Implement heartbeat behavior.
- [ ] Implement native message classification.
- [ ] Establish explicit connection ownership.
- [ ] Apply configurable transport parameters.
- [ ] Connect parser through direct Rust calls.
- [ ] Compile the complete pipeline.
- [ ] Execute against the real public exchange.
- [ ] Verify market-data reception and financial correctness.

### Constraints

- No mandatory dynamic stream registry.
- No legacy routing infrastructure.
- No generic processing pool.
- No unnecessary thread transitions.
- No mandatory database.
- No mandatory management server.

The first executable is an acquisition and processing validation target, not a production trading system.

### Review Gate

Workshop successfully builds an independent executable that acquires and processes real exchange market data.

---

## Step 12 — Integrity, Lifecycle & Recovery

### Objective

Make the first static Live pipeline operationally reliable.

### Tasks

- [ ] Introduce connection generation handling.
- [ ] Preserve subscription authority.
- [ ] Implement reconnection.
- [ ] Restore required subscriptions.
- [ ] Detect invalid market-data state.
- [ ] Implement depth continuity verification.
- [ ] Implement applicable trade integrity verification.
- [ ] Propagate invalidation through dependent components.
- [ ] Reject obsolete events and recovery completions.
- [ ] Restore valid state after interruption.
- [ ] Implement controlled shutdown.
- [ ] Add deterministic failure and recovery tests.

### SDK Expansion

Introduce only capabilities required by these implementations:

- Readiness.
- Invalidation.
- Reset.
- Recovery.
- Lifecycle coordination.
- Explicit execution requirements.

### Review Gate

The static pipeline demonstrates correct behavior during network interruptions, invalid messages, sequence gaps, and recovery.

---

## Step 13 — REST & Exchange-Specific Recovery

### Objective

Migrate REST capabilities required by acquisition, initialization, and recovery.

### Tasks

- [ ] Introduce required REST client implementations.
- [ ] Migrate relevant rate-limiting behavior.
- [ ] Preserve endpoint semantics.
- [ ] Implement depth snapshot acquisition.
- [ ] Implement applicable depth recovery.
- [ ] Implement supported trade recovery.
- [ ] Validate recovery continuity.
- [ ] Prevent obsolete responses from mutating current state.
- [ ] Preserve bounded resource usage.
- [ ] Add controlled REST integration tests.

### Known Legacy Limitation

The inspected automatic REST trade recovery policy supports Binance Spot only.

Other exchange profiles must not be advertised as supporting equivalent automatic recovery without implementation and verification.

### Review Gate

Verify recovery capabilities individually for each supported exchange profile.

---

## Step 14 — Extend Exchange Coverage

### Objective

Migrate existing exchange coverage into the new component architecture.

### Coverage Matrix

| Exchange | Spot | Linear | Inverse |
|---|---|---|---|
| Bybit | Trades + Depth | Trades + Depth | Trades + Depth |
| Binance | Trades + Depth | Trades + Depth | Trades + Depth |
| OKX | Trades + Depth | Trades + Depth | Trades + Depth |
| Bitget | Trades + Depth | Trades + Depth | Trades + Depth |
| Gate.io | Trades + Depth | Trades + Depth | Trades + Depth |

Total: 15 exchange profiles and 30 native feed cases.

### Proposed Migration Order

1. Bybit Spot.
2. Bybit Linear and Inverse.
3. Binance Spot.
4. Binance Linear and Inverse.
5. OKX.
6. Bitget.
7. Gate.io.

The order may be adjusted according to implementation dependencies.

### Tasks

- [ ] Migrate exchange-specific transport behavior.
- [ ] Migrate native subscriptions and acknowledgements.
- [ ] Migrate native parsing.
- [ ] Migrate instrument and quantity semantics.
- [ ] Migrate applicable integrity policies.
- [ ] Migrate supported recovery mechanisms.
- [ ] Register validated component implementations.
- [ ] Verify captured-message conformance.
- [ ] Verify real network connectivity.
- [ ] Record capability limitations per profile.

### Review Gate

Every migrated profile has independently verified acquisition, parsing, financial correctness, integrity, and explicitly documented recovery support.

Passing connectivity tests alone is insufficient.

---

## Step 15 — Remaining Live Functionality

### Objective

Migrate useful existing Live capabilities without reproducing unnecessary dynamic infrastructure.

### Candidate Components

- Live merge.
- Live quote conversion.
- Recording.
- External streaming.
- Optional persistence.
- Historical bootstrap.
- Optional monitoring.

### Tasks

- [ ] Review existing shared merge and conversion implementations.
- [ ] Reuse existing financial algorithms where compatible.
- [ ] Introduce supported multi-input dependencies where required.
- [ ] Introduce optional publication mechanisms.
- [ ] Introduce optional recording.
- [ ] Introduce persistence only when selected.
- [ ] Establish required historical initialization capabilities.
- [ ] Verify applicable historical/Live financial equivalence.

### Constraints

Do not automatically migrate:

- Dynamic stream registries.
- Dynamic routing infrastructure.
- Dynamic processing pools.
- Runtime graph construction.
- Unnecessary management services.

### Review Gate

Confirm that selected legacy capabilities have valid replacements while the new static architecture remains independent of legacy execution infrastructure.

---

# PART IV — OPERATIONAL INTEGRATION & OPTIMIZATION

## Step 16 — Forge CLI/TUI Integration

### Objective

Expose Workshop development, registration, compilation, and execution through the existing Forge interface.

CLI integration should evolve throughout earlier phases.

Full TUI integration should follow once the underlying workflows are stable.

### Tasks

- [ ] Reuse existing Forge path resolution.
- [ ] Reuse existing subprocess management.
- [ ] Reuse existing filesystem locking.
- [ ] Reuse existing artifact publication mechanisms.
- [ ] Integrate Workspace navigation.
- [ ] Integrate component creation and editing.
- [ ] Integrate Registry inspection.
- [ ] Integrate validation and tests.
- [ ] Integrate component registration.
- [ ] Integrate pipeline configuration.
- [ ] Integrate build execution.
- [ ] Integrate artifact inspection.
- [ ] Integrate local execution and monitoring.

### Constraints

- Preserve existing historical TUI functionality.
- Avoid competing user-interface systems.
- Reuse established Forge presentation conventions.
- Do not require a separate Runner daemon.

---

## Step 17 — Performance Benchmarking & Optimization

### Objective

Optimize verified components and complete compiled pipelines using measured evidence.

### Existing Design References

~~~text
.agents/workshop/decisiosn for speed/
~~~

### Optimization Areas

| Area | Candidate Optimization |
|---|---|
| Parsing | Borrowed JSON, SIMD, direct construction |
| Numerical processing | Specialized exact numeric decoding |
| Memory | Preallocation, reusable buffers, compact representations |
| Order book | Cache-aware structures and incremental updates |
| Execution | Direct static calls and reduced thread transitions |
| Observability | Compile-time instrumentation |
| Networking | Tokio, WebSocket, and TCP parameter tuning |
| Compilation | LTO, codegen units, target CPU |
| Scheduling | CPU affinity and host configuration |
| Optimization studies | Optuna |
| Compiler profiling | PGO |
| Alternative I/O | Compio / io_uring |

### Tasks

- [ ] Establish repeatable component benchmarks.
- [ ] Establish end-to-end pipeline benchmarks.
- [ ] Compare equivalent implementations.
- [ ] Measure latency distributions.
- [ ] Measure throughput.
- [ ] Measure allocations and memory usage.
- [ ] Measure CPU consumption.
- [ ] Introduce alternative implementations incrementally.
- [ ] Validate correctness before performance comparisons.
- [ ] Record benchmark environments and source revisions.
- [ ] Introduce additional execution topologies only when justified.

### Review Gate

Performance improvements are supported by measurements without sacrificing financial correctness or operational guarantees.

---

## Step 18 — Legacy Retirement Review

### Objective

Determine whether the old dynamic Live implementation is still required.

Legacy retirement is a separate architectural decision, not an automatic consequence of implementing new Live functionality.

### Requirements

- [ ] Required legacy functionality has verified replacements.
- [ ] Existing financial semantics are preserved.
- [ ] Exchange coverage is established.
- [ ] Integrity and recovery requirements are verified.
- [ ] Generated executables operate independently.
- [ ] Performance has been measured.
- [ ] Required operational interfaces are available.
- [ ] No necessary legacy consumers remain.
- [ ] Documentation is synchronized.
- [ ] Relevant fixtures and reference tests remain preserved.

### Decision

Retain or remove legacy functionality only after explicit review.

---

# PART V — IMPLEMENTATION MANAGEMENT

## 19. Consolidated Roadmap

| Step | Deliverable | Estimated Complexity |
|---:|---|---:|
| 0 | Architecture reconciliation and baseline | 2/10 |
| 1 | Repository restructuring | 4/10 |
| 2 | Minimal SDK | 4/10 |
| 3 | Component development environment | 4/10 |
| 4 | Registry, validation, and registration | 5/10 |
| 5 | Minimal static Builder | 5/10 |
| 6 | Canonical architecture review | 8/10 |
| 7 | Approved canonical foundations | 7/10 |
| 8 | Numerical and native parsing components | 6/10 |
| 9 | Offline financial pipeline | 5/10 |
| 10 | Order book and stateful contracts | 7/10 |
| 11 | First static Live acquisition | 7/10 |
| 12 | Integrity and lifecycle recovery | 9/10 |
| 13 | REST and exchange-specific recovery | 8/10 |
| 14 | Complete exchange coverage | 8/10 |
| 15 | Remaining Live functionality | 7/10 |
| 16 | Forge CLI/TUI integration | 5/10 |
| 17 | Performance optimization | 9/10 |
| 18 | Legacy retirement review | 4/10 |

Complexity estimates are subjective and intended for implementation planning, not development-time estimates.

## 20. Major Review Checkpoints

| Checkpoint | After Step | Review |
|---|---:|---|
| **A** | 1 | Repository structure and preserved functionality |
| **B** | 5 | Workshop development-to-compilation workflow |
| **C** | 6 | Canonical financial representation decisions |
| **D** | 9 | Financial component integration and static compilation |
| **E** | 10 | Stateful processing and ownership architecture |
| **F** | 13 | First reliable static Live pipeline |
| **G** | 14 | Exchange coverage and capability verification |
| **H** | 17 | Complete migrated functionality and performance |
| **I** | 18 | Legacy retirement decision |

Each checkpoint may modify subsequent implementation plans.

The roadmap must remain adaptable rather than becoming an inflexible specification.

## 21. Explicitly Excluded From Initial Scope

The following are not required to establish Workshop or migrate existing Live functionality:

- Lab Feature Engine.
- Financial feature engineering.
- Absorption, OFI, entropy, or other research features.
- ML training infrastructure.
- Backtesting framework.
- Production trading strategies.
- Private order execution.
- General-purpose graph construction.
- Full Lab componentization.
- Automatic component optimization.
- Distributed component registries.
- Dynamic plugin loading.
- Custom runtime schedulers.
- Global memory-management frameworks.
- Dedicated remote Runner daemon.

Develop these capabilities separately when concrete requirements emerge.

## 22. Mandatory Development Rules

Every implementation step must:

1. Inspect existing implementations before modifying them.
2. Follow `AGENTS.md` and applicable development standards.
3. Reuse verified functionality where appropriate.
4. Preserve established financial semantics.
5. Introduce only necessary abstractions.
6. Add applicable unit, conformance, and integration tests.
7. Verify affected Cargo feature configurations.
8. Preserve existing historical functionality.
9. Preserve required legacy reference functionality.
10. Update affected documentation.
11. Review implementation changes and verification results.
12. Follow established Git integration requirements.
13. Report blockers, limitations, and outstanding decisions.
14. Avoid silently implementing deferred functionality.

## 23. Baseline Limitations & Pending Decisions

This roadmap is based on the inspected GitHub repository and architecture notes.

The following remain subject to implementation review:

- Exact SDK package boundaries.
- Registry persistence format.
- Source promotion mechanism.
- Generated project locations.
- Canonical representation architecture.
- Numerical representation alternatives.
- Shared financial package organization.
- Final component interfaces.
- Final CLI command organization.
- Exchange migration order.

The proposed initial numeric decoder and Bybit Spot migration target are recommendations rather than finalized requirements.

The existing repository has been inspected, but tests and benchmarks have not been executed as part of this planning review. Locally retained native exchange fixtures have not been independently verified.

---

# Initial Implementation Authorization

The first implementation scope should cover only:

~~~text
STEP 0 — Architecture Reconciliation
STEP 1 — Repository Restructuring
STEP 2 — Minimal SDK
STEP 3 — Component Development Environment
STEP 4 — Registry & Registration
STEP 5 — Minimal Static Builder
~~~

After these steps, stop for architectural review.

The next major task will be:

~~~text
STEP 6 — Canonical Representation & Performance Review
~~~

Canonical financial representations should not be redesigned prematurely during Workshop foundation development.

---

## Final Principle

**First establish the tools required to develop components. Then determine the financial representations those components should use. Finally, rebuild Live through progressively developed, validated, registered, and statically compiled implementations.**

Workshop must grow through practical requirements.

Legacy Live provides the behavioral reference.

Lab remains operational and independent.

Financial feature engineering begins after the relevant computational requirements and component infrastructure have been established.
