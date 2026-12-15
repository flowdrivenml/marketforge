# Batch 10 — Market state, topologies and orders

## Objective and context

Extend static generation to Live depth, evaluate bounded execution alternatives and compose simulated order mechanisms. Original planning baseline `680f5798`. [Revision 1](AMENDMENTS.md) reviews `aa69f2ab`. Implementation requires separate authorization.

Use [Batch 08 results](../08-builder-market-state-and-observability/RESULT.md) and [review](../08-builder-market-state-and-observability/REVIEW.md) for C05 and D10 at `c8574bc3`. Use [Batch 09 results](../09-generation-analytics-and-execution/RESULT.md) and [review](../09-generation-analytics-and-execution/REVIEW.md) for C06/E03 at `a2789563` and revised G01/G02 at `ab88b3e9`. Preserve historical identities, evidence scope and native coverage gaps.

## References

[Roadmap](../ROADMAP.md) §§3–7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5, [SDK](../../design/workshop/sdk/DESIGN.md) §§2–5, 8–9, 12 and [conformance](../../design/workshop/conformance/DESIGN.md) §§3–5, 8–14 where applicable.

## Skills

`tasks` for planning and revision only.

## Tasks and ownership

Before execution, confirm integration of [Batch 09.2](../09-generation-analytics-and-execution/REMEDIATION-09.2.md) through `1dc50c14` and verification of affected dependencies (report at `2788d4b2`). Check Builder/Registry and depth for D13, trades and benchmark evidence for E07, and authenticated transport and financial contracts for G03. Refresh implementation, configuration and build identities from actual execution inputs. Match required cases to current evidence and rerun affected checks where inputs or coverage differ. Historical passes retain their original scope.

After this common prerequisite and authorization, start all three concurrently in isolated worktrees. No intra-batch dependency edges.

| Assignment | Existing inputs | Implementation ownership |
|---|---|---|
| [01 D13 Market-state specialization](01-market-state.md) | C06 including C05, D10, D11 and optional E03 | Builder, depth declarations, generated crates, minimal shared D10 boundaries and differential tests |
| [02 E07 Execution topologies](02-execution-topologies.md) | C04, C06 | Workshop execution and communication components, optional Live trade bindings and workloads |
| [03 G03 Order operations](03-order-operations.md) | Revised G01 and G02 | Workshop operation components, scoped authentication extensions, execution contracts and local peers |

## Integration boundaries

- Coordinate SDK exports, crate names, Cargo features and versions, Live targets and conformance case IDs before editing shared files. One integrator merges shared manifests and lockfile, then refreshes identities and reassesses evidence applicability on the integrated tree. D13 owns Builder edits. E07 can use existing C04/C06 without D13. G03 needs neither Builder nor Live.
- Keep reusable implementations under `workshop/components/`. Reuse Shared definitions, Workshop contracts and conformance. Add SDK capabilities only for concrete consumers. Preserve dependency-free SDK Core, historical behavior and legacy isolation.
- Use only official specification research, synthetic credentials, deterministic loopback peers and existing fixtures. No secrets access (including `.secrets/`), production endpoints, public acquisition or authenticated exchange requests. These restrictions override standing credential permissions. Keep native acceptance unverified.

## Out of scope

Real funds, production trading, G04 onward, Collector, Recorder, Bootstrap, historical initialization or backfill, deployment, F-stage, E08, H-stage and all other roadmap implementation. Leave unrelated architecture notes untouched.

## Combined acceptance criteria

- [ ] All applicable individual checks pass on the integrated tree. Run locked affected debug and release tests, SDK compilation probes, combined Workshop conformance, Builder tests, applicable formatting, static checks and documentation validation. Record actual selections, results and gaps.
- [ ] Verify offline default Live startup and inspect normal and build dependency graphs for default, individual and combined features and generated crates. Keep optional capabilities independently selectable and development tooling outside production.
- [ ] Repeat handwritten and generated trade and depth comparisons after shared inputs settle. Verify failed-case vetoes on fresh and cached builds, WS-only graphs, optimized and allocation evidence for disabled paths, and prefix validity through recovery and resets.
- [ ] Record the E07 direct baseline and decision on the same trade workload. Require completion accounting, fencing, control progress, bounded shutdown and open-loop comparisons for implemented workers. Otherwise record evidence for deferral and identify unexecuted worker checks.
- [ ] Exercise G03 separately with both transports enabled. Recheck typed wire bytes, metadata bindings, shared quotas, owner isolation, interleaved controls and unresolved per-item outcomes without replay. No order dependency enters market data.
- [ ] Record exact configurations, builds, fixtures and evidence scope. Isolate timed runs from compilation and other workloads. Use only guarded testing storage if persistence checks apply.
