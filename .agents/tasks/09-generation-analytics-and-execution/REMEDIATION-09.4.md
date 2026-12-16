# Batch 09.4 corrective revision

[Approved plan](PLAN-09.4.md) against audited implementation
`dfcd9f5eb1fc40b9ebe56a9aa1ed38652ac74ae8`. Its Engine and Workshop trees
match `1950d556b3371dcdc3544048f0fa7df4c965ad20`. All eight failures
remained applicable on `a4a8aafdd5a7038dc786c81faab88b2569530e3c`.
Four isolated workers reproduced them there before correction. The
integrator combined their commits with the D13 corrections on
`batch10/integration` at `3daa4b18d19ed525e1e43d7ba367e6692f6c368a`.
No architectural amendment or widening of native support.

## Reproductions and corrections

| Finding | Observed before correction | Fix and retained controls |
|---|---|---|
| 01 | A missing toolchain in a historical scope hid a matching failure and returned experimental. | `f44c2f1e`, `e12def72`. [Registry](../../../workshop/registry/evidence.py) records malformed IDs and finishes scanning adverse cases. Builder rejects invalid proof and preserves ambiguity handling. [Rollback matrix](../../../workshop/builder/test_plan.py) checks both orders, malformed alone, registered and unregistered trades and depth, optional and required proof, UUID and digest, untouched receipts, bytes and empty fresh store. |
| 02 | Positional OKX and Bitget arguments and Gate futures levels decoded. D08 returned Update, Live emitted changes and the old OKX binary published analytics. | `1f420e99`. [Borrowed maps](../../../workshop/components/parsing/depth/src/json.rs) fence envelopes, args, bodies and named levels. Native and direct tests cover malformed tails. Integrity and Live check state, changes and publication. Generated OKX rejects the peer. Keep arrays of books, positional levels, exact decimals and binary controls. |
| 03 | The published prefix still answered for generation 1 while Close completion was held. | `d2b59c4f`. [Delivery](../../../engine/src/live/live_depth.rs) invalidates once on observation including send-side reads and on terminal drop. [Live](../../../engine/src/live/tests/combined/analytics.rs) inspects authority in the callback before flush, then stalls completion through cancellation or a D09 snapshot. B01 duplex tests block the actual reply separately. Reconnection owns a fresh generation. |
| 04 | A conflicting ETHUSD_PERP symbol passed BTCUSD_PERP projections and admission. | `7291c5b1`. [Binance](../../../workshop/components/parsing/trades/src/json.rs) checks supplied aliases and route fields including borrowed socket projection. Native, separated, fused and socket controls reject mismatches including a final REST row without callbacks or history effects. Legitimate omissions remain valid. |
| 05 | Contradictory Bybit Subscribe returned Ready. Negative and unrelated pongs returned Heartbeat. Review also reproduced authentication on mixed OKX push and login. | `c8fe933f`, `4cd42d95`. [Session and Client](../../../workshop/components/connectivity/auth/src/ws/tests.rs) fence service, status and request identity before granting readiness or consuming a ping. Mixed OKX push/control frames fail. Private, Trade, interleaved orders and anonymous positive controls remain covered. |
| 06 | After head consumption with the task budget exhausted the observer had no 403 or 429 on cancellation. | `e14af082`, `d5d33882`. [HTTP](../../../workshop/components/connectivity/http/src/lib.rs) polls the head receiver immediately after the driver. Only the bounded handoff bypasses cooperative accounting. Duplex tests check withheld bodies and completed shutdown on the consuming poll. REST enforces shared 600 s and 60 s cooldowns through exact expiry. No inference of order acceptance or retry. |
| 07 | A competing writer acquired the lock while the executor was still active after repeated cancellation and runner shutdown. | `e90c3162`. [Builder](../../../workshop/builder/artifact.py) retains the private executor future and drains repeated cancellation until worker exit. Barrier tests check independent exclusion, staging lifetime, late failure, no cancelled publication, cleanup and subsequent use. |
| 08 | Local OKX emitted a second probe after a pre-dispatch pong. Bybit JSON crossing normalization failed to expire within the test bound. | `d2b59c4f`. [Protocol](../../../engine/src/live/session.rs) marks the current receipt and counts earlier buffered messages. Stale controls cannot acknowledge a new probe. Tests cross receipt and decode deadlines, seed two queued pongs and accept a timely third response. [Production cadence peers](../../../workshop/builder/test_session_timing.py) compare one unanswered probe and timeout in handwritten and generated trade and depth applications. |

The Live tests separate the pre-flush consumer assertion from real transport
backpressure. The queued-control unit test seeds the pending count. Loopback
timing compares observable protocol outcomes without modifying deployed clocks.
No additional routing service, worker, synchronized queue or frame copy was introduced.

## Review attachments

The local Batch 09 CHANGES.diff contains two Git comparisons. Lines
1–10801 take the original `dd2acc8c04ef7ea41e374a170c72768eb80e6a3c`
to `dfcd9f5e`. The remaining lines equal REVISION.diff for 09.4.
Apply the [Batch 10](../10-market-state-topologies-and-orders/RESULT.md)
cumulative attachment between these sections. Its generated depth tests
and order implementation are prerequisites for 09.4. This split avoids
charging either batch for the other's changes. Each section was checked
forward and reverse in a temporary Git index and compared with its intended
source tree. Attachments exclude planning, reports, workflow changes,
branding, review attachments and build outputs.

