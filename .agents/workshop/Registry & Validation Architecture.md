# Part 8 — Registry & Validation Architecture

This is where Workshop begins to become an actual **component development and composition system**, rather than simply an SDK containing interfaces and contracts.

We've already established:

- **SDK:** Defines how components are implemented and what they must declare.
- **Contracts:** Define requirements, guarantees, and compatibility.
- **Metadata:** Identifies implementations, configurations, and capabilities.
- **Lifecycle/Execution:** Define when components are valid and how they may execute.

Now we need infrastructure that can **discover implementations, verify their correctness, determine which combinations are valid, and provide reliable inputs to the Builder**.

I would treat your five proposed subsystems as separate *responsibilities*, not necessarily five independent services or frameworks.

---

## 1. Overall architecture

```text id="6etj1k"
                    WORKSHOP
                       │
                       ▼
                COMPONENT REGISTRY
                       │
                Available Definitions
                Available Implementations
                Versions & Metadata
                       │
                       ▼
               COMPATIBILITY RESOLVER
                       │
                Select Implementations
                Resolve Dependencies
                Check Graph Compatibility
                       │
                       ▼
                CONTRACT VALIDATOR
                       │
                Interface Compliance
                Semantic Requirements
                Execution Constraints
                Lifecycle Compatibility
                       │
                       ▼
                 TESTING FRAMEWORK
                       │
                Unit Tests
                Conformance Tests
                Replay Tests
                Integration Tests
                       │
                       ▼
             PERFORMANCE CERTIFICATION
                       │
                Latency Distributions
                Throughput & Allocations
                Resource Consumption
                Benchmark Comparisons
                       │
                       ▼
                    BUILDER
                       │
                 Validated Graph
                       │
                 Execution Planner
                       │
                 Rust Code Generator
                       │
                 Static Compilation
```

This represents the conceptual responsibilities, not a mandatory sequential execution process. Validation, resolution, and testing may interact iteratively, and not every development operation requires benchmarking.

**The fundamental distinction:**

| Subsystem | Central question |
|---|---|
| Registry | What components and implementations exist? |
| Contract Validator | Does an implementation satisfy its declared requirements and guarantees? |
| Testing Framework | Does the actual code behave correctly? |
| Performance Certification | How efficiently does the implementation behave under measured conditions? |
| Compatibility Resolver | Which implementations and configurations can work together? |

The five responsibilities are related but should not become one enormous validation engine.

---

# 2. Component Registry

The Registry is Workshop's **catalog of known component definitions and implementations**.

It does not execute components, implement algorithms, or determine whether they are correct.

Its responsibilities are discovery, indexing, identity, version management, and locating concrete Rust implementations.

### Registry structure

Recall our universal hierarchy:

```text id="o1586q"
Category
   │
   ▼
Component Type
   │
   ▼
Family (optional)
   │
   ▼
Component Definition
   │
   ├── Implementation A
   │
   ├── Implementation B
   │
   └── Implementation C
```

For example:

```text id="s7nedo"
Category: Data Transformation
    │
    └── Type: MarketDataParser
            │
            ├── Definition: Bybit Spot Canonical Parser
            │       │
            │       ├── Serde
            │       ├── SIMD
            │       └── Direct
            │
            └── Definition: OKX Spot Canonical Parser
                    │
                    ├── Serde
                    └── SIMD
```

The Registry stores or indexes metadata for this hierarchy.

**Instances do not belong in the reusable component catalog.** They belong to pipeline configurations, where they reference registered implementations.

### What gets registered?

A Registry entry should identify:

| Field | Example |
|---|---|
| Definition ID | `bybit.spot.canonical_parser` |
| Implementation ID | `simd` |
| Implementation version | `0.2.0` |
| Definition version | `1.0.0` |
| Rust package | `mf-bybit-parser` |
| Rust type | `BybitSimdParser` |
| Source location | Local path, Cargo dependency, or Git revision |
| Supported targets | Lab, Live |
| Configuration schema | Scratch capacity, parser settings |
| Requirements | Mutable input, CPU features |
| Validation evidence | Associated test results, if available |
| Benchmark evidence | Associated performance reports, if available |

Importantly, **one Cargo crate may contain multiple implementations**.

We shouldn't require every component or implementation to become an independent package.

