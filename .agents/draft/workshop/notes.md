Create a component in Workspace.
Implement it using established Rust interfaces.
Verify its financial and protocol correctness.
Benchmark it against existing implementations.
Register it.
Select it when constructing a pipeline.
Generate and compile the specialized executable.

Discussion sequence

| Order | Subject | What we need to establish |
|---:|---|---|
| 1 | Component model | What concretely constitutes a component |
| 2 | Rust package organization | Crates, modules, dependencies, visibility |
| 3 | SDK | Actual developer-facing interfaces |
| 4 | Component development | Workspace organization and scaffolding |
| 5 | Parameters | Compile-time versus startup configuration |
| 6 | Metadata | Minimal machine-readable implementation descriptions |
| 7 | Validation and testing | Structural, semantic, behavioral guarantees |
| 8 | Registry | Discovery, resolution, versioning, promotion |
| 9 | Pipeline construction | Component selection and logical dependencies |
| 10 | Builder | Concrete Rust generation and compilation |
| 11 | Artifacts | Reproducibility, caching, executable identity |
| 12 | Extended capabilities | Optimization, alternative topologies, deployment integration |
