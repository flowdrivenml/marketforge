# Workshop Benchmarking

## Purpose

Establish reproducible performance evidence for contract-compatible
components, configurations and compositions. Builder consumes that
evidence; Conformance establishes correctness independently.

## Architectural Boundaries

| Domain | Responsibility |
|---|---|
| SDK | Capability interfaces and reusable verification helpers. |
| Components | Component-specific workloads and benchmarks. |
| Benchmarking | Workloads, backend integration, experiments and evidence. |
| `engine/src/shared/measurement/` | Reusable optional measurement primitives. |
| Registry | Implementation identities and evidence associations. |
| Conformance | Correctness and contractual admissibility. |
| Builder | Evidence-backed selection and static composition. |

## Principles

- Compare equivalent financial semantics, workloads and measurement boundaries.
- Reuse established measurement libraries; avoid redundant backends.
- Investigate Metabench before developing custom backend integration.
- Separate workload preparation from measured execution.
- Preserve uncertainty, provenance and applicability; do not claim unsupported improvements.
- Persist structured results in `workshop_benchmarking`; keep large artifacts external.
- Exclude benchmark tooling and mandatory measurement overhead from production.

## Documentation

| Document | Responsibility |
|---|---|
| [DESIGN.md](DESIGN.md) | Benchmark architecture and evidence requirements. |
| [IMPLEMENTATION.md](IMPLEMENTATION.md) | Source ownership, backend integration and implementation order. |

### Design Navigation

Read only the sections relevant to the assignment.

| Subject | Section |
|---|---|
| Purpose and ownership | §§1–2 |
| Backend selection | §3 |
| Organization and workload definition | §§4–5 |
| Measurement dimensions and comparative validity | §§6–7 |
| Static specialization verification | §8 |
| Evidence and PostgreSQL persistence | §9 |
| Production isolation and implementation strategy | §§10–11 |

### Implementation Navigation

| Subject | Section |
|---|---|
| Source organization and shared measurement | §§1–2 |
| Infrastructure and backend integration | §§3–4 |
| Workload definitions and observability | §§5–6 |
| Existing implementation reuse | §7 |
| Evidence persistence and implementation order | §§8–9 |

## Development References

Mandatory repository standards remain applicable. Relevant specialized
methodologies are maintained under `.agents/skills/testing/` (including
`references/performance.md`) and `.agents/skills/rust-performance/`.
Activate specialized skills only according to `AGENTS.md`.

## Implementation Status

Workshop Benchmarking remains planned. Develop alongside representative
components and preserve existing historical benchmarking functionality.
Concrete interfaces and backend selection remain provisional.

Architectural documentation does not independently authorize implementation.
