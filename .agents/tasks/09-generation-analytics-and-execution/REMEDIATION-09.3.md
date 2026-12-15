# Batch 09.3 targeted corrections

Baseline `b8de508d` and starting HEAD `520dca43` differed only in Batch 10 planning. The tested implementation ends at `dfcd9f5e`. [09.2 evidence](REMEDIATION-09.2.md) retains its original scope.

## Reproduction and corrections

- **G01 · `9fb23401`**. The [standalone regression](../../../workshop/components/connectivity/auth/src/ws/tests.rs) failed to compile with E0599 because Session exposed neither a ping transition nor the next wake-up. Cancelling a subscription after the peer saw only its preflight ping reported `Uncertain`. Session and Client now share the scheduled transition. Only the requested write changes the subscription transmission result. Tests cover three cycles on each private protocol, missed deadlines, unsolicited and stale pongs, Close revocation and cancellation with zero subscription requests and `NotSent`.
- **C02/C03/C04 · `4c7f6556`**. [Six positional shapes](../../../workshop/components/parsing/trades/tests/normalize.rs) passed all three direct paths before correction. These included Gate spot and REST, Binance, Bybit and OKX REST rows and Bitget arguments. [Live](../../../engine/src/live/tests/live_trades.rs) already rejected the Gate and Bitget probes. All projections now enforce object boundaries through borrowed map visitors. Nine negative cases check JSON errors before normalization. Legal arrays and the REST failure classification for null data remain intact.
- **B08 · `dfcd9f5e`**. The [two-connection regression](../../../workshop/registry/test_registry.py) committed a result and competing registration together immediately before the result read. Association succeeded despite no snapshot containing both the result and a unique candidate. Reading immutable evidence first now detects ambiguity, leaving the result intact and unlinked. Both assessment and association interleavings passed.

## Local verification

Final commands exited zero. Counts overlap across selections.

- `cargo test --locked --all-features` for marketforge-auth, marketforge-trades, marketforge-live, marketforge-admission and marketforge-conformance passed 142 tests in each of debug and release. Each ignored one artifact-dependent driver. [Builder](../../../workshop/builder/test_artifact.py) explicitly ran it for eight generated configurations.
- Standalone auth without transport, HTTP only and WebSocket only passed 3, 15 and 23 tests. Native trades passed 11. Live trade loopback passed 11 with the same driver ignored. Default Live and SDK normal/build graphs remained empty of dependencies. Offline startup passed.
- [Release replay](../../../workshop/components/parsing/trades/examples/replay.rs) with normalization verified 770 trades from 146 JSON messages, 29 binary messages and 27 REST pages plus one expected rejection. Fixture-backed Live trade and borrowing tests passed. No new native coverage or performance claim.
- `python -m pytest -c forge/pyproject.toml workshop/registry workshop/builder workshop/conformance workshop/benchmarking -q` passed 54 tests. Both concurrency cases also passed separately. Forge guarded a disposable Unix-socket `marketforge_test` cluster with migrations 1–27. The cluster was stopped and removed.
- Rustfmt, selected all-target Clippy and Rustdoc with warnings denied, Forge-configured Ruff lint, changed Python file formatting, strict Pyright, internal links and Git whitespace checks passed. Historical Engine dependency dead-code warnings remain. Broader Ruff defaults reported pre-existing formatting and mutable-default diagnostics outside the edits.

All exchange interactions were simulated locally with synthetic credentials or replayed from existing captures. No Batch 10 implementation.
