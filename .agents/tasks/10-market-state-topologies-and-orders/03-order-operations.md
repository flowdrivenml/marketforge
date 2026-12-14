# G03 — Order operation mechanisms

## Objective and dependencies

Compose revised [G01 connectivity](../../../workshop/components/connectivity/auth/README.md) and [G02 financial contracts](../../../workshop/components/execution/README.md) for submission, amendment and cancellation. Own reusable operation adapters, narrow SDK additions, scoped G01 routes and local conformance. Keep G01 and G02 independently usable. No Batch 10 prerequisite.

## References

[Execution connectivity](../../design/live/networking/execution-connectivity.md) §§1–4, [testing environments](../../design/live/execution/testing-environments.md) §§1–5, [HTTP](../../design/live/networking/http-transport.md) §§2–4 and [WebSocket](../../design/live/networking/websocket-transport.md) §§4–7, 9. [Batch restrictions](README.md#integration-boundaries) override credential and native testing guidance.

## Skills

`tasks` for planning only.

## Requirements

- Record official source revisions and a support matrix by environment, account mode, product, operation, transport and batch limits. Check [Bybit orders](https://bybit-exchange.github.io/docs/v5/order/create-order), [Demo restrictions](https://bybit-exchange.github.io/docs/v5/demo), [Testnet WS Trade](https://bybit-exchange.github.io/docs/v5/websocket/trade/guideline), [OKX Demo](https://www.okx.com/docs-v5/en/#overview-demo-trading-services) and [OKX orders](https://www.okx.com/docs-v5/en/#order-book-trading-trade-post-place-order). Select REST and WS independently where supported. Exclude Bybit Demo WS Trade. Require OKX REST simulation headers.
- Extend closed G01 operations without arbitrary signed routes. Validate endpoint, credentials scope, intent and exact UTF-8 JSON before quota reservation, signing or transmission. Preserve original bytes, login, clock windows, heartbeat progress, shared quota scopes, cooldowns and redaction.
- Preserve venue-specific parameters across applicable spot, linear, inverse and option profiles. Validate revision, denomination, grids, flags, amendment semantics, omitted versus zero fields and target ID precedence. Separate client and venue order IDs from request and amendment IDs.
- Bound outstanding correlation by environment, account, generation, operation, request and item. Preserve native codes, times and transport facts separately from acknowledgment, refusal and unresolved outcomes. Never infer execution or automatically retry, switch transports or replay after ambiguous transmission.

## Out of scope

[Batch exclusions](README.md#out-of-scope), lifecycle tracking, reconciliation, private account state management and live acceptance testing.

## Acceptance criteria

- [ ] Verify each supported operation and transport using synthetic credentials, independent wire and signature expectations and deterministic loopback peers. Reject unsupported selections, wrong environments and malformed inputs before side effects. Check secret exclusion in errors, traces and artifacts.
- [ ] Exercise single and applicable batch replies including mixed, empty, missing, duplicate, reordered, contradictory and stale items. Preserve [Bybit timeouts](https://bybit-exchange.github.io/docs/v5/error) including `170007` at both levels in both environments. For [OKX 51412](https://www.okx.com/docs-v5/en/#error-code-rest-api), test timeout and explicit already-triggered refusal. Require independent unambiguous context for refusal. Missing or conflicting context stays unresolved.
- [ ] Test quota exhaustion, shared limits, blocked writes, cancellation before and after transmission, interrupted responses, lost acknowledgments and reconnects. Assert peer request counts and no ambiguous replay. Repeat G01 feature selections, G02 probes and [combined conformance](../../../workshop/conformance/tests/execution.rs). Report local outcomes separately from native acceptance.
