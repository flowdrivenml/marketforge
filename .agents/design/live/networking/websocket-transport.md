# WebSocket Transport

## 1. Component Definition

WebSocket transport is an independently selectable connectivity component family responsible for bidirectional WebSocket communication over a single physical connection.

```text
TCP → TLS → WebSocket → Exchange Protocol → Financial Processing
└───────────────────┘
  Transport component
```

TCP, TLS and WebSocket framing remain internal implementation layers. Independent component boundaries between these layers should be introduced only when concrete requirements justify them.

Preserve opportunities for cross-layer optimization, buffer reuse and allocation avoidance.

The transport remains independent of exchange-specific financial semantics.

## 2. Component Boundaries

| Responsibility | Owner |
|---|---|
| TCP connectivity | Transport |
| TLS negotiation and encryption | Transport |
| WebSocket handshake and framing | Transport |
| WebSocket protocol control frames | Transport |
| Message reception and transmission | Transport |
Logical boundaries do not require independent tasks, threads, queues or intermediate allocations.

## 3. Implementation Variants

| Implementation | Networking stack | Status |
|---|---|---|
| Tokio WebSocket | Tokio, rustls, Tungstenite | Initial reference implementation |
| Compio WebSocket | Compio with compatible TLS and WebSocket libraries | Experimental alternative |
| Specialized WebSocket | Optimized buffering, framing or protocol fusion | Future investigation |

All implementations satisfy equivalent transport contracts.

Backend selection is resolved statically during composition and compilation.

Do not assume completion-based I/O, specialized framing or alternative TLS implementations outperform the reference implementation without empirical evidence.

## 4. Connection and Subscription Model

Each transport instance owns one physical WebSocket connection.

A physical connection may carry one or multiple native subscriptions, subject to exchange protocol constraints.

A compiled pipeline may contain multiple transport instances sharing the same networking runtime.

Distinguish:

- Physical connection.
- Native subscription.
- Native feed.
- Logical financial stream.

A native subscription may produce multiple logical financial observations.

Dedicated, multiplexed and partitioned connection allocation are composition and execution-planning concerns.

Do not introduce separate single-subscription and multi-subscription transport contracts.

Multiple physical connections do not inherently require multiple threads.

## 5. Transport Contract

| Capability | Required semantics |
|---|---|
| Connection | Establish connectivity and complete the applicable handshake. |
| Reception | Deliver complete, ordered text and binary messages. |
| Transmission | Transmit supported application and protocol-control messages. |
| Protocol integrity | Preserve fragmentation, Ping/Pong and Close semantics. |
| Resource safety | Enforce applicable message, frame and buffering limits. |
| Cancellation | Preserve defined state and resource guarantees following cancellation. |
| Security | Preserve certificate and endpoint identity validation. |
| Failure | Expose typed failures without silent data loss. |
| Shutdown | Terminate the connection and release owned resources. |

Transport connectivity does not establish subscription readiness or financial state validity.

Preserve explicit backpressure and failure semantics.

### 5.1 Accounting for received messages

