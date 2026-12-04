# MarketForge — TCP/TLS/WebSocket Optimization

**Status:** Planned investigation
**Scope:** Network transport and protocol processing.
**Objective:** Minimize ingress latency, allocations, copies, buffering, and jitter without compromising protocol correctness.

## 1. Architecture

    Tokio Runtime           ← Async scheduling and I/O readiness
         │
         ▼
    TCP Socket              ← Kernel networking and buffering
         │
         ▼
    TLS (rustls)            ← Decryption and TLS record processing
         │
         ▼
    WebSocket (tungstenite) ← Framing, buffering, message assembly
         │
         ▼
    Exchange Parser         ← JSON/binary decoding
         │
         ▼
    Static Rust Pipeline

Tokio manages asynchronous execution. TCP, TLS, and WebSocket processing are separate layers with independent optimization opportunities.

## 2. Optimization Opportunities

Ranked approximately by ascending potential improvement. Actual gains depend on profiling.

| # | Optimization | Potential Gain | Difficulty |
|---|---|---|---|
| 1 | TCP socket tuning | Small–Moderate | 2/10 |
| 2 | WebSocket buffer tuning | Small–Moderate | 2/10 |
| 3 | WebSocket flushing optimization | Small–Moderate | 3/10 |
| 4 | TLS cryptographic provider selection | Small–Moderate | 3/10 |
| 5 | Compression configuration | Workload-dependent | 4/10 |
| 6 | Eliminate intermediate conversions | Moderate | 4/10 |
| 7 | Reusable transport buffers | Moderate | 5/10 |
| 8 | Reduce TLS/WebSocket memory copying | Moderate–Large | 7/10 |
| 9 | Unbuffered TLS integration | Potentially Large | 8/10 |
| 10 | Specialized WebSocket decoding | Uncertain–Large | 9/10 |
| 11 | Fused TLS → WebSocket → Parser processing | Potentially Large | 9/10 |

These are qualitative estimates, not measured speedups.

## 3. TCP Optimization

**Parameters:**
- `TCP_NODELAY`: Reduce latency of small outgoing writes.
- `SO_RCVBUF`: Optimize kernel receive buffering.
- `SO_SNDBUF`: Optimize outgoing buffering.
- TCP keepalive: Improve failure detection, not processing speed.

**Difficulties:** Kernel/application buffering interactions, burst handling, backpressure, socket configuration compatibility.

**Validation:** Receive latency, outgoing write latency, throughput, backlog, CPU consumption.

## 4. TLS Optimization

**Mechanisms:**
- Benchmark `rustls` cryptographic providers (`aws-lc-rs`, `ring`).
- Exploit supported CPU cryptographic acceleration.
- Investigate reusable TLS buffers.
- Reduce unnecessary encrypted/decrypted data copies.
- Evaluate the `rustls` unbuffered API.

**Difficulties:** Partial TLS records, handshake state, buffer ownership, nonblocking I/O integration, correctness under fragmented reads.

**Validation:** Decryption latency, cycles/byte, allocations, copied bytes, handshake correctness.

## 5. WebSocket Optimization

**Mechanisms:**
- Tune `read_buffer_size`.
- Tune `write_buffer_size`.
- Configure `max_write_buffer_size` for backpressure.
- Evaluate message/frame buffer limits.
- Optimize outgoing flush behavior.
- Avoid unnecessary message conversions and allocations.
- Benchmark compression where supported.
- Investigate specialized framing only if justified.

**Difficulties:** Fragmentation, partial messages, Ping/Pong, Close frames, subscription handling, reconnection, memory ownership, protocol compliance.

**Validation:** Frame-processing latency, allocations/message, throughput, p99/p99.9, connection stability.

## 6. Cross-Layer Optimization

**Goal:** Reduce unnecessary intermediate representations and memory movement.

    TCP Receive
        ↓
    Reusable Buffer
        ↓
    TLS Decryption
        ↓
    WebSocket Payload
        ↓
    Borrowed Exchange Message
        ↓
    Specialized Parser
        ↓
    Native Market Event

