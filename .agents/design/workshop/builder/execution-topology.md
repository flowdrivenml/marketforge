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