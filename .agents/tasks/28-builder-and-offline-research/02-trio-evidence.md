# 02 — H05.3 Verify individual trade trio scenarios

## Objective and dependencies

Let a caller verify and later query expiry or rejection for a particular
owner without rerunning the whole matrix. H01, C06, H03.5 and the H05.2
[hybrid adapter](../../../workshop/builder/hybrid_verification.py) are
available. The trio driver currently runs all cases together.

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#31-evidence-for-individual-trio-scenarios)
  §§1.1–1.4, 2–3.1 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§6.2–6.2.2, 10.2–10.8, 11.1–11.8, 11.10–11.14.
- [Conformance](../../design/workshop/conformance/DESIGN.md) §§7–12, 14.

## Skills and ownership

Use the [batch skills](README.md#skills) with Rust, Python, differential,
conformance and lifecycle checks. Own the Live [generated tests](../../../engine/src/live/tests/combined/generated.rs)
and [trio comparator](../../../engine/src/live/tests/combined/trio.rs),
trade driver helpers, trio Conformance cases, Builder adapter and focused tests.

## Requirements

Add exact run and lookup for concrete trio plans, release and Thin LTO.
Reuse existing driver resolution and ledger semantics. Share the actual
scenario execution between aggregate and single-case controls. Keep the
hybrid API and aggregate drivers available. No generated runtime switches,
new allocations, database persistence or promotion.

## Acceptance criteria

- [ ] Select every §3.1 case independently against three C04 controls
  with the applicable encodings and bindings. Confirm the same 38
  scenarios as the aggregate matrix. Check actual limits, logical
  errors, local indices, exact traces, summaries and bounded cleanup.
- [ ] Refuse foreign plans, unsupported writer combinations, empty,
  duplicate or unknown cases. Reject filter misses, mismatched completion,
  changed binaries, timeouts and incomplete output as evidence of success.
- [ ] Count invocations for cold lookup, fresh subsets, overlapping requests
  and exact reuse. Only explicit execution starts peers. Vary assessment,
  binary, profile, driver, harness and invocation separately. Verify
  interruption and contradictory observations cannot yield a reused pass.
- [ ] Compare direct and selected trio plans. Repeat previous allocations,
  exact hybrid and integrity cases and explicitly run both Rust driver
  profiles through matched fixtures.
