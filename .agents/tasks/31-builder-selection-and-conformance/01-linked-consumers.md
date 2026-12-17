# 01 — H01.6 Check linked depth consumers

**Verified on local main.** See the [execution evidence](RESULT.md#acceptance).

## Objective and dependencies

Expose and enforce the combined requirements of the consumers behind
one D13 callback. C05, D13, E03 and H01.5 are on main. Start independently.

## Context and references

[Plan compatibility](../../../workshop/builder/plan.py) checks stream,
catalog and store against the session. The [generator](../../../workshop/builder/generate_depth.py)
also reads best levels, optional changes and direct or prefix totals.
The current owner and wire checks alone cannot detect a session for
the same store with different analytics or instrument terms.

- [Compatibility](../../design/workshop/builder/COMPATIBILITY.md#7-linked-depth-consumers)
  §§1, 5–7 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§2.5, 3.4–3.7, 4.3–4.7, 4.10–4.11.
- [Book composition](../../design/workshop/builder/order-book-composition.md)
  §§2–5, [L2](../../design/live/market-state/order-book.md) §§5–10
  and [depth integrity](../../design/workshop/builder/depth-integrity-composition.md)
  §§6.1–6.4, 8–10.

## Skills and ownership

Use [batch skills](README.md#skills) with Python, graph mutation and
integration checks. Own [compatibility.py](../../../workshop/builder/compatibility.py),
the depth side of `_compatibility` in `plan.py` and focused consumer tests.
Leave `Trades` to 03 and output placement to 04.

## Requirements

Derive deterministic typed links from the selected uses to their actual
provider occurrence, data and revocation path, applicable conditions
and proof findings. Validate the union for each owner against the
[D13 export](../../../workshop/components/declarations/examples/registry/depth.rs)
during resolution and on report access. Check exact typed values including
units, revision, valuation, change setting, analytics capability and
reconstruction or snapshot requirements. Preserve distinctions between
invalid discovery, failed admission and unresolved optional proof.

Keep valid legacy snapshots, C06 bytes and charges unchanged on identical
inputs. Do not parse wire text, invent separate component verification
or duplicate runtime state. No new analytics or subscription format.

## Acceptance criteria

- [x] For an observation, plain book, changes-only book and combined
  direct or prefix book, show exactly the selected uses. Follow the
  committed version through invalidation. Retain incomplete coverage
  and absence of changes on recovery. Charge the store once per owner.
- [x] Cross ordinary and RPI links, then substitute an otherwise valid
  session with the same store but different terms, mode or capabilities.
  Include a boolean in place of a number. Reject before construction
  with the affected role and field, including fresh import and warm reuse.
- [x] Preserve independent owner findings, missing mandatory proof,
  optional unresolved cases, valid trade feedback and Batch 30's
  rejected-loser checks. Verify the mixed 401/400 pair and its single
  controls without duplicating writer cost.
- [x] Run focused `test_compatibility.py`, `test_depth_resolution.py`,
  `test_pair_choice.py::test_ordered_choice`, `test_revocation.py` and
  the new cases. Supply A and B with derived reports.
