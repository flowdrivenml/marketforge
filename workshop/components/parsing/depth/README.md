# Public L2 decoding

Bind one [catalog](../../connectivity/exchanges/README.md) depth selection
per decoder. The caller supplies the actual connection, subscription, request,
instrument revision, receipt time and native units. Check HTTP success and
body completeness first. Where wire fields omit identity, a trusted binding
is essential, particularly for raw Binance streams. Combined Binance messages
must match the selected stream. Supplied symbol, pair and market fields
must match the bound route on both the wrapper and its payload. Use a separate decoder for each selection.
This component consumes complete data frames. Control handling, continuity,
checksum verification and recovery stay upstream or downstream.

JSON envelopes, arguments, book bodies and Gate futures object levels
require named fields. Arrays remain valid for book collections and
positional levels where the selected protocol defines them.

## Native and normalized outputs

- `Decoder::decode` borrows the frame and exact JSON scalar text, retaining
  shared timestamps, sequence sentinels, checksums and binary root fields.
  JSON uses typed Serde projections over borrowed raw values. SBE reuses
  [subscription classification](../../connectivity/subscription/README.md)
  with the [B06 schema pins](../../../fixtures/ROUTES.md). Bitget 1/v5
  templates 1001 and 1002 and Gate USDT 1/v1 templates 3, 4 and 5 use signed
  price and size exponents. Each value is mantissa × 10^exponent.
- `Native::normalize` and direct `Decoder::normalize` both produce one
  [D01](../../depth/README.md) flat batch. The direct path skips the native
  row vector. Each call stages output privately and returns a complete result
  or an error. Field domain and representation validation occur during
  normalization. The original bytes remain in `header.extra`.
- `Fixed`, `Ticks` and `ExactDecimal` select independent
  [C01](../../numerical/README.md) price and amount fields. Bind scale or
  tick once. Use `with_counts` to retain supplied order counts. Source time
  uses the engine field where available, otherwise the service timestamp.
  Raw times and receipt time remain distinct.
- Native units can pass through unchanged. To convert, specify the original
  unit, desired unit and a positive base- or quote-denominated contract
  multiplier whenever contracts participate. Use the actual specification
  revision and per-level price. [Conversion](../../conversion/README.md) uses exact Decimal inputs and
  checked i128 ratios, rejecting overflow, recurring decimals and inexact
  output. A failed operation never publishes a rounded amount.

## Feed semantics

For [Gate futures](https://www.gate.com/docs/developers/futures/ws/en/)
JSON order-book objects use `X-Gate-Size-Decimal: 1` on both connections
and select `Decoder::require_gate_decimal_sizes` for REST and WebSocket.
[Recovery](../../recovery/README.md) checks this string representation.
Default decoding still accepts earlier integer-mode fixtures, where
fractional size may have been discarded before transmission.

| Source | Interpretation |
|---|---|
| [Binance](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md) | Partial depth gives bounded observations. Differential and USD-M RPI messages carry absolute sizes and update ranges. |
| [Bybit](https://bybit-exchange.github.io/docs/v5/websocket/public/orderbook) | Level one is an observation. Preserve update ID and cross sequence. Full-stream deltas require an external baseline. |
| [Bitget](https://www.bitget.com/docs/uta/websocket/sbe/sbe-intro) | Depth-one, five and RPI fifty give bounded observations. [Ordinary](https://www.bitget.com/docs/uta/websocket/public/Order-Book-Channel) and [RPI](https://www.bitget.com/docs/uta/websocket/public/RPI-OrderBook-Channel) JSON require `seq`. Only `books`, `books50` and `rpi-books` require `pseq` on snapshots and updates. Preserve `maxDepth` when supplied. |
| [OKX](https://www.okx.com/docs-v5/en/) | Five-level observations, ordinary and RPI images and absolute updates. Preserve order counts, checksum inputs and previous sequence, including −1. |
| [Gate](https://www.gate.com/docs/developers/futures/ws/en/) | Preserve full indicators and update ranges. OBU and RPI OBU deltas may omit an unchanged side or send an empty array. A null side invalidates the update. Spot and RPI snapshot-only channels give observations. Gate futures order-book images use the all event. |

[Bybit RPI](https://bybit-exchange.github.io/docs/v5/websocket/public/orderbook-rpi)
and [Bitget RPI](https://www.bitget.com/support/articles/12560603867770)
retain separate ordinary and RPI quantities. Sum them exactly for normalized
visible depth. Integer paths require each component on the selected grid.
[OKX RPI](https://www.okx.com/fr/help/okx-retail-price-improvement-program-rpi)
already provides the total, so retain its organic subquantity in native form
without adding it again.

All observed images, including depth-limited REST responses, establish
coverage only through their occupied edges. An empty side supplies no
edge. A standalone absolute update establishes no new coverage. Use
`bind_prior` only with a caller-verified prior header for the same context
and known range. It rejects context mismatches and levels outside the
prior coverage. Cross-stream bootstrap and stateful relative conversion are
outside this decoder. The selected incremental feeds use absolute amounts.
Zero deletes a level. Standalone BBO feeds are excluded.

## Verification

Run the following from the repository root with the B06 files available.

```sh
cargo test --locked -p marketforge-depth-decoding
root="$HOME/.local/share/marketforge/fixtures"
MARKETFORGE_B04_DEPTH_RUN="$root/b04-19d8a39d" cargo test --locked -p marketforge-live --features decode --test decode
cases=$(mktemp)
python3 workshop/components/parsing/depth/oracle.py "$root" > "$cases" &&
  cargo run --locked --release -p marketforge-depth-decoding --example verify_depth < "$cases"
rm "$cases"
```

[Independent expectations](oracle.py) use Python Decimal and little-endian
struct layouts from the XML, checking matrix, manifest, input and schema
digests. Keep the generated cases external. The [runner](examples/verify_depth.rs)
checks both paths, operation, sequence, timestamps, order, counts and every
price and quantity. Bounded preloaded loops measure decode, normalization
and direct composition separately. They do not establish comparative speed.

Batch 04 provides 1,434 frames with 191,152 levels across 129 JSON WebSocket,
25 SBE and 28 REST variants. Eight Bitget spot and linear RPI variants and
12 Gate spot RPI variants lack usable observations and remain unverified.
The [offline cases](tests/depth.rs) include synthetic malformed inputs,
unit conversions and equivalent JSON/SBE images. The Live test uses synthetic
input alone unless the original run path is set.
