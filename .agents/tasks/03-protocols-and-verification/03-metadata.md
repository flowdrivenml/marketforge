# B07 — Component metadata and configuration

## Objective and context

Make real implementation capabilities and effective configuration inspectable during development while retaining typed, independently configured production instances.

## References

[SDK design](../../design/workshop/sdk/DESIGN.md) §§5–6, 11–12, [SDK implementation](../../design/workshop/sdk/IMPLEMENTATION.md) §§4, 7–8, [components](../../design/workshop/components/DESIGN.md) §§6, 12–13 and [Registry identity model](../../design/workshop/registry/DESIGN.md) §§2–6.

## Skills

`tasks` for planning only.

## Dependencies and ownership

A02 and B01. Own SDK development conventions and declarations alongside existing components. Coordinate [identity boundaries](README.md) with B09/B10. B04/B05 can adopt the conventions without blocking initial work.

## Requirements

- Start from WebSocket and HTTP settings, numerical field bindings and catalog restrictions. Declare implementation, contract and requirement references, representations, construction constraints and conditional capabilities. Separate compiler guarantees, declarations, verified scope and measurements.
- Keep parameter types and semantic validation with components. Distinguish structural choices from initialization and operational values. Resolve defaults reproducibly outside the hot path. Keep independent limits, deadlines, field scales and policy choices independently selectable.
- Prefer typed Rust declarations. Evaluate serde, schemars and garde against actual extraction needs. Derive machine-readable output where practical, excluding secrets and private trust material. Avoid parallel schemas, reflection and mandatory tooling dependencies.

## Acceptance criteria

- [ ] Inspect representative declarations through a development consumer. Equivalent explicit and default settings resolve identically. A changed effective parameter changes configuration identity without creating a new implementation revision.
- [ ] Exercise simultaneous instances with different limits, scales and conditional properties. Reject inconsistent metadata, incompatible structural choices and invalid operational settings through authoritative validation before use. Verify actual Live behavior agrees with declared constraints.
- [ ] Check minimal SDK and production graphs. A declaration cannot confer native support or conformance. Document the identity and revision conventions consumed by B09/B10.

## Out of scope

Registry storage, discovery, promotion, Builder resolution, universal configuration managers and runtime mutation.