### Discovery and registration

I'd initially support two discovery mechanisms:

**Built-in components:** Workshop discovers implementations provided by MarketForge's own Rust packages.

**External components:** Workshop discovers implementations in a user's development workspace or explicitly referenced Rust packages.

For example:

```text id="u4vup9"
marketforge/
    engine/
    workshop/
    forge/

~/marketforge-workspace/
    components/
        absorption/
        custom_parser/
        my_strategy/
```

Workshop should work with both locations without requiring users to modify Engine internals.

A possible command:

```bash id="7axbjj"
mf component register ./components/absorption
```

Registration would inspect the component's manifest, identify the Rust package, record its definitions and implementations, and perform basic structural checks.

It would **not automatically certify correctness**.

### Versioning

We need to distinguish three identifiers:

| Identifier | Meaning |
|---|---|
| Definition version | Version of the promised behavior and contract |
| Implementation version | Version of one concrete implementation |
| Source revision | Exact source used for a particular build |

These are different.

For example, the SIMD parser could move from implementation `0.2.0` to `0.3.0` while satisfying the same canonical parser definition `1.0.0`.

Conversely, a change to the financial interpretation of its output may require a new definition version.

We can use semantic versioning conventions where practical, but **matching version numbers alone cannot establish semantic compatibility**.

### Important architectural decision

**The Registry exists during development and compilation, not inside the Live hot path.**

Once the Builder selects implementations and compiles a binary, that binary does not need the Registry to execute its strategy.

This preserves our static execution architecture.

---

# 3. Contract Validator

The Validator determines whether a component implementation satisfies the requirements associated with its definition and declared capabilities.

There are two distinct validation questions:

**Is the implementation individually valid?**

And:

**Is the implementation valid within this particular pipeline?**

The second involves the Compatibility Resolver, which we'll discuss separately.

### Structural validation

The Validator should verify that the implementation satisfies the SDK's Rust interfaces.

For example:

```rust id="e7uc6o"
trait Parser {
    type Input;
    type Output;
    type Error;

    fn parse(
        &mut self,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Error>;
}
```

A parser implementation must supply the required types and methods.

The most reliable authority here is the **Rust compiler**.

Rather than recreating Rust's type system in Workshop, the Validator can generate small compilation checks or use concrete integration tests.

This verifies actual type compatibility, trait bounds, lifetimes, and visibility.

### Semantic validation

Rust cannot determine whether a parsed quantity represents BTC, USDT, or contract units.

Therefore, the Validator must also examine the definition's semantic contract.

For example:

```text id="nmn058"
Definition:
    Bybit Spot Canonical Parser

Required Guarantees:
    Exact numeric representation
    Correct quantity denomination
    Correct snapshot/delta interpretation
    Preserved relevant source metadata
```

An implementation must claim the correct definition and pass the associated conformance tests.

**A declaration is not proof of correct behavior.**

This matters because otherwise anyone could register an implementation claiming to satisfy a contract that its algorithm violates.

### Execution and lifecycle validation

The Validator also examines declared restrictions.

For example:

```text id="naff3t"
Implementation:
    Stateful
    Sequential processing required
    Requires mutable input
    Supports synchronous execution
    Cannot run concurrently on the same instance
```

These properties become constraints used when constructing execution plans.

Some are directly verifiable through Rust trait bounds. Others require explicit declarations and behavioral tests.

We should be precise about which guarantees are compile-time enforced, which are tested, and which remain developer assertions.

---

# 4. Testing Framework

The Testing Framework is how Workshop gathers **actual behavioral evidence**, rather than relying exclusively on declarations.

I would distinguish four testing categories.

| Test type | Purpose |
|---|---|
| Unit | Verify internal algorithm behavior |
| Conformance | Verify compliance with a component definition |
| Replay | Verify behavior against deterministic market-data sequences |
| Integration | Verify connected components and their lifecycle interactions |

These tests operate at different levels.

## Unit testing

Individual component authors test their own implementation.

For example:

```rust id="u99cr9"
#[test]
fn parses_price_exactly() {
    // Implementation-specific test.
}
```

These tests should normally use ordinary Rust testing infrastructure.

Workshop doesn't need to invent a replacement for `cargo test`.

It should provide useful helpers, fixtures, test orchestration, and standardized reporting.

