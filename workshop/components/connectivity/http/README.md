# HTTP transport

`marketforge-http` implements `marketforge_sdk::http::HttpTransport` using Hyper’s
low-level HTTP/1 client. Tokio supplies I/O and timers through the caller's
runtime. This choice gives the component control of one request attempt, the
origin-form target and connection lifetime. The SDK has no Hyper or Tokio types.
The local [Live case](../../../../engine/src/live/tests/http.rs) shows the caller API.

## Request and response

Supply an HTTP/1.1 `Request<Vec<u8>>` with an absolute URI. Use HTTPS for remote
hosts. Plain HTTP accepts only literal loopback IPs. Rustls with AWS-LC checks
the certificate chain and endpoint identity using WebPKI roots or a supplied
trust store. The client rejects user information, invalid ports, unsupported
versions, CONNECT, upgrades, Expect, request trailers and caller-supplied transfer
encoding. Supply at most one matching Host and one exact Content-Length.
Hyper supplies framing. The client preserves the parsed URI's path and query
without normalizing dot segments or re-encoding parameters.

Each attempt returns a complete `Response<Vec<u8>>` or a typed `Failure`.
Redirects and error statuses remain visible. There is no automatic replay,
proxy discovery, redirect following, content decompression, character decoding
or application interpretation. The body contains bytes after HTTP framing.
Trailers, when present, are available as a header map in response extensions.
Header names follow HTTP case-insensitive semantics. Wire header casing and
field order are outside the contract.

For acquisition tools, `execute_observed_status` reports the status from
the response head even when the body is subsequently rejected or interrupted.
Once the driver makes a parsed head available, the observer runs in
the same poll, including when the driver terminates or exhausts its
cooperative budget. Socket I/O and bounded body reads remain cooperative.
The observation establishes neither body completeness nor application success.

## Bounds and cancellation

| Setting | Default | Scope |
|---|---:|---|
| `connect_timeout` | 5 s | DNS, TCP, TLS and client handshake |
| `request_timeout` | 15 s | Entire operation including setup and body |
| `reuse_for` | 30 s | One idle same-origin socket, checked on checkout. None disables reuse. |
| `max_request_bytes` | 1 MiB | Submitted body |
| `max_response_bytes` | 8 MiB | Accepted body, checked before appending each fragment |

Set positive byte limits and representable nonzero durations. The protocol
driver has a 64 KiB buffer limit and a 32 KiB header limit. TLS and socket
buffers are separate. A completed request may leave one idle socket until
the next operation or client drop. No background timer or request queue runs.

An exclusive mutable borrow admits one request. Use independently owned
clients for concurrency. The operation future drives the connection. Dropping
the future, timing out or encountering a framing or size error discards an
active connection. A stale connection can fail a request. Callers explicitly
decide whether any new attempt is safe.

Inspect `Failure.transmission` or call `failed_transmission()` before polling the
next operation. A dropped future cannot return a failure. `NotSent` excludes
HTTP request transmission. `Uncertain` means some or all bytes might have
reached the peer. Neither cancellation nor timeout implies rejection. An
unpolled future leaves the previous outcome unchanged. A completed HTTP
response clears failure state regardless of status.

## Local verification

Run from the repository root.

```sh
cargo test --locked -p marketforge-http --test conformance
cargo test --locked -p marketforge-live --features http --test http
cargo bench --locked -p marketforge-http --bench local
```

The conformance suite uses ephemeral loopback peers and in-memory certificates.
It checks request counts, connection reuse, raw body and header handling,
identity checks, bounded reception, expiry, failure and cancellation recovery.

The benchmark runs a closed loop on one Tokio thread, once with fresh sockets
and once with reuse. Each case warms up once before 100 small or 20 snapshot
requests. Client construction, fixture setup, request construction and result
checks are outside timing. Setup ends when a sender is ready. Times to the first
nonempty body bytes and complete response start at that boundary. These are
client-observed means including local peer scheduling. Throughput includes setup.
Any incorrect or failed response aborts the sample. This measures local HTTP/1.1
without TLS or external network latency.
