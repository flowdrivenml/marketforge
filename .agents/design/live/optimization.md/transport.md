# TCP/TLS/WebSocket Optimization

**Status:** Planned investigation
**Objective:** Minimize ingress latency, allocations, copies, and
buffering while preserving protocol correctness.

## Architecture

    TCP → TLS → WebSocket → Exchange Parser → Static Pipeline

Retain Tokio, rustls, and Tungstenite as the initial baseline.

Logical protocol boundaries do not require independent runtime
components, intermediate allocations, or thread transitions.

## Optimization Candidates

| Optimization | Estimated Potential | Difficulty |
|---|---|---:|
| TCP socket tuning | Small–moderate | 2/10 |
| WebSocket buffer tuning | Small–moderate | 2/10 |
| WebSocket flushing | Small–moderate | 3/10 |
| TLS cryptographic provider | Small–moderate | 3/10 |
| Compression configuration | Workload-dependent | 4/10 |
| Eliminate intermediate conversions | Moderate | 4/10 |
| Reusable transport buffers | Moderate | 5/10 |
| Reduce TLS/WebSocket copying | Moderate–large | 7/10 |
| Unbuffered TLS | Potentially large | 8/10 |
| Specialized WebSocket decoding | Uncertain–large | 9/10 |
| Fused TLS/WebSocket/parser processing | Potentially large | 9/10 |

Potential improvements are qualitative estimates, not measured results.

## Configuration Boundary

Startup-configurable TCP and WebSocket parameters belong to
`runtime-architecture.md`.

Configuration experiments belong to `optimizer/studies/tokio-latency.md`.

Do not duplicate their parameter definitions or optimization workflows.

Expose additional supported transport parameters through TOML
when their implementations become available.

## TLS Optimization

- Compare rustls cryptographic providers: `aws-lc-rs`, `ring`.
- Evaluate hardware cryptographic acceleration.
- Reuse encrypted and decrypted buffer storage.
- Minimize unnecessary data copying.
- Investigate the rustls unbuffered API when justified.

Preserve certificate validation, handshake state, partial-record
handling, nonblocking I/O semantics, and buffer ownership.

Measure decryption latency, cycles/byte, allocations, and copied bytes.

## WebSocket Optimization

- Minimize message assembly and representation conversions.
- Reuse message and framing buffers.
- Evaluate supported compression mechanisms.
- Investigate specialized framing only after profiling.

Preserve fragmentation, partial reads/writes, Ping/Pong,
Close handling, message ordering, and size limits.

## Cross-Layer Data Movement

    TCP Receive
        → Reusable Buffer
        → TLS Decryption
        → WebSocket Payload
        → Borrowed Parser Input
        → Native Market Event

- Prefer borrowing and reusable storage.
- Avoid unnecessary `Bytes → String → JSON Value → Event` conversions.
- Support direct canonical event construction.
- Minimize cloning and unnecessary thread handoffs.
- Preserve explicit ownership and buffer lifetimes.

Zero-copy processing is not universally achievable.
Minimize necessary data movement without weakening correctness.

Protocol fusion is an implementation optimization, not permission
to eliminate logical validation requirements.

## Implementation Compatibility

Alternative implementations must preserve:

- Transport and protocol semantics.
- Buffer ownership and lifetime guarantees.
- Bounded buffering and backpressure.
- Exchange subscription and heartbeat behavior.
- Connection recovery and feed integrity.

Introduce independently replaceable transport layers only when
actual implementation requirements justify their separation.

## Verification

Use identical representative workloads:

- Trades, depth deltas, and large snapshots.
- Fragmented WebSocket messages and partial TLS records.
- Multiple connections, sustained traffic, and bursts.
- Reconnection and recovery.

Measure:

- TCP-read-to-decoded-message latency.
- TLS and WebSocket stage latency.
- Complete ingress and event-processing latency: p50/p99/p99.9.
- Allocations, copied bytes, and CPU cycles per message.
- Throughput, resource consumption, and connection reliability.

Include all production-required copying and buffer preparation
in end-to-end comparisons.

Establish behavioral equivalence before accepting performance gains.

## Investigation Sequence

1. Profile existing transport implementations.
2. Reuse validated Tokio configuration-study results.
3. Identify unnecessary allocations and conversions.
4. Compare TLS cryptographic providers.
5. Introduce reusable buffers where beneficial.
6. Optimize cross-layer data movement.
7. Investigate unbuffered TLS.
8. Investigate specialized framing and protocol fusion if justified.
9. Validate improvements under authorized real exchange traffic.

## Decision

Preserve existing networking libraries as the baseline.
Introduce alternative implementations only when empirical evidence
justifies their additional complexity.

Keep implementation selection static and configuration selection
external to the production hot path.

## References

- [Tokio](https://docs.rs/tokio/)
- [Tokio Tungstenite](https://docs.rs/tokio-tungstenite/)
- [Tungstenite Configuration](https://docs.rs/tungstenite/latest/tungstenite/protocol/struct.WebSocketConfig.html)
- [Rustls](https://docs.rs/rustls/)
- [Rustls Unbuffered API](https://docs.rs/rustls/latest/rustls/unbuffered/)
- [Linux TCP](https://man7.org/linux/man-pages/man7/tcp.7.html)
- [WebSocket RFC 6455](https://www.rfc-editor.org/rfc/rfc6455)
