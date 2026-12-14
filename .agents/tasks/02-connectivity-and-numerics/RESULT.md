# Batch 02 execution result

## Identity

- Completed B01, B02, B03 and C01 locally on 2026-12-14.
- Original baseline `f35321d558a24d7d1569d7fff6e8fa67e8df0aa9`.
- Initial composition `e4fe54a8fc4f1ffe9f1291593ea75f7ba311835f`.
- Implementation, tested and integrated revision `91cd45ccfdb9ee95591fdc0cc2aff891ae9fe358`.
- Four isolated worker branches merged into `batch02/integration`. Local `main` fast-forwarded to the same tree. No remote push or documentation publication.

## Outcomes

| Assignment | Local commits | Acceptance evidence |
|---|---|---|
| B01 | `a33db421`, `60b1b72a` | 14 cases covering fragmented and partial I/O, control progress, interrupted reads, bounded writes, TLS identity, upgrades, timeout and shutdown. Live multiplexed two ordered connections. |
| B02 | `ba7f37de` | 8 cases covering raw body bytes, headers, status, single attempts, bounded reception, reuse, TLS, cancellation and recovery. Live checked an independent response. |
| B03 | `f55a726b`, `39c06a87` | 2 corruption and 6 inventory cases over 15 profiles, 272 WebSocket variants and 70 REST definitions. Two Live cases exercised exact selection, mixed encodings and refusals. |
| C01 | `365709a0` | 6 cases comparing independent integer expectations, divisibility, signed boundaries, overflow, binary and text errors. Live mixed field representations, converted 12.35 to 247 ticks of 0.05 and rejected 12.36. |
| Composition | `e4fe54a8`, `044fb943`, `91cd45cc` | Bybit spot profile rejected invalid depth before I/O. Loopback HTTP waited for the WebSocket tick assertion before releasing quantity 1.025, decoded as 1025 units. |

## Decisions and limits

The dependency-free SDK exposes narrow contracts with associated types. Live features enable static composition tests. Default startup remains offline. Both transports use caller-owned Tokio and explicit rustls AWS-LC providers. Cleartext is limited to loopback IPs. WebSocket uses bounded read-ahead and interruptible reads. Cancelling an active send retires the socket. Hyper's low-level HTTP/1.1 driver permits one operation and at most one idle connection per client, without automatic replay, redirects or content decoding. A failed operation distinguishes local rejection from possible delivery.

[Catalog evidence](../../../workshop/components/connectivity/exchanges/README.md) distinguishes documented variants from experimental matches. Gate spot SBE remains unavailable because the guide and schema disagree. No native availability, subscription acceptance or production pipeline was tested. Numerical decoding uses checked i128 alignment with explicit scale and independent field metadata. Shared canonical types, Lab code and the archived prototype are unchanged.

## Verification

Commands ran with locked dependencies available offline. In the table, `$f` ranges over websocket, http, numerical and exchanges. `$pkgs` expands to separate `-p marketforge-<name>` arguments for those four packages, sdk and live. The startup path is `scripts/engine/testing/test_live_startup.py`.

| Command or check | Exit | Result |
|---|---:|---|
| `cargo build --locked -p marketforge-live -p marketforge-sdk --no-default-features`, external path consumer via `cargo run --offline --locked` | 0 | Both built independently. External consumer imported all contracts and checked transmission states. |
| `cargo tree --locked --offline -e normal,build` per package and Live feature set, lock comparison | 0 | Default Live and SDK have no dependencies. Isolated features exclude unrelated components, Engine and peer tooling. All 377 existing external lock entries retained, 51 added. |
| `cargo test --locked -p marketforge-$f` and `cargo test --locked -p marketforge-live --features $f --test $f` | 0 | 36 component and 5 isolated Live tests passed. |
| `cargo test --locked $pkgs --all-features --no-fail-fast` | 0 | 42 passed including the combined case, 0 failed or ignored. Includes the preceding cases. |
| `cargo test --locked -p marketforge-engine --no-default-features --tests` | 0 | 231 passed. |
| `cargo test --locked -p marketforge-engine --features historical --tests --no-fail-fast` | 0 | 1,433 passed, 10 ignored by design for recorded inputs, dashboard export and cursor measurement. |
| Same historical package with `--lib shared::` and separately `--test historical_normalize` | 0 | 143 Shared passed with 224 filtered, 165 Lab normalization passed. Counts match baseline. |
| `cargo check --locked --workspace --all-targets --all-features`, `cargo fmt --all -- --check`, `git diff --check f35321d5 HEAD` | 0 | Passed. Existing Engine warnings include unused test variable and unused helpers in minimal builds. |
| `cargo clippy --locked $pkgs --all-targets --all-features -- -D warnings`, `RUSTDOCFLAGS='-D warnings' cargo doc --locked $pkgs --all-features --no-deps` | 0 | Clean. |
| `python -m pytest -q`, `ruff check`, `ruff format --check`, `pyright --project forge` on startup path | 0 | 1 passed with a single fresh build artifact and isolated startup. Strict typing and lint clean. Existing pytest-asyncio deprecation warning. |
| `zensical build --strict` in docs, `python3 docs/check_links.py` from root | 0 | Build passed, 158 HTML pages checked. |

An early partial snapshot lacked Lab configuration fixtures. All reported workspace checks used full checkouts. Final component checks ran again after integration. The [independent review](REVIEW.md) accepted the corrections to read cancellation, timeout bounds and Gate pagination.

## Workload samples

All four `cargo bench --locked --offline -p marketforge-$f --bench <target>` runs exited 0 after correctness checks at the tested revision. Rust 1.94.1, optimized profile, Linux x86_64, shared Ryzen 9 9950X host. These single-host samples include scheduling effects and establish no performance advantage. Transport peers used cleartext loopback on a current-thread runtime.

| Target | Workload | Observations |
|---|---|---|
| websocket / loopback | One then two connections, 96-byte bursts of 16 and 256 KiB bursts of two with eight fragments | 1024, 32, 2048 and 64 messages. Total handshake µs 177, 67, 86, 64. Burst-to-payload p50/p99 µs 5.66/31.17, 47.08/258.01, 8.69/27.56, 72.82/458.61. Messages/s 2189489, 32006, 2369646, 29850. |
| http / local | Fresh then reused, 100 × 128 bytes and 20 × 256 KiB each after warmup | 240 requests, zero failures. Mean setup / first body bytes / completion µs 8.96/16.84/18.23, 12.09/25.83/108.05, 0.40/6.89/7.10, 0.58/20.65/37.21. Body timings start at readiness. Requests/s including setup 36777, 8324, 133245, 26466. |
| exchanges / inventory | 500 single-threaded complete loads, validation and destruction | 11.53 ms total. Initialization only. |
| numerical / decode | Decimal, fixed and ticks across initialization, text, scaled, malformed and overflow strata | 45 samples of 100,000 operations after independent fixture preflight and warmup. Second text samples took 2.00, 1.63 and 1.90 ms respectively. |

## Attachment

Local `CHANGES.diff` covers all 44 implementation files, excluding reports. Reverse application checked cleanly and forward application to a temporary baseline index reproduced the exact implementation tree. SHA-256 `0b6a1b35c7e687c0a85600b24fbab05bc071e4312bdd4dcddab2b2e1533a4f89`.
