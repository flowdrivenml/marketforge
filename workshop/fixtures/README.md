# Public fixture acquisition

The development runner uses the same catalog, HTTP and WebSocket transports,
subscription plans and liveness policies as the Live checks. No financial
decoder or database is required. The [route inventory](ROUTES.md) documents
eligibility, schema hashes and venue limits. The [record format](FORMAT.md)
describes retained bytes, missing data and generated transport responses.

## Invocation

Run at the repository root. Listing, replay and tests are offline.

```sh
cargo run --locked -p marketforge-fixtures -- list
cargo test --locked -p marketforge-fixtures
cargo run --locked -p marketforge-fixtures -- replay "$run" > "$audit"
```

For explicitly authorized public acquisition only, first check access,
current instrument listings, quotas shared with other processes and
available disk space. Use a clean checkout and a new directory outside
the checkout under an existing parent. Choose one command per run.

```sh
cargo run --locked -p marketforge-fixtures -- trades "$run"
cargo run --locked -p marketforge-fixtures -- all "$run"
cargo run --locked -p marketforge-fixtures -- select "$run" Bitget-Inverse-instruments-all-get
```

`trades` covers eligible binary trades, JSON alternatives and recent and
historical GETs. `all` continues with the remaining eligible variants.
`select` accepts up to 32 exact public variant IDs from `list`. No
arbitrary URLs or credentials are accepted. Each venue has one owner
and one active attempt. Never overlap acquisitions for the same venue.

A run allows 840 seconds, five concurrent venues, at most 130 attempts
per venue and zero retries. Each attempt allows 12 total records and
4 MiB of application bytes plus bounded metadata. Budget eight seconds
for trade routes and four for other routes. Selected WebSocket trade streams allow 60 seconds each,
or 300 seconds when selecting only one quiet trade stream. Selected liquidation streams allow 120 seconds, contract statistics 70 seconds and `tickers` or `miniTicker` 12 seconds. Acquisition stops on detected
access or quota refusals at that venue. A fatal local error cancels
remaining work and leaves the run without a published matrix.

## Evidence

Retain `run.json`, `matrix.json` and all numbered directories together.
Pin the printed matrix SHA-256 separately. A fixture reference for
[Conformance](../conformance/README.md) combines the run, connection
ordinal and manifest SHA-256. A successful process exit means the
inventory was recorded. Inspect outcomes for unavailable or partial data.

Replay checks the inventory revision, per-connection provenance, manifest
and record digests, ordering and recorded observations. It writes the
audited attempts to stdout. Use a fresh audit path outside the run.
The audit includes native errors even for the first inventory revision,
whose original matrix retained only acknowledgment state. An error
without a correlatable request can coexist with a pending state. Silence
and data arriving before confirmation are distinct outcomes.

`classified_messages` counts complete inbound messages accepted by the
routing classifier. REST observations identify HTTP status and application
envelope shape. Check records against specifications before deriving any
financial expectations. Neither route acceptance nor a compatible payload
proves state continuity, complete history or verified venue support.
