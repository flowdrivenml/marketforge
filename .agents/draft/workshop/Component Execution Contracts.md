# MarketForge — Component Execution Contracts

**Status:** Architectural decision — Planned  
**Scope:** Workshop SDK, Validation, Builder, Lab, and Live.

## 1. Purpose

Execution contracts define **when and under which conditions components execute**, without prescribing how the Builder physically connects or schedules them.

The same logical pipeline may support multiple valid execution paths and topologies.

**Principle:** Components declare execution requirements; the Builder selects a compatible execution plan.

## 2. Execution Capabilities

| Capability | Responsibility |
|---|---|
| **Triggers** | Events or conditions initiating execution |
| **Ordering** | Sequential processing and event-order requirements |
| **Synchronization** | Coordination and alignment of multiple inputs |
| **Freshness** | Required validity and recency of input data |
| **Ownership** | Borrowing, retention, and transfer constraints |
| **Concurrency** | Thread-safety and simultaneous execution restrictions |
| **Blocking** | Whether processing may block |
| **Backpressure** | Permitted behavior when processing cannot keep up |

Capabilities are declared only when required by actual components.

## 3. Execution Triggers

Components may support different execution modes:

- **Event-driven:** Execute when a relevant observation arrives.
- **Timer-driven:** Execute at configured intervals.
- **Multi-input:** Execute when declared input conditions are satisfied.
- **Explicit:** Execute when invoked by another component or pipeline control.

A component may expose multiple supported triggers.

The selected pipeline instance determines which trigger configuration is used.

## 4. Multiple Inputs

Example — Absorption Feature:

~~~text
Trades ────────────────┐
                       ▼
                Absorption Feature
                       ▲
Order Book ────────────┘
~~~

Possible requirements:

- Trigger on new trades.
- Require a synchronized order book.
- Use the latest compatible book state.
- Enforce a declared freshness/alignment policy.
- Skip or invalidate observations when requirements are unmet.

Multiple inputs do not automatically require multiple threads, queues, or synchronization primitives.

## 5. Execution Topologies

One logical component graph may support multiple physical execution plans.

### A. Single-Thread Execution

~~~text
Thread 1
    Parser
       |
       v
    Order Book
       |
       v
    Feature
       |
       v
    Strategy
~~~

- Direct Rust calls.
- Minimal data movement.
- No mandatory inter-component queues.
- Preferred default for latency-sensitive pipelines.

### B. Multi-Thread Execution

~~~text
Thread 1                   Thread 2

Parser                     Feature
   |                          |
   v                          v
Order Book ── Bounded Queue ──► Strategy
~~~

- Explicit execution boundaries.
- Potential parallelism.
- Additional synchronization and ownership requirements.
- Queueing and backpressure overhead.

**Both plans may use the same component implementations when their contracts permit it.**

The Builder must reject invalid topologies.

## 6. Execution Paths & Branching

A logical pipeline may contain branches, alternative implementations, and multiple consumers.

~~~text
                  Order Book
                      |
             +--------+--------+
             |                 |
             v                 v
        OFI Feature      Absorption Feature
             |                 |
             +--------+--------+
                      |
                      v
                   Strategy
~~~

- Multiple consumers may share compatible upstream state.
- Branches may execute under different triggers.
- Independent branches may execute sequentially or concurrently.
- Component implementations may be substituted when contracts remain compatible.
- The Builder resolves dependencies, execution order, and ownership.
- Branching does not imply runtime dynamic dispatch.

Execution paths are determined by the validated graph and selected execution plan.

## 7. Ordering & Backpressure

Stateful components may require strict event ordering and exclusive state mutation.

When processing cannot keep up, permitted policies may include:

| Policy | Behavior |
|---|---|
| **Block** | Delay upstream processing |
| **Bounded Queue** | Limit pending observations |
| **Drop** | Discard observations where explicitly permitted |
| **Coalesce** | Combine observations when semantics allow |
| **Invalidate** | Mark state unreliable when continuity is lost |

The Builder must not introduce data loss, reordering, or aggregation that violates component contracts.

## 8. Execution vs. Lifecycle

| Contract | Responsibility |
|---|---|
| **Lifecycle** | Whether component state and outputs are valid |
| **Execution** | When and how valid processing may occur |

Both must be satisfied before dependent outputs are considered valid.

## 9. Workshop Responsibilities

- **SDK:** Defines execution capabilities and interfaces.
- **Components:** Declare supported triggers and execution constraints.
- **Validator:** Checks compatibility, ordering, and execution requirements.
- **Builder:** Selects topology, resolves branches, and generates concrete Rust wiring.
- **Lab:** Supports flexible execution and experimentation.
- **Live:** Uses statically compiled execution plans with minimal hot-path overhead.

CPU affinity, worker counts, queue capacities, and other deployment-specific parameters belong primarily to execution planning rather than component definitions.

## 10. Design Principles

1. Keep execution contracts minimal and capability-specific.
2. Separate logical component relationships from physical execution topology.
3. Support multiple valid execution plans for the same graph.
4. Prefer direct synchronous calls where practical.
5. Introduce queues and thread boundaries only when justified.
6. Support branching, multiple consumers, and multiple inputs.
7. Preserve event ordering and financial semantics.
8. Make freshness and synchronization requirements explicit.
9. Never introduce silent data loss or invalid state transitions.
10. Extend execution capabilities incrementally as real components require them.

**Principle:** Define what execution requires, not how it must be scheduled. Workshop may generate different optimized paths while preserving the same component contracts and observable correctness.
