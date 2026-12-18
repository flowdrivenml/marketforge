# Static Execution Topology

**Status:** Planned architecture
**Scope:** Builder, static pipeline composition, worker assignment,
communication boundaries, and topology optimization.

## 1. Principle

Logical component composition and physical execution topology
are independent architectural decisions.

A component graph defines computational dependencies.
An execution topology determines how those computations are
distributed across execution contexts.

Component boundaries must not automatically introduce thread
boundaries, queues, allocations, or synchronization.

## 2. Initial Topology

Prefer a single computational thread with direct, synchronous,
statically dispatched component calls.

    Worker 1:
        Parser -> Order Book -> Features -> Strategy

Networking may require an independently configured I/O runtime.
Its execution arrangement must be evaluated separately.

Establish this topology as the initial performance baseline.

Do not introduce additional computational workers before identifying
actual throughput, latency, or blocking limitations.

## 3. Alternative Topologies

The same logical pipeline may support multiple physical arrangements.

### Single Computational Worker

    Worker 1:
        Parser -> Order Book -> Features -> Strategy

Minimizes inter-thread communication and state transfer.

### Multiple Computational Workers

    Worker 1:
        Parser -> Order Book
                     |
             Communication boundary
                     |
                     v
    Worker 2:
        Features -> Strategy

May improve processing capacity or isolate computational bottlenecks.
Introduces additional communication and synchronization costs.

### Dedicated Specialized Workers

    Worker 1: Acquisition -> Parser -> Order Book -> Features
                                          |
                                          v
    Worker 2: Inference -> Strategy

Applicable when inference or another specialized workload justifies
independent execution.

These are candidate arrangements, not mandatory topology abstractions.

## 4. Communication Boundaries

Within a worker, prefer direct Rust calls, borrowing, and local
state ownership.

Between workers, introduce explicit communication mechanisms
appropriate to the transferred data and execution requirements.

Possible mechanisms include:

- Bounded queues.
- Ownership transfer.
- Shared immutable data.
- Explicit state publication.

Select communication mechanisms according to actual requirements.

Preserve required ordering, data completeness, state validity,
freshness, and overload behavior.

Do not introduce serialization, IPC, or shared mutable state
unless justified by the selected execution arrangement.

## 5. Component Reuse

Prefer reusing the same component implementations across compatible
topologies.

When crossing thread boundaries, adapt communication and ownership
mechanisms before modifying computational algorithms.

Introduce topology-specific implementation variants only when
required for correctness or demonstrated performance improvements.

Not every component must support concurrent execution.

## 6. Builder Responsibilities

The Builder must:

- Resolve concrete component implementations.
- Establish valid computational dependencies.
- Assign components to execution groups.
- Validate ownership and concurrency compatibility.
- Generate direct calls within each worker.
- Generate necessary communication between workers.
- Record execution requirements and selected topology.

Resolve topology before compilation.

Do not introduce mandatory runtime graph traversal, dynamic dispatch,
or a generalized scheduling framework.

Initially generate a minimal working topology. Extend supported
arrangements as actual workloads justify them.

## 7. Topology Optimization

Execution topology becomes an Optimizer search dimension when
multiple valid arrangements exist.

Candidate parameters may include:

- Computational worker count.
- Component-to-worker assignment.
- Communication boundary placement.
- Queue capacities and communication mechanisms.
- Dedicated I/O or inference workers.
- Compatible component implementation variants.

Evaluate only configurations satisfying applicable component
contracts and execution requirements.

The Builder constructs valid candidates.
The Optimizer evaluates their empirical performance.

Additional workers must not be assumed to improve latency.

## 8. Performance Verification

Compare alternative topologies using equivalent logical workloads,
component configurations, and financial semantics.

Measure applicable:

- End-to-end processing latency: p50, p99, p99.9.
- Sustainable throughput.
- Queueing and communication latency.
- CPU cycles per event.
- Cache misses and coherence overhead.
- Context switches and CPU migrations.
- Memory consumption.
- Dropped or delayed observations.

Verify behavioral equivalence before accepting performance results.

A topology improving one processing stage while degrading the
complete execution path is not automatically preferable.

Select the simplest topology satisfying the measured operating
requirements.

## 9. Host Configuration Boundary

Physical worker organization is independent of host CPU placement.

The Builder determines execution groups and their requirements.
The Runner assigns host resources and applies scheduling policies.
The Optimizer evaluates compatible combinations.

CPU affinity, SMT placement, IRQ affinity, CPU isolation, and
frequency configuration belong to deployment host profiles.

## 10. Implementation Sequence

1. Establish direct single-worker component composition.
2. Benchmark the complete computational path.
3. Identify actual processing bottlenecks.
4. Introduce justified worker boundaries.
5. Verify behavioral equivalence.
6. Compare alternative topologies empirically.
7. Extend Builder topology generation when repeated use warrants it.
8. Integrate valid configurations into Optimizer studies.

## Decision

Default to minimal, statically compiled execution with direct
component calls.

Introduce concurrency as a measured optimization rather than
an inherent property of component composition.

## 11. Diagnostic output placement

