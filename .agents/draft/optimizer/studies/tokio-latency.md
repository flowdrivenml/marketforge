# Tokio Latency Optimization Study

**Status:** Planned — Initial Optimizer study
**Scope:** Single Live instance; Tokio, WebSocket, TCP.
**Method:** Optuna-driven controlled benchmarking.

## Objective

Minimize p99/p99.9 ingress latency and jitter while preserving
correctness, throughput, connection stability, and bounded resources.

## Search Space

### Tokio Runtime

| Parameter | Optimization Target | Priority |
|---|---|---|
| Runtime flavor | Current-thread vs multithread scheduling | P1 |
| `worker_threads` | Worker count, contention, migration | P1 |
| `event_interval` | I/O and timer polling | P1 |
| `global_queue_interval` | Scheduling fairness | P2 |
| `max_io_events_per_tick` | I/O event batch capacity | P2 |
| `max_io_events_per_busy_tick` | I/O processing during runnable tasks | P2 |

### WebSocket

| Parameter | Optimization Target | Priority |
|---|---|---|
| `read_buffer_size` | Receive buffering | P1 |
| `write_buffer_size` | Outgoing buffering | P1 |
| Write/flush behavior | Outgoing message latency | P1 |
| `max_write_buffer_size` | Backpressure | P2 |
| `max_message_size` | Resource protection | P3 |
| `max_frame_size` | Resource protection | P3 |

### TCP

| Parameter | Optimization Target | Priority |
|---|---|---|
| `TCP_NODELAY` | Small outgoing write latency | P1 |
| `SO_RCVBUF` | Receive buffering under bursts | P1 |
| `SO_SNDBUF` | Outgoing buffering | P2 |
| Keepalive | Connection failure detection | P3 |

Verify parameter availability against pinned dependency versions.

Search only supported parameter combinations. Runtime-specific
parameters may not apply to every runtime flavor.

Runtime flavor changes may require instance restart.
Keepalive and message/frame limits primarily concern reliability
and resource protection, not direct latency reduction.

## Measurements

- Ingress latency: p50, p95, p99, p99.9, maximum.
- Message throughput and backlog.
- Task scheduling and network readiness delays.
- CPU and memory consumption.
- Connection stability and recovery.

Define measurement boundaries explicitly.

## Experimental Requirements

1. Establish baseline using existing defaults.
2. Benchmark one Live instance.
3. Execute repeated, warmed-up trials using identical controlled workloads.
4. Reject configurations violating correctness or reliability.
5. Validate promising configurations under authorized real exchange traffic.
6. Record hardware, runtime versions, workloads, and trial parameters.
7. Preserve the best verified configuration as an execution profile.

Optuna remains outside the Live execution path.

## Exclusions

- Alternative networking runtimes.
- Compiler optimization.
- CPU affinity and host tuning.
- Kernel bypass.
- Pipeline topology redesign.
- Parser, feature, and strategy optimization.

Preserve existing TLS, WebSocket, subscription, heartbeat,
reconnection, and recovery behavior.

## Decision

Retain Tokio as the initial I/O runtime.

Establish reproducible low-latency configurations before investigating
alternative networking implementations.

## References

- [Tokio Runtime Builder](https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html)
- [Tokio Scheduling](https://docs.rs/tokio/latest/tokio/runtime/)
- [Tungstenite Configuration](https://docs.rs/tungstenite/latest/tungstenite/protocol/struct.WebSocketConfig.html)
- [Tokio TCP Socket](https://docs.rs/tokio/latest/tokio/net/struct.TcpSocket.html)