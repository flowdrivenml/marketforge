# Networking Runtime Architecture

**Status:** Planned
**Difficulty:** 4–7/10
**Objective:** Statically selectable networking implementations with
configurable runtime parameters and runtime-independent computation.

## Backend Variants

| Implementation | I/O Mechanism | Role |
|---|---|---|
| TokioFeed | epoll readiness | Initial reference backend |
| CompioFeed | io_uring completion, where supported | Experimental alternative |

Use Tokio initially. Introduce Compio when comparative benchmarking
is justified. Do not assume io_uring outperforms epoll.

## Architecture

    TCP → TLS → WebSocket → Exchange Protocol → Static Pipeline

- Select concrete networking implementations before compilation.
- Share exchange subscription, heartbeat, and recovery logic.
- Deliver complete WebSocket messages through synchronous Rust interfaces.
- Keep downstream computation independent of asynchronous runtimes.
- Prefer direct calls without mandatory queues, IPC, or serialization.
- Exclude unselected backend dependencies where feasible.
- Account for additive Cargo feature resolution.

Introduce common interfaces through actual implementation requirements.

## Runtime Configuration

Expose supported networking parameters through TOML configuration
loaded during executable initialization.

Separate:

- Compile-time backend selection.
- Backend-specific runtime configuration.
- TCP configuration.
- WebSocket configuration.
- Host-level deployment configuration.

The same compiled executable must support multiple valid runtime
configurations without recompilation.

Resolve configuration before constructing runtimes and connections.
Do not introduce per-message configuration lookup or dynamic dispatch.

Configuration keys must correspond to implemented capabilities.

Reject unsupported parameters, invalid combinations, and incompatible
backend configurations rather than silently ignoring them.

Omitted parameters retain the established baseline defaults.

Record requested and effective configurations for reproducibility.

## Tokio Configuration

| Parameter | Responsibility |
|---|---|
| Runtime flavor | Current-thread or multithread scheduling |
| `worker_threads` | Runtime worker count |
| `event_interval` | Scheduler interval between external-event polls |
| `global_queue_interval` | Global task-queue polling interval |
| `max_io_events_per_tick` | Maximum I/O event batch |
| `max_io_events_per_busy_tick` | I/O batch while runnable tasks remain |

Illustrative TOML:

~~~toml
[network.tokio]
runtime = "multi_thread"
worker_threads = 2
event_interval = 31
global_queue_interval = 31
max_io_events_per_tick = 128
max_io_events_per_busy_tick = 8
~~~

Map supported parameters to `tokio::runtime::Builder`.

Validate runtime-specific parameter applicability.
Worker count does not determine computational pipeline topology.

Runtime flavor changes require runtime reconstruction, normally
through restarting the executable.

## Compio Configuration

| Parameter | Responsibility |
|---|---|
| `event_interval` | External-event polling interval |
| `local_queue_size` | Initial local scheduling queue size |
| `sync_queue_size` | Cross-thread wake-up queue capacity |
| `capacity` | Proactor submission/event queue capacity |
| `cqsize` | io_uring completion queue capacity |
| `thread_pool_limit` | Internal blocking worker limit |
| `sqpoll_idle_ms` | Optional SQPOLL activation and idle duration |
| `single_issuer` | Single-submitter optimization |
| `coop_taskrun` | Cooperative kernel task execution |
| `taskrun_flag` | Task-run notification |
| `defer_taskrun` | Deferred kernel task execution |

Illustrative TOML:

~~~toml
[network.compio]
event_interval = 31
local_queue_size = 256
sync_queue_size = 256

[network.compio.io_uring]
capacity = 256
cqsize = 512
~~~

Map supported parameters to Compio RuntimeBuilder and ProactorBuilder.

Introduce advanced parameters only when their implementation,
kernel compatibility, and parameter interactions are established.

Keep SQPOLL disabled by default.

Do not assume equivalent parameter names imply equivalent
scheduling behavior between Tokio and Compio.

## TCP Configuration

Expose supported socket parameters independently of the selected
networking backend.

| Parameter | Responsibility |
|---|---|
| `nodelay` | Disable Nagle buffering for outgoing writes |
| `recv_buffer_bytes` | Socket receive-buffer capacity |
| `send_buffer_bytes` | Socket send-buffer capacity |
| `keepalive` | Connection failure detection |

Illustrative TOML:

~~~toml
[network.tcp]
nodelay = true
recv_buffer_bytes = 262144
send_buffer_bytes = 131072
keepalive = true
~~~

Apply settings at the appropriate socket lifecycle boundary.
Record effective socket configuration where observable.

## WebSocket Configuration

| Parameter | Responsibility |
|---|---|
| `read_buffer_size` | Receive-buffer capacity |
| `write_buffer_size` | Outgoing buffering threshold |
| `max_write_buffer_size` | Maximum outgoing buffering |
| `max_message_size` | Incoming message limit |
| `max_frame_size` | Incoming frame limit |
| `flush_policy` | Outgoing write/flush behavior |

Illustrative TOML:

~~~toml
[network.websocket]
read_buffer_size = 65536
write_buffer_size = 0
max_write_buffer_size = 1048576
max_message_size = 16777216
max_frame_size = 16777216
flush_policy = "immediate"
~~~

Map configuration to the selected WebSocket implementation.

Flush policies are MarketForge-level behavior, not necessarily
native library configuration fields.

