# MarketForge — Tokio Latency Optimization Study

**Status:** Planned
**Scope:** Single live instance; Tokio runtime, WebSocket, and TCP configuration.
**Method:** Optuna-driven benchmarking.
**Goal:** Identify configurations minimizing latency and jitter without compromising throughput or reliability.

## 1. Tokio Runtime

| Parameter | Optimization Target | Priority |
|---|---|---|
| `new_current_thread()` vs `new_multi_thread()` | Single-thread vs multithread scheduling | P1 |
| `worker_threads(n)` | Worker count, contention, task migration | P1 |
| `event_interval(n)` | Frequency of I/O and timer polling | P1 |
| `global_queue_interval(n)` | Task scheduling fairness and responsiveness | P2 |
| `max_io_events_per_tick(n)` | I/O event batch capacity | P2 |
| `max_io_events_per_busy_tick(n)` | I/O batch capacity while tasks remain runnable | P2 |

## 2. WebSocket — Tokio Tungstenite

| Parameter | Optimization Target | Priority |
|---|---|---|
| `read_buffer_size` | Receive throughput, memory usage | P1 |
| `write_buffer_size` | Outgoing buffering and latency | P1 |
| `max_write_buffer_size` | Backpressure and bounded buffering | P2 |
| `max_message_size` | Memory limits and message validation | P3 |
| `max_frame_size` | Frame limits and memory protection | P3 |
| Write/flush behavior | Subscription and control-message latency | P1 |

## 3. TCP — Tokio Networking

| Parameter | Optimization Target | Priority |
|---|---|---|
| `TCP_NODELAY` | Latency of small outgoing writes | P1 |
| `SO_RCVBUF` | Receive buffering under bursts | P1 |
| `SO_SNDBUF` | Outgoing buffering | P2 |
| TCP keepalive | Connection failure detection | P3 |

Keepalive and message/frame limits are primarily reliability or resource-control settings, not direct speed optimizations.

## 4. Optuna Study

### Experimental Workflow

    Optuna
       ↓
    Select Parameter Configuration
       ↓
    Configure Single Tokio Instance
       ↓
    Run Representative Workload
       ↓
    Collect Latency Measurements
       ↓
    Evaluate Objective
       ↓
    Repeat
       ↓
    Validate Best Configuration

### Metrics

- p50 / p95 / p99 / p99.9 latency.
- Maximum observed latency.
- Message throughput.
- CPU utilization.
- Task scheduling delays.
- Network readiness delays.
- Memory usage.
- Connection stability and recovery.

### Objective

Minimize **p99/p99.9 ingress latency**, subject to:

- Correct message processing.
- No unacceptable throughput regression.
- No persistent backlog.
- No connection instability.
- Acceptable CPU and memory consumption.

## 5. Experimental Requirements

1. Preserve existing Tokio/WebSocket functionality.
2. Establish baseline using current defaults.
3. Benchmark one live instance.
4. Use Optuna to explore supported parameter combinations.
5. Run repeated trials with warm-up periods.
6. Use reproducible replay/socket workloads for controlled comparisons.
7. Validate promising configurations against real exchange connections.
8. Record runtime versions, hardware, workload, and trial settings.
9. Reject configurations that compromise reliability.
10. Preserve the best validated configuration as an execution profile.

**Important:** Runtime flavor is a structural choice and may require restarting the instance. Test it as a separate categorical configuration. Not every combination of parameters is applicable to every runtime flavor.

## 6. Implementation Boundaries

- Optuna runs outside the live processing path.
- Experiments must not alter trading algorithms.
- Keep existing TLS, WebSocket, and exchange protocol implementations.
- Preserve subscription, heartbeat, reconnection, and recovery behavior.
- Do not replace Tokio with Mio/epoll during this study.
- Do not include compiler, CPU affinity, kernel bypass, or feature-engine optimization in this initial scope.

## 7. References

- Tokio Runtime Builder:
  https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html
- Tokio Runtime Scheduling:
  https://docs.rs/tokio/latest/tokio/runtime/
- Tungstenite WebSocket Configuration:
  https://docs.rs/tungstenite/latest/tungstenite/protocol/struct.WebSocketConfig.html
- Tokio TCP Socket:
  https://docs.rs/tokio/latest/tokio/net/struct.TcpSocket.html

## Architectural Decision

Retain Tokio as the default live I/O runtime.

Conduct a focused Optuna study of Tokio scheduling, WebSocket buffering, and TCP configuration using a single MarketForge live instance.

Use the results to establish measured, reproducible low-latency execution profiles.

**No Tokio replacement unless benchmarks demonstrate a meaningful bottleneck.**
