# Local development

Set up a checkout and verify the Python and Rust toolchains before using providers or the testing registry. All commands here start at the repository root unless shown in a subshell.

## Install the toolchains

On Linux or macOS, install the contributor environment and select it for the
`uv run` commands below:

```bash
./install.sh --dev --skip-market-init
export UV_PROJECT_ENVIRONMENT="$PWD/.install/dev"
```

The development installer selects testing for provisioning, migrations, and market initialization. It verifies Rustfmt and Clippy and installs pinned Zensical in `.install/docs`. The development and standard installations can coexist. Forge commands still default to production. Pass `--testing` for testing registry commands, including `mf tui --testing`.

For manual setup, use Python 3.12 or newer, uv, Neovim, and Rust/Cargo 1.89 or newer. The repository has no checked-in Rust toolchain pin or declared Cargo minimum Rust version. The repository root contains the Cargo workspace manifest and shared `Cargo.lock`. Engine remains a package with its own `engine/Cargo.toml`. Managed Engine builds target the host and reject a configured foreign target. Conversion's atomic no-replace publication implementation is Linux-only.

```bash
uv sync --project forge --locked --group dev --group lab
uv run --project forge --locked mf --version
rustc --version
cargo --version
```

uv uses the Forge project environment, normally `forge/.venv`. The `dev` group includes pytest, Ruff and Pyright. The `lab` group includes PyArrow, Polars, JupyterLab, and ipykernel. Keep `--group lab` on commands that exercise dataset inspection or its tests. Forge installs the `mf` and `marketforge` entry points from the same package. Use `uv run --project forge …` from the checkout to select that environment explicitly. Configuration and paths derive from the checkout or the global `--project-root` argument. [Python project configuration](https://github.com/flowdrivenml/marketforge/blob/main/forge/pyproject.toml) · [Cargo features and targets](https://github.com/flowdrivenml/marketforge/blob/main/engine/Cargo.toml)

## Check a small baseline

```bash
uv run --project forge --locked --group dev pytest -c forge/pyproject.toml \
  forge/tests/unit/historical/archives/test_source_regressions.py -k observed_bybit_directory_variants
cargo test --locked --manifest-path engine/Cargo.toml \
  --features historical --test historical_normalize depth_boundary::
```

The Python selection exercises three saved Bybit listing variants through an HTTP mock. The Rust selection covers depth boundary checks. Each command should report tests passing with a nonzero number selected. Neither requires provider access nor a registry. Cargo writes to the repository root’s `target/` by default and may download locked dependencies on the first build. See [Testing](testing.md) for wider selections and fixture prerequisites.

## Build the executable Forge will use

```bash
uv run --project forge --locked mf engine build normalize --dry-run
uv run --project forge --locked mf engine build normalize
uv run --project forge --locked mf engine status
```

Use `merge` or `convert` as the explicit target when that stage changes. The default managed build selects normalization. Forge builds approved release targets with the historical and monitor features and installs independent copies under `.bin/`. Cargo's own build output is separate. A direct Cargo test or build leaves Forge's installed executable as it was. `engine status` reports the installed checksum and recorded revision. Compare that revision to the code you intend to exercise, and rebuild after relevant edits. A verified checksum establishes installation integrity. Recorded revision and dirty state are limited source provenance. [Managed Engine implementation](https://github.com/flowdrivenml/marketforge/blob/main/forge/historical/engine/managed.py) · [Engine CLI](../reference/cli/engine.md)

## Local research data

The repository now stores maintained notebooks and research code in
`workspace/research/`. Updating the checkout leaves ignored and untracked
files in the original `research/` directory. Migrate local data separately.

1. In the original checkout, inventory both trees with `git status --ignored --short -uall -- research/ workspace/research/`. Include hidden files and inspect symlinks before copying. Back up the source outside the checkout.
2. Copy only local files to matching relative paths in `workspace/research/`. Stop on existing destinations or symlinked parents. Compare colliding files separately and never overwrite them.
3. Compare file counts, relative paths and SHA-256 digests with the original inventory. Verify notebook inputs and confirm that private and generated files stay out of Git. Keep the originals until verification is complete.

## Set up the testing registry when needed

Create a dedicated PostgreSQL database named `marketforge_test`. Give its intended role the privileges to own its objects and apply migrations. See [PostgreSQL setup](../getting-started/installation.md#postgresql-credentials) for connection configuration. Use a nonblank `TEST_DATABASE_KEY` or the same key in the checkout's `.secrets/postgres.env`. Forge reads that file as data. Keep the URL out of commands, reports, and Git.

```bash
uv run --project forge --locked mf database migrate --testing
uv run --project forge --locked mf database status --testing
uv run --project forge --locked mf doctor --testing
```

Migration writes to the selected database. Verify purpose `testing` and review pending migrations in the status output. Testing workflows check both the database name and the purpose marker. Some pytest fixtures require the environment variable explicitly even when a CLI would use the file. See [Testing database](testing.md#testing-database-and-artifacts) for fixture behavior. Schema setup needs no provider metadata download. Use the separate [advanced Bybit tutorial](../examples/bybit/manual-normalization.md) when you intend to populate market metadata and acquire archives.

## Verify installer changes

The installer tests use mocked package managers by default. Run them with the
Forge development environment from the checkout:

```bash
uv run --project forge --locked --group dev pytest scripts/install/tests
```

To include the PostgreSQL test, set `MARKETFORGE_INSTALL_TEST_PG_BIN` to the
directory containing `initdb`, `pg_ctl`, and `psql`. The test starts its own
temporary cluster and uses separate databases. It requires a non-root user.

## Build and preview the handbook

Zensical is pinned in `docs/requirements.txt`. The development installer makes it available in `.install/docs`:

```bash
(cd docs && ../.install/docs/bin/zensical build --strict)
python3 docs/check_links.py
```

For a manual installation, use a separate documentation environment.

```bash
python3 -m venv docs/.venv
docs/.venv/bin/python -m pip install -r docs/requirements.txt
(cd docs && .venv/bin/zensical build --strict)
python3 docs/check_links.py
(cd docs && .venv/bin/zensical serve)
```

The build writes to ignored `docs/site/`. Stop the preview with Ctrl-C. Inspect navigation, links and diagrams in the browser. The native Mermaid fence added in `docs/zensical.toml` lets Zensical initialize rendering on pages with diagrams. A Markdown build verifies page generation. A browser check verifies Mermaid rendering. The pinned Zensical theme fetches the Mermaid runtime when a diagram page loads. [Zensical diagrams](https://zensical.org/docs/authoring/diagrams/)

The commands in this handbook work without a clipboard helper. If your shell has `cpout`, use it separately for human-readable output. In Bash or Zsh, enable `set -o pipefail` before piping a check so the check's failure reaches the shell. Keep interactive commands and machine-consumed output in their original form.

## Workshop SDK

The dependency-free `marketforge-sdk` library at `workshop/sdk/` defines
`websocket::WebSocket`, `http::HttpTransport` and `numerical::DecodeNumber`.
Rust consumers can import `marketforge_sdk` through a path dependency.
Select a concrete implementation when composing each instance. The SDK
does not own an executor, message queue or exchange protocol.

Verify the isolated build and inspect the dependencies from the repository root.

```bash
cargo build --locked -p marketforge-sdk --no-default-features
cargo tree --locked -p marketforge-sdk --edges normal,build,features
```

## Standalone Live startup

The `marketforge-live` package under `engine/src/live/` builds independently
of Engine and the archived prototype. With default features it prints
`MarketForge Live: offline startup complete` and exits successfully.
It takes no configuration, credentials or runtime services. It does not
connect to exchanges or exercise a Workshop component pipeline.

```bash
cargo build --locked -p marketforge-live
./target/debug/marketforge-live
uv run --project forge --locked --group dev python -m pytest scripts/engine/testing/test_live_startup.py
```

The test builds in a temporary directory, copies just the executable to
an empty directory and checks its output and exit status with a five-second timeout.

## Live component checks

The `live-trades` feature enables the [current trade path](https://github.com/flowdrivenml/marketforge/blob/main/engine/src/live/README.md). It binds the instrument revision and numerical settings per subscription.
The [loopback checks](testing.md#typed-live-trades-and-depth-recovery) exercise
that path without exchange access. Admission and reference selection are
optional consumers. The independent [depth path](https://github.com/flowdrivenml/marketforge/blob/main/engine/src/live/DEPTH.md)
combines depth integrity, recovery and a selected book store.
Run these commands from the repository root after installing the Rust toolchain.
The TLS builds use rustls with AWS-LC and need a native C toolchain.

| Feature | Workshop package | What the Live check exercises |
|---|---|---|
| `websocket` | `marketforge-websocket` | Two independent connections on a shared Tokio runtime |
| `http` | `marketforge-http` | An HTTP/1.1 request and response with a local peer |
| `exchanges` | `marketforge-exchanges` | Offline endpoint and feed selection |
| `numerical` | `marketforge-numerical` | Exact decimal, fixed-point and tick decoding for independent fields |
| `depth,numerical` | `marketforge-depth` | Borrowed L2 snapshot, instrument context and bounded coverage |
| `trades` | `marketforge-trades` | Native public trades with independently selected numerical fields |
| `decode` | `marketforge-depth-decoding` | Native book messages and normalization to typed L2 batches |
| `normalize` | `marketforge-trades` with `normalize` | Typed execution fields and exact quantity selection |
| `integrity` | `marketforge-integrity` | Generation-bound depth updates and invalidation |
| `observations` | `marketforge-observations` | Independent public observations without L2 storage |
| `books` | `marketforge-books` | Static substitution of tree, dense and sorted-vector stores |
| `live-trades` | WebSocket, subscription, heartbeat and normalized trades | Dedicated and multiplexed typed delivery |
| `admission` | `marketforge-admission` | Trade and liquidation identity and ordering checks |
| `causal` | `marketforge-conversion` with `causal` | Execution price and reference selection at a decision boundary |
| `trade-recovery` | `marketforge-trade-recovery` | Loopback trade history and suspension when the REST and WebSocket join is unproven |
| `recovery` | `marketforge-recovery` | REST snapshot reconciliation with buffered depth updates |
| `live-depth-ws` | WebSocket, subscription, heartbeat, depth decoding, integrity and books | Typed WebSocket sessions without HTTP recovery. The depth CLI requires `live-depth`. |
| `live-depth` | WebSocket, subscription, heartbeat, depth decoding, integrity, recovery and books | Complete publications and loss of authority |
| `ordering` | `marketforge-ordering` | Delivery of whole messages across sources |
| `diagnostics` | `marketforge-observability` | Local counters, gauges and health |
| `observability` | `marketforge-observability` with `distribution` | Optional bounded timing distributions for trades |

```bash
cargo test --locked -p marketforge-live --features websocket --test websocket
cargo test --locked -p marketforge-live --features http --test http
cargo test --locked -p marketforge-live --features exchanges --test exchanges
cargo test --locked -p marketforge-live --features numerical --test numerical
cargo test --locked -p marketforge-live --features depth,numerical --test depth
cargo test --locked -p marketforge-live --all-features --tests
```

The `connectivity` test uses Bybit spot paths and two ephemeral loopback
destinations. It releases a pending HTTP response only after Live receives
and decodes a WebSocket price. The test supplies synthetic field values and
metadata. It never uses an exchange address for a connection.

### Transport guarantees

The initial implementations use the caller's Tokio runtime. Configure
runtime scheduling separately from per-connection limits and deadlines.
Both validate server certificates and endpoint identity. Cleartext is
limited to literal loopback addresses. The HTTP client issues one attempt,
preserves non-success statuses and encoded response bytes, and never
follows redirects or decompresses responses automatically.

A failed send with `Transmission::NotSent` excludes delivery of that
payload. With `Transmission::Uncertain`, bytes may have reached the peer.
Do not replay automatically. Successful WebSocket writes establish local
flush only. An HTTP response still requires application-level interpretation.
Use the [testing guide](testing.md#workshop-component-verification) for
cancellation checks, resource bounds and repeatable workloads.

### Evidence and exact values

The catalog describes public candidates for Binance, Bybit, Bitget, OKX
and Gate.io across spot, linear and inverse markets. Exact selection is
experimental. Restricted, ambiguous and unresolved variants are unavailable.
A documented route or a successful loopback test cannot establish native
availability or subscription acceptance. No native support is claimed.

Use independent scales and instrument metadata at field initialization.
For example, `12.35` is exactly 247 ticks of `0.05`, while `12.36` is
inexact and must be rejected. Keep integer results paired with their
original field configuration. Shared remains authoritative for financial
units and canonical Decimal values.

### Subscription and heartbeat policies

Enable `subscription` and `heartbeat` independently or together for
[protocol checks](testing.md#protocol-and-contract-verification). Both
use the WebSocket and exchange components. Bind the catalog profile,
instrument choices and connection limits before opening the connection.
The compiled subscription set can contain one or multiple identities.
One native frame can yield several ordered observations. Keep the
original frame or parsed document alive while using borrowed results.

Track acceptance separately for each subscription. Replace the connection
generation and reset heartbeat state when replacing a socket. Use one
monotonic clock and wake at the earliest applicable deadline, including
during interrupted I/O. Transport Ping/Pong belongs to the WebSocket
component. An exchange may also require text or JSON probes on binary feeds.

Development-only declarations describe effective settings and constraints.
They cannot establish verified guarantees. The default Live executable
requires no declarations, database, test runner or measurement backend.
