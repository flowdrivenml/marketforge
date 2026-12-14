# D02 — Native depth decoding and normalization

## Objective and dependencies

Decode public book frames and REST snapshots and normalize to compatible [D01 batches](../../../workshop/components/depth/README.md). Own depth parsing and statically selected transformations. Start from D01, B06, B04 and C01. Integrate C02's signed exponent capability when available.

## References

[Native decoding](../../design/live/parsing/native-decoding.md) §§0–8, [depth normalization](../../design/live/normalization/depth-normalization.md) §§1–8, [quantity semantics](../../design/live/normalization/trade-normalization.md) §§3–4, [depth representations](../../design/live/normalization/canonical-representations.md) §3 and [shared decoding requirements](README.md#decoding-requirements).

## Skills

`tasks` for planning only.

## Requirements

- Map each feed to snapshot, bounded observation, absolute or relative semantics from specifications. Include partial images, ordinary and RPI streams, eligible Bitget 1001/1002 and Gate USDT 3/4/5. Distinguish depth-one book images from standalone BBO feeds. Investigate missing Gate RPI order-book and Bitget RPI book captures.
- Preserve sequences and sentinels, native timestamp units, checksum inputs including original formatting, counts, side ordering and authoritative coverage. Use flat ordering when splitting sides loses meaning. Keep message-wide data once. Normalize times with checked arithmetic.
- Support native denomination and operation passthrough. Select price, amount, optional counts and applicable conversions independently. Bind validated instrument revisions, multiplier, price and exactness policy for base, quote or contract conversion. Reject missing inputs. Any required absolute/relative conversion needs explicit known prior state. Avoid hidden books and dependencies on C03 or D03–D05.

## Acceptance criteria

- [ ] Independently verify snapshots, bounded images and update sequences, including empty sides, deletion versus zero delta, interleaved rows, counts and contract units. Prove native and normalized outputs agree on promised fields. Check separated and applicable fused paths.
- [ ] Exercise incorrect stream, scale, sequence fields, invalid late levels, unknown baseline, overflow and insufficient coverage. Publish no partial failed batch. Demonstrate static Live consumption without storage and run shared decoding checks.
- [ ] Preserve reconstruction inputs without implementing sequence enforcement, checksum verification, recovery, synchronized books or standalone BBO processing.
