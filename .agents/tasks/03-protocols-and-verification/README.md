# Batch 03 — Protocols and verification

## Objective and context

Prepare statically composed public WebSocket protocols and reusable development tools for real Workshop components. This plan requires execution approval.

Baseline `620de3ae794498731c6ac7524a63a0534ad00f14`. [Batch 02 results](../02-connectivity-and-numerics/RESULT.md) and [review](../02-connectivity-and-numerics/REVIEW.md) establish the starting contracts, 36 component cases, six Live cases and four local workloads. Preserve the guarantees behind those cases. The catalog contains 15 profiles and 272 WebSocket variants, all without native verification.

## References

[Roadmap](../ROADMAP.md) §§3–7, [platform](../../design/platform/repository-structure.md) §§3–5, 7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5 and [SDK implementation](../../design/workshop/sdk/IMPLEMENTATION.md) §§1–2, 7–8. Use each assignment's additional references only where applicable.

## Skills

`tasks` for planning only.

## Tasks and parallel execution

All roadmap prerequisites below are complete. All five assignments can start concurrently in isolated worktrees.

| Task | Inputs | Primary ownership |
|---|---|---|
| [B04 Subscription and classification](01-subscriptions.md) | B01, B03 | Connectivity subscription policies and classifiers |
| [B05 Heartbeat and liveness](02-heartbeats.md) | B01, B03 | Connectivity heartbeat policies and connection state |
| [B07 Metadata and configuration](03-metadata.md) | A02, B01 | SDK development declarations and concrete configuration bindings |
| [B09 Conformance](04-conformance.md) | A02, B01 | Shared suites, compile cases and correctness evidence |
| [B10 Benchmarking](05-benchmarking.md) | A02, B01 | Shared primitives, workloads and measurement evidence |

## Coordination and constraints

- One integrator owns SDK exports, shared catalog edits, workspace and Live manifests, dependency versions/features, lockfile, shared migration sequencing and combined Live tests. Owners supply family modules, package dependencies and isolated cases. Coordinate edits to existing components by file. Recheck resolved graphs after merging.
- B04/B05 agree early on typed endpoint requirements and how one frame inspection exposes identity and heartbeat information. Each tests independently against B01. Only joint composition waits for both. Reconcile [A04 public evidence](../01-stage-a-foundation/04-exchange-research-results.md) and [B03 exclusions](../../../workshop/components/connectivity/exchanges/README.md) with dated official documentation and pinned schemas. Map each applicable variant to a tested policy or explicit sourced gap. Keep documented candidates, experimental selections and native support distinct. Require native availability and subscription acceptance evidence for support. Never parse descriptive prose at runtime.
- B07 coordinates stable identities with contract owners. B09/B10 start with Batch 02 fixtures and agree on revision, configuration and fixture references. Protocol owners supply deterministic cases immediately. Bind their cases and declarations when interfaces settle. Comparative results require matching correctness evidence. Neither runner depends on the other.
- B09/B10 reuse Forge's PostgreSQL migration and test safeguards. Their design schemas are absent at baseline. Keep schema changes separate, test exclusively on verified `marketforge_test` and report unavailable checks. Store immutable candidate references pending B08. Registry foreign keys and promotion require B08.
- Keep reusable execution under `workshop/components/`, canonical finance in Shared and static composition in Live. Preserve independent instance and runtime selection. No legacy code, compulsory scheduler, global selector or per-message discovery.

## Combined acceptance criteria

- [ ] Run isolated and joint Live cases on deterministic local peers. Interleave acknowledgments, JSON or SBE data, application heartbeats and transport Ping/Pong on dedicated and multiplexed connections. Verify ordered identity, independent deadlines, backpressure and uncertain sends. Reject incompatible profiles before I/O.
- [ ] Carry a real resolved configuration through requirement-level verification and a bounded workload. Link compatible results, reject stale evidence and verify independent database round trips. Keep tooling outside Live.
- [ ] Rerun Batch 02 regressions, external SDK consumption, minimal startup, feature combinations, formatting, lint, documentation and affected historical tests. Inspect normal/build trees and representative optimized code for claimed specialization. Document reproducible commands, limitations and skipped checks.

## Out of scope

B06 capture, B08 Registry, authenticated access, live probes, Builder generation, financial decoding, recovery orchestration and subsequent roadmap tasks. Offline cases establish neither native support nor M02.
