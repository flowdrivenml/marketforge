# 01 — H01.2 and H02.1 Resolve and select book stores

## Objective and dependencies

Extend fixed H01.1 admission with an opt-in restricted choice for
reconstructed Depth and DepthPair. Use existing C05, D13 and D11.
Own new alternative resolution and selection modules and focused tests
under `workshop/builder/`. Preserve [resolve](../../../workshop/builder/plan.py)
and existing explicit builds. Supply the decision interface to [06](06-verification.md).

## References

- [Compatibility](../../design/workshop/builder/COMPATIBILITY.md#2-resolving-a-bounded-choice-of-book-stores)
  §§1–2.2 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§2.3–2.5, 3.9, 4.3–4.12, 5.1–5.12 and 10.2.
- [Book composition](../../design/workshop/builder/order-book-composition.md)
  §§1–7 and [paired authority](../../design/workshop/builder/depth-integrity-composition.md)
  §§6.1–6.3.

## Skills

Use the [batch skills and boundaries](README.md#skills-and-boundaries)
with Python boundary cases, differential checks and Rust adapter integration.

## Requirements

First produce the complete admissible set and scoped refusals for a
finite caller-supplied domain. Reuse typed validation and native exports.
Then apply explicit preference or unique-survivor selection. Return a
reproducible decision, including alternatives and rationale. Provide
fresh decision validation for import and construction. Keep existing
plan and generated identities for the identical concrete winner.
Exclude timing-based ranking, range inference and topology search.

## Acceptance criteria

- [ ] Exercise BTree, both vector searches and both dense traversals.
  Check single and paired cases, explicit pins, missing range guarantees,
  invalid grids, sparse capacity, changed limits and nested copies.
- [ ] Under shared admissible conditions show a 1600-slot pair fits
  while a 1604-slot pair fails at 1600. Check equality, no solution,
  ambiguity, preference order, input permutation and mandatory proof.
- [ ] Reject stale decisions and abort on inconsistent exports. Compare
  selected direct and prefix plans with explicit controls, including
  generated source, owner roles, refusal behavior and paired loopback traces.