## Combined verification

Linux x86_64 with Rust and Cargo 1.94.1. Cargo offline throughout. Counts
overlap. The matrix used the same locked sources for debug and release.

| Command or selection | Debug | Release |
|---|---:|---:|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features` | 419 | 419 |
| `-p marketforge-auth` with neither transport, HTTP, WebSocket, both | 3 / 16 / 26 / 38 | 3 / 16 / 26 / 38 |
| Same with orders | 10 / 30 / 40 / 55 | 10 / 30 / 40 / 55 |
| `-p marketforge-trades` native and normalize | 12 / 22 | 12 / 22 |
| `-p marketforge-live` live-trades, live-depth, live-depth-ws | 25 / 33 / 11 | 25 / 33 / 11 |
| Live live-trades,live-depth,observability,ordering | 55 | 55 |
| Live live-trades with `--test live_trades --example trade_topology` | 15 | 15 |

The workspace covered combined Workshop execution conformance, three SDK
positive and four compile-fail probes, Gate null sides, Bitget sequences,
D09 cooperative drain and the affected components. Trade-enabled suites
ignored one artifact-only driver. Builder ran that exact ignored case on
eight JSON/SBE binaries with one and two symbols and both representations.
The driver SHA-256 was
`54a9e475afb28fc82568e1483d03e40fadd5f909be2e27b10a897284fff1e929`.
The release auth check with `websocket,log/release_max_level_trace`
failed as required with E0080 at the private logging guard.

An initial concurrent Builder and Cargo run stalled two combined debug
depth executable tests. The shared target/debug/marketforge-live hard link
pointed to the live-trades-only fingerprint. Running those matrices
serially restored the requested executable and both tests passed unchanged.

- `python -m pytest -c forge/pyproject.toml workshop/{registry,builder,conformance,benchmarking} -q`
  with `-m 'not database'` passed 76 and `-m database` passed 12.
  Registry `-k 'contention or concurrent'` separately passed three,
  including both races. Used a disposable Unix-socket PostgreSQL 18
  marketforge_test database with Forge testing marker and migrations
  1–27. Rollback tests made no permanent evidence promotion.
- Existing B04 recordings passed release trades replay with normalize
  (770 trades, 29 binary, 146 text, 27 pages and one rejection) and
  depth oracle piped into verify_depth (1,434 frames, 191,152 levels,
  129 JSON, 28 REST and 25 SBE variants). Eight Bitget and twelve Gate
  RPI selections lacked authentic fixtures. Synthetic cases and native
  evidence remain distinct. No recording acquisition.
- Checked locked normal/build graphs across SDK, execution, each Live
  feature, combined Live and eight auth selections. SDK and default Live
  retain no dependencies. WS-only depth excludes HTTP and recovery.
  Market data excludes auth, orders and development tooling. Generated
  builds assert their own feature and artifact identities.
- Workspace Rustfmt, scoped all-target Clippy with all features and
  `--no-deps -- -D warnings`, three individual Live configurations,
  Rustdoc with warnings denied, Ruff lint and format and strict Pyright
  on 15 affected Python files passed. Offline startup passed one test.
  Strict Zensical and local links across 158 pages passed. Git whitespace
  checks passed. The historical Engine dependency retains its unrelated
  dead-code warning. No broad Engine lint cleanup or lint suppression.
- [Batch 10 results](../10-market-state-topologies-and-orders/RESULT.md)
  record regenerated identities, optimized controls and isolated timing.
  No real credentials, authenticated exchange requests, production access,
  deployment, native acceptance, real funds or Batch 11 work.

## Local main verification

Local main fast-forwarded from `d8f5b34fd8c4702e2f7a150ca95db6d6ab9455ce`
to `8f88fffc3ae3e81cd2c474bb940a42141f9a829e`. All 50 incoming commits
were confirmed reachable. Verification on that main revision reproduced
the combined matrix and generated identities. The final reporting commits
change task records only. The agent issued no push. During reporting,
`origin/main` advanced to `8f88fffc` at 17:32:02 UTC on 2026-12-16.
The tracking reflog records an update by push. A read-only remote lookup
confirmed that tip. The initiating actor is unknown.

After fast-forward, the serial rerun reproduced all Rust, Python, SDK,
feature, startup, documentation and replay counts above. The intentional
logging guard failed with E0080 again. Source, lock, graph, fixture,
artifact, assessment, optimized control and allocation comparisons matched.
The separate [E07 repeats](../10-market-state-topologies-and-orders/RESULT.md#e07-on-local-main)
met the original thresholds. The disposable PostgreSQL cluster was stopped.
The seven clean, inactive worker worktrees and eight merged branches including
the integration branch were removed after verification. Worker artifact
stores, original E07 binaries and run data are retained locally under
`~/.cache/marketforge/09.4-8f88fffc/`. Unrelated branches and checkouts
were left intact.