The [Tokio transport](../../../../workshop/components/connectivity/websocket/README.md#input-ordering)
can read ahead while a send is blocked. Its
[`receive_observed`](../../../../workshop/components/connectivity/websocket/src/lib.rs)
can announce a queued Ping or Close before the automatic reply finishes.
Cancelling and resuming a receive can repeat that announcement. A read,
a control notification and a message returned to the caller therefore
describe different events.

**Implemented for bounded trade capture.**
[`run_controlled`](../../../../engine/src/live/live_trades.rs) calls
`InputPolicy::charge` once for each complete non-Close message returned
by the transport when accounting is enabled. This precedes classification.
A fragmented message contributes one payload.
Use the UTF-8 byte length of Text and the payload length of Binary,
Ping and Pong. Empty payloads of these kinds still cost one message.
Close ends the session without a charge. Preserve the automatic replies,
the request input boundary and the original receipt observation.

The [collector policy](../infrastructure/collector-implementation.md#22-limits-for-one-acquisition)
can limit which returned payloads enter processing. The transport may
already have buffered or answered an input that exceeds the allowance.
This accounting excludes framing, handshake traffic, outgoing messages
and data still in the transport. Keep the transport's per-frame,
per-message, buffering and operation limits in force independently.

## 6. Interface Requirements

Support implementation-specific message representations, including borrowed payloads and owned messages.

Illustrative SDK interface:

```rust
pub trait WebSocketReceive {
    type Message<'a>
    where
        Self: 'a;

    type Error;

    async fn receive(&mut self)
        -> Result<Self::Message<'_>, Self::Error>;
}
```

The concrete interface must account for cancellation safety, simultaneous read/write progress, control-frame servicing and buffer lifetimes.

Do not impose:

- Tokio, Compio or Tungstenite types as universal contract types.
- Mandatory boxed futures.
- Mandatory `Send`, `Sync` or `'static` bounds.
- Mandatory channels or task spawning.
- Unnecessary payload copying or serialization.
- Runtime backend selection.

Concurrency constraints follow the selected execution topology.

## 7. Configuration Architecture

Distinguish shared transport configuration from backend-specific runtime configuration.

```text
WebSocket Transport
├── Shared configuration
│   ├── TCP
│   ├── TLS
│   ├── WebSocket
│   └── Operation deadlines
└── Backend-specific configuration
    ├── Tokio
    └── Compio
        └── io_uring
```

Shared parameters must retain equivalent semantics across implementations wherever supported.

Backend-specific parameters must not be forced into artificial universal abstractions.

Runtime scheduler configuration belongs to the runtime instance, not individual connections.

### 7.1 TCP Parameters

| Parameter | Responsibility |
|---|---|
| `nodelay` | Nagle algorithm control. |
| `recv_buffer_bytes` | Kernel receive-buffer capacity. |
| `send_buffer_bytes` | Kernel send-buffer capacity. |
| `keepalive` | TCP failure detection. |
| `keepalive_idle` | Idle period preceding keepalive probes. |
| `keepalive_interval` | Interval between probes. |
| `keepalive_retries` | Permitted failed probes. |
| `connect_timeout` | Connection establishment deadline. |
| `local_address` | Local source address selection. |
| `tcp_quickack` | Linux-specific acknowledgment behaviour. |
| `tcp_busy_poll` | Linux-specific busy polling. |

Advanced socket options require platform compatibility and empirical justification.

Record effective socket settings where observable.

### 7.2 TLS Parameters

| Parameter | Responsibility |
|---|---|
| `tls_provider` | Cryptographic provider selection. |
| `tls_session_resumption` | Subsequent handshake optimization. |
| `handshake_timeout` | Applicable initialization deadline. |

Cryptographic provider selection may require structural specialization or build-level dependency selection.

Certificate and endpoint validation are mandatory security guarantees, not optimization variables.

### 7.3 WebSocket Parameters

| Parameter | Responsibility |
|---|---|
| `read_buffer_size` | Receive-buffer capacity. |
| `write_buffer_size` | Outgoing buffering threshold. |
| `max_write_buffer_size` | Maximum pending outgoing buffering. |
| `max_message_size` | Incoming message size limit. |
| `max_frame_size` | Incoming frame size limit. |
| `flush_policy` | Outgoing write and flush behaviour. |
| `compression` | Negotiated compression where supported. |
| `write_timeout` | Outgoing operation deadline. |
| `close_timeout` | Shutdown deadline. |

Buffering semantics may differ across WebSocket libraries.

Message and frame limits are resource-safety constraints, not unrestricted optimization parameters.

### 7.4 Tokio Parameters

| Parameter | Responsibility |
|---|---|
| `runtime_flavor` | Current-thread or multithreaded scheduler. |
| `worker_threads` | Runtime worker count. |
| `event_interval` | I/O and timer polling interval. |
| `global_queue_interval` | Global task-queue polling interval. |
| `max_io_events_per_tick` | I/O event processing budget. |
| `max_io_events_per_busy_tick` | I/O processing budget during runnable work, where supported. |
| `max_blocking_threads` | Blocking worker limit. |
| `disable_lifo_slot` | Experimental scheduler configuration. |

Validate parameter applicability against the selected runtime flavor, dependency version and supported API configuration.

### 7.5 Compio Parameters

| Parameter | Responsibility |
|---|---|
| `event_interval` | External event polling interval. |
| `local_queue_size` | Initial local scheduling queue capacity. |
| `sync_queue_size` | Cross-thread wake-up queue capacity. |
| `capacity` | Proactor submission/event capacity. |
| `cqsize` | Completion queue capacity. |
| `thread_pool_limit` | Internal blocking worker limit. |
| `sqpoll_idle` | Kernel submission polling configuration. |
| `sqpoll_cpu` | Submission polling thread affinity. |
| `single_issuer` | Single-submitter optimization. |
| `coop_taskrun` | Cooperative kernel task execution. |
| `taskrun_flag` | Task-work notification. |
| `defer_taskrun` | Deferred kernel task execution. |

Validate kernel compatibility, driver availability, feature requirements and parameter interactions.

Keep advanced io_uring mechanisms optional.

Verify the actual I/O driver during benchmarking.

### 7.6 Configuration Policy

The parameter inventory defines candidate implementation capabilities, not a finalized configuration schema.

- Verify API availability against pinned dependencies.
- Expose only implemented and supported parameters.
- Reject unsupported parameters and invalid combinations.
- Resolve and validate configuration before connection or runtime construction.
- Preserve requested and effective configuration for reproducibility.
- Avoid per-message configuration resolution.
- Do not require recompilation for ordinary operational parameter changes.
- Keep optimization search spaces separate from configuration definitions.

## 8. Legacy Live Reuse

Develop transport implementations independently of legacy Live architecture. Prioritize protocol correctness, minimal execution overhead and explicit resource ownership. Legacy code and tests may be consulted for relevant behavioural knowledge but impose no implementation or architectural requirements.

## 9. Conformance

Maintain shared transport conformance suites covering:

- Connection establishment and handshake validation.
- Text and binary message transmission.
- Message ordering and fragmentation.
- Partial reads and writes.
- Protocol control frames.
- Frame and message size limits.
- Backpressure and resource exhaustion.
- Cancellation and failure propagation.
- Connection termination and resource cleanup.

Reuse applicable legacy integration tests from:

`engine/tests/live/integration/websocket/`

Exchange-specific subscription, heartbeat and financial recovery verification remain separate contractual concerns.

## 10. Benchmarking

Compare implementations using equivalent transport guarantees and representative workloads.

| Metric | Measurement objective |
|---|---|
| Ingress latency | Defined receive boundary to available WebSocket payload. |
| Tail latency | Behaviour under bursts and competing connections. |
| Throughput | Sustained messages and bytes per second. |
| CPU cycles | Computational cost per message or byte. |
| Allocations | Allocation frequency and volume. |
| Data movement | Payload copying and buffer conversions. |
| Resource consumption | Memory, threads and scheduling costs. |
| Reliability | Connection stability under representative workloads. |

Include individual and multiple physical connections, fragmented messages, small trade messages and large depth snapshots.

Separate initialization, handshake and steady-state measurements.

Reuse Workshop benchmarking infrastructure and established measurement libraries.

## 11. Implementation Sequence

1. Establish the transport contract.
2. Reuse or adapt the existing Tokio implementation.
3. Introduce validated transport and Tokio runtime configuration.
4. Establish reusable conformance and benchmark workloads.
5. Establish reference performance profiles.
6. Optimize supported initialization parameters.
7. Introduce Compio when comparative investigation is justified.
8. Investigate advanced transport optimizations according to measured bottlenecks.

## 12. Builder Integration

Builder may jointly optimize:

- Transport implementation.
- Networking runtime configuration.
- Number of physical connections.
- Subscription allocation.
- Connection-to-thread placement.
- Communication boundaries.
- Supported transport parameters.

Optimization remains constrained by protocol correctness, exchange restrictions, resource budgets and component compatibility.

Reuse compiled executables for initialization-only configuration experiments.

## Related Documents

- [Builder networking runtime selection](../../workshop/builder/DESIGN.md#63-networking-runtime-selection)
- [TCP/TLS/WebSocket Optimization](../optimization/transport.md)

## Status

Component architectural design established.

Concrete SDK signatures, supported parameter ranges, dependency APIs and optimal configurations must be established during implementation and verification.

No further preliminary architectural investigation is required before developing the initial Tokio implementation.

### Configuration Ownership and Reusability

Separate configuration definitions, reusable profiles and instance-specific parameters.

#### Configuration Definitions

Configuration types, defaults and validation belong to the corresponding component family or implementation.

Proposed source organization:

```text
workshop/components/connectivity/websocket/
├── config/
│   ├── tcp.rs
│   ├── tls.rs
│   └── common.rs
└── implementations/
    ├── tokio/
    │   └── config.rs
    └── compio/
        └── config.rs
```

Share configuration definitions only where parameter semantics are equivalent. Backend-specific parameters remain implementation-owned.

#### Configuration Profiles

Reusable parameter sets belong to Workspace, independently of component source code.

```text
workspace/config/profiles/
├── tcp/
├── tls/
├── websocket/
└── runtime/
    ├── tokio/
    └── compio/
```

Multiple component instances and pipelines may reference the same profiles.

Illustrative pipeline configuration:

```toml
[runtimes.network]
backend = "tokio"
profile = "tokio/low-latency"

[components.transport_1]
implementation = "websocket.tokio"
runtime = "network"
tcp_profile = "low-latency"
websocket_profile = "default"

[components.transport_2]
implementation = "websocket.tokio"
runtime = "network"
tcp_profile = "low-latency"
websocket_profile = "default"
```

#### Responsibility Separation

| Domain | Responsibility |
|---|---|
| Component | Configuration types, defaults and validation. |
| Workspace | Reusable parameter profiles and instance overrides. |
| Registry | Configuration schemas and supported parameters. |
| Builder | Profile resolution, compatibility validation and structural specialization. |
| Executable | Resolved typed parameters and operational state. |

Configuration reuse must not imply shared mutable runtime state.

Resolve profile references before execution. Runtime configuration lookup in the transport hot path is prohibited.

Directory structures and TOML schemas are illustrative. General profile resolution, precedence and identity mechanisms remain subject to Builder architecture.
