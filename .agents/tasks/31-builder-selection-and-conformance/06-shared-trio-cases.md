# 06 — H05.7 Complete exact shared-trio cases

**Verified on local main.** See the [execution evidence](RESULT.md#acceptance).

## Objective and dependencies

Extend exact lookup, forced verification and missing-only completion
to the existing Bitget shared trio. C06, H01, H03.6 and H05.2–5 are on
main. The [aggregate driver](../../../engine/src/live/tests/combined/generated.rs)
already compares six scenarios to handwritten C04. Neither hybrid nor
dedicated-trio coverage applies. Start independently using the Batch 30 Ledger.

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#41-individual-shared-scenarios)
  §§2–4.1 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§6.2.1, 8.5, 11.3–11.6, 11.10–11.13.
- [Conformance](../../design/workshop/conformance/DESIGN.md) §§7–10,
  12, 14 and [subscription](../../design/live/networking/subscription-protocol.md)
  §§3–6.1.

## Skills and ownership

Use [batch skills](README.md#skills) with Rust, Python, differential,
Conformance and cancellation checks. Own `combined/generated.rs`, the
shared scenario entry, [trade cases](../../../workshop/conformance/trade_cases.py),
[trade verification](../../../workshop/builder/trade_verification.py),
the new suite, adapter and focused tests. Keep `live_trades.rs` with 03
and Ledger with 05. Preserve the common trade case fields.

## Requirements

Select `Accepted`, `Rejected`, `Malformed`, `Short`, `Exhausted` and
`CrossSymbol` from the same existing comparison. Keep aggregate mode
intact. Require a dedicated exact selector, one intended ignored test
and one completion marker after all assertions. Bind the real driver,
helper sources, assessment, profile, environment, ordered group,
expected result and actual arguments. Avoid assuming a separate Rust
file named after every layout or inheriting the two-frame default.

Use the [shared fixture](../../../workshop/builder/test_shared_trio.py)
for JSON and SBE with Decimal or fixed settings. Preserve session
freshness and cancellation. Exclude new allocations, unrelated writer
scenarios, reuse across fixtures and new verification infrastructure.

## Acceptance criteria

- [x] Compare all six outcomes to C04 on a representative release.
  Verify reverse confirmations, early suppression, index two, completed
  frames before `Incomplete`, successful short Close and atomic rejection.
  Include both wire formats and numerical families across focused cases.
- [x] Complete a partial suite in declared order. Prove only missing
  peers run and warm lookup starts none. Reject changed order, count,
  cap, deadline, foreign suite or wrong session before construction.
  Check stale driver or harness, failure veto, execution error and
  cancellation during a fill.
- [x] Reject unknown or duplicate selectors, zero matches, missing or
  extra markers, ambient selector leakage and disabled Python assertions.
  The dedicated and hybrid selectors must continue rejecting shared input.
- [x] Run focused new cases, `test_shared_trio.py`, existing hybrid and
  trio verification, `test_completion.py` trade cases and relevant
  `test_artifact.py` aggregate controls. Repeat affected selectors with
  the optimized driver. Supply C and D with the shared release and cases.
