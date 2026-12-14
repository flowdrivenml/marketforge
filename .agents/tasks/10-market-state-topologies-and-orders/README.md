# Batch 10 — Market state, topologies and orders

## Objective and context

Extend static generation to Live depth, evaluate bounded execution alternatives and compose simulated order mechanisms. Planning baseline `680f5798`. Execution requires separate approval.

Use [Batch 08 results](../08-builder-market-state-and-observability/RESULT.md) and [review](../08-builder-market-state-and-observability/REVIEW.md) for C05 and D10 at `c8574bc3`. Use [Batch 09 results](../09-generation-analytics-and-execution/RESULT.md) and [review](../09-generation-analytics-and-execution/REVIEW.md) for C06/E03 at `a2789563` and revised G01/G02 at `ab88b3e9`. Preserve historical identities, evidence scope and native coverage gaps.

## References

[Roadmap](../ROADMAP.md) §§3–7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5, [SDK](../../design/workshop/sdk/DESIGN.md) §§2–5, 8–9, 12 and [conformance](../../design/workshop/conformance/DESIGN.md) §§3–5, 8–14 where applicable.

## Skills

`tasks` for planning only.

## Tasks and ownership

All prerequisites are available. All three assignments can start concurrently in isolated worktrees. No intra-batch dependency edges.

| Assignment | Existing inputs | Implementation ownership |
|---|---|---|
| [01 D13 Market-state specialization](01-market-state.md) | C06 including C05, D10, D11 and optional E03 | Builder, depth declarations, generated crates and D10 differential tests |
| [02 E07 Execution topologies](02-execution-topologies.md) | C04, C06 | Workshop execution and communication components, optional Live trade bindings and workloads |
| [03 G03 Order operations](03-order-operations.md) | Revised G01 and G02 | Workshop operation components, scoped authentication extensions, execution contracts and local peers |

## Integration boundaries

- Coordinate SDK exports, crate names, Cargo features and versions, Live targets and conformance case IDs before editing shared files. One integrator merges shared manifests and lockfile, then refreshes build identities from actual inputs. D13 owns Builder edits. E07 can use existing C04/C06 without D13. G03 needs neither Builder nor Live.
- Keep reusable implementations under `workshop/components/`. Reuse Shared definitions, Workshop contracts and conformance. Add SDK capabilities only for concrete consumers. Preserve dependency-free SDK Core, historical behavior and legacy isolation.
- Use only official specification research, synthetic credentials, deterministic loopback peers and existing fixtures. No `.secrets/` access, public acquisition or authenticated exchange requests. These restrictions override standing credential permissions. Keep native acceptance unverified.

## Out of scope

Real funds, production trading, G04 onward, Collector, Recorder, Bootstrap, historical initialization or backfill, remote deployment, F-stage, E08, H-stage and all other roadmap implementation. Leave unrelated architecture notes untouched.

## Combined acceptance criteria

- [ ] All individual checks pass on the integrated tree. Run locked affected debug and release tests, SDK compilation probes, combined Workshop conformance, Builder tests, applicable formatting, static checks and documentation validation. Record actual selections, results and gaps.
- [ ] Verify offline default Live startup and inspect normal and build dependency graphs for default, individual and combined features and generated crates. Keep optional capabilities independently selectable and development tooling outside production.
- [ ] Repeat handwritten and generated trade and depth comparisons after shared inputs settle. Exercise E07 with the same trade workload and G03 separately with both transports enabled. No order dependency enters market data.
- [ ] Record exact configurations, builds, fixtures and evidence scope. Isolate timed runs from compilation and other workloads. Use only guarded testing storage if persistence checks apply.
