# C02 — Native trade representations and decoding

## Objective and dependencies

Decode public trade frames and REST pages into selectable native representations. Start from B06, B04 and C01. Own trade modules under `workshop/components/parsing/` and coordinate numerical changes with D02.

## References

[Native decoding](../../design/live/parsing/native-decoding.md) §§0–8, [byte processing](../../design/live/parsing/architecture.md.md) §§3–6, 8, 10, [trade representations](../../design/live/normalization/canonical-representations.md) §2, [numerics](../../design/live/numerical/numerical-representation.md) §§1–6. Apply the [shared decoding requirements](README.md#decoding-requirements).

## Skills

`tasks` for planning only.

## Requirements

- Cover individual and aggregate WebSocket trades and applicable recent and historical REST responses, including distinct API envelopes. Use Bitget 1003 and Gate USDT 2 for eligible SBE. Preserve order within each frame or page, identifiers and ranges, maker/side flags, signed quantities, native units, times and missing fields. Keep group semantics intact.
- Extend [C01](../../../workshop/components/numerical/README.md) and its narrow SDK capability for exact mantissa × 10^signed-exponent inputs. Handle native widths without lossy casts, reject wire sentinels at the schema boundary and keep unsigned-scale consumers working. Share the extension with D02.

## Acceptance criteria

- [ ] Replay and independently verify all 23 captured WebSocket variants and 27 record-bearing GET variants. Test the Bitget inverse history error separately and seek a representative successful page where publicly available. Keep gaps explicit.
- [ ] Prove exact values and metadata on multi-trade frames, large IDs, aggregate ranges, scientific notation and both exponent signs including zero and extrema. Test invalid scale, inexact ticks, overflow, absent fields, invalid rows and truncation. Demonstrate independent field settings and borrowed frame reuse in an offline Live consumer.
- [ ] Run C01 regressions and shared decoding checks. No canonical trade normalization, side reinterpretation, denomination conversion or fabricated individual fills.
