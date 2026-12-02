# 08 — Resource and Exchange Quota Management

## 1. Status

Status: Architectural reference — deferred implementation.

Static resource management must build upon the completed MarketForge
Resource Manager, exchange limiter infrastructure and process
orchestration architecture.

Inspect their actual implementation before establishing Static-specific
resource interfaces.

Do not introduce a second independent resource allocation authority.

---

## 2. Objective

Provide explicit, configurable and inspectable resource ownership
across independently executing Static instances, Dynamic Live,
Bootstrap and Historical workloads.

Static must support both independently operated and centrally managed
execution without introducing unnecessary resource coordination into
the continuous financial hot path.

The architecture must distinguish computational resources from
exchange-imposed operational restrictions.

---

## 3. Resource Ownership Model

| Resource domain | Applicable controls |
|---|---|
| CPU | Worker counts, dedicated threads, affinity, scheduling |
| Memory | State budgets, queue capacities, retained payloads |
| Network | Connections, socket buffers, local binding, bandwidth |
| Exchange quotas | Connection admission, subscriptions, REST operations |
| Storage | Capacity, throughput, temporary storage, retention |
| PostgreSQL | Connection capacity, concurrent operations, recording throughput |
| Accelerators | GPU allocation, device memory, inference resources |
| Supporting processes | Bootstrap and other authorized descendants |

Distinguish:

- Requested resource configuration.
- Validated resource requirements.
- Authorized resource grants.
- Actually enforced limits.
- Actual resource consumption.

These representations must not be conflated.

Application-level accounting does not independently establish
operating-system resource enforcement.

---

## 4. Independent and Managed Execution

### Independent execution

A standalone Static instance may execute using explicitly configured
resource allocations without requiring Dynamic Live or a continuously
running Resource Manager.

The operator assumes responsibility for coordinating shared host
resources and externally imposed quotas.

Independent execution must not imply unrestricted resource ownership.

### Managed execution

A centrally managed instance receives resource grants from the
authoritative MarketForge Resource Manager.

```text
MarketForge Resource Manager
        │
        ├── Dynamic Live
        ├── Static instance A
        ├── Static instance B
        ├── Historical workloads
        └── Bootstrap
```

Static must reuse the completed resource grant and admission contracts.

Resource ownership must not depend on whether an instance was launched
through Forge, Ratatui or the executable directly.

---

## 5. Resource Admission

The execution-plan compiler establishes resource requirements but does
not independently reserve resources.

```text
Declarative recipe
        ↓
Compiled resource requirements
        ↓
Resource admission
        ↓
Authorized allocations
        ↓
Component construction
        ↓
Execution
```

Admission must occur before the corresponding resources are consumed.

Failed initialization must release acquired allocations.

Resource reservations must remain associated with the owning instance
and execution generation.

After unexpected termination, abandoned reservations must be reconciled
through authoritative ownership evidence rather than blindly reclaimed.

---

## 6. CPU and Execution Placement

Expose meaningful controls over:

- Async runtime worker population.
- Blocking worker population.
- Dedicated acquisition contexts.
- Dedicated processing contexts.
- CPU affinity.
- CPU placement.
- Supported scheduling policies.
- Computational parallelism.

Logical component relationships must remain distinct from physical
thread and worker assignments.

The implementation should investigate:

- Cache locality.
- SMT sibling contention.
- CPU migration.
- Context-switch overhead.
- NUMA locality where applicable.
- Interference between acquisition, computation and recording.
- Runtime scheduling latency.

Do not universally assign dedicated threads to every component.

Do not assume that CPU affinity or additional workers necessarily
improve performance.

Specialized execution placement must be justified through measurements.

Operating-system-specific controls must report unsupported or
ineffectively applied settings explicitly.

---

## 7. Memory Ownership

Static must account for applicable retained resources:

- Native transport buffers.
- Intermediate communication queues.
- Parsed financial observations.
- Trade identity history.
- Reconstructed order books.
- Financial recovery buffers.
- Rolling computational state.
- Feature vectors.
- Model state.
- Publication buffers.
- Recording batches.
- Bootstrap catch-up storage.

