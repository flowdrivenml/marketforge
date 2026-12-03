# MarketForge — Tokio & io_uring Network Component Architecture

**Status:** Architectural decision — Planned
**Difficulty:** 4–7/10 for existing runtime integrations
**Scope:** Component SDK, networking, static Builder, execution optimization.
**Objective:** Support interchangeable Tokio and Compio networking implementations without affecting downstream computational components.

## 1. Architectural Decision

Define one logical `WebSocketFeed` component with independently developed implementations:

- `TokioFeed` — Tokio + Linux epoll.
- `CompioFeed` — Compio + Linux io_uring, when supported.

Both implementations must satisfy the same external component contract.

The MarketForge Builder selects an implementation at build time and produces a statically compiled executable.

**Principle:** Different implementations, identical external semantics, no mandatory runtime dispatch.

## 2. Component Structure

    WebSocketFeed Contract
             |
       +-----+-----+
       |           |
       v           v
    TokioFeed   CompioFeed
       |           |
     epoll      io_uring
       |           |
       +-----+-----+
             |
             v
       WebSocket Message
             |
             v
        Exchange Parser
             |
             v
         Normalizer
             |
             v
          OrderBook
             |
             v
          Features
             |
             v
          Strategy

Downstream components must remain independent of networking runtime selection.

## 3. Rust Implementation Structure

Proposed organization:

    components/
      network/
        contracts/
        tokio/
        compio/
      exchanges/
        bybit/
          protocol/
          parser/

Responsibilities:

| Module | Responsibility |
|---|---|
| Network Contracts | Common feed interfaces and semantics |
| Tokio Backend | Tokio TCP/TLS/WebSocket integration |
| Compio Backend | Compio TCP/TLS/WebSocket integration |
| Exchange Protocol | Subscriptions, ACKs, heartbeat policies |
| Exchange Parser | Convert exchange messages into native events |
| Static Builder | Select implementation and generate wiring |

Share exchange protocol logic whenever possible.

Avoid duplicating subscription, acknowledgment, and recovery state machines across network backends.

## 4. Component Contracts

Both networking variants must provide equivalent capabilities.

### Connectivity

- Establish TCP connections.
- Support secure WSS connections.
- Validate TLS certificates.
- Perform WebSocket handshakes.
- Support connection timeouts.
- Handle connection closure.

### WebSocket Protocol

- Process text and binary messages.
- Handle fragmented messages.
- Handle Ping/Pong and Close frames.
- Preserve message ordering.
- Enforce payload size limits.
- Handle partial reads/writes.
- Support bounded buffering.

### Exchange Integration

- Send subscription requests.
- Receive and interpret acknowledgments.
- Handle heartbeat requirements.
- Detect connection failures.
- Support reconnection.
- Restore subscriptions.
- Propagate feed integrity and recovery signals.

### Data Delivery

The computational pipeline receives complete WebSocket messages through a synchronous interface.

Conceptual Rust contract:

```rust
trait MessageConsumer {
    type Error;

    fn on_message(
        &mut self,
        payload: &[u8],
    ) -> Result<(), Self::Error>;
}
```

The networking backend may internally use completely different asynchronous APIs.

The shared contract must also define:

- Connection identity.
- Message ordering.
- Buffer lifetime.
- Error propagation.
- Cancellation behavior.
- Backpressure semantics.

## 5. Static Compilation

The Builder selects exactly one networking implementation for the generated pipeline.

Example configuration:

```toml
[network]
component = "websocket-feed"
implementation = "compio"
```

Conceptual generated structure:

```rust
struct LivePipeline {
    parser: BybitParser,
    book: ArrayOrderBook,
    features: MicrostructureFeatures,
    strategy: AlphaStrategy,
}
```

The selected networking implementation drives this concrete pipeline.

Requirements:

- No runtime backend registry lookup.
- No mandatory `Box<dyn Component>` dispatch.
- No unnecessary network-to-computation channels.
- Direct synchronous downstream processing where appropriate.
- Unselected networking implementations excluded from the final dependency graph where feasible.

