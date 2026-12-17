# 01 — Resolve two dedicated trade connections

## Objective and dependencies

Extend [C05](../../../workshop/builder/plan.py) so a caller can select
two physical connections while retaining one ordered logical specification
and one assessment. Reuse the [trade declaration adapter](../../../workshop/components/declarations/examples/registry/trades.rs)
and [C04 preparation](../../../engine/src/live/live_trades.rs). Apply the
[batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Builder](../../design/workshop/builder/DESIGN.md) §§2.3, 3.6,
  4.3–4.6, 4.10–4.11, [6.2.1](../../design/workshop/builder/DESIGN.md#621-resolving-a-fixed-subscription-set),
  10.2–10.3, 11.10–11.11 and [dispatch](../../design/workshop/builder/dispatch-specialization.md#1-trade-diagnostics)
  §§1–1.1.
- [Subscription](../../design/live/networking/subscription-protocol.md)
  §§3–6.1 and [parsing composition](../../design/workshop/builder/parsing-composition.md)
  §§3–4.

## Skills

Use the [batch skills](README.md#skills) with Python test design and
integration across the existing Rust exporter.

## Requirements

Own `workshop/builder/plan.py` and planner tests. Define one explicit
opt-in allocation for the diagnostic pair in dispatch §1. Reject invalid
requests before generation, including repeated logical identities,
unsupported arity, market or feed and decoder combinations outside the
current trade contract. A split must not make an invalid pair valid.

Resolve each actual connection through the existing one-symbol export.
Keep allocation metadata out of the exporter's strict input. Check one
consistent set of [build inputs](../../../workshop/builder/inputs.py)
across both discoveries. Represent the two owners, local bindings,
request groups, acknowledgment and heartbeat policies, projections and
logical destinations in deterministic order. Retain the SBE classifier
only where applicable. Give [02](02-generation.md) one authoritative
mapping usable by both validation and emission.

Preserve the distinction between an occurrence and its candidate identity.
Keep mandatory evidence, exact failure vetoes, mutation checks and fresh
import semantics for the whole plan. Diagnose which occurrence failed.
Preserve legacy role names and command semantics for existing allocations.
Document any change to snapshot compatibility. Never reinterpret a stale
snapshot as a current selection.

## Acceptance criteria

- [ ] With identical ordered settings the default exports one two-symbol
  request and the pair exports two single-symbol requests. Check actual
  native arguments, endpoints, fixed counts, clock settings, component
  roles and links. Vary symbol order, revisions, field domains and scales.
- [ ] Reordered inventory gives the same snapshot. Swapping the logical
  symbols changes the mapping and selection identity. A fresh import
  round-trips. Cross-allocation, edited and stale snapshots fail.
- [ ] Reject a duplicate with different terms, a bad second binding,
  ambiguous or missing declarations, changed inputs between exports and
  unsupported allocation requests. Missing mandatory proof or an exact
  current failure on either owner blocks construction. Missing optional
  proof alone leaves the plan experimental. Exercise this offline without
  changing the Registry assessment rules.
- [ ] Existing [trade plan cases](../../../workshop/builder/test_plan.py)
  and depth planning retain their outcomes. Resolution opens no sockets.