Distinguish message counts, financial record counts, retained payload
bytes, allocated memory and process resident memory.

Bounded queue populations do not establish an aggregate memory bound.

The implementation should reuse the completed MarketForge memory
accounting architecture and investigate preallocation where resource
requirements can be established during initialization.

Custom components must declare applicable resource requirements,
but their declarations must not be interpreted as proof of actual
memory enforcement.

---

## 8. Resource Allocation Within the Compiled Graph

The compiled execution plan should establish resource relationships
at appropriate scopes:

```text
Instance allocation
        │
        ├── Acquisition allocation
        ├── Processing allocation
        ├── Communication allocation
        ├── Recording allocation
        ├── Publication allocation
        └── Bootstrap allocation
```

Avoid assigning independent unrestricted budgets to every component.

Shared resources must have explicit ownership and accounting.

Where compatible, several components may share one execution context,
memory pool or operational service.

The Resource Manager should not participate in every financial
observation merely to enforce resources already granted to an
instance.

---

## 9. Resource Adjustments and Graph Immutability

Static's immutable execution topology does not necessarily require
immutable operational resource allocations.

Distinguish:

| Adjustment | Architectural treatment |
|---|---|
| CPU affinity adjustment | Potentially permitted operational change |
| Authorized CPU allocation | Potentially adjustable |
| Compatible memory budget adjustment | Subject to safe accounting and ownership |
| Existing worker allocation | Adjustable only where execution contracts permit |
| Communication mechanism replacement | Requires new execution plan |
| Additional acquisition connection | Requires new execution plan |
| Component replacement | Requires new execution plan |
| Financial dependency modification | Requires new execution plan |

The exact permitted adjustments must follow the completed Resource
Manager and Static execution contracts.

Resource reductions must not silently discard accepted observations,
invalidate financial state or introduce unreported discontinuities.

Automatic resource scaling should remain optional.

For workloads prioritizing predictable latency, users should be able
to retain fixed resource allocations throughout execution.

---

## 10. Resource Pressure

Resource exhaustion must produce explicit outcomes according to the
compiled execution contracts.

Potential responses include:

- Bounded waiting.
- Backpressure propagation.
- Optional consumer isolation.
- Rejection of additional resource requests.
- Controlled processing suspension.
- Financial invalidation and recovery.
- Component termination.
- Instance termination.

Do not silently reduce financial guarantees to remain within resource
limits.

A performance-oriented instance must not automatically sample,
aggregate or discard required observations merely because its
resource allocation becomes insufficient.

Resource pressure management must preserve the distinction between
financial correctness and operational availability.

---

## 11. Shared Exchange Quota Ownership

This is a critical multi-process architectural requirement.

Independent Static instances do not independently acquire complete
exchange quotas.

```text
Shared public network egress
        │
        ├── Dynamic Live
        ├── Static instance A
        ├── Static instance B
        └── Bootstrap-related recovery operations
```

Depending on the exchange, these workloads may consume the same
applicable:

- Active connection allowance.
- Connection-attempt quota.
- Subscription-operation quota.
- Outbound protocol message quota.
- REST request weight.
- Endpoint-specific request allowance.
- Account-scoped restriction.
- Exchange cooldown.

Reuse the authoritative exchange ownership domains established by
MarketForge Live.

Do not simplify all exchange restrictions into one universal IP-based
limiter.

Different restrictions may apply simultaneously at different scopes.

---

## 12. Cross-Process Quota Coordination

The completed in-process limiter architecture must be inspected for
its suitability across independently executing processes.

Potential coordination strategies include:

### Explicit quota partitioning

Each instance receives an authorized subset of the applicable
aggregate exchange allowance.

Partitioning must account for all simultaneous MarketForge workloads
and applicable external consumers.

### Shared quota coordinator

A common authority coordinates applicable admission operations across
Dynamic Live and Static processes.

### Independent quota ownership domains

Instances operate using genuinely distinct, authorized ownership
domains where the exchange contract permits.

The final mechanism must preserve actual exchange restriction
semantics.

Static must not require the complete Dynamic Live daemon solely to
obtain exchange quota admission.

Computational Resource Management and exchange quota enforcement
remain distinct responsibilities, even if their operational interfaces
are coordinated.

