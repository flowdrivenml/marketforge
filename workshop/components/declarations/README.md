# Inspecting component settings

Enable the relevant `marketforge-declarations` features in a development
consumer. This package binds concrete Rust settings to the
[SDK development declaration](../../sdk/development/src/lib.rs). Production
components and SDK Core remain independent of extraction and serialization.

```rust
use marketforge_declarations::fixed;
use marketforge_numerical::Domain;

let (declaration, decoder) = fixed(2, Domain::Signed)?;
let snapshot = serde_json::to_value(&declaration)?;
assert!(declaration.matches_export(&snapshot));
```

A fresh declaration from the intended typed inputs is authoritative. Compare
any imported snapshot against it before use. Extra claims, incompatible
representations and stale settings fail comparison. No untyped parameter
map enters the component.

| Feature | Binding and typed settings | Contract requirements |
|---|---|---|
| `books` | `books::{tree, dense, vector}` bind i64 units, context, optional emission and storage policy. | `depth.book` follows [D01.1–5](../depth/README.md#contract-revision-1). |
| `numerical` | `fixed`, `decimal`, `ticks` accept a domain, plus scale or authoritative tick size where applicable. Equivalent ticks normalize to the same exact decimal string. | `numerical.decode` follows [C01.1–4](../numerical/README.md#input-and-verification). |
| `websocket` | `websocket` validates [Config](../connectivity/websocket/README.md#configuration-and-lifetime) before I/O. Frame and reassembly limits independently bound a complete single-frame payload. | `websocket.transport` covers ordered delivery (B01.1), bounded buffering (B01.2) and cancellation (B01.3). |
| `http` | `http` constructs a [Client](../connectivity/http/README.md#bounds-and-cancellation). Setting `reuse_for` to None disables same-origin reuse. | `http.transport` covers single attempts (B02.1) and bounded bodies (B02.2). |
| `exchanges` | `feed` resolves an [experimental candidate](../connectivity/exchanges/README.md) with exact market, depth, cadence, data encoding and schema. | `exchanges.websocket` covers exact selection (B03.1). Selection does not establish native support. |

Pass either transport's `Config::default()` to inspect its effective defaults.
Durations preserve seconds and nanoseconds. Declarations cover WebPKI
defaults only. Private trust stores stay outside export and never inherit
the identity of public roots. This restriction applies only to metadata.

## Evidence identity

- `implementation` and `version` identify a logical implementation declaration.
  `contract` and `revision` identify its semantic contract separately. Both
  versions start at `"1"` and evolve independently of package versions.
  Preserve requirement IDs across compatible changes.
- The concrete Rust types bind structural representation at build time.
  The resolved `configuration` object records initialization and operational
  parameters for one binding. Compare by JSON value, independent of object
  key order. No runtime mutation is supported. A different scale, limit or
  timeout changes the configuration without versioning the implementation.
- Pair these identities with immutable source, dependency and build revisions
  for evidence. For example, `marketforge-numerical.fixed` and
  `numerical.decode` revision `"1"` with `{"scale":2,"domain":"signed"}`
  can be evaluated against C01.1. The declared conditional capabilities
  alone imply no passing verification or benchmark outcome.

[Serde derive](https://serde.rs/derive.html) exports the declaration.
[schemars](https://docs.rs/schemars/) would add schema generation without
a current schema consumer. [garde](https://docs.rs/garde/) would duplicate
validation already performed by typed constructors and the catalog.
Revisit these choices if a separate external input format is needed.

## Verification

Run the development consumer against all bindings from the workspace root.

```sh
cargo test --locked -p marketforge-declarations --all-features --test consumer
cargo tree --locked -p marketforge-live --all-features -e normal,build
cargo tree --locked -p marketforge-declarations --features numerical -e normal,build
```

## Registry export

Run `cargo run --locked --offline -p marketforge-declarations --all-features --example registry`
to inspect fresh development bindings. The [Registry](../../registry/README.md)
uses this projection to separate implementation declarations from configuration
snapshots, conditional properties and compiler target facts.

The [trade plan](../../builder/README.md) supplies a typed C04 selection to
the exporter via `Inventory(trades=...)`. It adds subscription requests,
acknowledgments, binary classification when selected, heartbeat and the
fused trade projection. B04 and B05 requirements follow the
[conformance index](../../conformance/README.md). For `trades.fused` revision
1, C02.1 covers complete native frame decoding and C03.1 covers exact
normalization to detailed executions in native units. Both apply to the
resolved instruments, schema and field settings. They remain declarations
until configuration-specific evidence is available.

### Financial development candidates

Use `-- --financial` after the registry example command for three additional
[typed bindings](examples/registry/financial.rs). These declarations apply
only to the exported configurations. The `marketforge-execution` and
`marketforge-spectra` dependencies belong to development targets. The
export adds no runtime dependency to Live or the two component libraries.

| Contract revision 1 | Subject | Requirement and preconditions |
| --- | --- | --- |
| `spectra.trade_bars` | `Bars` with a two-tick threshold | `BAR.1` closes at the second individual base trade with exact integer totals and event availability. `BAR.2` rejects decreasing timestamps without changing the open bar. |
| `execution.spot_paper` | `Paper<Direct>` and `Paper<Reprice>` from a flat start | `PAPER.1` applies the configured limit policy, latency and fee against subsequent executable quotes. `PAPER.2` retains exposure after a lost placement without submitting again. |

Each contract uses one ordered input. Reset the subject before changing
stream, units or instrument. The [Spectra](../spectra/README.md) and
[local execution](../execution/README.md) guides cover broader functionality.