Prefer separate backend crates and build-time dependency selection.

Cargo features are additive and can unify across dependencies; avoid relying on mutually exclusive feature flags as the primary backend-selection mechanism.

## 6. io_uring — Important Technical Properties

`io_uring` is a Linux asynchronous I/O interface.

It uses submission and completion rings to coordinate operations between userspace and the kernel.

    Rust Application
          |
          v
    Submission Queue
          |
          v
      Linux Kernel
          |
          v
    Completion Queue
          |
          v
    Rust Application

Unlike epoll readiness notification, io_uring can submit actual I/O operations and receive completion results.

### Important Limitations

- Does not bypass Linux TCP/IP.
- Does not eliminate TLS processing.
- Does not eliminate WebSocket framing.
- Does not automatically provide zero-copy networking.
- Does not guarantee lower latency than epoll.
- Does not automatically remove system calls.
- Does not automatically eliminate allocations.

Performance depends on the actual operations, runtime implementation, and workload.

## 7. io_uring Buffer Ownership

Completion-based I/O requires careful buffer lifetime management.

A buffer submitted to the kernel must remain valid while the operation is outstanding.

Conceptually:

    Allocate / Acquire Buffer
              |
              v
       Submit Read Operation
              |
              v
       Kernel Uses Buffer
              |
              v
       Operation Completes
              |
              v
       Recover Buffer Ownership
              |
              v
       Process Received Data
              |
              v
          Reuse Buffer

Requirements:

- No mutation while the kernel owns a submitted buffer.
- No premature buffer deallocation.
- Safe handling of cancellation.
- Safe handling of partial completions.
- Explicit buffer reclamation.
- No retained references into recycled buffers.

Use the runtime's safe ownership APIs wherever possible.

Do not introduce custom unsafe buffer management without demonstrated performance requirements.

## 8. io_uring Advanced Capabilities

Investigate these optimizations only when supported and relevant.

| Capability | Potential Benefit | Difficulty |
|---|---|---|
| Batched submissions | Reduce I/O submission overhead | Medium |
| Registered buffers | Reduce repeated buffer-management overhead | Medium–High |
| Registered file descriptors | Reduce selected file-reference overhead | Medium |
| Multishot receive | Multiple receive completions per submission | High |
| Provided buffer rings | Kernel selection of reusable receive buffers | High |
| SQPOLL | Poll submission queue using a kernel thread | High |
| Poll-first receive | Avoid an unnecessary initial receive attempt | Medium |
| Zero-copy send | Reduce eligible transmission copies | High |

These are optional capabilities, not requirements for the first Compio implementation.

### Multishot Receive

A single receive submission can produce multiple completions.

Requirements:

- Track operation lifetime.
- Detect final completion.
- Handle errors and cancellation.
- Manage receive-buffer availability.
- Handle buffer exhaustion.
- Ensure correct stream ordering.

### SQPOLL

Can reduce selected submission-related system calls.

Trade-offs:

- Additional CPU consumption.
- Kernel support and permissions.
- Dedicated polling resources.
- Potential contention with market-data processing.

Do not enable by default.

## 9. Kernel and Cloud Compatibility

The Builder and Runner must verify that the target environment supports the selected backend.

Validate:

- Linux kernel version.
- io_uring availability.
- Required io_uring operations.
- Runtime backend capabilities.
- Security restrictions.
- Resource limits.
- AWS EC2 compatibility.

Linux exposes:

    /proc/sys/kernel/io_uring_disabled

The value can restrict io_uring creation.

Compio can use a polling backend in supported configurations.

**Critical:** A successful Compio benchmark does not prove that io_uring was used.

Record and verify the actual I/O driver.

Do not silently treat a polling fallback as an io_uring performance result.

## 10. TLS and WebSocket Integration

Both variants must support equivalent secure WebSocket behavior.

    TCP
     |
     v
    TLS
     |
     v
    WebSocket
     |
     v
    Exchange Message

