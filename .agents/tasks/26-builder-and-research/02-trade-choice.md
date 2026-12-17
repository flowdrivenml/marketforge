# 02 — H02.2 and H03.4 Select authorized trade layouts

## Objective and dependencies

Choose a concrete connection allocation from caller-permitted layouts.
[H03.2](../22-builder-hybrid-trades/RESULT.md) and [H01 admission](../../../workshop/builder/compatibility.py)
already support the individual plans. No dependency on 01 or 03.

## References

- [Trade choice](../../design/workshop/builder/COMPATIBILITY.md#3-choosing-a-trade-allocation)
  §§1, 2.2, 3 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§5, 6.2–6.3, 10.2–10.8.
- [Connection dispatch](../../design/workshop/builder/dispatch-specialization.md) §§1–1.4.

## Skills

Use the [batch skills](README.md#skills-and-boundaries) with Python
boundary, adapter integration and differential cases.

## Requirements

Own a new trade choice module and its tests under `workshop/builder/`.
Use [Trades.groups and resolve](../../../workshop/builder/plan.py)
unchanged. Reuse [book decision](../../../workshop/builder/choice.py)
semantics for stable comparison, hard requirements, explicit preference,
snapshot and fresh construction. Report actual membership, isolation,
per-socket allowances, costs and scoped refusals. Keep the concrete
winner usable through existing C05 and C06 calls. Exclude new dispatch
code, implicit repartitioning, speed rankings and venue limit inference.

## Acceptance criteria

- [ ] Two symbols with one socket allowed admit only sharing. Requiring
  isolation then admits neither. With two sockets allowed, distinguish
  pin, tie and preference. For three symbols exercise all singleton
  positions, unsatisfiable simultaneous isolation and a restricted domain.
- [ ] Reject invalid indices including booleans, duplicate options,
  incompatible arities, repeated subscriptions and mixed representations.
  Check mandatory proof, permutation invariance, changed losers, nested
  mutations, stale imports and inconsistent exports.
- [ ] Compare selected and explicit plans, owner mappings, emitted source,
  assessments and cache reuse on Bitget JSON and SBE. Demonstrate different
  allowance semantics with the existing [dedicated controls](../../../engine/src/live/tests/combined/dedicated.rs).
  Preserve ordinary pinned selection and the [hybrid regressions](../../../workshop/builder/test_artifact.py).
