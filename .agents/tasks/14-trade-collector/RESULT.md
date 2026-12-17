# Batch 14 — E04.1 offline result

The [independent collector](../../../engine/src/collector/README.md)
accepted 5, committed 5 and read back 5 individual BTCUSDT spot trades.
Three immutable segment directories covered inclusive positions 1–2,
3–4 and 5. Each of five physical files held one row. The first two
segments sealed on controlled idle ticks and shutdown sealed the tail.
Separate tests forced size rotation. Coverage remains unknown and
durability false. See [review](REVIEW.md) for negative controls.

## Identities

- Baseline `1576847a884539213edfa996834a8926abd1c0c3`.
- Supplied marketforge-offline-e04.patch SHA-256
  `1165ffe5dcd5a21a7de4f17714f79e6ba49af887210b33aaa15018795f4443d4`.
  Applied after check and committed as `d6caafcf0eac19d003c05e37dd8974e6faee38bc`.
- Collector implementation tree `80b1872ef993ed966ef054367599275a2d1d1f28`
  before task reports. Cargo.lock SHA-256
  `a5363b721eb4f29d7a8e6d4b48e76c1295a89ec00f09ea86488a417d5fb04f23`.
- Linux x86_64, Rust and Cargo 1.94.1. Release SHA-256 for collector
  `8a66ade5865494d2639da60f5ae20b897d1a246df926f97cbbf773f04f5aea15`
  and default Live
  `f161df1a42bd2a70a9e1511a1dae4e84f2bdfc2c9dbb1fac0e6311e55b35c9a7`.

## Verification

Frozen Cargo with cached dependencies. Counts per profile, zero ignored
in the listed Rust selections. The component suite ran before and after
adding the independent package.

| Target | Debug | Release |
| --- | ---: | ---: |
| Public HTTP example with synthetic loopback | 13 | 13 |
| All-feature Auth library and integration | 89 | 89 |
| G08 offline admission | 5 | 5 |
| Live opt-in projection | 4 | 4 |
| Collector admission and storage | 6 | 6 |
| Independent Lab readback | 3 | 3 |

The G08 Python oracle passed 10 prefixes, 14 grid, 4 minimum, 5 scope,
8 fill and 19 replay controls. C06 artifact and depth suites passed
47 cases before and after integration with the Forge environment.
Both standalone collector profiles drained exactly five rows. Default
Live printed offline startup complete. Normal and build dependency trees
for default Live, live-trades and live-depth excluded Engine, Parquet and
collector. Collector enabled Engine parquet without historical, SQLx,
HTTP, WebSocket, Auth or execution. Historical is a test dependency.
No canonical schema or historical code changed.

~~~sh
export RUSTUP_TOOLCHAIN=1.94 CARGO_NET_OFFLINE=true
bash scripts/engine/testing/check_components.sh
forge/.venv/bin/python -m pytest -q workshop/builder/test_artifact.py workshop/builder/test_depth.py
cargo run --frozen --release -p marketforge-live
cargo run --frozen --release -p marketforge-collector
cargo test --frozen -p marketforge-collector
cargo test --frozen --release -p marketforge-collector
cargo tree --frozen -p marketforge-collector -e normal,build,features
cargo fmt --all -- --check
cargo clippy --frozen -p marketforge-collector --all-targets --no-deps -- -D warnings
cargo doc --frozen -p marketforge-collector --no-deps
~~~

Scoped Clippy also passed the ordinary collector, projection test and
HTTP example. Zensical and 158-page site validation passed. Existing
Engine dead-code and pytest-asyncio loop-scope warnings remain. Git
whitespace checks cover task paths only. The unrelated local draft is
excluded. No database or venue access, performance measurement, durable
recovery, live continuity or native acceptance.
