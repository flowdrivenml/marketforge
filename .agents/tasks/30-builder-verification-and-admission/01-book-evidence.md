# 01 — H01.5 and H02.5 Reject inconsistent book decisions

## Objective and dependencies

Bring [book choice](../../../workshop/builder/choice.py) into line with
[joint](../../../workshop/builder/joint.py) and [trade](../../../workshop/builder/trade_choice.py)
selection. H01.4 and H02.4 already enumerate explicit ordered permissions.
The current input comparison alone misses different findings on a
repeated binding. Ready independently.

## References

[Compatibility](../../design/workshop/builder/COMPATIBILITY.md#6-consistency-across-book-alternatives)
§§1–2.2, 4–6 and [Builder](../../design/workshop/builder/DESIGN.md)
§§4.3–4.11, 5–6, 10.2.

## Skills and ownership

Use [batch skills](README.md#skills) with model and differential tests.
Own `choice.py`, `test_choice.py` and `test_pair_choice.py`.
Keep joint and trade paths as regression controls.

## Requirements

Apply §6 to singles, homogeneous pairs and ordered pairs. Reuse existing
canonical node comparison semantics and retain within-plan validation.
Check the requested specification even for the first alternative.
Keep preference, tie, eligibility and import behavior on consistent data.
No new resolver or changes to evidence sources.

## Acceptance criteria

- [ ] Inject individually valid plans with equal inputs and conflicting
  findings or capabilities for a shared binding. Reject either order,
  including an ineligible loser, before selection and on fresh import
  and warm construction. Assert no build invocation on conflict.
- [ ] Reject wrong concrete stores, swapped roles and changed inputs.
  Accept repeated identical nodes and genuinely distinct bindings.
  Compare unchanged decision snapshots and winners with baseline fixtures.
- [ ] Run both owned modules and relevant placement, joint and trade
  choice controls using local resolver fixtures.
