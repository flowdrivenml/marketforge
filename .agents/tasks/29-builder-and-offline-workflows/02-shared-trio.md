# 02 — H03.6 Share a socket across three trade symbols

## Objective and dependencies

Offer an explicit one-socket allocation for three Bitget spot symbols.
B04, C06 and H03.5 are available. [C04](../../../engine/src/live/live_trades.rs)
supports generic binding counts. Discovery and allocation currently
exclude this combination. Start independently.

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#4-explicit-shared-trio)
  §§1–4 and [Compatibility](../../design/workshop/builder/COMPATIBILITY.md)
  §§1, 2.2, 3.
- [Builder](../../design/workshop/builder/DESIGN.md) §§6.2–6.2.2, 8, 10.2–10.8, 11.

## Skills and ownership

Use the [batch skills](README.md#skills) with Rust feature, Python,
differential and asynchronous protocol checks. Own the
[trade registry](../../../workshop/components/declarations/examples/registry/trades.rs),
trade layout and planning branches, [choice](../../../workshop/builder/trade_choice.py),
trade generation, [launcher](../../../workshop/builder/artifact.py)
and trade controls. Coordinate common planner hunks through the coordinator.

## Requirements

Implement §4 for homogeneous JSON or SBE. Derive roles, wiring, local
indices, deadlines and limits from the ordered group. Keep existing
defaults and isolation requirements. Exclude new runtime routing,
venue access, new H05 evidence and throughput claims.

## Acceptance criteria

- [x] One socket admits only explicit sharing among trio choices. Any
  isolation excludes it. Verify ties, preferences, stale alternatives,
  registry count and unsupported markets, units, duplicate symbols,
  mixed decoder types and unchanged one- and two-symbol choices.
- [x] Match direct and selected plan, source and assessment. Check one
  owner and one report. Refuse non-loopback endpoints before connecting
  through launcher and direct binary, using a local no-network guard.
- [x] Compare generated output with handwritten C04 controls for JSON
  and SBE with supported Decimal and fixed settings. Include position
  two, reversed confirmations, early traffic, exhaustion before final
  confirmation, completion at cap and Close. Reject a malformed late row
  and cross-symbol frame atomically. Repeat hybrid and dedicated controls.
