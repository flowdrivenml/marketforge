# 06 — L01.1 Evaluate a target profile offline

## Objective and dependencies

Detect incompatible target declarations and missing host facts before
adding transport. The Forge CLI and [configuration root](../../../forge/shared/paths.py)
exist. No deployment command or probe is required for this standalone
service. Start independently.

## References

- [Deployment implementation](../../design/deployment/remote-deployment-implementation.md#11-offline-target-requirements-and-supplied-facts)
  §§1–2, 5 and [Deployment](../../design/deployment/remote-deployment.md)
  Ownership, Target profile and build.
- [Target capabilities](../../design/deployment/target-capabilities.md)
  §§3–8, [compiler tuning](../../design/workshop/builder/compiler-tuning.md)
  §§1–2 and [Storage](../../design/workspace/STORAGE.md) §§3–6.

## Skills and ownership

Use the [batch skills](README.md#skills) with Python model, filesystem
and isolation checks. Own a new Forge deployment service, focused unit
tests and a local usage example alongside the service.

## Requirements

Implement the §1.1 loader and deterministic comparison as separable
operations. Document the complete fixture format and typed result.
Take instance requirements and synthetic facts explicitly. Keep Forge
independent of Workshop imports, Lab and historical storage. Exclude CLI
registration, host discovery, SSH, credentials, packaging and activation.

## Acceptance criteria

- [x] Load a named temporary profile. Reject invalid names, paths,
  aliases, malformed or oversized files, links, unsupported fields and
  booleans as byte counts. No sensitive value appears in errors.
- [x] Exercise glibc 2.9 versus 2.10, wrong OS, architecture, ABI
  and triple, incomplete CPU observations, a flag missing on one CPU,
  wrong layout, unwritable storage and exact and one-byte-short space.
  Never relax a stricter artifact requirement.
- [x] Demonstrate deterministic reasons across ordering changes.
  Distinguish missing facts from known mismatches. Reevaluate changed
  observations without changing declared requirements. Run with process,
  network, database and write operations forbidden. Repeat Forge help
  and configuration-path regressions.
