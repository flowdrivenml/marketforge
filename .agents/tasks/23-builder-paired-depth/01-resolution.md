# 01 — Resolve an explicit ordinary and RPI pair

## Objective and dependencies

Extend [depth selection](../../../workshop/builder/depth.py) and the
[C05 planner](../../../workshop/builder/plan.py) to resolve one pair
through two existing D13 exports. Own these files and focused resolution
cases. Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Depth composition](../../design/workshop/builder/depth-integrity-composition.md#61-selection-and-identity)
  §6.1 and [Builder](../../design/workshop/builder/DESIGN.md) §§4.3–4.6,
  4.10–4.11, 6.2, 10.2–10.3 and 11.10–11.11.
- [Subscription](../../design/live/networking/subscription-protocol.md)
  §§3–6.1 and [D13 selection](../10-market-state-topologies-and-orders/D13.md#selection-and-evidence).

## Skills

Use the [batch skills](README.md#skills) with Python test design and
integration across the real Rust adapter.

## Requirements

Make pairing explicit in the plan union. Derive both owner selections
from one validated ordinary specification using the mapping in §6.1.
Revalidate nested copies before serialization. Retain the single-depth
projection including settings used by the adapter for binding identity.
Check consistent [inputs](../../../workshop/builder/inputs.py) across
both exports, including analytics dependencies when selected.

Expose each physical owner's exact feed, socket, session, event consumer
and stream identity. Reuse the resolver's capability and proof checks at
each occurrence. Attribute local errors to the owner or invalid setting.
Give [02](02-generation.md) the same mapping and input selection.

## Acceptance criteria

- [ ] Inspect both real exports for exact ordered channel ownership,
  catalog, request arguments, clocks, `OkxChain`, representation and
  reconstruction. Neither has a snapshot role. Verify wiring and generation.
- [ ] Reject invalid routes, reversed base channel, observation mode,
  inconsistent size or units, invalid grid, capacity, valuation or
  operational bounds, REST settings and unchecked nested edits. Keep
  a single ordinary or RPI selection independent of the pair.
- [ ] Reject missing, ambiguous or inconsistent exports and changed common
  inputs. Missing mandatory D13.1 blocks both occurrences. Inject a current
  failure independently on either owner and require construction refusal.
  Optional gaps retain experimental status.
- [ ] Reordered inventory preserves canonical output. Fresh imports
  round-trip. Pair versus single and changed terms have distinct identities.
  Reject stale, edited or swapped wiring. Preserve prior snapshot shapes.
