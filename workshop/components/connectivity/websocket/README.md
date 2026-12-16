# Tokio WebSocket transport

Select `marketforge_websocket::Connection` at composition time and import
`marketforge_sdk::websocket::WebSocket`. Each connection runs on the caller's
Tokio runtime with I/O and timers enabled. The component does not start a
runtime or worker. The [Live test](../../../../engine/src/live/tests/websocket.rs)
shows two connections sharing one scheduler. Transport readiness only means
that the WebSocket handshake has completed.

## Configuration and lifetime

Pass a typed `Config` and an absolute endpoint to `Connection::connect`.
Use `wss` with certificate and host validation. The default trust store
uses WebPKI roots. Explicit private roots are supported. Rustls uses AWS-LC.
Cleartext `ws` is limited to loopback IP literals for local peers.
The concrete `Connection::connect_with_flag` variant can set one static
`X-` extension header with value `1` during upgrade. Live uses it for Gate
futures decimal sizes. Ordinary `connect` sends no extension flag.

| Setting | Default | Scope |
|---|---:|---|
| `nodelay` | true | TCP socket |
| `connect_timeout` | 10 s | Resolution and TCP connection |
| `handshake_timeout` | 10 s | TLS and HTTP upgrade together |
| `read_timeout` | 60 s | One receive, including any automatic control flush |
| `write_timeout` | 10 s | One send through local flush |
| `close_timeout` | 5 s | Local close through peer acknowledgment |
| `max_frame_bytes` | 4 MiB | Incoming frame payload |
| `max_message_bytes` | 8 MiB | Reassembled incoming message |
| `max_write_bytes` | 4 MiB | Outgoing frame buffer including 145 bytes reserved for masking, framing and a control reply |
| `max_read_ahead` | 4 | Complete incoming messages buffered during a stalled send |

Deadlines and capacities must be positive and representable on the host.
The write limit must exceed the reserve. These limits apply at the WebSocket
layer. TLS, protocol read
buffers and kernel socket buffers have their own storage. Compression and
automatic retries are absent.

## Input ordering

Call `mark_input` immediately before a correlated send. After receiving a
message, `received_before_send` identifies complete messages from bytes
already read at that mark. It covers the queued prefix and bytes retained
inside TLS and the frame codec. A fragmented message requires the read
completing it. Bytes still in the kernel have no user-space receipt yet.
B01 drains previously buffered TLS plaintext separately from fresh
socket input. When no plaintext is pending, TLS can still combine reads.
Both paths use the TLS stream's ordinary read interface so an earlier
deferred error takes precedence over queued plaintext.
The mark survives ordinary sends and reads during a blocked flush.
Only the owner places a new mark. The transport does no payload parsing
for correlation and needs no additional frame storage.

For overlapping requests, take an independent `input_boundary()` immediately
before each dispatch. After receive, compare the matching request with
`received_before(boundary)` on that same connection. Read-ahead retains
one read counter per queued message. Later writes and diagnostic marks
do not change receipt order. Discard all snapshots on replacement.

## Progress and failure

- The caller drives progress by polling operations. Each receive returns an
  owned Tungstenite message in order, including Ping, Pong and Close. Ping
  and Close trigger automatic replies. A received Close ends the session.
  Use `receive_observed` to fence publication while an automatic reply
  is blocked. Its callback runs before flushing. Resuming a cancelled
  receive can report the same queued control again. Use `send_observed`
  for equivalent Close notification during write-side read-ahead.
  `buffered_messages` counts queued messages only. Use the input mark
  for correlation across codec buffering as well.
- A single mutable owner serializes application operations. Each send waits
  for a flush and services input during blocked writes. Read-ahead overflow
  terminates the connection with `Backpressure`. Drain queued messages before
  local shutdown. Closing with unread data reports `Unread`.
- Send accepts text, binary, Ping and Pong. Use `close()` for shutdown.
  Oversized or unsupported output is locally rejected without changing
  the session. A closed connection also returns `Transmission::NotSent`.
  Once accepted for writing, failure is `Transmission::Uncertain`. Local
  flush does not establish peer processing.
- Dropping a pending receive preserves partial frames and control messages
  awaiting a flush. The owner can send while the peer is idle and resume
  receiving in order. Each new receive starts a fresh deadline. If a Close
  reply is pending, sends are rejected. Resume receiving or close to flush.
- Cancelling a pending send drops the socket and leaves delivery uncertain.
  Do not retry blindly. Timeouts and wire
  errors are terminal. Repeated use after termination yields `Closed`,
  and closing an already released session is a no-op.

## Verification

Run from the repository root.

```sh
cargo test --locked -p marketforge-websocket
cargo test --locked -p marketforge-live --features websocket --test websocket
cargo bench --locked -p marketforge-websocket --bench loopback
cargo run --locked --release -p marketforge-websocket --example wss
```

The generic ordering case checks independent frame bytes and message
boundaries. Loopback peers cover TLS, upgrades, limits and terminal states.
Sixteen-byte duplex pipes force partial writes, read-ahead, Ping, Close,
cancellation and timeout without relying on operating system queue sizes.

The loopback workload uses one current-thread runtime and one or two
connections. It pre-encodes bursts of 16 small binary messages or two
256 KiB messages in eight fragments each. Setup and shutdown are outside
the steady-state sample. Total TCP and WebSocket handshake time is separate.
Latency runs from the start of a peer burst to each complete payload.
Throughput includes local peer work, scheduling and payload checks.
Each of three repetitions checks the warm-up burst payload before sampling.
A bounded three-significant-digit [Shared histogram](../../../../engine/src/shared/measurement/)
records latencies in nanoseconds outside the timed interval. The reported
percentiles describe closed-loop bursts only. This workload
does not measure exchange latency or TLS throughput.

The WSS example uses an ephemeral loopback certificate and one current-thread
runtime. It compares 16 individually flushed 98-byte writes with one
1568-byte write containing the same frames. Each of five repetitions per
shape excludes setup and 64 warmup bursts, checks 4096 measured bursts and
reports frames/s and burst-start to frame-receipt p50 and p99. Client
receive allocation counts and requested bytes include runtime work during
that interval. Timing includes peer writes and frame checks. TLS write
grouping does not prescribe TCP packet boundaries. The separate duplex
tests force buffered plaintext, interrupted reads and blocked writes.
