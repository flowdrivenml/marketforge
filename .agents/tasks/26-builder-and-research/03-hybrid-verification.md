# 03 — H05.2 Verify individual hybrid trade scenarios

## Objective and dependencies

Answer which exact checks cover a current Bitget hybrid plan. Start
from explicit C05 plans, C06 binaries and H05.1 session semantics.
Use 02 only in combined acceptance.

## References

- [Hybrid scope](../../design/workshop/builder/dispatch-specialization.md#2-hybrid-verification-scope)
  §§1.1–1.4, 2–2.2 and [paired reuse](../../design/workshop/builder/depth-integrity-composition.md) §7.
- [Builder](../../design/workshop/builder/DESIGN.md) §§6.2.1–6.2.2,
  10.2–10.8, 11.1–11.7, 11.10–11.14 and
  [Conformance](../../design/workshop/conformance/DESIGN.md) §§7–12, 14.

## Skills

Use the [batch skills](README.md#skills-and-boundaries) with Rust,
Python, conformance, lifecycle, differential and integration checks.

## Requirements

Own [hybrid Rust test controls](../../../engine/src/live/tests/combined/hybrid.rs),
their [entry point](../../../engine/src/live/tests/combined/generated.rs),
the [existing driver](../../../workshop/builder/test_artifact.py),
new trade verification modules and dedicated tests. Preserve aggregate
driver calls. Factor reusable execution and session logic into Conformance
without importing pytest at runtime. Share applicable [paired checks](../../../workshop/conformance/paired_cases.py)
without weakening scope. Builder revalidates the concrete plan, obtains
the artifact and requests explicit run or lookup. Support the synthetic
three-symbol fixture under both portable profiles. Keep wire settings,
effective overrides and unsupported cases visible. Exclude persistence,
deployment claims, specialized CPU verification and Live runtime changes.

## Acceptance criteria

- [ ] Run all eleven protocol cases individually against the handwritten
  control. Exercise all three layouts, JSON and SBE, Decimal and fixed
  bindings across the suite. Verify the second shared member's logical
  label for rejection and expiry with position 2 isolated. Exercise both
  writer failures only on their supported layout and settings.
- [ ] Count invocations for empty coverage, a subset, exact hits without
  peer execution and missing cases. Distinguish changed layout, proof,
  ceiling, binding, frame limit, timeout, profile, recipe, driver and
  executable. Confirm unchanged bytes alone never establish coverage.
- [ ] Reject foreign fixtures, stale plans, unknown or empty case requests,
  zero-test success and altered inputs during execution. Cover unexpected
  exit, interruption, contradictory rerun, optimized Python and historical
  reports. Preserve C06 receipts and repeat existing aggregate, dedicated,
  single, paired verification and CPU controls.