Compio provides TLS/WebSocket integration, including WebSocket support based on Tungstenite.

Before implementation, verify:

- Supported TLS providers.
- Certificate verification.
- WebSocket protocol compatibility.
- Compression behavior.
- Read/write buffering.
- Ping/Pong handling.
- Fragmentation.
- Cancellation and shutdown.
- API stability and maintenance status.

Do not assume the two backends have identical buffering behavior.

Differences must either be normalized by the contract or explicitly documented.

## 11. Cancellation and Shutdown

io_uring operations may remain in flight when cancellation is requested.

Dropping an async operation does not necessarily mean the underlying kernel operation has completed.

Requirements:

1. Track outstanding operations.
2. Initiate cancellation safely.
3. Handle cancellation completions.
4. Reclaim buffers only when safe.
5. Close connections correctly.
6. Prevent stale completions from affecting reused connection identities.
7. Guarantee deterministic resource cleanup where required.

Test cancellation during:

- TCP connection establishment.
- TLS handshake.
- WebSocket handshake.
- Pending reads.
- Pending writes.
- Reconnection.
- Subscription restoration.
- Shutdown.

## 12. Error Handling and Recovery

Networking variants must preserve equivalent recovery behavior.

    Connection Failure
            |
            v
    Stop Invalid Delivery
            |
            v
    Close / Cancel Operations
            |
            v
    Release Resources
            |
            v
    Reconnect
            |
            v
    Restore Subscriptions
            |
            v
    Reestablish Feed Validity
            |
            v
    Resume Processing

Distinguish:

- Transport failure.
- TLS failure.
- WebSocket protocol failure.
- Exchange subscription failure.
- Market-data sequence gap.
- Component processing failure.

A networking backend must not silently convert failures into successful message delivery.

## 13. Backpressure and Scheduling

A fast network backend is insufficient if downstream processing cannot keep up.

### Preferred

    Network Receive
          |
          v
    Complete Message
          |
          v
    Direct Static Pipeline

No mandatory queue between networking and computation.

### Alternative

    Network Worker
          |
          v
    Bounded Queue
          |
          v
    Processing Worker

Use a thread boundary only when the execution plan requires it.

Define:

- Maximum buffered data.
- Queue capacity.
- Overflow behavior.
- Fairness across connections.
- Maximum processing budget.
- Blocking component behavior.
- Recovery after overload.

Never silently discard critical ordered market-data updates.

## 14. Validation Framework

Both variants must pass the same conformance suite.

### Protocol Tests

- Successful connection.
- TLS verification.
- WebSocket handshake.
- Text/binary frames.
- Fragmented frames.
- Partial reads/writes.
- Ping/Pong.
- Close handshake.
- Malformed messages.
- Buffer limits.

### Exchange Tests

- Subscription ACKs.
- In-place subscription changes.
- Heartbeats.
- Reconnection.
- Subscription restoration.
- Sequence integrity.
- Feed recovery.

### Resource Tests

- Cancellation.
- Shutdown.
- Buffer reclamation.
- Connection cleanup.
- Repeated reconnect cycles.
- Long-running stability.
- Burst traffic.
- Backpressure.

Reuse applicable fixtures and behavioral tests from the previous MarketForge live engine.

The old implementation is a reference, not an architectural dependency.

## 15. Performance Comparison

Compare Tokio and Compio using identical workloads.

### Benchmark Modes

| Mode | Purpose |
|---|---|
| TCP benchmark | Isolate I/O orchestration overhead |
| TLS/WebSocket benchmark | Compare complete network ingress |
| Controlled exchange replay | Compare equivalent market-data workloads |
| Live Bybit connection | Validate real network behavior |

### Metrics

- Packet-to-userspace latency where measurable.
- Network-read-to-message latency.
- TLS/WebSocket processing latency.
- Event-to-decision latency.
- p50/p99/p99.9 latency.
- Throughput.
- CPU cycles per message.
- CPU utilization.
- Allocations per message.
- Bytes copied.
- Context switches.
- Memory usage.
- Buffer exhaustion.
- Connection reliability.

