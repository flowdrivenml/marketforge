# Bybit Testnet public observation of BTCUSDT spot

Pre-implementation evidence for [G05 §D](01-bybit-testnet.md#d-verification-and-capability-decisions).
Scope is one unsigned GET for server time followed by one unsigned GET
for instrument metadata. No credential lookup, account, private session,
order, retry, redirect or alternative origin. The public record is
independent of the proposed [multisource manifest](SOURCE-MANIFEST.md).

## Reference inputs

Bybit V5 documentation reviewed 2026-12-16 at
[`97c75d6e`](https://github.com/bybit-exchange/docs/tree/97c75d6e812e21728a9f5819ed11b4719b965043/docs/v5).

| Source | Check |
| --- | --- |
| [Guide](https://github.com/bybit-exchange/docs/blob/97c75d6e812e21728a9f5819ed11b4719b965043/docs/v5/guide.mdx) | Global Testnet origin `https://api-testnet.bybit.com` only |
| [Time](https://github.com/bybit-exchange/docs/blob/97c75d6e812e21728a9f5819ed11b4719b965043/docs/v5/market/time.mdx) | `/v5/market/time`, seconds and nanoseconds, microseconds if supplied, envelope milliseconds |
| [Instrument](https://github.com/bybit-exchange/docs/blob/97c75d6e812e21728a9f5819ed11b4719b965043/docs/v5/market/instrument.mdx) | `/v5/market/instruments-info?category=spot&symbol=BTCUSDT`, exactly one Trading row, BTC base and USDT quote |

Check the current documentation against the pin before accepting a new
observation. Retain the decimal spelling of the price tick, base and
quote precision, minimum amount and separate limit and market quantity
maxima. All must be positive and exactly representable. Deprecated
quantity limits cannot substitute for missing fields. No inference to
post-only, margin, derivatives or another account or environment.

## Offline regression

Run the [component checks](../../../scripts/engine/testing/README.md#offline-component-checks)
or just the example tests below with a populated Cargo cache.

~~~sh
set -o pipefail
cargo test --frozen -p marketforge-auth --no-default-features --features http --example bybit_public 2>&1 | cpout
~~~

The [test peer](../../../workshop/components/connectivity/auth/examples/bybit_public/loopback.rs)
binds to an ephemeral IPv4 loopback port per test. It exercises B02,
capture and on-disk replay. A late clock body permits metadata inspection
with both clock checks false. A truncated time body prevents the listing.
A truncated listing leaves only the accepted time body. The tests reject
a changed body, an existing capture directory and a synthetic report
outside its test route. Test binaries refuse external sends. Normal builds
retain the fixed Testnet origin and have no endpoint override.

Use the original executable and independently recorded digests to replay
the [retained observations](RESULT.md#timing-evidence). Keep the original
records unchanged. A future native check needs its own fresh directory,
reviewed inputs and applicable approval. No automatic retries.

## Procedure

From the repository root, build and test without venue access.

~~~sh
cargo test --locked -p marketforge-auth --no-default-features --features http --example bybit_public
cargo build --locked --release -p marketforge-auth --no-default-features --features http --example bybit_public
~~~

For an authorized public check, confirm the global Testnet destination
is applicable to the operator's region and network. Do not send if
uncertain. Use a new directory outside the repository. The binary below
uses the default Cargo target directory unless overridden.

~~~sh
bin="${CARGO_TARGET_DIR:-target}/release/examples/bybit_public"
base="$(mktemp -d)" || exit 1
out="$base/observation"
"$bin" --public-testnet "$out"
~~~

The example uses B02 with a 64 KiB response bound, a fresh connection per
route and a one-second pause after the first response. A failed clock
request or invalid body skips the listing. A valid slow time response
still permits public metadata inspection. Exit zero on capture means
both public responses passed the structural checks. Inspect the separate
`clock.g01_clock.qualified` flag. It requires the G01 sample check and
a difference between the envelope and nested times no larger than
round-trip time rounded up to milliseconds. The latter is a conservative
local consistency check. It cannot certify clock accuracy or authorize
use in a later request.

Report schema `marketforge.bybit.public/2` retains the full cold
`elapsed_ns` for `g01_clock`. Each accepted response also records
monotonic durations under `timing`.

| Field | Interval |
| --- | --- |
| `setup_ns` | Before B02 execution through transport readiness, including connection setup |
| `headers_ns` | Ready callback immediately before submission through HTTP status callback |
| `body_ns` | Status callback through return of the complete bounded body |
| `request_ns` | Readiness through return, including headers and body |

Require `headers_ns + body_ns == request_ns` and
`setup_ns + request_ns == elapsed_ns`. Missing or reversed marks
invalidate the observation. The separate `clock.request_clock`
diagnostic applies the same 500 ms limit and timestamp consistency
check to `request_ns`. It includes scheduling and transfer time.
It cannot override `g01_clock`, qualify a previous sample, measure
venue processing in isolation or grant entry to §B. Replay schema 1
with its original executable. Its setup time cannot be recovered.

Retain a copy of the exact executable outside Git alongside the
observation. After a complete observation, replay with that executable
and record hashes independently, including the executable itself.

~~~sh
"$bin" --replay "$out"
sha256sum "$out"/{report,time,spot}.json
~~~

`report.json` includes the build digest, documentation pin, fixed routes,
local receipt offsets, HTTP and venue outcomes and body digests when
available. Only accepted public bodies are written as `time.json` and
`spot.json`. Inspect any failure record before proceeding. Preserve the
reason and leave missing evidence unknown. A transport or proxy failure
does not determine exchange availability.

Replay verifies the route, HTTP success, venue code, scope, document pin,
accepted fields, length and SHA-256 of both bodies. Require the exact
executable digest, monotonic spacing, consistent phase sums and both
clock assessments reconstructed from recorded durations. Each body is bounded
at 64 KiB and the combined report at 136 KiB. Replay cannot authenticate
the report itself or remeasure elapsed time. With `--samples DIR` the same
two filenames are decoded offline without a report, assuming HTTP 200.
The output marks the report as unmatched. Documentation examples and
synthetic inputs never count as native observations.

Record source revision and build identity, observation time, regional
basis, review expiry and any denial alongside independently retained
digests. Exclude stale or unreviewed records. Keep capture files outside
Git. A public observation supplies no verification of account mode, order
permissions, quotas, native ordering, fill history or source ownership.
[Entry to §B](G05-A.md#entry-decision-for-b) requires separate evidence
and approval.
