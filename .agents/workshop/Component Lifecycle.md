# MarketForge — Component Lifecycle

**Status:** Architectural decision — Planned  
**Scope:** Workshop SDK, Validation, Builder, Lab, and Live.

## 1. Purpose

Lifecycle contracts define **how components initialize, become operational, handle invalidation, recover, and shut down**.

They enable independent components to coordinate state and validity without exposing their internal implementations.

## 2. Lifecycle Capabilities

| Capability | Responsibility |
|---|---|
| **Initialize** | Prepare resources and initial state |
| **Warmup** | Bootstrap state from historical data |
| **Ready** | Indicate whether outputs are valid and usable |
| **Execute** | Perform normal processing |
| **Invalidate** | Mark state or outputs as unreliable |
| **Reset** | Discard or reinitialize state |
| **Recover** | Restore valid operation |
| **Shutdown** | Release resources and stop gracefully |

Capabilities are **optional**, not mandatory methods.

Stateless components should not implement unnecessary lifecycle interfaces.

## 3. Example — Order Book

~~~text
CREATED
   |
   v
INITIALIZING
   |
   v
SYNCHRONIZING
   |
   v
 READY <-----------+
   |               |
   | Sequence gap  |
   v               |
 INVALID           |
   |               |
   v               |
RECOVERING --------+
~~~

The state machine is illustrative, not universal.

- The order book determines its internal transitions.
- Synchronization is required before advertising valid book state.
- Sequence gaps or invalid data may trigger invalidation.
- Recovery restores readiness only after its requirements are satisfied.

## 4. Invalidation Propagation

~~~text
Order Book INVALID
        |
        v
Feature Input INVALID
        |
        v
Strategy Cannot Act on Invalid Data
~~~

- Components declare which inputs require valid upstream state.
- Invalidity propagates through dependent connections.
- Downstream components must not unknowingly consume stale or invalid outputs.
- Recovery of an upstream component does not automatically imply downstream readiness.
- Components decide whether invalidation requires reset, recovery, or another defined action.

## 5. Lifecycle Ownership

| Responsibility | Owner |
|---|---|
| Define lifecycle interfaces and capabilities | SDK |
| Declare supported lifecycle behavior | Component definition / implementation |
| Implement state transitions and recovery algorithms | Component implementation |
| Validate lifecycle compatibility | Workshop Validator |
| Generate lifecycle coordination | Builder |

The Builder coordinates components but does not implement their internal recovery algorithms.

## 6. Historical Warmup

Stateful components may support bootstrap from historical observations.

~~~text
Historical Data
       |
       v
Component Warmup
       |
       v
Validated Initial State
       |
       v
Live Processing
~~~

- Warmup is optional and parameterized.
- Components define sufficient initialization conditions.
- Historical and live observations must satisfy compatible data contracts.
- Transitioning from historical to live data requires valid continuity.
- Historical bootstrap does not automatically establish live synchronization.

## 7. Lifecycle vs. Execution

| Contract | Responsibility |
|---|---|
| **Lifecycle** | Whether a component is initialized, valid, ready, or recovering |
| **Execution** | When, where, and under which scheduling conditions it processes data |

Both requirements must be satisfied before dependent outputs are considered valid.

## 8. Performance Requirements

Lifecycle contracts must not introduce unnecessary Live overhead.

- No mandatory runtime component registry.
- No mandatory dynamic dispatch.
- No universal state machine.
- No mandatory event bus or inter-component queues.
- Prefer direct Rust calls and lightweight readiness checks.
- Keep expensive recovery operations outside the normal hot path where practical.
- Allow the Builder to generate specialized lifecycle coordination.

## 9. Incremental Development

| Component | Initial Lifecycle Requirements |
|---|---|
| Numeric Decoder | Construction only |
| Parser | Optional initialization |
| Order Book | Initialization, readiness, invalidation, recovery |
| Stateful Feature | Warmup, readiness, reset |
| WebSocket Feed | Start, interruption, reconnection, shutdown |

Introduce additional capabilities only when actual components require them.

## 10. Design Principles

1. Keep lifecycle interfaces minimal and capability-specific.
2. Do not impose unnecessary methods on stateless components.
3. Components own their internal state and recovery logic.
4. Workshop validates and coordinates declared lifecycle behavior.
5. Propagate invalidation through dependent components.
6. Never silently treat invalid or unsynchronized outputs as valid.
7. Keep historical bootstrap optional and explicit.
8. Preserve independent development of atomic and composite components.
9. Avoid unnecessary runtime abstractions and hot-path overhead.
10. Extend lifecycle capabilities incrementally.

**Principle:** Lifecycle defines when component outputs can be trusted, what happens when validity is lost, and how correct operation resumes.
