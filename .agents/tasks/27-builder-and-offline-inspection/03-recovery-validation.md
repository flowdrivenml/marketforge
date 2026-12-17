# 03 — H08.1 Validate generated depth recovery

## Objective and dependencies

Verify a generated Binance spot instance from first acquisition through
same-socket recovery and retirement. [Generated tests](../../../workshop/builder/test_depth.py)
already compare a successful gap. The [handwritten test](../../../engine/src/live/tests/live_depth.rs)
also exercises stale, behind-gap and refused acquisition. D09, D13, C06
and the H05 session ledger are present. No new layout is required.

## References

- [Depth integrity](../../design/workshop/builder/depth-integrity-composition.md#8-generated-same-socket-recovery-validation)
  §§1–4, 7–8 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§7.8–7.12, 8.9, 10.8, 11.1–11.8, 11.10–11.14.
- [Conformance](../../design/workshop/conformance/DESIGN.md) §§7–12, 14 and
  [Live depth](../../../engine/src/live/DEPTH.md) Binding and delivery,
  Progress and limits, Generated selections.

## Skills and ownership

Use the [batch skills](README.md#skills-and-boundaries) with numerical,
differential, asynchronous lifecycle and conformance checks. Own new
recovery peer and case modules under `workshop/conformance/` and a new
Builder verification adapter and tests. Reuse [framing](../../../workshop/builder/depth_peers.py)
and [observation handling](../../../workshop/conformance/observations.py).
Keep runtime modules independent of pytest.

## Requirements

Use the `BRIDGE` settings with BTree capacity 50, snapshot 50, changes,
3000 ms acknowledgment and two publications explicitly in both plans.
Use weight 10 for replay cases and 5 for budget refusal. Reject weight
4 at resolution. Compare direct and prefix releases. Supply named results and
run or lookup semantics under §8. Exclude new recovery modes, acquisition
outside scripted loopback, reconnect, CPU profiles and production approval.

## Acceptance criteria

- [ ] Exercise every §8 row against both releases. Check one WebSocket,
  exact HTTP route and request count, Pong fences, ordered events,
  generation, ordinals, quantities, quote totals and incomplete coverage.
  Compare independently with the handwritten depth control.
- [ ] Weight 4 refuses before I/O, 5 admits just the first acquisition
  and 10 admits both. Check stale and behind-gap integrity failures
  separately from budget refusal. Negative cases cannot publish ordinal 2.
- [ ] Bound waits, close listeners, reap children and interrupt a stalled
  script. Refuse unknown cases, optimized-away assertions and unexpected
  exits. Incomplete runs or contradictory failures cannot supply a pass.
- [ ] Count peer runs for missing, fresh, subset and reused cases. Change
  either assessment, executable, effective settings or script independently.
  Reject stale inputs and demonstrate no peer on lookup. Repeat the
  existing generated depth and handwritten recovery regressions.
