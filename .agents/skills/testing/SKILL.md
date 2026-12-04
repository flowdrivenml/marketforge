---
name: testing
description: >
  Design, implement, execute, and evaluate MarketForge tests using
  selectively loaded verification methodologies and language-specific
  workflows. Explicit activation only.
---

# Testing

## Purpose

Establish implementation correctness through proportional,
reproducible, and meaningful verification.

Select testing methodologies according to the affected contracts,
implementation risks, and requested verification depth.

Prefer stronger guarantees over larger test counts.

## Invocation

All parameters are optional.

~~~yaml
profile: standard
references: auto
~~~

Natural-language instructions may select methodologies, workloads,
components, configurations, and verification requirements directly.

Do not require explicit parameters when the requested testing
operation is sufficiently clear.

## Verification Profiles

| Profile | Scope |
|---|---|
| `focused` | Changed behavior and directly affected contracts |
| `standard` | Relevant unit, component, integration, regression, and static checks |
| `full` | Broad portable verification across applicable configurations |

Use `standard` by default.

Use focused verification during ordinary implementation.

Expand verification when shared contracts, architectural boundaries,
or significant regression risks are affected.

A profile does not independently authorize expensive workloads,
external services, or unrelated implementation changes.

Mandatory correctness requirements remain applicable regardless
of the selected profile.

## Reference Selection

| Reference | Load when |
|---|---|
| `design.md` | Designing ordinary tests, assertions, fixtures, or regressions |
| `conformance.md` | Verifying component definitions and interchangeable implementations |
| `differential.md` | Comparing implementations or execution strategies |
| `mathematical.md` | Verifying numerical and mathematical correctness |
| `generative.md` | Property-based testing or fuzzing |
| `lifecycle.md` | Verifying state transitions, failures, recovery, or concurrency |
| `integration.md` | Verifying component boundaries and complete workflows |
| `replay.md` | Replaying synthetic, captured, or recorded observations |
| `network.md` | Testing real exchange or external-service interactions |
| `performance.md` | Benchmarking, profiling, or resource verification |
| `rust.md` | Designing or executing Rust verification |
| `python.md` | Designing or executing Python verification |

When `references: auto` is selected, load only references relevant
to the requested operation.

When references are explicitly selected, load only those references
and report any resulting limitations.

A directly assigned reference may be used independently without
activating this skill or loading sibling references.

Do not load unrelated skills or architectural notes.

## Testing Methodology

Select techniques according to the behavior being verified.

| Behavior | Preferred Techniques |
|---|---|
| Deterministic transformations | Example-based, table-driven |
| Interchangeable implementations | Conformance |
| Optimized algorithms | Differential |
| Numerical calculations | Mathematical, differential, metamorphic |
| Input validation | Table-driven, property-based |
| Untrusted input boundaries | Generated malformed inputs, fuzzing |
| Stateful components | Scenario-based, state-machine |
| Failure and recovery | Fault injection |
| Component interactions | Integration |
| Market-data processing | Synthetic and captured replay |
| External protocols | Controlled integration, authorized network tests |
| Computational efficiency | Controlled performance measurements |

Combine techniques when they establish distinct guarantees.

Do not require every technique for every component.

## Test Design

- Verify observable behavior and authoritative contracts.
- Establish expected results independently of the implementation.
- Prefer small, deterministic, representative inputs.
- Reuse shared conformance cases across compatible implementations.
- Avoid duplicated assertions that establish no additional guarantee.
- Prefer native testing tools over custom execution infrastructure.
- Introduce reusable fixtures only when they reduce actual duplication.
- Avoid freezing incidental implementation details.
- Keep ordinary tests inexpensive and isolated.
- Preserve meaningful existing regression coverage.

Do not introduce a testing framework solely in anticipation of
future requirements.

## Verification Selection

1. Identify affected behavior and authoritative contracts.
2. Inspect relevant existing tests.
3. Identify uncovered requirements and regression risks.
4. Select appropriate testing methodologies.
5. Load applicable references.
6. Implement or update necessary tests.
7. Execute focused verification.
8. Expand verification according to affected boundaries.
9. Evaluate and report actual results.

Prefer the smallest reliable test crossing the changed boundary.

## Specialized Verification

The following operations require explicit authorization or an
assignment that clearly requests them:

- Large recorded historical workloads.
- Real external-network testing.
- Sustained fuzzing campaigns.
- Extended performance benchmarks.
- Load, stress, and soak testing.
- Resource-intensive verification.
- Tests requiring externally managed infrastructure.

Small deterministic synthetic workloads and captured local fixtures
may be used during ordinary verification.

Never use production resources as substitutes for testing resources.

## Failure Handling

Investigate actual failures and preserve meaningful evidence.

Distinguish:

- Implementation defects.
- Incorrect test expectations.
- Existing regressions.
- Missing prerequisites.
- Environmental failures.
- Unsupported configurations.

Do not weaken assertions, disable meaningful tests, or repeatedly
rerun flaky tests merely to obtain passing results.

Correct implementation defects within the authorized task scope.

When execution alone is requested, report defects without modifying
the implementation unless correction is authorized.

## Integration With Other Skills

### Tasks

The Tasks skill governs assignment scope, coordination, integration,
and result artifacts.

Testing governs verification methodology and execution.

Record verification evidence through the existing task artifact
workflow rather than creating duplicate reporting systems.

### Rust Performance

The Rust Performance skill governs optimization techniques.

Testing establishes behavioral equivalence, numerical correctness,
and measured performance.

Do not claim optimization success without appropriate evidence.

### Git

The Git skill governs commit, integration, and publication policies.

Testing establishes the verification status of the affected
implementation revisions.

## Completion

Report concisely:

- Verification scope.
- Testing methodologies used.
- Actual commands and exit statuses.
- Passed, failed, and skipped tests where available.
- Important guarantees established.
- Unverified behavior and limitations.

Use existing task reports when applicable.

Do not reproduce extensive successful command output unless requested.

## Core Principle

Establish the required guarantees through the simplest reliable
verification methods.

Increase testing depth when correctness risks justify it, not
merely because additional testing is possible.
