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

## Outcome

**ACCEPTABLE** within the [task constraints](README.md#integration-boundaries). No unresolved blocking or required corrections. Evidence covers synthetic inputs, deterministic peers, existing fixtures, local builds and guarded storage. No native execution acceptance was tested. Final verification and measurement scope appear in [RESULT.md](RESULT.md).