## Conformance testing

This is particularly valuable for interchangeable implementations.

Imagine:

```text id="wsldef"
Definition: Bybit Spot Canonical Parser

Implementations:
    Serde
    SIMD
    Direct
```

All three implementations must satisfy the same observable semantic behavior.

Conceptually:

```text id="x2uf7s"
                     Test Fixtures
                          │
               ┌──────────┼──────────┐
               ▼          ▼          ▼
             Serde       SIMD      Direct
               │          │          │
               ▼          ▼          ▼
             Output     Output     Output
               │          │          │
               └──────────┼──────────┘
                          ▼
                Semantic Conformance
```

This does not mean every implementation must produce identical internal structures.

It means their outputs must satisfy the same definition, including any exactness or explicitly permitted numerical tolerances.

For canonical financial parsing, I'd generally require exact values where the definition promises exactness.

**This is what makes implementation substitution trustworthy.**

Without conformance testing, an implementation label such as `SIMD` says nothing about financial correctness.

## Replay testing

This is especially important for our existing historical infrastructure.

MarketForge already has normalized historical trades and depth data, captured WebSocket fixtures, and replay-related processing capabilities.

We can reuse these assets.

Consider testing an order-book implementation:

```text id="6n12pm"
Historical Depth Sequence
           │
           ▼
    Order Book Component
           │
           ▼
     Reconstructed State
           │
           ▼
      Reference State
           │
           ▼
         Compare
```

Replay enables us to verify:

- Ordered state transitions.
- Snapshot initialization.
- Gap handling.
- Recovery behavior.
- Deterministic outputs where applicable.
- Correctness over long event sequences.

We should also test invalid input, malformed messages, out-of-order events, and intentionally introduced sequence gaps.

**Replay tests should verify that failures are handled correctly, not merely that the happy path produces expected values.**

## Integration testing

Now imagine:

```text id="imzvcr"
Parser → Order Book → Feature
```

Each component may pass its individual tests while the complete pipeline fails.

Possible problems include:

- Incorrect lifecycle propagation.
- Mismatched timestamp interpretation.
- Stale feature inputs.
- Invalid synchronization assumptions.
- An adapter modifying numerical values incorrectly.

Integration tests should verify component interactions, especially around boundaries.

A particularly useful capability would be testing a composite component as a unit while retaining the ability to test its internal implementations independently.

### Testing and production eligibility

I would distinguish:

```text id="o0pn48"
Registered
    │
    ▼
Structurally Valid
    │
    ▼
Conformance Tested
    │
    ▼
Integration Tested
    │
    ▼
Eligible for Selected Deployment Policy
```

These are not necessarily mandatory global statuses.

They represent evidence that Workshop can track.

A prototype used in Lab might be allowed with incomplete validation.

A production Live pipeline may impose stricter requirements.

**Eligibility belongs to an explicit policy, not to the mere fact that a component is registered.**

---

# 5. Performance Certification

This is where MarketForge can provide a particularly useful development experience.

The objective is not simply to report that a component is fast.

It is to provide **reproducible performance evidence under specified conditions**.

For our static Live architecture, this matters because we expect multiple implementations of the same definition.

Example:

```text id="73mhea"
Definition:
    Bybit Spot Canonical Parser

Implementations:
    Serde
    SIMD
    Direct
```

All three might be correct.

But which should the Builder select?

We need measurements.

### Performance dimensions

| Dimension | Metrics |
|---|---|
| Latency | p50, p95, p99, p99.9, maximum |
| Throughput | Events/messages processed per second |
| Memory | Peak usage, persistent state, scratch capacity |
| Allocations | Allocation count and bytes per operation |
| CPU | CPU utilization, cycles where measurable |
| Stability | Variability across repeated measurements |

We must distinguish *component-level processing latency* from *end-to-end feed latency*. A parser benchmark cannot certify the performance of the entire WebSocket → strategy path.

### Why the environment matters

Imagine we benchmark two parsers:

| Implementation | p50 | p99 |
|---|---:|---:|
| Serde | 7 µs | 14 µs |
| SIMD | 4 µs | 19 µs |

*Illustrative numbers only.*

Which is faster?

SIMD has a better median.

Serde has a better p99.

For a latency-sensitive application, the answer depends on our optimization objective.

