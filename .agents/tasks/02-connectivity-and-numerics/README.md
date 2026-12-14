# Batch 02 — Connectivity and numerics

## Objective

Give Live independently selectable WebSocket, HTTP and exact numerical capabilities plus validated exchange definitions. This proposal covers only the four assignments below. Execution requires approval.

## Context and references

Planning baseline `9c1828322a531ac7dce4bd5bd43ed3a961a1e49e`. [Stage A](../01-stage-a-foundation/RESULT.md) delivered an empty SDK library, standalone offline Live and [A04 evidence](../01-stage-a-foundation/04-exchange-research-results.md). Shared is still an Engine module. No component framework or exchange support exists in new Live.

- [Roadmap](../ROADMAP.md) §§3–7, [platform](../../design/platform/repository-structure.md) §§3–5, 7 and [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5.
- [SDK implementation](../../design/workshop/sdk/IMPLEMENTATION.md) §§1–3, 5–7 and [component design](../../design/workshop/components/DESIGN.md) §§8–9, 12, 14–16.
- [Conformance](../../design/workshop/conformance/DESIGN.md) §§3–10, 14–15 and [benchmarking](../../design/workshop/benchmarking/DESIGN.md) §§4–8, 10–11.

## Skills

`tasks` for planning only.

## Tasks

| ID | Assignment | Completed prerequisite | Owned path under `workshop/components/` |
|---|---|---|---|
| B01 | [WebSocket transport](01-websocket.md) | A02 | `connectivity/websocket/` |
| B02 | [HTTP transport](02-http.md) | A02 | `connectivity/http/` |
| B03 | [Exchange definitions](03-exchange-definitions.md) | A04 | `connectivity/exchanges/` |
| C01 | [Numerical representations](04-numerics.md) | A02 | `numerical/` |

## Parallel execution and ownership

- All four can start concurrently in isolated branches and worktrees. A03 supplies the Live integration target for each. Only combined checks wait for the corresponding outputs. B03 can split research reconciliation by exchange under one definition owner.
- Each owner supplies its implementation, family-specific SDK modules where justified, package manifests, tests, workloads and a separate Live integration case. B03 owns declarative resources and validation. Agree on the minimal endpoint inputs with B01/B02 and share TCP/TLS settings only where semantics match.
- One integrator coordinates SDK exports, shared files, workspace membership, compatible dependency versions and features, root lockfile, Live manifest and combined wiring. Exchange small interface changes as needed. Keep vendor types local and inspect resolved feature graphs after integration.

## Shared constraints

Build independently of legacy Live. Pair each narrow SDK contract with a concrete implementation and consumer. Keep canonical financial definitions in `engine/src/shared/`. Live owns static composition. Select implementations per instance and compatible runtimes independently at composition time. Bind operational settings at initialization. Avoid global backend switches, compulsory runtimes and per-message backend selection.

## Combined acceptance criteria

- [ ] Run each Live case in isolation and together. Use a documented B03 profile with explicit local test destinations for B01 and B02. Pass known numeric payload bytes through each to C01 and check exact results. Reject incompatible inputs before I/O. No public traffic or production fallback.
- [ ] Exercise each package alone, the external SDK consumer, minimal Live startup (`scripts/engine/testing/test_live_startup.py`) and combined builds. Inspect normal/build dependencies for unwanted backends, prototype code and test tooling. Rerun affected Shared and Lab regressions.
- [ ] Map reusable cases to guarantees with independent expectations. Run bounded benchmark samples after correctness checks. Record workload, configuration, boundaries, counts and limitations. Separate setup from measured operations and keep benchmark dependencies out of production. Document supported settings, limitations and reproducible commands. Verify formatting, lint, documentation and tests on the integrated revision.

## Out of scope

B04–B10, C02 onward, exchange probes, credentials, capture, Builder and generalized runtime, registry, verification or measurement infrastructure. Loopback and configuration checks establish neither native support nor M02.
