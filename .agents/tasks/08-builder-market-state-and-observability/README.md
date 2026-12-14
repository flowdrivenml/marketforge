# Batch 08 — Builder, market state and observability

## Objective and context

Plan the existing typed trade path, compose recoverable Live books, and provide optional ordering and instrumentation. Planning baseline `44d1df07`. Execution requires separate approval.

Use [Batch 07 results](../07-live-trades-integrity-and-recovery/RESULT.md) and [review](../07-live-trades-integrity-and-recovery/REVIEW.md), including the D09 scheduling correction at `3f9f5225`. Retain the original evidence scopes. Captured payloads, scripted integration and native venue verification establish different facts.

## References

[Roadmap](../ROADMAP.md) §§3–7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5, [SDK](../../design/workshop/sdk/IMPLEMENTATION.md) §§1–8 and [conformance](../../design/workshop/conformance/DESIGN.md) §§3–12 as applicable.

## Skills

`tasks` for planning only.

## Tasks and dependencies

All prerequisites are complete. Start all four assignments concurrently in isolated worktrees. No assignment depends on another Batch 08 deliverable.

| Assignment | Roadmap inputs | Independent starting point and ownership |
|---|---|---|
| [C05 Initial Builder](01-builder-plan.md) | B07, B08, B09, C04 | Accepted C04 bindings, development declarations, Registry queries and Builder tests |
| [D10 Live order books](02-live-order-books.md) | D09, B04, B05 | Dedicated Live depth composition, socket and recovery peers, book substitutions |
| [E01 Multi-stream merge](03-stream-ordering.md) | C04 | Shared merge adapters, Workshop ordering policies and typed consumer tests |
| [E06 Operational instrumentation](04-observability.md) | B10, C04 | Measurement policies, C04 instrumentation points and overhead checks |

## Integration boundaries

- Coordinate SDK exports, feature names, manifests, lockfile and test targets centrally. E06 owns changes to C04 diagnostics. D10 owns the depth path. Coordinate any common connection code and Live entry-point edits before merging. E01 consumes complete typed messages. C05 starts from pinned C04 and rechecks any changed effective settings and evidence identities at integration.
- Keep reusable implementations in `workshop/components/`, narrow contracts in SDK and handwritten composition in Live. Preserve default offline Live, dependency-free SDK Core, historical consumers and legacy isolation. Builder, Registry, conformance and benchmarking remain outside production.
- Use deterministic local peers and existing [fixture pins](../../../workshop/fixtures/ROUTES.md). Keep missing native coverage explicit. Use only verified testing storage for persistence checks. Isolate measurement windows from compilation and competing workloads.

## Out of scope

Historical initialization, trade backfill, Recorder, Bootstrap, ownership handover, all F-stage work, remote deployment and subsequent roadmap tasks. No changes to those designs or future lifecycle contracts. Exclude generation, compilation orchestration, Builder book specialization, global optimization and end-to-end comparative evaluation.

## Combined acceptance criteria

- [ ] Verify each selection independently and together. Recheck default startup, normal/build dependency graphs, affected SDK probes, historical regressions, component guidance and links.
- [ ] Compare the C05 plan with the integrated handwritten C04 bindings. Exercise optional E01 and E06 consumers on the same deterministic inputs and compare financial outputs under equivalent policies. Neither is required by C04 or D10.
- [ ] After the relevant pairs land, feed complete D10 outputs to E01 and observe D10 recovery with E06. Confirm invalidation, ordering, coverage and publication decisions remain intact. Record exact revisions, settings, evidence gaps and measurement uncertainty.