And these figures might change with message sizes, exchange payload structure, CPU architecture, buffer ownership, or whether the SIMD implementation needs to copy its input.

Therefore, every benchmark report should identify its conditions.

For example:

```text id="88ivrp"
Implementation:
    BybitSimdParser 0.2.0

Workload:
    Captured Bybit Spot messages
    Mixed trades and depth
    Defined message-size distribution

Environment:
    CPU model and features
    Rust compiler version
    Compiler optimization flags
    Operating system
    Execution configuration

Results:
    Latency distribution
    Throughput
    Allocation behavior
    Memory consumption
```

A benchmark is not universally valid outside the conditions under which it was measured.

### What does certification mean?

I would avoid initially building an elaborate certification authority.

Instead, define a **performance report** as a reproducible artifact.

Optionally, Workshop can evaluate that report against a performance policy.

For example:

```text id="1dptnt"
Profile: low_latency_parser

Requirements:
    No steady-state heap allocations
    p99 processing latency below a target
    Supported target CPU
    Required throughput achieved
```

A report can then say:

```text id="hs4hvz"
Performance:
    PASS for profile low_latency_parser
```

This is a scoped statement, not proof that the implementation is universally fast.

Different hardware or workloads may produce different results.

### Performance versus correctness

This distinction is essential:

**Performance certification must never substitute for semantic conformance.**

A parser that processes ten million messages per second but misinterprets quantities is not a valid alternative implementation.

Our evaluation order should therefore be:

```text id="unhny1"
Correctness
    │
    ▼
Compatibility
    │
    ▼
Performance Comparison
```

Performance should influence selection **only among candidates that satisfy the required contracts**.

### Relationship to Optuna

This subsystem can also supply measurements to our planned optimization workflows.

For example, Optuna might explore:

- WebSocket buffer sizes.
- Parser scratch capacities.
- Tokio runtime parameters.
- Socket buffer configurations.

Workshop's benchmark infrastructure provides repeatable measurements.

The optimization subsystem proposes configurations and evaluates results.

**We should not make Optuna a dependency of the SDK, Registry, or ordinary component testing.**

---

# 6. Compatibility Resolver

This is arguably the most architecturally interesting responsibility.

The Registry knows which implementations exist.

The Validator knows whether they satisfy their individual contracts.

The **Compatibility Resolver determines whether a selected collection can form a valid pipeline**.

Consider:

```text id="0nce0g"
WebSocket → Parser → Order Book → Feature → Strategy
```

There are multiple implementation choices.

```text id="3unf5p"
Parser:
    Serde
    SIMD
    Direct

Order Book:
    BTreeMap
    DenseArray
    TopN

Feature:
    FullDepth
    NearTouch
```

Not every combination is valid.

### Example: Representation incompatibility

Suppose:

```text id="zzd670"
WebSocket:
    Provides immutable borrowed bytes

SIMD Parser:
    Requires mutable bytes
```

There is no direct compatible connection under those declarations.

Possible resolutions include:

- Select a parser accepting immutable input.
- Select a WebSocket implementation exposing a suitable mutable buffer.
- Introduce an explicit copying adapter, if allowed.

The Resolver identifies the alternatives.

The Validator confirms that the resulting combination satisfies the contracts.

The Builder ultimately generates the selected implementation.

### Example: Financial incompatibility

Suppose:

```text id="3t70kz"
Order Book:
    Maintains top 10 levels

Feature:
    Requires complete retained depth
```

Those components are not compatible merely because both expose `BookView`.

A top-10 book does not satisfy a requirement for complete depth.

The Resolver must reject that connection unless the feature's actual requirements are satisfied by the available data.

This is why we invested time in semantic and data contracts earlier.

### Example: Execution incompatibility

Suppose:

```text id="2qcj4p"
Component A:
    Exposes borrowed output

Component B:
    Requires ownership transfer to a separate worker
```

A zero-copy, direct cross-thread connection may be impossible under the selected types and lifetimes.

The Resolver can consider compatible alternatives or explicit adapters.

But it should not silently insert an expensive conversion simply to make the pipeline compile.

---

## 7. How resolution should work

I'd distinguish two modes.

### Explicit resolution

The user selects specific implementations:

```text id="o5042a"
Parser:     SIMD
Order Book: DenseArray
Feature:    Incremental
```

