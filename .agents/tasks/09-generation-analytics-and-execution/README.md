# Batch 09 — Generation, analytics and execution

## Objective and context

Prepare the first generated trade executable (M04), optional book analytics and two independent foundations for simulated execution. Proposed assignments only. Execution requires approval.

Planning baseline `4a09cf7b`. Use the [Batch 08 result](../08-builder-market-state-and-observability/RESULT.md) and [review](../08-builder-market-state-and-observability/REVIEW.md) for accepted implementation `c8574bc3`. Preserve prior artifacts, evidence identities, experimental status and native coverage gaps.

## References

[Roadmap](../ROADMAP.md) §§3–7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5, [SDK](../../design/workshop/sdk/DESIGN.md) §§2–5, 8–9, 12 and [conformance](../../design/workshop/conformance/DESIGN.md) §§3–5, 8–14 as applicable.

## Skills

`tasks` for planning only.

## Tasks and dependencies

All prerequisites exist. Start all four assignments concurrently in isolated worktrees. No intra-batch prerequisite edges.

| Assignment | Roadmap inputs | Ownership |
|---|---|---|
| [C06 Static generation](01-static-generation.md) | C05 | Workshop Builder, generated trade crate, local build and artifact tests |
| [E03 Book analytics](02-book-analytics.md) | D01, D03 | Traversal consumers, indexes, analytical workloads and D10 consumer tests |
| [G01 Authenticated connectivity](03-authenticated-connectivity.md) | A04, B01, B02 | Environment selection, signing, time, authenticated sessions and local peers |
| [G02 Execution contracts](04-execution-contracts.md) | A02, A04 | Financial SDK capabilities, typed examples and conformance cases |

## Integration boundaries

- Coordinate SDK exports, Cargo dependencies, features, lockfile, Live test targets and evidence identities centrally. Keep reusable implementations under `workshop/components/`. Reuse Shared financial definitions without importing Engine into production. Preserve offline default Live, dependency-free SDK Core, historical consumers and legacy isolation.
- G01 owns wire bytes, authentication, session generation, request correlation and transport facts. G02 owns financial identities, intents, events and interpretation. Agree on environment, account scope, correlation and [transmission semantics](../../../workshop/sdk/src/lib.rs) up front. Use independent fixtures and typed stand-ins on each side. Neither package requires the other. Combine only in a development test.
- Use deterministic local peers, existing captures and synthetic test inputs. G01/G02 must check the official specifications linked from A04 before implementation and record applicable revisions and unresolved differences. The credential note in [connectivity §5](../../design/live/networking/execution-connectivity.md) grants no authority here. No real credentials or authenticated network requests. Native acceptance under [testing §5](../../design/live/execution/testing-environments.md) remains deferred pending separate authorization.

## Out of scope

Real-money execution, production trading, order operations and lifecycle tracking, G03 onward, Collector, Recorder, Bootstrap, historical initialization or backfill, all F-stage work, remote deployment and subsequent roadmap tasks. Leave their designs and interfaces untouched.

## Combined acceptance criteria

- [ ] Verify each selection independently and together. Recheck default startup, SDK probes, normal/build dependency graphs, affected historical tests, documentation and links. Keep development tools and unselected capabilities out of generated and handwritten production paths.
- [ ] Repeat C06 equivalence after shared integration. Exercise E03 on D10 committed outputs and revocations separately. Record exact plans, builds, fixtures and measurement conditions. Use only guarded testing storage for persistence checks and isolate timed runs.
- [ ] Feed G01 local session outcomes and scripted private payloads to a G02 test consumer. Demonstrate correlation, account and environment isolation, uncertain delivery and separate financial outcomes without sending an order. Record local evidence separately from documented capabilities and unverified native behavior.
