# Workshop Conformance

## Purpose

Conformance verifies whether component implementations and composed capabilities satisfy their declared SDK contracts.

It produces correctness evidence scoped to requirements, implementation revisions, configurations and operating conditions. Registry and Builder consume that evidence when determining eligibility and compatibility.

## Architectural Boundaries

| Subsystem | Responsibility |
|---|---|
| [SDK](../sdk/DESIGN.md) | Authoritative contract requirements and reusable verification interfaces. |
| [Components](../components/README.md) | Concrete implementations and implementation-specific tests. |
| [Registry](../registry/DESIGN.md) | Implementation discovery, revision identities and recorded promotion eligibility. |
| Conformance | Verification execution, correctness evidence and eligibility evaluation. |
| [Benchmarking](../benchmarking/DESIGN.md) | Performance measurement and comparative evidence. |
| [Builder](../builder/README.md) | Evidence-backed compatibility resolution and final composition validation. |

## Architectural Principles

- Shared suites verify contracts across interchangeable implementations.
- Evidence establishes only the requirements and applicability scope actually verified.
- Configuration and specialization coverage must be explicit; generalization requires justification.
- Fixtures preserve provenance, and expected results are established independently of the implementation under test.
- Component conformance does not independently establish composition correctness.
- Passed, Failed, Not verified, Not applicable and Execution error remain distinct outcomes.
- Skipped, unavailable or incomplete verification cannot establish successful conformance.
- Promotion applies per contract and applicability domain; unrelated verified capabilities remain independently usable.
- Historical evidence is preserved, while current applicability is reassessed after relevant changes.
- Performance improvements cannot compensate for correctness violations.
- Conformance infrastructure remains outside production execution; required operational validation remains part of component contracts.

## Documentation

| Document | Responsibility |
|---|---|
| [DESIGN.md](DESIGN.md) | Authoritative verification architecture, evidence requirements and promotion principles. |
| IMPLEMENTATION.md | Rust ownership, suite adapters, fixture organization and evidence integration (planned). |

### Design Navigation

Read only the sections relevant to the assigned task. Expand scope when contract dependencies or composition boundaries require it.

| Subject | Section |
|---|---|
| Purpose and responsibility boundaries | §§1–2 |
| Requirement identities and traceability | §3 |
| Conformance dimensions | §4 |
| Verification mechanisms and existing tools | §5 |
| Shared suites and implementation adapters | §6 |
| Fixtures, expected results and external verification | §7 |
| Configuration and specialization coverage | §8 |
| Composition verification | §9 |
| Outcomes and incomplete verification | §10 |
| PostgreSQL evidence persistence and provenance | §11 |
| Evidence validity and reassessment | §12 |
| Registration and promotion eligibility | §13 |
| Production isolation | §14 |
| Incremental implementation strategy | §15 |

## Execution and Persistence

Ordinary conformance execution is deterministic and offline. Live capture and external integration verification must be explicitly invoked.

Authenticated execution verification is restricted to Bybit and OKX Demo/Testnet environments.

Reuse existing MarketForge PostgreSQL infrastructure through `workshop_conformance`, referencing registered identities in `workshop_registry`. Large fixtures, logs and artifacts remain external with reproducible references.

## Development References

Mandatory repository standards remain applicable.

| Reference | Responsibility |
|---|---|
| `.agents/skills/testing/` | Contract verification, fixtures, differential testing and compilation tests. |
| `.agents/skills/rust-performance/` | Compiled-code inspection and structural specialization verification. |
| `.agents/skills/tasks/` | Task execution, review and evidence management. |

Paths are repository-relative. Specialized skills are activated only according to `AGENTS.md`.

## Development Strategy

Develop reusable suites alongside representative component implementations and compositions.

Reuse established Rust testing infrastructure, including `trybuild` where applicable. Extend shared verification interfaces through demonstrated requirements.

Reuse existing fixtures and tests only where permitted by the relevant component specifications.

## Implementation Status

Concrete Rust module boundaries, adapter APIs, fixture organization and evidence schemas remain subject to implementation design.

Required verification coverage and the policy for aggregating evidence into current promotion eligibility require further specification.

Architectural documentation does not independently authorize implementation.
