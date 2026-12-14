# E01 — Multi-stream merge and ordering

## Objective and dependencies

Compose independent current [C04 streams](../../../engine/src/live/README.md) with selectable Workshop ordering policies. Start with complete typed messages and scripted source progress. Use [E02 decision coordinates](../../../workshop/sdk/src/causal.rs) to check causality. No D10 dependency.

## References

[Merge and convert](../../design/live/analytics/merge-convert.md) §§1–2, 4–6, [Shared adaptation](../../design/workshop/components/IMPLEMENTATION.md) §§3–5, [Shared head selection](../../../engine/src/shared/merge/kway.rs), [key ordering](../../../engine/src/shared/merge/ordering.rs) and [Shared tests](../../../engine/tests/shared/merge/main.rs).

## Skills

`tasks` for planning only.

## Requirements

- Reuse Shared K-way selection where all active heads are required. Isolate reusable code from Engine as necessary, preserving historical APIs, rank ordering and error timing. Check timestamp range and precision when adapting Live nanoseconds to Shared keys.
- Select timestamp basis, stable tie-breaking, source validation, head selection, buffering, bounded waiting, watermark and late-event behavior independently where compatible. Provide direct delivery without global ordering. Specify which guarantees each combination can establish.
- Distinguish pending, inactive, resumed and exhausted sources. Define monotonic watermark advancement, idle transitions, deadline ties, late arrivals, capacity exhaustion and final draining. Bound retained backing storage. Preserve whole frames, source identity, generation, ordinals and per-source order. Never reorder individual depth mutations.
- Preserve original information availability independently of event order and release time. Keep adapters thread-agnostic. No mandatory queue, synchronization, runtime or universal payload.

## Acceptance criteria

- [ ] Differentially check equivalent strict merges against Shared and independent expected sequences. Run `shared_merge` and affected historical merge tests. Cover empty inputs, equal timestamps, regressions, overflow and reproducible ties.
- [ ] Drive controlled clocks through silence, reactivation behind a watermark, late and rejected messages, bounded waiting, backpressure and exhaustion. Verify atomic delivery or explicit failure without silent loss or overstated chronology.
- [ ] Exercise multiple typed C04 sources and a complete depth batch. Show with E02 that later knowledge cannot revise an earlier decision. Measure bounded selection and delivery under equivalent guarantees.

## Out of scope

Historical source acquisition, new conversion logic and communication or execution infrastructure. Apply [batch exclusions](README.md#out-of-scope).
