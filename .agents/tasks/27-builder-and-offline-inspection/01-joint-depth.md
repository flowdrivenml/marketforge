# 01 — H01.3 and H02.3 Joint depth decisions

## Objective and dependencies

Select a feasible store and output placement when both decisions are open.
Start with [H02.1](../25-builder-and-research/01-book-choice.md) and
[H04.1](../26-builder-and-research/01-output-placement.md) on main.
The sequential interfaces require a store winner before placement.

## References

- [Compatibility](../../design/workshop/builder/COMPATIBILITY.md#4-joint-book-and-output-selection)
  §§1–2.2, 4 and [execution topology](../../design/workshop/builder/execution-topology.md) §§11–11.2.
- [Builder](../../design/workshop/builder/DESIGN.md) §§5.1–5.6, 5.8–5.11, 10.2–10.8.

## Skills and ownership

Use the [batch skills](README.md#skills-and-boundaries) with Python
boundary, evidence and generated integration checks. Own a new decision
module and focused tests in `workshop/builder/` and any required factoring
in [choice](../../../workshop/builder/choice.py) and
[placement](../../../workshop/builder/placement.py).

## Requirements

Expose a typed opt-in request, deterministic explanation, snapshot
revalidation and construction through the existing resolver and C06.
Apply §4 to a single ordinary OKX prefix fixture. Retain all option
costs, constraints and evidence. Preserve both sequential entry points.
Exclude new stores, writer support for additional stores, pair overrides,
generator changes and performance scoring.

## Acceptance criteria

- [ ] Compare BTree 400 and dense bitmap 900–1300 step 1 with the §2.1
  domain guarantee. Verify 800 and 802 slots. Exercise 799, 800 and
  802 ceilings, unresolved ties, explicit preference and restricted pairs.
- [ ] Prefer dense inline but require nonwaiting with one writer thread
  and four lines. BTree writer wins only if authorized. Refuse zero
  threads or three lines even on a warm cache. Report dense writer as
  unsupported. Reject malformed grids, duplicate pairs and invalid types.
- [ ] Reordered options preserve identity. Changed preference, losing
  evidence, nested mutation, inconsistent bindings, interrupted discovery
  or a stale import cannot silently change the winner.
- [ ] Compare admitted plans, emitted sources, assessments and healthy
  traces against explicit builds. Repeat store, placement, terminal
  refusal and paired regressions.
