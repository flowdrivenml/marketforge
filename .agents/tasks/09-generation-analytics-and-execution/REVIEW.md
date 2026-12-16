# Batch 09 independent review

Baseline `dd2acc8c04ef7ea41e374a170c72768eb80e6a3c`. Reviewers inspected isolated checkouts against the four approved assignments and additional execution constraints. The [result](RESULT.md) records combined verification and exact evidence scope.

## G02 · execution contracts

Initial review at `b83367e3` required three corrections. The reviewer rechecked `10398e6c` with 11 contract tests, three SDK suites and independent Rust probes. All three are resolved.

- **G02-R1** · [Reply validation](../../../workshop/components/execution/src/account.rs) accepted an indeterminate [OKX 50004](https://www.okx.com/docs-v5/en/#error-code-rest-api) timeout as rejection. Venue-specific tests now check both [Bybit](https://bybit-exchange.github.io/docs/v5/error) and OKX timeout classifications, success codes and conflicting outer responses.
- **G02-R2** · [Binding](../../../workshop/components/execution/src/lib.rs) accepted a linear contract with ETH quote and settlement. It now checks the selected stablecoin pairs. The product matrix covers invalid currency pairs and valid USD quotes with supported OKX stablecoin settlement.
- **G02-R3** · The [SDK reply](../../../workshop/sdk/src/execution.rs) lost native [OKX batch timing](https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-place-multiple-orders). The mixed batch preserves separate optional item milliseconds and gateway microseconds. The reviewer checked reversed gateway timestamps and retention of distinct item times.

## E03 · book analytics

Acceptable at `2ebc7ab3`. Seven financial cases, a compile-fail test and three Live depth cases passed independently. A separate borrow-checker probe rejected mutation under a live index handle with E0502. Review covered quote-denominated inverse contracts, coverage, checked arithmetic, publication lifetime and equivalent work in all 48 workload cells. The publisher supplies monotonic commit ordinals and synchronous invalidation. The coordinator measured the workloads separately.

## C06 · static generation

Review at `4a4453eb` required two corrections. The reviewer rechecked worker revision `d3dbc433`, merged at `a2789563`, matched all eight current case records against sources, executable hashes and tool identities, and reran the dedicated JSON differential case with both output failures. Both findings are resolved.

- **C06-R1** · [Build identity](../../../workshop/builder/compile.py) included system ld while the ELF used bundled LLD. Pin tool lookup and fingerprint the actual linker, shim and native tools. The revised test changes a tool digest and requires a cache miss. ELF inspection identified LLD 21.1.8.
- **C06-R2** · [Emission](../../../workshop/builder/generate.py) could block the socket owner and report backpressure after a partial stdout write. Complete owned diagnostics now enter a bounded channel through nonblocking admission. The [writer](../../../workshop/builder/diagnostics.rs) reports I/O failure separately. Regressions cover closed and saturated pipes. Accepted output can still be lost on sink failure or drain timeout.

## G01 · authenticated connectivity and combined consumer

Review at `18380e06` covered the four feature selections and [joint development tests](../../../workshop/conformance/tests/execution.rs). The reviewer ran 22 authentication and two combined cases. Both corrections were accepted at `a82d8a16` on code and verification evidence.

- **G01-R1 · blocking** · A release logging override could enable Tungstenite frame traces despite the default logging ceiling. The [production guard](../../../workshop/components/connectivity/auth/src/ws/mod.rs) rejects that feature combination. The negative release probe failed with E0080 at the intended assertion.
- **G01-R2** · [REST cooldowns](../../../workshop/components/connectivity/auth/src/rest.rs) were applied after body completion. The new oversized 403/429 regression failed before correction. Both holds start in the existing B02 status callback and survive body failure. The regression checks beyond ordinary request spacing. All 23 release cases passed.

## Additional findings and re-review

Reviewed HEAD `0ecaef1eddf6026cb8d6a5ec1a67303395c0963c` differs from previous implementation `a27895633626ccfdb30bf2176bf01150a69e85cd` only by these reports. All four findings were confirmed. Two independent reviewers evaluated isolated, uncommitted changes against that HEAD. The committed patches matched their reviewed copies byte-for-byte. The combined revision is `ab88b3e9cdc8de429aaaa4022303d5f0d3a5a4ed`.

| Finding | Defect, correction and evidence |
|---|---|
| G01-R3 · RESOLVED | [Session classification](../../../workshop/components/connectivity/auth/src/ws/mod.rs) discarded unrecognized selectors, allowing an account confirmation limited to BTC to satisfy an unrestricted request. Compare the entire acknowledgment argument with the same typed argument used for subscription. [Regressions](../../../workshop/components/connectivity/auth/src/ws/tests.rs) cover all four channels, additional and duplicate fields, null selectors, mismatched instrument scope, retired generations and private metadata. An intermediate strict parser rejected a valid metadata case. The revised parser accepts nullable instrument metadata and escaped field names on pushes while keeping acknowledgment checks strict. |
| G01-R4 · RESOLVED | [POST admission](../../../workshop/components/connectivity/auth/src/rest.rs) skipped invalid bytes in ignored strings. An invalid nested value reached a local peer. Validate size, UTF-8 and JSON syntax before quota, signing or transport. [Tests](../../../workshop/components/connectivity/auth/src/rest_tests.rs) verify no request number or quota is consumed and independently verify the signature over the original Unicode, whitespace and number spelling. |
| G02-R4 · RESOLVED | [Reply validation](../../../workshop/components/execution/src/account.rs) accepted definitive results for [Bybit backend timeout 170007](https://bybit-exchange.github.io/docs/v5/error). Demo and Testnet each accepted a rejected timeout item and both definitive outcomes under a timeout envelope. The validator now requires unresolved items for timeout envelopes and rejects timeout codes on explicit refusals. The [audited sets](../../../workshop/components/execution/README.md#interpreting-observations) retain the previous Bybit timeouts. [OKX errors](https://www.okx.com/docs-v5/en/#error-code-rest-api) explicitly identify 50004 and 51149 as indeterminate. Request timeout 51054 is treated conservatively. Ambiguous cancellation code 51412 still needs independent context. |
| G02-R5 · RESOLVED | [Batch cases](../../../workshop/components/execution/tests/contract.rs) exposed five contradictions. [OKX summary codes](https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-place-multiple-orders) now reject refusals under success, acknowledgments under failure and uniformly definitive outcomes under partial success. Unresolved items do not count as either fact. Empty lists supply no item facts. Bybit retains its separate batch semantics. |

The reviewers accepted G01 patch `8c83e3a4` and G02 patch `78c7023e` (SHA-256 prefixes of full-index Git diffs). They independently ran 16 WebSocket, 15 HTTP and 27 combined authentication cases, 15 execution cases in each profile and the execution SDK compile probes. No additional required corrections remain.

## Outcome

**ACCEPTABLE** within the [task constraints](README.md#integration-boundaries). No unresolved blocking or required corrections. Evidence covers synthetic inputs, deterministic peers, existing fixtures, local builds and guarded storage. No native execution acceptance was tested. Final verification and measurement scope appear in [RESULT.md](RESULT.md).

## 09.4 independent review

Three read-only reviewers inspected the [approved corrections](PLAN-09.4.md)
and their Batch 10 consumers. All follow-ups were reviewed again before
local integration. The integrator owns execution of the [verification matrix](REMEDIATION-09.4.md).

- **01, 02, 07 and D13**. No remaining source defect identified. Requested
  stronger cached artifact checks and a positive fractional contract
  control after valuation preflight. Addressed in `e12def72`, `a2d9466b`
  and exact scale assertions in `3b61152a`.
- **03, 04, 08 and E07**. The first Close barrier was after the automatic
  flush. A queued pong case was missing. The reviewer rechecked
  `d2b59c4f` at `3daa4b18` for pre-flush invalidation, idempotent
  cancellation, pending snapshot retirement and two stale replies followed
  by a timely response. Queue accounting is tested separately from B01
  transport buffering.
- **05, 06 and G03**. Mixed OKX push and control frames could advance
  authentication or readiness. The withheld-body case alone could not
  establish driver termination. The reviewer accepted `4cd42d95` and
  `d5d33882` after inspecting Session, Client and shutdown assertions.

No remaining required correction identified. Review does not establish
exchange acceptance or authorize experimental artifact promotion.
