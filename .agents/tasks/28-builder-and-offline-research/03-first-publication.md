# 03 — H08.2 Verify initial book authority

## Objective and dependencies

Establish the first valid Binance book across confirmation and initial
replay. D09, D10, D13, C06 and H08.1 are available. Existing [recovery
peers](../../../workshop/conformance/recovery_peer.py) confirm first and
exercise a gap after publication. This task starts independently.

## References

- [Depth integrity](../../design/workshop/builder/depth-integrity-composition.md#9-authority-before-the-first-publication)
  §§1–4, 7–9 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§7.1–7.3, 7.8–7.11, 11.3–11.8, 11.10–11.14.
- [Conformance](../../design/workshop/conformance/DESIGN.md) §§7–12, 14
  and [Live depth](../../../engine/src/live/DEPTH.md) Binding and delivery,
  Progress and limits, Generated selections.

## Skills and ownership

Use the [batch skills](README.md#skills) with numerical, differential,
conformance and asynchronous lifecycle checks. Own recovery cases and
peer scripts in Workshop Conformance, the [verification adapter](../../../workshop/builder/recovery_verification.py)
and focused tests. Reuse the existing session ledger unchanged.

## Requirements

Expose independent named run and lookup for §9 using direct and prefix
releases, weight 5, acknowledgment 3000 ms and limit one. Preserve §8
defaults. Use scripted loopback only. Exclude new recovery modes,
reconnect, deployment signals, public acquisition and production claims.

## Acceptance criteria

- [ ] Fence an early bridge, prove no HTTP before confirmation and
  verify the only publication includes it. Check exact event order,
  request route, generation, ordinal, scaled quantities, quote totals,
  coverage and terminal revocation independently for each binary.
- [ ] Exercise duplicate early data, wrong acknowledgment and expiry
  without HTTP. Distinguish protocol failure from a harness timeout.
- [ ] Withhold the HTTP response through the 128-frame fence. Require
  complete replay on success. Exercise 129 frames and Close separately
  with no partial publication. Check cancellation, no extra requests,
  bounded shutdown and reaping on interrupted scripts.
- [ ] Verify missing, fresh, subset and stale coverage with peer counts.
  Changing limit, case, script, assessment or executable invalidates reuse.
  Repeat §8 and the [handwritten recovery controls](../../../engine/src/live/tests/live_depth.rs)
  including overflow, bad tail, Close and retirement.