The Resolver checks compatibility.

If invalid, it explains why.

This should be our initial implementation.

### Assisted resolution

Later, Workshop may select implementations according to constraints:

```text id="raoji1"
Requirements:
    Target: Live
    CPU: x86-64 with AVX2
    Processing: Same thread
    Numerical representation: Exact
    Priority: Lowest p99 latency
```

Workshop finds compatible candidates and uses available performance evidence to rank them.

However, a benchmark-based recommendation is not proof of optimality for every workload.

**I would deliberately postpone automatic optimization until explicit resolution works reliably.**

Otherwise, we'd be building a complex constraint solver before we have enough real component definitions to justify it.

---

# 8. Dependency resolution and version locking

We also need to resolve dependencies.

For example:

```text id="kwkcr3"
AbsorptionFeature
      │
      ├── Requires compatible BookView
      │
      └── Requires compatible TradeEvent
```

These are **contract dependencies**.

They are different from Rust package dependencies.

For instance:

```text id="d19lee"
Rust dependency:
    rust_decimal = ...

Contract dependency:
    Canonical depth semantics v1
```

Cargo should remain responsible for resolving Rust packages.

Workshop resolves component contracts, implementations, and pipeline compatibility.

We shouldn't reproduce Cargo's package-management functionality unnecessarily.

### Immutable build resolution

Once a pipeline is validated, the Builder should capture exactly what was selected.

Conceptually:

```text id="13pzfr"
Pipeline Build 128

Parser:
    Definition: bybit.spot.parser@1
    Implementation: simd@0.2.0
    Source revision: abc123...

Order Book:
    Definition: canonical.l2.book@1
    Implementation: dense_array@0.4.0
    Source revision: def456...

Toolchain:
    Recorded Rust version

Configuration:
    Resolved compile-time parameters

Dependency graph:
    Locked package dependencies
```

The actual format can be decided later.

The important point is that the compiled executable must have **traceable implementation and dependency provenance**.

Otherwise, replacing a component package could silently change future binaries built from the same logical pipeline configuration.

This becomes increasingly important when we begin comparing strategy performance across different builds.

---

# 9. A complete development example

Let's follow a developer who wants to create a faster parser.

### Step A — Create

```bash id="9ci7t2"
mf component new bybit-fast-parser --type market_data_parser
```

Workshop scaffolds a Rust project against the SDK.

The developer implements an existing parser definition, rather than inventing another definition with slightly different semantics.

### Step B — Register

```bash id="veuulp"
mf component register ./bybit-fast-parser
```

Workshop discovers its Rust package, metadata, definition references, and implementation identifier.

The Registry now knows the implementation exists.

### Step C — Validate

```bash id="3yudjh"
mf component validate bybit-fast-parser
```

Workshop checks metadata, declared contracts, and compile-time interface compliance.

### Step D — Test

```bash id="plz379"
mf component test bybit-fast-parser
```

Workshop runs applicable conformance fixtures and other requested tests.

We now have evidence that the implementation behaves correctly.

### Step E — Benchmark

```bash id="irbtsi"
mf component benchmark bybit-fast-parser
```

Workshop measures performance under a specified workload and environment.

Results can be compared with the existing Serde and SIMD implementations.

### Step F — Resolve

The developer selects the implementation for a Live pipeline.

Workshop checks:

- Input compatibility.
- Output semantics.
- Execution requirements.
- Lifecycle compatibility.
- Required target capabilities.
- Dependency constraints.

### Step G — Build

The Builder generates concrete Rust wiring referencing the selected implementation and compiles the executable.

```text id="boy6eb"
Custom Parser
      │
      ▼
Contract-Compatible Order Book
      │
      ▼
Financial Features
      │
      ▼
Strategy
      │
      ▼
Compiled Live Executable
```

**The runtime doesn't need the Registry, Validator, Testing Framework, or Benchmark Framework.**

Those are development and build-time tools.

---

# 10. Critical architectural boundaries

This is where I'd be particularly careful to avoid duplicated responsibilities.