---

## 13. Quota Admission Versus Financial Hot Path

Cross-process quota coordination should operate at the appropriate
admission boundaries.

```text
Physical connection requested
        ↓
Acquire authorized connection capacity
        ↓
Acquire connection-attempt admission
        ↓
Establish connection
```

```text
Outbound subscription or REST operation
        ↓
Acquire applicable quota
        ↓
Transmit operation
```

Ordinary inbound financial observations should not require an
inter-process quota request for every message.

The objective is to enforce shared restrictions without imposing
unrelated coordination overhead on steady-state market-data
processing.

Any applicable inbound restrictions must nevertheless remain
enforced according to the actual exchange contract.

---

## 14. Quota Authority and Failure Handling

Cross-process quota coordination must preserve the correctness
guarantees established by the completed exchange limiter.

Particular attention is required for:

- Atomic admission across overlapping quota domains.
- Active connection ownership.
- Cancellation and permit release.
- Expired or abandoned reservations.
- Actual transmission timing.
- Heartbeat priority.
- Recovery request admission.
- Exchange-reported usage feedback.
- Shared cooldown propagation.
- Temporary exchange restrictions.

Process replacement must not reset an applicable shared quota window
or exchange cooldown.

If a shared quota coordinator becomes unavailable, an instance must
not silently assume unrestricted exchange access.

Existing authorized allocations may remain usable only where their
validity can still be established.

Quota authority failure must have explicit operational semantics.

Do not implement automatic fail-open behavior.

---

## 15. Shared Storage and Database Resources

Independent instances may share PostgreSQL, disk storage and
historical dataset infrastructure.

Resource coordination must account for:

- Aggregate database connection usage.
- Recording write concurrency.
- Disk throughput.
- Temporary Bootstrap storage.
- Historical read workloads.
- Available storage capacity.
- Recording retention operations.

Resource authorization does not independently establish recording
writer ownership.

The existing recorder remains authoritative for recording identities,
durability and continuation.

Preserve the established `data/` directory and storage architecture.

Do not introduce separate Static persistence infrastructure merely
to facilitate resource accounting.

---

## 16. Bootstrap Resource Coordination

Bootstrap must execute within explicitly authorized resources.

A stateful Static instance may temporarily require additional
resources for:

- Historical preparation.
- PostgreSQL exports.
- Dataset reconciliation.
- Historical replay.
- Computational initialization.
- Continuous observation buffering.
- Incremental catch-up.

The Resource Manager must consider these requirements alongside
ongoing acquisition and processing.

Bootstrap and its owned descendant processes must not independently
consume unrestricted resources.

Resource accounting must avoid counting the same shared resource
reservation several times across the parent instance and its
supporting processes.

Detailed Bootstrap integration belongs to milestone 09.

---

## 17. Accelerator Resources

Future registered components may require GPU or other accelerator
resources.

Potential workloads include:

- Machine learning inference.
- Large feature transformations.
- Statistical computation.
- Research workloads.

The component catalogue should eventually describe applicable
accelerator requirements.

Resource Management may need to coordinate device selection,
device memory ownership and concurrent workloads.

Accelerator support must remain optional.

Native acquisition and ordinary CPU-based financial pipelines
must not instantiate accelerator runtimes or their supporting
dependencies unnecessarily.

The exact accelerator architecture belongs to subsequent Research
and Development discussions.

---

## 18. Resource Configuration and Inspection

Resource controls should be exposed through declarative recipes and
the dedicated Static Ratatui interface.

Inspection should distinguish:

```text
CPU
    Requested allocation
    Authorized allocation
    Applied affinity
    Actual utilization

Memory
    Configured budget
    Accounted retained state
    Actual process memory

Exchange quotas
    Ownership domain
    Authorized allowance
    Active connection population
    Current restriction state

Storage
    Authorized recording resources
    Pending recording population
    Actual storage pressure
```

The dedicated interface should expose both instance-level and
component-level resource information where available.

Unsupported, disabled and unavailable measurements must remain
explicit.

Do not report unavailable measurements as zero consumption.

The central Python Forge TUI should provide access to the relevant
specialized interfaces.

