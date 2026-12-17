# 01 — H04.1 Select diagnostic output placement

## Objective and dependencies

Give a caller with a slow output consumer a way to require that session
callbacks avoid waiting on stdout. Start from the existing H02.1 single
book decision and the [E07 operating decision](../10-market-state-topologies-and-orders/RESULT.md#e07-operating-decision).
This task is independent of trade layout selection.

## References

- [Static topology](../../design/workshop/builder/execution-topology.md#11-diagnostic-output-placement)
  §§1–7, 9–11.2 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§6.4–6.12, 8, 10.2–10.8, 11.4–11.8.
- [Book choice](../../design/workshop/builder/COMPATIBILITY.md) §2
  and [retirement](../../design/workshop/builder/depth-integrity-composition.md) §§6.1–6.3.

## Skills

Use the [batch skills](README.md#skills-and-boundaries) with Python,
Rust, generated integration, lifecycle and differential checks.

## Requirements

Own a placement adapter, [depth specification](../../../workshop/builder/depth.py),
depth resolution in `plan.py`, [generation](../../../workshop/builder/generate_depth.py),
source projection in `compile.py` and focused tests. Reuse
[Diagnostics](../../../workshop/builder/diagnostics.rs). Limit the new
choice to the ordinary single member of the
[prefix fixture](../../../workshop/conformance/paired_depth.py).
Expose admissible placements, costs, exclusions, decision import and fresh
construction. Follow §11 for authority and failure handling. Keep direct
callers, trades, pairs, compiler profiles and E08 projections compatible.
Exclude computational worker splits, automatic optimization and host tuning.

## Acceptance criteria

- [ ] Exercise zero and exact thread and queue budgets, a required
  nonwaiting callback, impossible constraints, ties and preferences.
  Reject stale book or placement decisions, nested pair overrides and
  unsupported shapes before building.
- [ ] Inspect emitted source and receipts. Only the isolated single adds
  writer support. Distinguish both placements on warm caches. Compare
  healthy ordered publications and terminal revocations with the inline
  single control using the same inputs.
- [ ] Adapt single-owner pipe tests and the [held receiver](../../../workshop/builder/test_depth_terminal.py)
  to cover queue refusal, closed and stalled pipes, writer exit during
  pending reads, terminal refusal, error precedence and bounded drain.
  Repeat pair, revocation and E08 construction regressions.