| Concern | Responsible subsystem |
|---|---|
| Define component interfaces | SDK |
| Define semantic contracts | SDK / component definitions |
| Store available implementation metadata | Registry |
| Resolve selected implementations and dependencies | Compatibility Resolver |
| Check declared contracts and capabilities | Contract Validator |
| Verify actual behavior | Testing Framework |
| Measure performance | Performance Certification |
| Construct validated execution graph | Builder |
| Choose physical execution topology | Builder execution planner |
| Generate Rust source | Builder code generator |
| Compile the executable | Builder build orchestration |
| Expose workflows through CLI/TUI | Forge |

There is an important overlap between the Validator and Resolver.

**The Resolver asks whether a proposed combination satisfies the constraints. The Validator supplies the rules and checks used to answer that question.**

They can share an implementation internally.

We do not need two independent systems duplicating compatibility logic.

Similarly, Performance Certification can initially be a reporting layer over the Testing Framework's benchmark infrastructure.

There is no need to build a separate performance service.

---

# 11. What about third-party components?

One final consideration: eventually, someone may develop components outside the MarketForge repository.

We should support them, but we need to distinguish **compatibility from trust**.

A third-party component can:

- Compile successfully.
- Pass conformance tests.
- Produce excellent benchmark results.

Yet still contain malicious behavior, hidden network operations, or unsafe resource usage.

Rust's type system and ordinary tests cannot certify the absence of such behavior.

For early development, I would treat externally registered Rust components as **trusted local code**, with explicit user approval before building or executing them.

Later, we may introduce additional trust policies or build isolation where justified.

This shouldn't become a major dependency of our initial architecture.

---

# 12. Implementation priorities

I would not implement all five subsystems at once.

Instead, establish the smallest vertical workflow that proves the architecture:

| Phase | Deliverable |
|---|---|
| **1. Minimal Registry** | Discover local/built-in implementations and resolve identities |
| **2. Minimal Validation** | Metadata checks, contract references, Rust compile-time compliance |
| **3. Conformance Testing** | Shared fixtures and tests for alternative implementations |
| **4. Explicit Compatibility Resolution** | Validate a selected pipeline without automatic optimization |
| **5. Builder Integration** | Generate and compile a pipeline using resolved implementations |
| **6. Performance Reports** | Reproducible benchmarks and comparisons |
| **7. Advanced Resolution** | Optional automatic selection using constraints and measured performance |

Notice that **Builder integration happens before sophisticated performance certification**.

This is deliberate.

We need to demonstrate that a registered component can actually be resolved and compiled into a working static pipeline before expanding Workshop's tooling.

A good first milestone would be:

```text id="xsg2bz"
Two parser implementations
          │
          ▼
     Minimal Registry
          │
          ▼
    Contract Validation
          │
          ▼
     Conformance Tests
          │
          ▼
    Explicit Resolution
          │
          ▼
    Generated Rust Wiring
          │
          ▼
      Compiled Binary
```

That would already prove several of our most important architectural assumptions.

---

## 13. My proposed simplification

I would retain all five responsibilities in our architecture, but initially implement them as **three cooperating modules**:

| Module | Contains |
|---|---|
| **Registry** | Discovery, metadata, identity, version references |
| **Validation** | Contract checks, conformance testing, compatibility resolution |
| **Benchmarking** | Performance measurements, reports, optional certification policies |

The Builder remains a separate Workshop subsystem.

The SDK remains an independent Rust contract library.

Conceptually:

```text id="utywt3"
WORKSHOP
│
├── SDK
│    └── Interfaces and Contracts
│
├── Registry
│    └── Discovery and Metadata
│
├── Validation
│    ├── Contract Validation
│    ├── Compatibility Resolution
│    └── Testing
│
├── Benchmarks
│    └── Performance Evidence
│
└── Builder
     ├── Validated Graph
     ├── Execution Planner
     ├── Rust Codegen
     └── Compilation
```

This is a **logical organization**, not a requirement for separate crates or complicated module hierarchies.

As functionality grows, we can split modules when there is a concrete maintenance or architectural advantage.

### The most important takeaway

These subsystems establish a chain of increasingly strong evidence:

**Discovered → Structurally valid → Behaviorally verified → Compatible with the pipeline → Performance-characterized → Compilable into the selected execution plan.**

Each answers a different question.

But none requires introducing additional complexity into the final Live hot path.

And crucially, **we should build this incrementally, alongside actual components and the Builder—not as a giant independent framework.**