### Experimental Rules

1. Use the same target host.
2. Use compatible compiler optimization profiles.
3. Keep downstream algorithms identical.
4. Control TLS/WebSocket configuration differences.
5. Verify the actual io_uring backend.
6. Include warm-up.
7. Repeat trials.
8. Test sustained traffic and bursts.
9. Validate correctness before comparing speed.
10. Reject improvements that compromise reliability.

A runtime improving TCP throughput but worsening event-to-decision latency is not automatically preferable.

## 16. Optuna Integration

Treat the networking implementation as a categorical build-time parameter.

Example:

```toml
[optimization]
network_backends = ["tokio", "compio"]
objective = "p99_9_event_to_decision"
```

Conceptual workflow:

    Optuna
       |
       v
    Select Backend
       |
       v
    Generate Static Pipeline
       |
       v
    Compile / Reuse Binary
       |
       v
    Execute Benchmark
       |
       v
    Validate Correctness
       |
       v
    Collect Performance Metrics
       |
       v
    Select Next Trial
       |
       v
    Publish Verified Configuration

Additional backend-specific runtime parameters may be optimized independently.

Do not assume identical parameter names imply identical behavior between runtimes.

## 17. Implementation Order

### Phase 1 — Contracts

1. Define `WebSocketFeed` capabilities.
2. Define message delivery semantics.
3. Define buffer ownership.
4. Define lifecycle and cancellation contracts.
5. Define common conformance tests.

### Phase 2 — Tokio

1. Implement Tokio reference backend.
2. Establish working secure WebSocket connectivity.
3. Validate exchange protocol behavior.
4. Establish performance baseline.

### Phase 3 — Compio

1. Implement Compio backend.
2. Verify actual io_uring operation.
3. Integrate TLS/WebSocket.
4. Reuse exchange protocol logic.
5. Pass the same conformance tests.
6. Benchmark against Tokio.

### Phase 4 — Optimization

1. Compare complete ingress latency.
2. Investigate backend-specific buffering.
3. Investigate advanced io_uring capabilities.
4. Integrate implementation selection into Optuna.
5. Publish validated backend profiles.

## 18. Architectural Rules

- Networking backends are interchangeable implementations of one logical component.
- Backend selection occurs before compilation.
- Computational components remain runtime-independent.
- Preserve static downstream execution.
- Avoid mandatory IPC and queues.
- Share exchange protocol logic.
- Preserve event ordering and recovery.
- Verify actual io_uring usage.
- Treat advanced io_uring operations as optional optimizations.
- Never assume io_uring is faster than epoll.
- Benchmark on the intended deployment environment.
- Preserve implementation and benchmark provenance.

## 19. Decision

**MarketForge Live will support statically selectable networking implementations, initially Tokio and Compio.**

Tokio provides the correctness and performance baseline.

Compio provides an alternative execution backend for evaluating Linux io_uring.

Both must satisfy the same external contract and conformance requirements.

The Builder selects the implementation, while Optuna evaluates performance.

Downstream components must not depend on the selected async runtime.

**Goal:** Enable empirical networking optimization without coupling MarketForge's computational architecture to Tokio, io_uring, or any particular asynchronous I/O implementation.

## References

- Compio documentation — docs.rs/compio
- Compio WebSocket integration — docs.rs/compio/latest/compio/ws/
- Compio driver — docs.rs/compio-driver
- Tokio — docs.rs/tokio
- Tokio Tungstenite — docs.rs/tokio-tungstenite
- Linux io_uring — man7.org/linux/man-pages/man7/io_uring.7.html
- Linux io_uring multishot — man7.org/linux/man-pages/man7/io_uring_multishot.7.html
- Cargo features — doc.rust-lang.org/cargo/reference/features.html
- Linux io_uring security configuration — docs.kernel.org/admin-guide/sysctl/kernel.html
