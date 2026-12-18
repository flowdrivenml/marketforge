# Workshop Registry

## Purpose

Registry catalogues independently versioned implementations for discovery,
verification and static composition. Running Live instances require no Registry access.

## Documentation

[Registry Design](DESIGN.md) defines the registration model and boundaries.

| Subject | Section |
|---|---|
| Purpose, implementation identity and registration unit | §§1–2 |
| Metadata, declarations and conditional properties | §§3–5 |
| Configuration discovery and registration | §§6–7 |
| Versioning, provenance and evidence association | §§8–9 |
| Discovery interface and persistence | §§10–11 |
| Production isolation and implementation strategy | §§12–13 |

## Architectural Boundaries

[SDK](../sdk/README.md) defines contracts and declarations.
[Components](../components/README.md) supply implementations.
[Conformance](../conformance/README.md) and [Benchmarking](../benchmarking/README.md)
produce evidence. [Builder](../builder/README.md) resolves compatible compositions.

The [development Registry](../../../../workshop/registry/README.md) supports typed discovery, immutable revisions and scoped evidence assessment.
[Builder](../../../../workshop/builder/README.md#requirements-and-proof) uses the typed exports and can check linked catalog evidence. Discovery alone cannot establish composition verification.
