# 06 — O01.1 Check study definitions offline

## Objective and dependencies

Answer whether a requested trial budget extends the same declared
research problem. O01 has no ROADMAP prerequisites. The shared
[optimization package](../../../forge/lab/optimization/__init__.py) has
no study service and the locked Forge environment lacks Optuna.
Deliver a pure definition comparison usable before opening a storage backend.

## References

- [Optimization](../../design/optimization/README.md) §§3–7,
  [studies](../../design/optimization/STUDIES.md#9-offline-comparison-of-declared-definitions)
  §§1–2, 4–6, 8–9 and [search space](../../design/optimization/SEARCH_SPACE.md) §§3–5, 7.
- [Lab optimization](../../design/lab/OPTIMIZATION.md) §§4–6 and
  [implementation](../../design/lab/IMPLEMENTATION.md) §7.

## Skills and ownership

Use the [batch skills](README.md#skills-and-boundaries) with Python,
serialization and exact numerical boundary checks. Own `forge/lab/optimization/`,
new focused study tests and a section of the [notebook guide](../../../docs/content/research/notebooks.md).

## Requirements

Implement the §9 versioned definition, deterministic export and strict
import, identity and directional comparison with field-level reasons.
Demonstrate the API with an explicit project-scoped research example
using synthetic data selection and evaluation partition identities.
Accept declarations without running objectives or reading the host.
Exclude optimizer dependencies, storage adapters, trial orchestration,
a new search language and actual continuation.

## Acceptance criteria

- [ ] Round-trip declarations in separate processes without scientific
  extras. Mapping order and project relocation preserve identity.
  Objective priority, exact types and integers above 2^53 survive.
  Reject duplicate names or keys, malformed versions, nonfinite values,
  Boolean budgets and ambiguous or missing required fields.
- [ ] Distinguish equality, growth, reduction, foreign identity and
  revision change. Report simultaneous differences deterministically.
  Change each comparison dimension independently, including time bounds,
  units, direction, partition order, constraints, environment, seed,
  sampler, pruner and concurrency. A budget increase masks none of them.
- [ ] Verify input immutability and no implicit storage, credential,
  registry, notebook or optimizer access. Document precisely what a
  successful comparison leaves unverified.
