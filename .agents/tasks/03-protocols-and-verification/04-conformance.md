# B09 — Contract conformance and evidence

## Objective and context

Turn existing contract tests into reusable verification with durable, requirement-scoped results. Start with B01 ordering and cancellation, B02 single-attempt semantics and C01 independent exact fixtures.

## References

[Conformance](../../design/workshop/conformance/DESIGN.md) §§2–15, [SDK implementation](../../design/workshop/sdk/IMPLEMENTATION.md) §§2, 5, 8, [components](../../design/workshop/components/DESIGN.md) §15 and [Registry schema ownership](../../design/workshop/registry/DESIGN.md) §11.

## Skills

`tasks` for planning only.

## Dependencies and ownership

A02 and B01. Own `workshop/conformance/`, shared cases, compiler fixtures and `workshop_conformance` evidence. Follow [batch coordination](README.md) for SDK identity references, family adapters and PostgreSQL. No B08 or benchmark dependency.

## Requirements

- Map stable requirement IDs and contract revisions to applicable cases, independent expectations, fixture provenance and configuration. Extract generic suites only where contracts overlap. Keep implementation-specific construction and white-box tests local. Retain ordinary Rust tests.
- Integrate deterministic B03 exclusions and B04/B05 cases as available. Distinguish synthetic, specification-derived and authentic evidence. Preserve scope for individual implementations, specializations and composed behavior.
- Use trybuild for applicable positive and negative compilation cases. Persist append-only results with §11 provenance and §10 outcomes. Preserve history separately from current applicability and reference large external artifacts reproducibly.

## Acceptance criteria

- [ ] Exercise common numerical cases across compatible decoders and real B01/B02 peers through SDK boundaries. Include negative and generated boundary inputs. Show that a deliberate contract violation is detected without weakening existing regressions.
- [ ] Compile a valid composition and reject an incompatible representation or ownership use for the intended diagnostic. A missing dependency, unrelated compiler error or empty selection cannot pass.
- [ ] Trace a requirement through cases to persisted results and back. Verify failed, not verified, not applicable and execution-error outcomes separately. Demonstrate partial coverage, changed fixture/configuration invalidation and historical retention across runs on the guarded test database.
- [ ] Run suites without Registry or database access and surface persistence failures separately. Verify production builds exclude verification tooling.

## Out of scope

Registry promotion, Builder eligibility logic, native fixture acquisition and custom test frameworks.
