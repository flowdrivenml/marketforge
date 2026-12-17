# 05 — L01.2 Derive offline target requirements from pinned recipes

## Objective and dependencies

L01.1 accepts manually populated [requirements](../../../forge/deployment/__init__.py).
H06.1–2 and C06 already record compiler settings in a
[manifest](../../../workshop/builder/artifact.py). Remove manual CPU
transcription from the Batch 29 example. Ready independently.

## References

[Deployment](../../design/deployment/remote-deployment-implementation.md#12-requirements-from-a-pinned-local-build)
§§1–2, [target capabilities](../../design/deployment/target-capabilities.md)
§§3–8 and [compiler tuning](../../design/workshop/builder/compiler-tuning.md)
§§1–2.

## Skills and ownership

Use [batch skills](README.md#skills) with parser, integrity and numerical
boundary tests. Own `forge/deployment`, its example and
[test_deployment.py](../../../forge/tests/unit/test_deployment.py).

## Requirements

Implement §1.2 with explicit size and structure bounds, strict types and
redacted errors. Validate the [recipe](../../../workshop/builder/compile.py)
shape and canonical digest. Match the [inventory](../../../forge/tui/build_inventory.py)
identity checks without importing the TUI. Share only pure logic where
useful and coordinate changes to inventory with 02. Supply the trusted [CPU contract](../../../workshop/builder/cpu.py)
from outside production Forge. Preserve existing profile parsing,
comparison outcomes and explicit artifact requirements. No artifact
discovery, executable reads, probing, shell, CLI or remote operations.

## Acceptance criteria

- [x] Map release, Thin LTO and specialized fixtures. Reject missing or
  mismatched pins, changed recipes, duplicates, malformed or oversized
  data, unknown profiles, wrong targets and contradictory CPU records.
  Check semantically invalid fixtures even with matching recomputed pins.
- [x] Require instance and ABI and space floors. Compare numeric ABI,
  exact disk equality, missing facts and one CPU missing a flag. Preserve
  stricter profile requirements and unchanged manual comparisons.
- [x] Run deployment units and executable example with synthetic facts.
  Check a real receipt at integration without making the unit suite
  dependent on Workshop, Cargo, local CPU support or a configured host.
