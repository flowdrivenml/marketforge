# Public fixture format v1

The development library captures one public GET or one physical WebSocket
session per fresh directory. The caller supplies public route, instrument,
schema, revision, connection and generation information in `provenance`.
Use a separate directory for each replacement. Keep synthetic sessions
separate from native evidence. Use local, responsive storage outside Git.

## Bytes and order

- `manifest.json` records the endpoint, budgets, outcome and ordered records.
  Read each payload at `<ordinal>.bin` starting at zero. Preserve whitespace,
  numeric spelling and binary bytes. HTTP body bytes exclude HTTP framing.
  GET records have empty bodies. The manifest retains the request URL and
  selected response header values as byte arrays. No cookies are retained.
- Monotonic nanoseconds are offsets from this attempt's start. UTC nanoseconds
  are relative to the Unix epoch. Timestamps refer to application dispatch
  or receipt of a complete message, including any transport buffering.
  They do not measure exchange event time or establish cross-socket order.
- Inbound transport Ping, Pong and Close are controls. Automatic replies are
  indicated in control annotations, without inventing outgoing observations.
  Close uses the code and reason returned by the transport. Only complete text
  and binary application messages are candidates for native data.
- The utility writes bytes before optional classification. A hit is an
  observation's subscription index. The annotation lists at most 128 hits
  with the full count and a truncation flag. This limit leaves raw data intact.

## Limits and replay

One invocation allows one connection attempt without retries, at most one
batched subscription request and independent heartbeat probes. The caller
must enforce venue and run limits across invocations. Upper bounds are
600 seconds, 4,096 records (including outbound), 128 MiB of total payload,
8 MiB per inbound WebSocket message and a separate 16 MiB manifest.
Network deadlines bound awaited operations. Local writes are synchronous.
A storage failure or dropped future leaves an incomplete directory.
Replay rejects a pending marker or missing publication files.

`duration`, `message_limit` and `byte_limit` delimit samples.
`unavailable` means transport evidence was unavailable at that point.
`truncated` indicates an omitted oversized message or incomplete response
body. Neither condition produces a fabricated payload. A status may be
observable without a complete body. A locally flushed or uncertain write
cannot prove subscription acceptance. Use the per-selection states separately.

`replay` verifies the manifest against `manifest.sha256`, checks each ordinal,
monotonic offset, size and digest, then returns the manifest and raw records.
Pin the manifest SHA-256 independently in evidence to detect substitution of
both files. Local digests alone do not authenticate the source.

Run `cargo test --locked -p marketforge-fixtures --lib` for offline checks.
