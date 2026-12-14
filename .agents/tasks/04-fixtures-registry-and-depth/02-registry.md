# B08 — Registry and PostgreSQL integration

## Objective and dependencies

Implement development-only registration and indexed discovery in `workshop/registry/`. Consume [B07 declarations](../../../workshop/components/declarations/README.md), [B09 scopes](../../../workshop/conformance/evidence.py) and [B10 measurements](../../../workshop/benchmarking/evidence.py). Database verification requires guarded `marketforge_test` with verified testing purpose and migration privileges. No B06 or D01 dependency.

## References

[Registry](../../design/workshop/registry/DESIGN.md) §§2–13, [SDK](../../design/workshop/sdk/DESIGN.md) §§5–6, 11–12, [Conformance](../../design/workshop/conformance/DESIGN.md) §§3, 10–14 and [Benchmarking](../../design/workshop/benchmarking/DESIGN.md) §§7–10.

## Skills

`tasks` for planning only.

## Requirements

- Discover explicit built-in and user declarations. Validate exported metadata against fresh typed bindings, contract revisions, requirements, configuration constraints and construction information. Extend B07 only where real examples require structured conditions or schema information. Exclude secrets and avoid duplicate hand-maintained definitions.
- Register independently versioned implementations once across configurations. Bind immutable revisions to source, declaration digest, contracts, dependencies and applicable features. Keep configurations, instances and builds distinct. A changed configuration alone must not create another implementation revision. Handle repeat submissions, concurrent conflicts and changed provenance transactionally.
- Add `workshop_registry` through the next [Forge core migration](../../../forge/shared/database/sql/core/) (0027 if still free). Preserve 0025/0026 and their append-only rows. Add indexed, referentially constrained associations to exact results and linked samples without rewriting history or requiring prior registration to run verification. Update schema status, doctor, provisioning guards and disposable migration fixtures.
- Query candidates by family, capability, contract/version, representation, parameters, platform and execution conditions. Return machine-readable declarations, compiler facts, verification and measurements separately. Evaluate conditional applicability structurally. Unknown conditions cannot establish compatibility.
- Derive promotion eligibility per contract, requirement and applicable configuration from valid B09 outcomes. Preserve partial successes, failures and uncovered domains. Use B10 validation for scope digest, distinct build identities, workload, environment and external artifacts. Keep stale or unverifiable history readable without granting current eligibility.

## Acceptance criteria

- [ ] Discover actual numerical, WebSocket, HTTP and catalog declarations. Show multiple configurations of one implementation and conditional matches and exclusions. Reject tampered exports, invalid settings and identity collisions.
- [ ] Test fresh and populated upgrades, repeat migration, rollback, concurrent registration, immutable history, missing-schema diagnostics and independent readback on the testing database only.
- [ ] Link the Batch 03 signed scale-two C01.1 result and sample when available, or reproduce that case with the guarded runner. Reject mismatched revisions, typed settings, builds and evidence. Show partial coverage without promoting other requirements, scales or representations. Preserve unlinked historical records.

## Out of scope

Builder selection, runtime lookup or plugins, Workspace profiles, evidence generation engines and production database operations.