Preserve protocol correctness and mandatory control-message handling.

Message and frame limits are safety constraints, not unrestricted
performance optimization parameters.

## Configuration Policy

The preceding TOML schemas and values are illustrative,
not finalized interfaces or measured optimal settings.

- Verify API availability against pinned dependency versions.
- Expose parameters incrementally.
- Preserve backend-specific capabilities.
- Avoid universal abstractions that conceal meaningful differences.
- Do not require recompilation for ordinary initialization parameters.
- Keep configuration parsing and validation outside processing hot paths.

## Protocol Compatibility

Preserve equivalent behavior across networking implementations:

- TCP/TLS connectivity and certificate validation.
- WebSocket framing, fragmentation, Ping/Pong, and closure.
- Message ordering, size limits, and bounded buffering.
- Subscription acknowledgments and restoration.
- Connection identity, error propagation, and feed invalidation.
- Cancellation, recovery, and resource cleanup.

Transport reconnection alone does not establish restored market-data validity.

Reuse applicable legacy Live protocol logic, fixtures, and regression tests.

## Buffer Ownership

- Prefer borrowed payloads and reusable storage.
- Preserve buffer validity throughout outstanding I/O operations.
- Reclaim buffers only after safe completion or cancellation.
- Prevent stale completions from affecting replacement connections.
- Handle partial reads/writes and buffer exhaustion explicitly.
- Prefer runtime-provided safe ownership APIs.

Completion-based I/O does not automatically provide zero-copy networking,
allocation-free execution, or lower latency.

## Advanced io_uring Investigations

| Mechanism | Potential Benefit |
|---|---|
| Batched submissions | Reduced submission overhead |
| Registered buffers | Reduced buffer-management overhead |
| Registered descriptors | Reduced file-reference overhead |
| Multishot receive | Multiple completions per submission |
| Provided buffer rings | Reusable receive-buffer selection |
| SQPOLL | Reduced submission-related system calls |
| Poll-first receive | Avoid unnecessary initial receive attempts |
| Zero-copy send | Reduced eligible transmission copies |

These are optional implementation capabilities, not necessarily
ordinary configuration parameters.

Introduce only after baseline measurements justify investigation.

## Deployment Compatibility

Verify kernel, driver, runtime, permissions, resource limits,
TLS/WebSocket support, and required io_uring operations.

Inspect `/proc/sys/kernel/io_uring_disabled` where applicable.

Verify the actual I/O driver during benchmarking.
Do not classify a polling fallback as an io_uring result.

## Execution Topology

Prefer direct network-to-computation execution initially.

Introduce dedicated networking workers only when justified.

Cross-worker communication must preserve ordering, ownership,
freshness, bounded buffering, and overload semantics.

Physical topology belongs to Builder.
CPU placement and host scheduling belong to Runner.

## Optimizer Integration

    Optimizer
        ↓
    Generate TOML configuration
        ↓
    Validate configuration
        ↓
    Launch existing executable
        ↓
    Benchmark
        ↓
    Record results
        ↓
    Next trial

Reuse compiled executables for initialization-only parameter changes.

Recompile only when backend, compiled capabilities, or static
pipeline composition changes.

The networking implementation exposes supported parameters.
The Optimizer defines candidate values, search spaces, constraints,
trial budgets, and optimization objectives.

## Verification

Compare equivalent configurations using:

- Controlled TCP and TLS/WebSocket workloads.
- Identical market-data replay.
- Sustained and burst traffic.
- Authorized real exchange acceptance tests.

Measure ingress and event-to-decision p50/p99/p99.9 latency,
throughput, CPU cycles, allocations, copies, context switches,
memory consumption, and connection reliability.

Verify correctness before comparing performance.

Record actual backend, effective runtime configuration,
hardware, kernel, compiler, and workload.

## Implementation Sequence

1. Establish working Tokio reference implementation.
2. Expose relevant Tokio, TCP, and WebSocket configuration.
3. Verify protocol correctness, ownership, cancellation, and recovery.
4. Establish default-configuration performance baseline.
5. Execute single-instance Tokio optimization study.
6. Implement Compio alternative when justified.
7. Expose supported Compio configuration.
8. Execute shared conformance tests and comparative benchmarks.
9. Investigate advanced backend-specific optimizations.

## References

- [Tokio Runtime Builder](https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html)
- [Tokio TCP Socket](https://docs.rs/tokio/latest/tokio/net/struct.TcpSocket.html)
- [Tokio Tungstenite](https://docs.rs/tokio-tungstenite/)
- [Tungstenite Configuration](https://docs.rs/tungstenite/latest/tungstenite/protocol/struct.WebSocketConfig.html)
- [Compio Runtime Builder](https://docs.rs/compio/latest/compio/runtime/struct.RuntimeBuilder.html)
- [Compio Proactor Builder](https://doc.compio.rs/x86_64-unknown-linux-gnu/compio/driver/struct.ProactorBuilder)
- [Compio WebSocket](https://docs.rs/compio/latest/compio/ws/)
- [Linux io_uring](https://man7.org/linux/man-pages/man7/io_uring.7.html)
- [Linux io_uring Multishot](https://man7.org/linux/man-pages/man7/io_uring_multishot.7.html)
- [Linux Kernel Configuration](https://docs.kernel.org/admin-guide/sysctl/kernel.html)
- [Cargo Features](https://doc.rust-lang.org/cargo/reference/features.html)