Neither interface should participate in continuous resource
accounting on the financial hot path.

---

## 19. Performance Considerations

Resource coordination must remain proportionate to its actual
responsibilities.

Avoid:

- Centralized per-observation resource admission.
- Unnecessary global locks.
- Repeated invariant resource lookups.
- Per-message inter-process communication.
- Unnecessary resource sampling.
- Unconditional diagnostic aggregation.
- Excessive worker populations.
- Speculative automatic scaling.

Where appropriate, establish local resource grants during
initialization and enforce them through efficient component-local
mechanisms.

Measure the overhead of resource accounting, quota coordination and
optional monitoring independently.

Static should offer maximum practical resource control without
requiring users to pay continuously for inactive management
capabilities.

---

## 20. Verification and Acceptance

Representative verification must establish:

- Independent instance execution with authorized allocations.
- Managed execution using authoritative resource grants.
- Aggregate resource ownership across multiple Static instances.
- Simultaneous Dynamic Live and Static execution.
- Correct shared exchange quota enforcement.
- Preservation of applicable exchange cooldowns across restarts.
- Correct admission and cleanup after failed initialization.
- Resource reconciliation following unexpected process termination.
- Explicit resource exhaustion behavior.
- Safe handling of supported resource adjustments.
- Preservation of financial guarantees under resource pressure.
- Database and recording resource coordination.
- Bootstrap resource accounting.
- Effective operating-system configuration inspection.
- Optional resource monitoring overhead.
- Absence of unnecessary cross-process coordination in the ordinary
  financial message path.

Public multi-instance acquisition must not be enabled before
shared exchange quota ownership has been established.

Use deterministic loopback and controlled quota simulations before
conducting bounded public exchange verification.

Benchmark equivalent workloads under representative resource
allocations.

---

## 21. Implementation Direction

When this milestone begins:

1. Inspect the completed Resource Manager and exchange limiter.
2. Identify existing reusable resource admission interfaces.
3. Establish resource ownership across independent processes.
4. Integrate Static execution-plan resource requirements.
5. Establish supported standalone resource configuration.
6. Establish managed resource grants.
7. Resolve cross-process exchange quota coordination.
8. Preserve shared cooldown and connection ownership semantics.
9. Integrate applicable CPU, memory, network and storage controls.
10. Establish resource reconciliation after process failure.
11. Integrate Bootstrap and supporting process allocations.
12. Establish effective resource inspection.
13. Expose meaningful configuration through the dedicated Ratatui.
14. Verify resource enforcement and financial correctness.
15. Measure coordination and accounting overhead.

Do not redesign the completed Resource Manager speculatively.

Extend or generalize its ownership boundaries only where required
by independent Static execution.

---

## 22. Deferred Decisions

Establish the following using the completed implementation and
representative workload measurements:

- Shared resource authority deployment.
- Cross-process quota coordination mechanism.
- Resource grant and reservation representation.
- Reservation expiry and reconciliation.
- Operating-system CPU and memory enforcement.
- CPU placement and scheduling strategies.
- Permitted runtime resource adjustments.
- Optional automatic scaling.
- Shared PostgreSQL resource allocation.
- Bootstrap descendant accounting.
- Accelerator resource ownership.
- Resource inspection protocol.
- Resource management TUI integration.

Relevant architectural references:

```text
.agents/live/resource-management.md
.agents/live/bootstrap/
.agents/research-and-development/README.md
```

Review these references for compatibility with independently executing
Static instances before implementation.

---

## 23. Final Architectural Principle

Static must provide explicit control over execution resources without
introducing unnecessary continuous management overhead.

Resource requirements are resolved during construction.

Shared resources are authorized before consumption.

Local execution operates within established resource ownership.

Exchange restrictions remain mandatory across process boundaries.

Computational resources, exchange quotas and financial state ownership
remain distinct authorities.

Resource adjustments must preserve the compiled financial topology
and its correctness guarantees.

Independent execution must remain possible.

Centralized coordination must remain available where required.

Users should be able to allocate resources precisely, inspect actual
consumption and identify bottlenecks without sacrificing the
performance advantages of specialized Static execution.