**Implemented H04.1.** The [E07 decision](../../../tasks/10-market-state-topologies-and-orders/RESULT.md#e07-operating-decision)
keeps computation on the current thread. A separate requirement can
justify isolating output. The single [depth generator](../../../../workshop/builder/generate_depth.py)
writes to a locked stdout in the session callback. A reader that stops
consuming can therefore prevent the session from advancing. A caller
may require callbacks to avoid waiting on that pipe. This is a liveness
constraint. It supplies no throughput ranking or reason to move book state.

### 11.1 Admission and identity

Start with a freshly revalidated [store decision](COMPATIBILITY.md#22-selection-and-freshness)
for one reconstructed ordinary OKX spot prefix book. Hold that logical
choice fixed. Compare only explicitly permitted placements.

| Placement | Additional writer threads | Queued lines | Can wait on stdout in callback |
|---|---:|---:|---|
| Inline | 0 | 0 | Yes |
| Dedicated diagnostic writer | 1 | 4 | No |

Account separately for the line in service. Queue capacity counts
messages, with no bound on encoded bytes implied. Respect explicit
ceilings on both resources and any prohibition on callback pipe waits.
Report each refusal. Resolve a sole survivor or an explicit ordered
preference among eligible placements. Leave unresolved ties unbuilt.

Keep policy and losers in the decision. Recheck both decisions before
construction. Bind the concrete placement to the specification, plan
execution description, generated inputs and assessment. Default singles
keep their existing inline identity and source. Existing multi-owner
compositions retain their own policies. Reject single-only overrides
nested inside pairs. Keep placement out of the native depth constructor
export. It changes no venue, binding or decoder setting.

### 11.2 Writer lifecycle

Reuse [Diagnostics](../../../../workshop/builder/diagnostics.rs) and
[paired refusal rules](depth-integrity-composition.md#6-paired-ordinary-and-rpi-authority)
for the isolated writer. Format one owned line before nonwaiting enqueue.
Keep borrowed rows, mutable books and analytical authority on the owner.
Revoke before attempting to report invalidation. Latch refused terminal
events even if close ignores the callback result. Observe writer exit
while the session is pending. Release every sender before awaiting the
existing bounded drain. Success requires successful session termination,
drain and flush. Preserve the initiating error through cleanup. A slow
reader can cause explicit failure and lost diagnostics. This contract
does not guarantee lossless delivery or bound a silent peer's lifetime.

### 11.3 Dense stores with isolated output

**Implemented H04.2.** A caller with a declared grid may also require
nonwaiting output. [Admission](../../../../workshop/builder/depth.py)
supports BTree 400 and both dense stores. The [generator](../../../../workshop/builder/generate_depth.py)
already separates book construction from the diagnostic sink. Permit
dense-linear and dense-bitmap under the same ordinary OKX prefix fixture
and §§11.1–11.2. Keep the remaining fixture guards. Require a valid
explicit grid, its exact inclusive capacity per side and sufficient
capacity for the declared depth. A compatible sample cannot establish
the price domain.

Apply this boundary consistently to direct construction, fixed-store
placement and [joint selection](COMPATIBILITY.md#4-joint-book-and-output-selection).
A newly supported writer can change a sole survivor into a tie. Recheck
old refusals as well as winners. The placement cannot relax a store
limit, authorize a different pair or change the native export. Preserve
existing inline and paired behavior.

For an integrity control, use scale two and a grid from 800 to 1600
with step two. After a valid 10.00 bid and 12.00 ask, a continuous
update inserting a better bid at 10.01 is representable but off grid.
It cannot be discarded as an irrelevant deep level. Both output paths
must revoke authority without rounding, switching stores or publishing
a second view. Preserve the initiating failure through writer cleanup.

### 11.4 Composition-wide writer budgets

**Implemented H04.3.** Extend [aggregate limits](COMPATIBILITY.md#12-aggregate-limits-and-identity)
with optional strict nonnegative integer ceilings `writer_threads` and
`queue_lines`. Count only diagnostic writer threads and reserved channel
entries. A queued executable owns one writer and four entries even for
two books or three sockets. Inline costs zero of each. The in-flight
write, callback, runtime threads, bytes and throughput are outside these
units. A full queue retains its existing terminal behavior.

Derive the charge once from the concrete output topology. Reuse it for
fixed plans, alternative rejection and placement reporting. Enforce
both composition and request limits, including nonwaiting requirements.
Equality passes. A three-line ceiling excludes every queued plan even
when the request allows four. Only an explicitly permitted inline
alternative can then win. Never resize a channel or rewrite an input.

Omit absent new dimensions independently, including on legacy bounded
requests. Preserve canonical unextended plans and receipts by deriving
costs without adding unconditional serialized fields. Explicit ceilings
bind selection and assessment even when loose. Equivalent generated
sources keep the same build recipe. Report rejected dimensions with
actual and allowed values. Historical readers must retain zero limits.

### 11.5 Output during Bybit reset recovery

**Implemented H04.4.** Extend §§11.1–11.4 to the prefix member of the
[Bybit full recovery fixture](depth-integrity-composition.md#10-bybit-full-recovery-after-an-update-id-reset).
Use its BTree with 10,000 slots per side, one or two weight units,
two publications and the 3,000 ms acknowledgment deadline. Keep the
WebSocket depth absent. The HTTP image size is a separate setting.
Both peers are local and each invocation owns one generation.

Allow explicit isolation of stdout while acquisition and reconstruction
remain on the same owner. Keep the D09 allowance, replay bounds and
exact failure causes. On reset invalidate before retrying HTTP, even
when reporting can fail. The writer must also be observed while a
response is outstanding. Do not retain a borrowed view across enqueue
or report success before terminal delivery and drain.

This addresses pipe waits in a recovery callback. It provides no
evidence for additional computational workers. The existing inline
direct and prefix verification scopes cannot cover a writer executable.
The opt-in queued recovery comparison binds its own inline direct control
and queued prefix subject. At weight two it checks successful replacement
and retirement of an outstanding HTTP request when the WebSocket closes.
The publication cap covers two deliveries in generation one. Historical
readback uses the same session-local authority contract as the inline
recovery comparison.