**Investigate:**
- Shared/reusable buffer ownership.
- Borrowed message representations.
- Avoiding `Bytes → String → JSON Value → Event` conversions.
- Direct parsing into native event structures.
- Eliminating unnecessary clones.
- Inline processing without additional thread handoffs.

**Difficulties:** Rust lifetimes, partial protocol records, safe buffer reuse, stateful processing, cross-layer API compatibility.

Zero-copy processing is not universally achievable; minimize unnecessary copies rather than eliminating all copying.

## 7. Relationship to Tokio Optimization Study

### Existing Tokio Study

Focuses on configuration tuning using Optuna:

- Runtime flavor and worker count.
- Event and queue polling intervals.
- I/O event batch limits.
- TCP socket configuration.
- WebSocket buffer sizes.
- Outgoing flush behavior.

### This Investigation

Focuses on implementation efficiency:

- TLS processing and cryptographic providers.
- WebSocket framing and message assembly.
- Compression behavior.
- Buffer ownership and reuse.
- Memory allocations and copying.
- Cross-layer integration.
- Alternative protocol implementations.

**Rule:** Do not duplicate configuration experiments already covered by the Tokio study.

Configuration-only experiments can use the existing Optuna harness. Implementation changes require separate correctness and performance validation.

## 8. Testing Requirements

Benchmark using identical workloads:

- Small trade messages.
- Large depth snapshots.
- Incremental order-book updates.
- Multiple simultaneous connections.
- Fragmented WebSocket messages.
- Partial TLS records.
- Sustained traffic and bursts.
- Reconnection and recovery.

**Metrics:**
- TCP-read-to-decoded-message latency.
- TLS decryption latency.
- WebSocket framing latency.
- Allocations/message.
- Bytes copied/message.
- CPU cycles/message.
- Throughput.
- p50/p99/p99.9 latency.
- Protocol correctness and connection reliability.

Measure individual stages and complete ingress performance.

## 9. Integration with Component Architecture

Treat networking and protocol implementations as interchangeable infrastructure components.

    Transport Component
           │
           ▼
       TLS Component
           │
           ▼
     WebSocket Component
           │
           ▼
      Parser Component
           │
           ▼
    Static Live Pipeline

Requirements:
- Common transport/protocol contracts.
- Static implementation selection where practical.
- Compatible buffer ownership.
- Independent component tests.
- Cross-component integration tests.
- No mandatory IPC or dynamic dispatch in the critical path.
- Preserve existing exchange-management and recovery behavior.

## 10. Investigation Order

1. Profile existing TCP/TLS/WebSocket processing.
2. Reuse results from the Tokio Optuna configuration study.
3. Identify unnecessary allocations and conversions.
4. Benchmark TLS cryptographic providers.
5. Introduce reusable buffers where beneficial.
6. Optimize cross-layer data movement.
7. Investigate unbuffered TLS.
8. Consider specialized framing implementations only if profiling justifies them.
9. Validate improvements under real exchange traffic.

## Decision

**Keep Tokio and existing networking libraries as the baseline.**

Investigate TCP/TLS/WebSocket implementation efficiency separately from Tokio runtime scheduling.

Only introduce alternative implementations when benchmarks demonstrate improvements without sacrificing correctness or reliability.

**Goal:** Minimize the cost of transforming encrypted network bytes into native MarketForge events while preserving the statically compiled component architecture.

## References

- Tokio: https://docs.rs/tokio/latest/tokio/
- Tokio Tungstenite: https://docs.rs/tokio-tungstenite/latest/tokio_tungstenite/
- Tungstenite Configuration: https://docs.rs/tungstenite/latest/tungstenite/protocol/struct.WebSocketConfig.html
- Rustls: https://docs.rs/rustls/latest/rustls/
- Rustls Unbuffered API: https://docs.rs/rustls/latest/rustls/unbuffered/
- Linux TCP: https://man7.org/linux/man-pages/man7/tcp.7.html
- WebSocket RFC 6455: https://www.rfc-editor.org/rfc/rfc6455
