# Marketforge execution composition

Design proposal · 2026-12-16 · [Repository baseline `265f9366`](https://github.com/flowdrivenml/marketforge/commit/265f93664fa796dd40b30de32dd262556ced393b)

**Make execution a family of capabilities. Ship one reference composition that users can take apart.** A user should be able to change how an order is worked without implementing a venue protocol, or replace the entire order management system (OMS) while retaining typed venue access. A market-data-only build should link no execution machinery.

## What users implement

| User objective | User owns | Marketforge can supply |
| --- | --- | --- |
| Change placement, slicing or repricing | Execution policy, parent goals, child scheduling | Validation, risk checks, transport, tracking and recovery |
| Implement proprietary routing or risk | Route selection or risk policy, declared inputs and limits | Candidate capabilities, account views, admission and venue adapters |
| Replace the OMS | Correlation, pending exposure, order state, reconciliation and recovery guarantees | Typed order operations, authentication, quotas, native evidence decoding where verified |
| Integrate another venue | Native operations, identity, units, source authority, capability evidence | Generic transports, compatible SDK contracts and conformance cases |

Users can combine these entry points. A custom OMS can reuse the local tracker. A consumer of raw connectivity assumes responsibility for any guarantees it bypasses. Label an assembly as managed only when the selected implementations satisfy the managed contracts.

## Boundaries and ownership

| Layer | Responsibility |
| --- | --- |
| Strategy / decision | Decide desired exposure or issue a direct order intent. A parent order is optional. |
| Execution policy | Choose when, where, how much and at what price to act. Consume declared observations, order views and timer events. Emit typed proposals. |
| Robot risk and admission | Evaluate limits against confirmed and reserved exposure. Authorize, refuse or explicitly defer a proposal with a deadline. Account for all strategies sharing a limit. |
| Venue connectivity | Prepare valid native actions, enforce route and quota constraints, sign exact payloads, dispatch and classify replies. Own credentials and sessions. |
| Evidence adapter | Validate private and queried records. Establish identity, ordering and coverage separately for each fact. Surface missing proof. |
| Lifecycle and account state | Track attempts, effective order terms, reports, fills and fees. Keep account observations distinct from inferred exposure. |
| Recovery | Request missing evidence, stage history, resolve disputes and publish readiness. Keep network I/O out of the state transition logic. |

Give each mutable fact one authoritative writer. The account-level risk owner coordinates reservations across orders. Each existing G04 tracker owns one order. A single thread may own both. Splitting workers requires a defined handoff and bounded capacity. Independent per-strategy checks against the same available balance can double-spend a limit.

## Minimal extension contract

Start with two concrete consumers, a direct limit policy and a user-defined repricer. Extract only the interface both require. An illustrative Rust shape is `on_event(&mut self, event, view, output)`, with concrete associated types, a borrowed read-only view and a bounded action sink. The interface is provisional.

- Supply event time, input availability and scheduled wakeups explicitly. A policy can retain private state. It cannot reach the managed sender or spend credentials through the view.
- Return local admission results to the policy, including refusal, expiry and capacity exhaustion. Do not silently drop proposals or queue them indefinitely. Recheck terms, risk, readiness and validity at dispatch after any deferral.
- Keep a user goal ID separate from child order IDs. Preserve venue-specific types where semantics differ. Unsupported instructions fail explicitly. Never silently emulate amend with cancel followed by placement.
- Keep exchange behavior in Workshop implementations and shared financial definitions in their existing owner. Add a narrow SDK capability only for a demonstrated substitution point. An internal helper does not need its own component, trait, crate or queue.

**Example.** A repricer wants 10 base units and replaces only after confirmed cancellation. Its first limit fills 3. It requests cancellation and another 2 fill before cancellation takes effect. A cancellation ACK does not free 7 units. Once terminal evidence and identified fills agree on 5 executed, at most 5 remain for a replacement, subject to fresh admission. If evidence is incomplete, retain the unresolved exposure. The policy decides whether to reprice. The tracker determines what is known.

## Managed execution invariants

1. **Before dispatch.** Bind environment, account, product, instrument revision, quantity denomination and exact terms. Validate steps and price precision. Reserve exposure and an attempt for every batch slot before any write. Reuse `ValidateIntent`, G03 preparation and G04 `Attempt` where applicable. Abort locally if any reservation fails. Release only reservations proven unused. Preserve per-item outcomes even under a successful envelope.
2. **During transmission.** Retain the attempt independently of the sending future. Bind only the actual request ID with owner, namespace and generation. A dropped future may leave no returned ID. `Transmission::NotSent` closes that attempt. `Uncertain` or a lost reply preserves the obligation to reconcile. Never replay automatically, including by switching from WebSocket to REST.
3. **After submission.** Keep transport disposition, operation reply, effective financial change and executions independently observable. A rejected amendment or cancellation can leave the original order active. A fill may precede its ACK or arrive after a terminal report. Deduplicate by scoped execution identity, preserve fee asset and sign, and quarantine contradictions. Never derive individual fills from cumulative differences.
4. **On gaps.** Fence stale callbacks. Suspend affected exposure increases on loss of required evidence, including queue overflow. Preserve permitted cancellations and recovery capacity. Reconnect and subscription readiness alone cannot clear uncertainty. Require action-specific proof and comparable source revisions. Join complete staged history with concurrent updates by execution ID. Missing open orders do not establish non-execution.
5. **On restart.** G04 is in memory. Do not claim crash recovery. A managed restart must re-establish outstanding obligations before resuming exposure increases. If proof is unavailable, stay blocked and expose the unresolved scope. Durable journaling, retention and restart guarantees remain separate design decisions.

## Builder and performance

At build time, resolve required and provided capabilities per environment, product, account mode, operation, transport, representation, evidence source and owner. Reject unsupported combinations, missing recovery requirements and conflicting writers. At runtime, check actual authorization, clock validity, session health, metadata revision, available budgets and state continuity. A valid build cannot prove current venue readiness.

Generate concrete Rust calls. Allow a fused encoder and sender when it preserves the same observable admission, cancellation and evidence semantics. No mandatory task per order, boxed future, global event bus or intermediate canonical allocation. Apply thread bounds at actual ownership transfers. Measure before adding another thread or specializing a codec.

**Current constraints matter.** The simulated REST path reserves a shared slot for one second after GET and five seconds after POST. Early attempts return `Error::Quota`. Each physical trading WebSocket owner permits one outstanding operation with a four-second deadline. These local controls affect admission and throughput. Model a busy owner explicitly. Treat pipelining as a separate protocol and correlation change.

Measure proposal-to-admission, queue residence, preparation/signing, local write completion, correlated ACK, first authoritative report, first fill and effective cancellation separately. Use monotonic local timestamps and retain venue clocks with their units. Report p50/p95/p99, sample counts, offered and admitted rates, refusals, timeouts, unresolved outcomes and allocations under steady and burst loads. Compare identical workloads and controls. Keep local replay, loopback and venue measurements separate.

## Roadmap alignment and acceptance

1. **G05.** Keep the proposed Bybit Testnet evidence work scoped to venue integration. Reuse G01–G04. The existing tracking bridge is test-only. Prove native mappings and recovery boundaries before claiming support. G06 covers OKX separately. Hyperliquid remains a separate proposal.
2. **RB01–RB04, independent of native acceptance.** Exercise direct and custom policies against deterministic replay and paper execution. Use the same policy with an injected clock and simulated outcomes. Keep robot risk in RB03. Paper operation requires no venue writes.
3. **G07 and RB05.** Preserve G07 dependencies on G05, G06 and C06. Verify generated venue composition separately from the paper robot. Demonstrate policy substitution without editing the adapter and adapter reuse without the default OMS.
4. **Conformance.** Run identical traces through modular and fused variants. Compare actions, reservations, final economic effects and unresolved evidence. Cover partial fills racing cancellation, fill before ACK, mixed batches, interrupted writes, stale generations, duplicate fees, missing history pages, quota refusal and saturation. Add negative composition tests for incompatible units, unsupported routes and missing guarantees.

**First acceptance criterion.** A third-party repricer changes only policy code and composition configuration. The same trace yields one cancellation, no premature replacement, at most five replacement units and no duplicate fill accounting. A lost placement reply leaves one unresolved attempt and generates no automatic resubmission.

## Repository references

- [SDK execution types](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/workshop/sdk/src/execution.rs) and [transmission semantics](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/workshop/sdk/src/lib.rs)
- [Authenticated operations](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/workshop/components/connectivity/auth/README.md#simulated-orders), [REST budget](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/workshop/components/connectivity/auth/src/rest.rs) and [test bridge](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/workshop/components/connectivity/auth/src/tracked.rs)
- [Local lifecycle and source agreement](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/workshop/components/execution/README.md#local-order-lifecycle) and [G04 measurement report](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/.agents/tasks/11-order-lifecycle-and-composition-benchmarks/RESULT.md)
- [Task roadmap](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/.agents/tasks/ROADMAP.md), [G05 plan](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/.agents/tasks/12-bybit-testnet-integration/README.md) and [Hyperliquid proposal](https://github.com/flowdrivenml/marketforge/blob/265f93664fa796dd40b30de32dd262556ced393b/.agents/tasks/12-bybit-testnet-integration/PROPOSED-AMENDMENT-HYPERLIQUID.md)

