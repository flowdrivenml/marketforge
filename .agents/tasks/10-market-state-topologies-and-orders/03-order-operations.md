# G03 — Order operation mechanisms

## Objective and dependencies

Compose revised [G01 connectivity](../../../workshop/components/connectivity/auth/README.md) and [G02 financial contracts](../../../workshop/components/execution/README.md) for submission, amendment and cancellation on Bybit Demo, Bybit Testnet and OKX Demo. Own reusable operation adapters, narrow SDK additions, scoped G01 routes and local conformance. Keep G01 and G02 independently usable. Apply the [shared prerequisites](README.md#tasks-and-ownership). No D13 or E07 dependency.

## References

[Execution connectivity](../../design/live/networking/execution-connectivity.md) §§1–4, [testing environments](../../design/live/execution/testing-environments.md) §§1–5, [HTTP](../../design/live/networking/http-transport.md) §§2–4 and [WebSocket](../../design/live/networking/websocket-transport.md) §§4–7, 9. [Batch restrictions](README.md#integration-boundaries) override credential and native testing guidance.

## Skills

`tasks` for planning and revision only.

## Requirements

- Record official source revisions and a support matrix by environment, account mode, product, operation, transport and batch limits. Check [Bybit orders](https://bybit-exchange.github.io/docs/v5/order/create-order), [Demo restrictions](https://bybit-exchange.github.io/docs/v5/demo), [Testnet WS Trade](https://bybit-exchange.github.io/docs/v5/websocket/trade/guideline), [OKX Demo](https://www.okx.com/docs-v5/en/#overview-demo-trading-services) and [OKX orders](https://www.okx.com/docs-v5/en/#order-book-trading-trade-post-place-order). Select REST and WS independently where supported. Exclude Bybit Demo WS Trade. Require OKX REST simulation headers.
- Extend closed G01 operations without arbitrary signed routes. Validate endpoint, credential scope and typed G02 intents. Derive exact UTF-8 JSON wire bytes solely from validated fields before quota reservation, signing or transmission. Reject duplicate fields and arbitrary JSON overrides. Preserve exact signed bytes, login, clock windows, scheduled heartbeat deadlines, Close fencing, cooldowns and redaction.
- Preserve venue-specific parameters across applicable spot, linear, inverse and option profiles. Validate revision, denomination, grids, flags, amendment semantics, omitted versus zero fields and target ID precedence. Separate client and venue order IDs from request and amendment IDs.
- Bind applicable OKX `instIdCode` mappings to environment, instrument and metadata revision. Reject missing, stale or conflicting bindings before side effects. Establish REST and WS field choices and encodings independently.
- Derive quota keys, windows and costs from documented operation and environment rules. Share REST/WS budgets where required. Distinguish instrument and option-family scopes, operation-specific limits, batch item charges and single-item batch exceptions.
- Classify operation replies deterministically and separately from subscriptions, private pushes and heartbeat traffic. Preserve G01 object-only envelopes and disjoint correlation spaces. Bound outstanding correlation by physical session owner, generation, account, environment, operation, request and item. Fence timed-out identifiers against late replies and unsafe reuse.
- Account for every submitted item independently. Missing, ambiguous or malformed replies remain unresolved without invented native codes. Preserve native codes, times and transport facts separately from acknowledgment, refusal and unresolved outcomes. Never infer execution or automatically retry, switch transports or replay after ambiguous transmission.

## Out of scope

[Batch exclusions](README.md#out-of-scope), lifecycle tracking, reconciliation, private account state management and live acceptance testing.

## Acceptance criteria

- [ ] Verify each supported operation and transport using synthetic credentials, independent wire and signature expectations and deterministic loopback peers. Reject unsupported selections, wrong environments and malformed inputs before side effects. Prove mismatched quantities or targets, duplicate fields and invalid metadata bindings cause zero reservations, signatures and sends. Check secret exclusion in errors, traces and artifacts.
- [ ] Interleave controls, pushes and operation replies across concurrent owners with identical generation and request numbers. Exercise timeout, late replies, identifier reuse and reconnects. Require no cross-completion or false readiness.
- [ ] Exercise single and applicable batch replies including mixed, empty, missing, duplicate, reordered, contradictory and stale items. Preserve [Bybit timeouts](https://bybit-exchange.github.io/docs/v5/error) including `170007` at both levels in both environments. For [OKX 51412](https://www.okx.com/docs-v5/en/#error-code-rest-api), test timeout and explicit already-triggered refusal. Require independent unambiguous context for refusal. Missing or conflicting context stays unresolved.
- [ ] Verify quota boundaries across transports, operations, instruments, option families and single versus multi-item batches. Test exhaustion, blocked writes, cancellation before and after transmission, interrupted responses, lost acknowledgments and reconnects. Assert peer request counts and no ambiguous replay. Repeat G01 feature selections, G02 probes and [combined conformance](../../../workshop/conformance/tests/execution.rs). Report local outcomes separately from native acceptance.
