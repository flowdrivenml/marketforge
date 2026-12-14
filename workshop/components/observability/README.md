# Operational diagnostics

Use one owner per instance. The [SDK](../../sdk/src/observability.rs) unit
policy disables an individual point or a whole frame pipeline. Each field
of `Metrics` selects its own static collector. No runtime registry, locks,
background tasks or output devices are required.

| Field | C04 input | Typical policy |
|---|---|---|
| `frames` | One per successful delivery | `Counter` |
| `rows` | Number of executions in each delivery | `Counter` |
| `batch` | Last delivered frame size in executions | `Gauge` |
| `early_rows` | Valid executions discarded before confirmation | `Counter` |
| `decode` | Classification, decode and normalization | `Elapsed` or `Distribution` |
| `consume` | Synchronous typed callback | `Elapsed` or `Distribution` |
| `total` | Local receipt after wall timestamp to callback completion, including intervening protocol work | `Elapsed` or `Distribution` |
| `health` | Connection, activity, committed progress, failure and disconnection | `Health` |

Counters saturate at u64::MAX and flag overflow. A gauge distinguishes
empty from zero. The elapsed sum saturates at Duration::MAX. Durations use
a local monotonic clock. Neither exchange timestamps nor receipt wall times
are subtracted from it. All observations accumulate until the owner replaces
the collector. Transport timeouts and missed acknowledgment or heartbeat
deadlines indicate a stall. Retiring a generation disconnects without
reporting a rejection, including during a write.

Enable `distribution` to preallocate a bounded [Shared HDR histogram](../../../engine/src/shared/measurement/src/lib.rs)
per selected point. Specify a valid upper limit in nanoseconds (at least
two) and a positive sampling interval N. Attempts 1, 1 + N, … read the
clock. N = 1 selects every attempt. The receipt and decode points advance
on inbound messages including controls. Callback sampling advances on each
callback attempt. Only successful deliveries commit durations. Periodic
workloads can bias sampled results. Oversized durations or exhausted
sample counts increment a saturating rejection count. Empty snapshots
have no summary. Nonempty snapshots include sample count, exact extrema,
mean rounded down to nanoseconds, and HDR p50, p95, p99 and p99.9 bucket
estimates with three significant digits, capped by the bound.

Health tracks connectivity separately from observed activity. `Progress`
while connected counts a committed delivery, establishes validity and
clears degradation. The count saturates and survives reconnection.
`Stalled` clears liveness and degrades the instance. `Invalidated` and
`Rejected` clear validity independently of liveness. Disconnection,
including cancellation of an active session, clears connectivity, liveness
and validity. Reconnection alone cannot establish validity. These signals
describe the instance and confer no authority on financial state.

Pull snapshots outside collection. `Reporter::poll` takes caller-provided
monotonic offsets and a positive interval. It runs one snapshot and one
sink attempt on the first poll and at most once per interval thereafter.
Missed intervals do not accumulate. A sink error is returned separately
and consumes that interval. Use a bounded nonblocking sink and perform
external I/O separately. Pulling a histogram scans bounded storage.
[C04](../../../engine/src/live/README.md) lends the selected collector to
one session, then returns control to its owner for shutdown reporting.

See [verification and measurement](../../benchmarking/observe/README.md).
