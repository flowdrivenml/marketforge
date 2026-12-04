# 10 — Processing Runtime

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the existing Live computational
execution infrastructure.

It examines:

- Dedicated CPU processing workers.
- Processor registration.
- Cooperative scheduling.
- Execution leases.
- Input and output mailboxes.
- Aggregate resource accounting.
- Retained computational state.
- ProcessingService.
- Dependency readiness.
- Dynamic worker resizing.
- Processor failure handling.
- Coordinated retirement.
- Terminal processing reports.
- Shutdown.
- Current limitations.

The financial algorithms implemented by Merge and Convert
will be examined separately in Document 11.

This review concerns how those algorithms execute.

No fresh compilation, test execution or performance
measurement was performed.

---

## 2. Purpose

The processing runtime provides a reusable environment
for executing computationally intensive financial operations.

It separates financial computation from asynchronous
network communication and application orchestration.

```text
Tokio runtime
│
├── WebSocket communication
├── REST communication
├── Source execution
├── Router dispatch
├── Management interfaces
└── ProcessingService coordination

Dedicated CPU processing runtime
│
├── Merge computation
├── Convert computation
└── Future financial processors
```

The dedicated processing pool is intended to prevent
ordinary Derived financial computation from executing
directly inside network-oriented asynchronous tasks.

It also establishes explicit ownership and resource
limits for computational work.

---

## 3. Source Organization

The low-level processing infrastructure resides within:

```text
engine/src/live/infrastructure/processing/
├── controller.rs
├── instance.rs
├── lifecycle.rs
├── mailbox.rs
├── pool.rs
├── scheduler.rs
├── regressions.rs
├── pool/
│   └── resize.rs
└── mod.rs
```

The stream-facing processing infrastructure resides within:

```text
engine/src/live/stream/processing/
├── controller.rs
├── lifecycle.rs
├── operations.rs
├── conversion.rs
├── pipeline.rs
├── service.rs
└── mod.rs
```

The important separation is between:

```text
Generic computational execution

Financial stream integration

Actual financial operation implementation
```

The generic processing pool does not need to know how
currency conversion or event-time Merge works.

---

## 4. Complete Processing Architecture

```text
Upstream financial producers
              │
              ▼
         StreamRouter
              │
              ▼
    Processing subscriptions
              │
              ▼
       ProcessingService
              │
              ▼
        Input mailbox
              │
              ▼
      ProcessingScheduler
              │
       ┌──────┼──────┐
       ▼      ▼      ▼
    Worker Worker Worker
       │      │      │
       └──────┼──────┘
              ▼
      Processor execution
              │
              ▼
        Output mailbox
              │
              ▼
       ProcessingService
              │
              ▼
         StreamRouter
              │
              ▼
      Downstream consumers
```

Financial computation and Router publication are separate
execution boundaries.

A processor can successfully calculate an output without
that output having been accepted by the Router yet.

---

## 5. Architectural Ownership

| Component | Responsibility |
|---|---|
| ProcessingPool | Own dedicated CPU workers |
| ProcessingHandle | Shared access to the existing pool |
| ProcessingScheduler | Decide which registered processor executes next |
| ProcessorToken | Identify a computational registration |
| ExecutionLease | Authorize one processor execution turn |
| ProcessorInstance | Own one registered processor and its input |
| ProcessorIngress | Admit work into a specific registration |
| ProcessorMailbox | Retain bounded computational work |
| BufferBudget | Account aggregate managed work |
| WorkBatch | Own extracted work and its accounting reservation |
| ProcessingOutput | Admit calculated publications |
| ProcessingService | Coordinate financial stream processing |
| ProcessingReport | Retain terminal processing evidence |
| StreamRuntimeRegistry | Establish financial execution authority |

These components cooperate without creating independent
competing financial stream registries.

---

## 6. Processor Interface

The generic computational contract is:

```rust
pub trait Processor: Send + 'static {
    fn run_turn(&mut self, max_events: usize) -> bool;

    fn try_run_turn(
        &mut self,
        max_events: usize,
    ) -> Result<bool, String>;
}
```

The processor owns its mutable computational state.

The return value establishes whether additional eligible
work remains.

Conceptually:

```text
Ok(false)
    No immediately eligible additional work.

Ok(true)
    Processor should receive another scheduling turn.

Err(reason)
    Processor execution failed.
```

The existing default fallible interface can delegate
to the ordinary `run_turn` implementation.

Production Derived processors implement the fallible
execution path.

### Architectural importance

Future financial operations can potentially implement
this interface without constructing their own dedicated
thread pools.

The actual future operation must still establish:

- Input contracts.
- Output contracts.
- Computational state.
- Initialization.
- Resource accounting.
- Failure semantics.

The generic processor interface does not independently
provide those financial responsibilities.

---

## 7. Dedicated ProcessingPool

The principal worker owner is:

```rust
ProcessingPool
```

Relevant implementation:

```text
infrastructure/processing/pool.rs
```

The pool creates ordinary operating-system threads.

Worker names follow:

```text
marketforge-cpu-0

marketforge-cpu-1

marketforge-cpu-2
```

The pool also creates a separate supervisor thread:

```text
marketforge-cpu-supervisor
```

The supervisor owns the worker thread join handles.

The worker population is independent of the ordinary
Tokio task population.

### Important distinction

Dedicated threads do not mean that the workers have
exclusive access to physical CPU cores.

The current implementation does not independently
establish:

- CPU affinity.
- Exclusive physical core allocation.
- NUMA placement.
- Operating-system CPU quotas.
- Reserved CPU capacity relative to other processes.

Those are separate resource-management capabilities.

---

## 8. Processing Configuration

The current configuration is represented through:

```rust
ProcessingConfig
```

Illustrative configuration:

```toml
[runtime.processing]
workers = 4
ready_queue_capacity = 1024
max_events_per_turn = 512
buffered_events = 65536
buffered_bytes = 67108864
```

The actual Rust default constructor contains:

| Field | Default |
|---|---:|
| workers | 1 |
| ready_queue_capacity | 1024 |
| max_events_per_turn | 512 |
| buffered_events | 65536 |
| buffered_bytes | 64 MiB |

The configured workers can be changed dynamically
through the existing management integration.

The remaining configuration settings establish the
initial pool and mailbox contracts.

Dynamic worker resizing does not automatically resize
all corresponding memory or scheduling limits.

---

## 9. Pool Startup

The processing pool startup process establishes:

```text
Validate configuration
          ↓
Construct shared scheduler
          ↓
Construct aggregate buffer budget
          ↓
Start configured CPU workers
          ↓
Start worker supervisor
          ↓
Transfer worker ownership to supervisor
          ↓
Expose ProcessingHandle
```

If worker creation fails during initial startup, the
implementation requests shutdown and joins the workers
that were already created.

The pool does not intentionally return a partially
constructed successful worker population.

The supervisor creation path also contains cleanup
for the workers already created.

This is an important existing startup correctness
mechanism.

---

## 10. ProcessingHandle

The existing pool exposes:

```rust
ProcessingHandle
```

The handle provides shared access to the underlying
pool authority.

It does not create another independent worker pool.

Applicable operations include:

- Register processor.
- Notify processor.
- Admit managed work.
- Request processor retirement.
- Observe worker state.
- Observe failure state.
- Acknowledge failures.
- Request worker resizing.
- Begin pool shutdown.

The distinction between owning the pool and holding
a shared handle is important.

The handle can remain available to computational
owners while the pool supervisor retains actual
thread lifecycle ownership.

---

## 11. ProcessorToken

A computational registration is identified through:

```rust
pub struct ProcessorToken {
    pub id: u64,
    pub generation: u64,
}
```

The processor generation is distinct from the
financial stream runtime generation.

For example:

```text
Financial stream:
    btc-merged-trades

Runtime generation:
    5

Processor ID:
    12

Processor registration generation:
    Separate allocated value
```

These identities serve different responsibilities.

The financial runtime generation establishes stream
execution and publication authority.

The processor token establishes the current
computational registration.

The pool uses an independently allocated registration
generation to prevent obsolete ingress or retirement
handles from affecting replacement registrations.

---

## 12. Processor Registration

Before a processor can execute, it must reserve
a registration in the processing scheduler.

Conceptually:

```text
Construct processor
         ↓
Allocate registration token
         ↓
Validate pool availability
         ↓
Validate registration capacity
         ↓
Register processor
         ↓
Associate managed input mailbox
```

Registration does not automatically schedule a CPU
execution turn.

A processor can be registered and remain idle.

### Registration capacity

The existing:

```text
ready_queue_capacity
```

setting is broader than the number of entries
currently present in the ready queue.

Each registered processor reserves scheduling
capacity, including while idle.

Retained failures and processors undergoing certain
destruction transitions also participate in the
applicable registration accounting.

This protects the ability of an already registered
processor to receive subsequent scheduling turns.

---

## 13. ProcessingScheduler

The scheduling state machine is:

```rust
ProcessingScheduler
```

Relevant implementation:

```text
infrastructure/processing/scheduler.rs
```

Its principal processor states are:

```rust
enum ProcessorState {
    Idle,
    Ready,
    Running,
    RunningNotified,
}
```

The scheduler maintains:

```text
Registered processor population

Ready processor queue

Active execution population

Scheduler identity

Registration capacity
```

The scheduler does not directly execute financial
computations.

It decides which registered processor can receive
the next execution lease.

---

## 14. Notification Coalescing

A processor can receive many work notifications.

Consider:

```text
Processor A receives event 1.

Processor A receives event 2.

Processor A receives event 3.
```

The scheduler does not need three independent
ready-queue entries for Processor A.

Repeated notifications are coalesced.

### Idle processor

```text
Idle
  ↓
Notification
  ↓
Ready
```

### Already ready processor

```text
Ready
  ↓
Another notification
  ↓
Still Ready
```

### Running processor

```text
Running
  ↓
New notification
  ↓
RunningNotified
```

When the running turn completes, the processor is
returned to the ready queue if another activation
is required.

This prevents the scheduler from accumulating an
unbounded duplicate activation population.

---

## 15. Round-Robin Scheduling

The ready queue is implemented through a FIFO
population of processor tokens.

For example:

```text
Ready queue:

Processor A
Processor B
Processor C
```

After Processor A receives an execution turn,
it can be returned to the end of the queue if
additional work remains.

```text
Processor B
Processor C
Processor A
```

This establishes cooperative round-robin scheduling.

The scheduler does not guarantee equal wall-clock
CPU time for each processor.

Different computational operations may require
different amounts of work per turn.

The fairness guarantee concerns scheduling opportunities,
not identical computational cost.

---

## 16. ExecutionLease

A worker receives an owned execution capability:

```rust
ExecutionLease
```

The lease identifies:

- The issuing scheduler.
- The authorized processor registration.

Its completion consumes the lease.

This prevents a previously completed lease from
being replayed against another execution turn.

The lease also prevents safe ordinary code from
creating arbitrary scheduler completion authority.

### Single-owner processor execution

The scheduler does not allow the same registration
to execute two simultaneous turns.

For example:

```text
Worker 1 executes Processor A.

Worker 2 cannot simultaneously acquire Processor A.

Worker 2 may execute Processor B.
```

This is a critical existing property for stateful
financial algorithms.

A processor can own mutable financial state without
requiring a separate lock around every individual
financial calculation.

---

## 17. Parallelism Model

The current worker pool supports parallel execution
between independent processor registrations.

For example:

```text
Worker 0 → BTC Merge

Worker 1 → ETH Merge

Worker 2 → BTC Convert

Worker 3 → ETH Convert
```

However, one processor registration is executed
by at most one worker at a time.

Increasing the pool from four workers to eight
does not automatically parallelize the internal
computation of one existing processor.

It increases the available simultaneous execution
capacity for independent runnable processors.

### Consequence for future Spectra

An independent Spectra processor could execute
concurrently with other registered processors.

A single expensive Spectra algorithm would need
its own explicitly designed partitioning or
internal computation strategy if it requires
additional parallelism.

The current pool does not automatically partition
arbitrary financial algorithms.

---

## 18. Processor Turn Execution

The worker loop performs:

```text
Acquire scheduler lock
          ↓
Obtain execution lease
          ↓
Transfer processor out of shared registration
          ↓
Release scheduler lock
          ↓
Execute processor turn
          ↓
Reacquire scheduler lock
          ↓
Record result
          ↓
Complete execution lease
          ↓
Return, reschedule or retire processor
```

The actual computational turn executes outside
the central pool scheduling lock.

This allows independent workers to execute
different processors concurrently.

The worker returns the processor to shared ownership
after completing its turn.

If the processor fails or is retiring, its ownership
is instead removed through the appropriate terminal
path.

---

## 19. Scheduling Turn Budget

The configured turn setting is:

```text
max_events_per_turn
```

The worker supplies this value to:

```rust
processor.try_run_turn(max_events_per_turn)
```

The processor is responsible for respecting its
applicable cooperative execution contract.

The generic worker pool does not independently
interrupt a processor after counting the requested
number of financial operations.

This is a cooperative scheduling model.

It is not a preemptive computational scheduler.

### Important consequence

The configured event budget cannot independently
guarantee a maximum execution duration.

A processor can perform an expensive operation
inside one turn.

A processor that never returns can retain its
worker indefinitely.

The existing shutdown deadline does not provide
a safe mechanism for forcibly terminating arbitrary
Rust computation.

---

## 20. Confirmed Turn Budget Interpretation

The existing production DerivedProcessor uses two
separate loops within one computational turn.

Conceptually:

```rust
for _ in 0..max {
    admit_available_input();
}

for _ in 0..max {
    process_eligible_financial_event();
}
```

The first loop admits up to the configured number
of applicable input publications.

The second loop processes up to the configured
number of eligible financial events.

These are different computational units.

Additionally, admitting one input publication can
inspect multiple financial records.

### Consequence

With:

```toml
max_events_per_turn = 512
```

the actual production processor may:

```text
Admit up to 512 input publications.

Process up to 512 eligible financial records.
```

The setting therefore does not represent one strict
combined limit of 512 elementary financial operations.

This is a confirmed implementation characteristic.

It does not establish that the current turn duration
is operationally unacceptable.

### Recommended remaining work

Document the actual work-unit semantics.

Measure representative turn duration.

If stronger scheduling fairness is required, establish
an explicit combined work or time budget.

Do not assume that one trade, one complete depth
publication and one conversion operation have
identical computational cost.

---

## 21. ProcessorMailbox

The existing bounded work representation is:

```rust
ProcessorMailbox<E>
```

Relevant implementation:

```text
infrastructure/processing/mailbox.rs
```

The mailbox stores queued work with its applicable
accounted byte size.

Its limits are represented through:

```rust
pub struct MailboxLimits {
    pub max_events: usize,
    pub max_bytes: usize,
}
```

The mailbox maintains FIFO ordering.

Its admission validation considers:

- Whether admission is closed.
- Maximum individual work size.
- Local event capacity.
- Local byte capacity.
- Shared aggregate budget availability.

A mailbox does not silently accept an unlimited
population of computational work.

---

## 22. Managed Mailbox Admission

The current managed mailbox is associated with
a specific processing registration.

The corresponding ingress handle is:

```rust
ProcessorIngress<E>
```

Admission validates that the registration remains
current and authorized.

The managed admission path coordinates:

```text
Validate current registration
             ↓
Validate mailbox capacity
             ↓
Reserve aggregate budget
             ↓
Insert work
             ↓
Notify scheduler
```

The pool retains the applicable registration
authority during the admission and scheduler
notification transition.

This avoids accepting a work item into a mailbox
without the corresponding execution registration
being able to receive its required activation.

---

## 23. Rejected Work Ownership

The mailbox and processing ingress interfaces
return rejected work to the caller.

For example:

```text
Input event supplied.

Mailbox capacity exhausted.

Admission rejected.

Original input returned with the error.
```

The rejection does not silently consume the
original work item.

This allows the caller to establish its own
explicit failure disposition.

The production financial adapter treats an
unrecoverable complete input delivery rejection
as a continuity failure.

It does not continue processing later financial
events while pretending that the rejected
delivery was accepted.

---

## 24. Aggregate BufferBudget

One particularly important existing capability is:

```rust
BufferBudget
```

The processing pool creates a shared aggregate
buffer budget using:

```text
buffered_events

buffered_bytes
```

The budget is shared by applicable managed
processor mailboxes.

It accounts for:

```text
Queued work

In-flight work

Retained terminal work
```

This is more sophisticated than independently
limiting only the number of entries waiting
inside each mailbox.

### Example

Suppose a processor extracts a large input from
its mailbox.

The input leaves the ordinary queue.

However, the processor still owns its memory
and computational responsibility.

The existing aggregate budget transfers the
charge from queued ownership to in-flight
ownership.

It does not immediately release the reservation.

---

## 25. Aggregate Accounting States

The shared budget exposes:

```rust
BufferStatus
```

The representation contains applicable:

```text
Queued events
Queued bytes

In-flight events
In-flight bytes

Retained terminal events
Retained terminal bytes

Completed events
Completed bytes

Abandoned events
Abandoned bytes

Indeterminate events
Indeterminate bytes

Rejected events
```

The current retained budget population is:

```text
Queued
    +
In-flight
    +
Retained terminal
```

Completed and abandoned work are no longer
ordinary retained resource ownership.

They remain observable through their cumulative
accounting counters.

This distinction is useful for both runtime metrics
and terminal processing diagnostics.

---

## 26. WorkBatch

Managed processors extract work through:

```rust
take_work(...)
```

The returned representation is:

```rust
WorkBatch<E>
```

The batch owns:

- Extracted work population.
- Accounted bytes.
- Associated mailbox state.
- Applicable accounting reservation.
- Terminal disposition.

The reservation remains owned by the batch while
its payload is retained.

The managed mailbox deliberately distinguishes
this interface from the simpler unmanaged
`take_batch` operation.

Managed processors must not bypass tracked work
ownership merely by removing events from the
ordinary queue.

---

## 27. Work Completion

A tracked batch can be settled through:

```rust
complete(...)
```

This establishes successful completion of the
applicable computational work ownership.

It releases the corresponding retained accounting
reservation when the batch is disposed of.

The completion does not independently establish
successful downstream Router publication.

For example:

```text
Input processed successfully.

Derived output admitted to output mailbox.

Router has not yet accepted that output.
```

The input computational work and output
publication remain separate ownership units.

---

## 28. Abandoned And Indeterminate Work

The existing accounting distinguishes:

```text
Completed work

Abandoned work

Indeterminate work
```

### Completed

The owner explicitly established successful
processing.

### Abandoned

The owner explicitly discarded or cancelled
retained work.

### Indeterminate

The work batch was dropped without an explicit
successful or abandoned disposition.

This can occur during applicable unexpected
failure or unwinding.

### Financial significance

An indeterminate computational batch must not
automatically be replayed as though none of
its financial operations were performed.

Some computation may have occurred before the
failure.

The current architecture conservatively preserves
that uncertainty.

---

## 29. Terminal Work Retention

When processing terminates, applicable work
can move into a retained terminal population.

For example:

```text
Processor fails.

Three input publications remain queued.

Two calculated outputs remain unpublished.
```

The corresponding retained terminal work can
remain owned by a ProcessingReport.

Its accounting reservation remains active while
the report retains that population.

This prevents terminal diagnostic ownership
from becoming an unaccounted memory population.

The implementation does not label all terminal
retained work as actively executing.

This distinction is already explicitly tested.

---

## 30. ProcessingInput

The stream-facing computational input is:

```rust
pub struct ProcessingInput {
    pub stream_id: String,
    pub input_position: usize,
    pub role: InputRole,
    pub admission_ordinal: u64,
    pub delivery: RouterDelivery,
}
```

This preserves the relevant Router delivery
rather than passing only an isolated trade
or price-level value.

The processing input retains:

- Upstream stream identity.
- Declared input position.
- Data or reference role.
- Processor-local admission order.
- Complete Router delivery and custody.

This provides the financial context required
by the existing Derived processing algorithms.

---

## 31. Router Input Adapter

The stream-facing input adapter resides within:

```text
stream/processing/pipeline.rs
```

Its principal forwarding function is:

```rust
forward_router_input(...)
```

The adapter verifies that the delivery is
eligible for the current processing phase.

It checks applicable:

- Financial event validity.
- Consumer synchronization.
- Baseline acquisition conditions.
- Retained byte accounting.
- Processor ingress authority.

The adapter assigns an admission ordinal only
when the corresponding managed input is
successfully admitted.

This creates a deterministic local processing
admission boundary.

### Ordering qualification

Processor-local admission order is not necessarily
the original physical network arrival order
across different exchange connections.

It describes the actual ordering established
when the processing adapter accepts work.

---

## 32. Input Capacity Failure

If a complete Router delivery cannot enter
the bounded processing input mailbox, the
current service can terminate the affected
financial processing association.

Conceptually:

```text
Valid Router delivery extracted
             ↓
Input mailbox rejects admission
             ↓
Record rejected delivery identity
             ↓
Revoke processor publication authority
             ↓
Retire processor
```

The corresponding diagnostic representation is:

```rust
RejectedRouterInput
```

It retains applicable:

```text
Upstream stream identity

Publication sequence

Runtime generation

Accounted bytes

Complete-delivery discard evidence
```

The processor does not silently skip the
rejected observation and continue.

This is an important existing financial
continuity guarantee.

---

## 33. ProcessingOutput

Calculated financial publications are submitted
through:

```rust
ProcessingOutput
```

Relevant implementation:

```text
stream/processing/pipeline.rs
```

The output owner contains:

- Bounded output mailbox.
- Shared publication fence.
- Shared notification mechanism.
- Applicable Derived metrics.
- Terminal output failure state.
- Discontinuity observation sink.

A CPU worker invokes:

```rust
try_emit(publication)
```

to submit a calculated financial publication.

The operation does not directly perform ordinary
Router fan-out inside the CPU worker.

---

## 34. Output Mailbox Admission

The calculated output must satisfy:

```text
Current processor publication fence

Output mailbox capacity

Aggregate buffer budget

Valid retained byte accounting
```

The output admission operation preserves the
calculated publication if admission is rejected.

For example:

```text
Convert calculates a valuation.

Output mailbox has insufficient capacity.

Calculated output is rejected.
```

The implementation can fence further output
admission and retain the failure reason.

Already accepted output remains available
for the corresponding terminal accounting.

The processor must not continue as though
the rejected calculated publication had
successfully crossed the output boundary.

---

## 35. CPU Execution Versus Router Publication

The architecture establishes separate stages.

```text
CPU worker calculates financial result
                 ↓
ProcessingOutput accepts calculated result
                 ↓
ProcessingService extracts pending output
                 ↓
Router accepts publication
                 ↓
Downstream consumer receives publication
```

A processor can have successfully completed its
financial calculation while its output remains
pending.

This allows the CPU execution thread to remain
independent of the ordinary asynchronous
Router delivery lifecycle.

It also permits the runtime to distinguish
calculated, admitted and published output
through separate metrics.

---

## 36. Router Busy Retry

The output forwarding implementation attempts:

```rust
producer.try_publish(...)
```

If the Router returns:

```text
PublishError::Busy
```

the pending output is returned to the front of
its output mailbox.

The original accounting charge is preserved.

The processing service schedules another
publication attempt using the applicable
retry deadline.

The default retry delay is:

```text
1 millisecond
```

Conceptually:

```text
Processor calculates output once
             ↓
Router temporarily busy
             ↓
Retain calculated output
             ↓
Retry Router admission
             ↓
Publication accepted
```

The financial processor does not need to
reexecute the calculation merely because
Router admission was temporarily contended.

This is a particularly useful existing
correctness and performance mechanism.

---

## 37. Other Router Rejections

Not every Router rejection is treated as
temporary contention.

For example:

```text
Capacity

Revoked authority

Invalid publication

Router shutdown
```

can cause terminal failure of the applicable
processing association.

The original output is retained or accounted
through the corresponding failure lifecycle.

The implementation does not automatically
repeat every rejected financial publication
indefinitely.

### Important distinction

```text
Busy:
    Temporary admission contention.

Capacity:
    Applicable resource admission failed.

Revoked:
    Execution no longer possesses authority.
```

These failures require different treatment.

---

## 38. ProcessingService

The principal stream-facing execution owner is:

```rust
ProcessingService
```

Relevant implementation:

```text
stream/processing/service.rs
```

It integrates:

```text
Shared StreamRuntimeRegistry

StreamRouter

ProcessingPool

Processor associations

Input subscriptions

Input mailboxes

Output mailboxes

Retained financial processing state

Lifecycle commands

Terminal reports
```

The service uses the existing shared financial
runtime registry.

It does not independently assign unrelated
financial stream runtime authority.

The service itself runs an asynchronous
coordination task.

CPU execution remains owned by the dedicated
processing pool.

---

## 39. Processing Association

Each active processing association combines
the applicable:

```text
Financial stream identity

Runtime generation

Processor instance

Input subscription population

Input mailbox

Output mailbox

Router producer

Retained processing state

Readiness state

Retry deadline

Startup deadline

Retirement state
```

The association is the stream-facing owner
connecting a financial definition with
its actual computational registration.

The registry establishes whether the financial
stream is authoritative.

The processing association establishes how
the corresponding computational resources
are owned and executed.

---

## 40. StartProcessor

The existing startup request is:

```rust
pub struct StartProcessor {
    pub stream_id: String,
    pub inputs: Vec<ProcessingInputSpec>,
    pub output_semantics: PublicationSemantics,
    pub input_limits: MailboxLimits,
    pub output_limits: MailboxLimits,
    pub factory: Box<
        dyn FnOnce(ProcessorContext)
            -> Result<PreparedProcessor, String>
        + Send
    >,
}
```

This is a reusable computational construction
interface.

The request supplies the processor factory and
the applicable financial input and output
contracts.

The current production Derived startup path
constructs this request from the corresponding
validated stream definition.

The service verifies that the requested inputs
match the existing graph's ordered input
specifications.

---

## 41. ProcessorContext

A processor factory receives:

```rust
ProcessorContext
```

The context supplies applicable:

```text
Managed input mailbox

ProcessingOutput

Retained processing state
```

This allows the actual computation to consume
managed input and submit calculated output
through existing infrastructure.

The factory does not need to independently
construct another worker scheduler or Router.

### Future extensibility

This is a useful foundation for new financial
processor implementations.

However, some context and retained-state structures
are currently specific to existing Derived
processing.

The interface should not be described as a
complete general-purpose plugin system.

---

## 42. PreparedProcessor

The factory returns:

```rust
PreparedProcessor
```

with:

```text
A boxed Processor implementation.

An asynchronous readiness future.
```

The existing convenience constructor can
establish an immediately completed factory
readiness condition.

The readiness future allows computational
construction to be distinguished from
additional initialization requirements.

This may become useful for future stateful
financial processors.

However, the current interface does not
independently implement historical Bootstrap
or continuous catch-up.

Those remain future execution contracts.

---

## 43. Processor Planning And Construction

The production Derived startup path performs
operation resolution through:

```rust
tokio::task::spawn_blocking(...)
```

The actual processor factory is also invoked
through Tokio's blocking execution facility.

This keeps potentially expensive construction
work out of the ordinary asynchronous service
execution path.

Conceptually:

```text
Asynchronous management task
             ↓
Blocking planning/construction task
             ↓
Construct financial processor
             ↓
Register processor in dedicated CPU pool
```

### Important resource distinction

Processor planning and construction do not
necessarily execute inside the dedicated
MarketForge CPU worker population.

They can execute on Tokio's blocking threads.

Consequently:

```toml
workers = 4
```

does not establish that every computational
operation associated with processor startup
and execution is limited to four operating-system
threads.

The future Resource Manager should account
for these construction workloads separately.

---

## 44. Processing Startup Sequence

The service startup process performs:

```text
Validate request and service capacity
                 ↓
Validate declared graph inputs
                 ↓
Begin financial runtime generation
                 ↓
Create managed input mailbox
                 ↓
Create managed output mailbox
                 ↓
Attach authorized Router producer
                 ↓
Attach required input subscriptions
                 ↓
Construct processor
                 ↓
Register processor with CPU pool
                 ↓
Await applicable readiness
                 ↓
Validate and freeze dependencies
                 ↓
Mark financial stream Running
```

The service can establish subscriptions before
the processor has completed construction.

This allows the existing Router queues to
retain applicable early financial observations.

The application can prepare these associations
before activating required cold Sources.

---

## 45. Processing Phases

The stream-facing service distinguishes its
own association phases.

```text
Starting

Ready

Retiring

Terminal
```

These complement the shared financial runtime
registry lifecycle.

For example:

```text
Registry:
    Starting

Processing association:
    Starting

CPU registration:
    Already exists

Required inputs:
    Not yet ready
```

The corresponding processor is not yet an
ordinary Running financial stream.

The service must establish the complete
applicable dependency readiness contract.

---

## 46. Dependency Readiness

The current readiness confirmation requires
applicable:

- Processor construction completed.
- Processor readiness future completed.
- Input subscriptions remain active.
- Input observers report applicable synchronization.
- Required upstream runtime states are Running.
- Required input generations agree.
- Dependency generation freezing succeeds.
- Processor admission remains open.

Only after these conditions does the service
mark the financial stream Running.

This is an important distinction between:

```text
Processor exists

Processor dependencies are available

Processor is financially ready
```

### Current qualification

The readiness checks establish current runtime
and subscription availability.

They do not independently establish that every
historical initialization requirement of an
arbitrary future stateful algorithm has been
completed.

Such requirements must participate in the
processor's own initialization contract.

---

## 47. Startup Deadline

The Derived processing configuration includes:

```toml
[runtime.processing.derived]
startup_timeout_ms = 5000
```

The processing association establishes its
startup deadline before its processor factory
has necessarily completed.

This deadline covers applicable startup and
input readiness conditions.

If the association remains Starting when the
deadline expires, the service can fail and
retire it.

### Cross-component configuration concern

The current defaults include:

```text
Source initial readiness timeout:
    30 seconds

Derived startup timeout:
    5 seconds
```

A cold Derived operation may depend on a
Source requiring:

- WebSocket connection establishment.
- Subscription acknowledgment.
- REST snapshot acquisition.
- Snapshot reconciliation.
- Financial publication.

The Derived startup deadline can therefore
expire before the upstream Source reaches
its own permitted readiness deadline.

### Recommended remaining work

Establish compatible startup deadlines across
the complete cold dependency graph.

A Derived processor should not fail merely
because an otherwise valid upstream Source
requires a longer authorized initialization
period.

The actual operational frequency of this
condition requires executable verification.

---

## 48. Processing Input Polling

The service maintains asynchronous receive
operations for the applicable input
subscription population.

It rotates its input polling starting
position through a retained cursor.

This provides an existing mechanism for
avoiding a permanently fixed preferred
input position.

When a processor is not yet constructed,
the service can observe terminal subscription
failure without immediately forwarding
ordinary financial work into a nonexistent
processor registration.

Once the processor instance exists, applicable
Router deliveries can be admitted into its
managed input mailbox.

### Scalability consideration

The current service reconstructs its receive
future population as part of its main
coordination loop.

Large association populations may therefore
introduce repeated:

- Subscription enumeration.
- Temporary future allocation.
- Input status inspection.
- Synchronization overhead.

No production bottleneck was established.

Representative profiling should determine
whether this architecture requires optimization.

---

## 49. Output Forwarding Fairness

The service processes pending output
cooperatively.

The inspected output forwarding loop allows
up to:

```text
64 output publication attempts
```

per applicable Ready association during one
service iteration.

This prevents one association from
unconditionally draining its entire output
population before the service considers
other associations.

However, it is not a strict bound on the
complete service iteration duration.

The service can also perform:

- Readiness checks.
- Dependency validation.
- Failure handling.
- Status updates.
- Retirement.
- Other association work.

This behavior should be evaluated under
representative multi-processor workloads.

---

## 50. Derived Processing Configuration

The production Derived processor uses
additional operation-specific limits.

```toml
[runtime.processing.derived]
max_inputs = 128
state_events = 4096
state_bytes = 16777216
startup_timeout_ms = 5000
stall_timeout_ms = 5000
retry_delay_ms = 1
planning_steps = 100000
```

These provide controls for:

| Setting | Purpose |
|---|---|
| max_inputs | Immediate and applicable original Source fan-in |
| state_events | Retained computational financial event population |
| state_bytes | Accounted retained computational input bytes |
| startup_timeout_ms | Startup and required input readiness deadline |
| stall_timeout_ms | Retained computational progress deadline |
| retry_delay_ms | Applicable temporary processing/Router retry delay |
| planning_steps | Conversion planning work limit |

These settings coexist with the pool's aggregate
buffer budget.

They do not independently represent the complete
memory footprint of the financial algorithm.

---

## 51. Retained Processing State

The production Derived processor maintains:

```rust
RetainedProcessingState
```

Relevant implementation:

```text
stream/processing/operations.rs
```

Its current retained structures include:

```text
Pending input publications

Per-publication consumption cursors

Ordered head-selection heap

Reference-input retained work

Progress deadline

Derived execution status
```

The processor can retain an input publication
after extracting it from the ordinary mailbox.

For example:

```text
Event-time Merge receives data.

Another required input has not advanced
its ordering frontier.

The original input remains retained.
```

The corresponding WorkBatch remains charged
while the processor retains that publication.

This is an important existing resource
ownership mechanism.

---

## 52. Ordered Head Selection

The retained ordered processing representation
uses a heap of applicable publication heads.

Conceptually:

```text
Pending publication A
    Current eligible head

Pending publication B
    Current eligible head

Pending publication C
    Current eligible head
```

The processor can select the next applicable
head without reconstructing and sorting its
complete retained publication population
for every emitted financial event.

It retains the original publication and its
current consumption cursor.

After consuming one record, the next head
from the same publication can become eligible.

This is useful existing infrastructure for
event-time financial processing.

The exact Merge ordering algorithm will be
examined in Document 11.

---

## 53. Conversion Reference Ownership

The retained processing state also contains
reference-input work holds.

For example:

```text
Reference Source:
    BTCUSDT trades

Principal data:
    ETHBTC trades
```

The conversion processor needs applicable
reference financial observations after the
ordinary input delivery has been consumed.

The existing implementation retains the
corresponding reference WorkBatch.

When a newer retained reference replaces
the previous one, the previous work
ownership can be completed.

This preserves accounting for retained
reference input populations.

However, the aggregate budget does not
independently account for every allocation
inside the conversion algorithm's internal
state.

---

## 54. Mailbox Events Versus Financial Events

Several different units appear in the
processing configuration.

### Mailbox event

An admitted work item, which can contain a
complete Router publication.

### Financial event

An individual trade, depth operation or
Derived financial event within a publication.

### Depth level operation

One individual retained price-level change
within a logical depth operation.

For example:

```text
One input mailbox event

Contains:
    One Router trade publication

Containing:
    100 canonical trades
```

That mailbox event contains 100 financial
trade records.

A single depth publication can also contain
many price-level operations.

### Architectural consequence

The current resource settings do not all
count the same financial unit.

The local Derived retained-state calculation
counts the applicable financial event population.

The managed mailbox aggregate event count
counts accepted mailbox work items.

The runtime documentation and metrics should
make these units explicit.

---

## 55. Retained-State Limit Timing

The production Derived processor can transfer
a complete accepted WorkBatch into its
retained processing state.

It then refreshes the corresponding retained
event and byte accounting and checks the
operation-specific state limits.

If the resulting population exceeds those
limits, processing fails.

This is an explicit bounded failure contract.

However, the operation-specific retained-state
limit is not necessarily a strict preallocation
reservation for every intermediate internal
structure.

The aggregate mailbox reservation provides
an additional outer bound.

A future analytical processor must establish
its own appropriate state-allocation contract.

---

## 56. Computation Stall Deadline

The production ordered processor can retain
financial work while waiting for an eligible
event-time frontier.

The implementation establishes a progress
deadline when:

```text
Ordered processing is active.

Pending financial work exists.

No eligible head can currently progress.
```

The default stall timeout is:

```text
5 seconds
```

A healthy idle processor with no retained
pending financial work does not automatically
fail merely because no new observation
arrived within five seconds.

This distinction is important.

```text
Idle:
    No work requires progress.

Stalled:
    Retained work cannot make required progress.
```

The service can schedule a processor activation
when its retained-work deadline expires.

---

## 57. Stall Deadline Is Not A CPU Timeout

The stall deadline does not forcibly interrupt
an executing financial calculation.

It concerns the processor's retained financial
progress conditions.

For example:

```text
Processor executing expensive computation
for 20 seconds.
```

The ordinary retained-work stall timer does
not independently terminate that running
Rust computation.

The worker remains occupied until its turn
returns or the containing process is
terminated.

Future computational operations must preserve
appropriate cooperative execution behavior.

This will become particularly important for:

- Expensive Spectra calculations.
- Large state updates.
- ML inference.
- Model initialization.
- Future optimization algorithms.

---

## 58. Retained State Synchronization

The current Derived processor owns a shared
retained-state structure protected by a mutex.

The worker holds the state lock while performing
the applicable computational turn.

The service reads the same retained state
for:

- Status.
- Progress deadlines.
- Terminal reporting.

This establishes consistent observations.

However, service status collection can wait
while a processor holds the retained-state
lock.

### Potential consequence

A long-running computational turn may delay
some service observation and coordination
operations.

The existing architecture does not provide
complete lock-free metrics and deadline
observation for arbitrary processor state.

No operational latency defect was measured.

This should be evaluated before introducing
more expensive future processor families.

Prefer publishing lightweight observation
snapshots where actual workload measurements
justify it.

---

## 59. Dynamic Worker Resizing

Dynamic worker resizing is already implemented.

Relevant implementation:

```text
infrastructure/processing/pool/resize.rs
```

The pool handle exposes:

```rust
set_workers(target, expected_revision)
```

The requested target is absolute.

For example:

```text
Current workers:
    4

Requested target:
    8
```

The request means that the pool should
transition to eight workers.

It does not mean that eight additional
workers should be created.

The low-level resize interface permits
targets from 1 through 1024.

The management layer applies its own
applicable operator limits.

---

## 60. Resize Revision

The pool maintains a resize revision.

A resize request includes the expected
revision.

This prevents unrelated concurrent resize
operations from silently overwriting one
another.

The current pool permits one pending
resize transition.

A repeated request for the same pending
target can return its existing revision.

A conflicting target during an existing
resize transition is rejected.

This is a useful operational concurrency
contract.

---

## 61. Worker Growth

Increasing the worker count follows a
staged activation process.

```text
Request larger target
          ↓
Create additional worker threads
          ↓
Keep new workers inactive
          ↓
Verify staged worker creation
          ↓
Activate staged workers
          ↓
Confirm resulting worker population
```

If some new workers cannot be created,
the staged workers are retired.

The original worker population is
preserved.

This avoids partially activating a failed
growth operation without reporting its
actual outcome.

The implementation also coordinates growth
with the shared shutdown state.

New workers must not become active after
shutdown authority has been established.

---

## 62. Worker Shrink

Reducing the worker count follows cooperative
retirement.

```text
Current workers:
    8

Requested workers:
    4
```

The supervisor selects applicable worker
controls for retirement.

An idle selected worker can exit.

A worker executing a processor turn must
complete its applicable turn before exiting.

The processor registration and financial
state remain available for subsequent work
on the surviving pool.

Worker resizing does not inherently require
recreating every registered financial
processor.

### Important consequence

Worker shrink completion is not necessarily
immediate.

A long-running active turn can delay the
actual worker retirement.

The requested worker target and achieved
worker population remain separate
observations.

---

## 63. Worker Supervisor

The separate supervisor thread owns the
worker join handles throughout normal
execution and resizing.

It periodically:

- Observes requested resize target.
- Creates staged workers.
- Requests selected worker retirement.
- Joins finished workers.
- Updates worker population metrics.
- Confirms resize completion.
- Coordinates pool shutdown.

The current supervisor uses a separate
wait mechanism with a ten-millisecond
polling interval.

This prevents the supervisor from
consuming a scheduler notification
intended for an idle CPU worker.

The separation is explicitly covered by
existing tests.

---

## 64. Worker Population Metrics

The pool exposes detailed worker
observations through:

```rust
PoolStats
```

The relevant categories include:

```text
Requested workers

Configured workers

Starting workers

Running workers

Retiring workers

Started workers

Exited workers

Active workers

Executing processors

Unexpected worker exits

Resize revision

Resize pending
```

These categories must remain distinct.

For example:

```text
Requested workers:
    8

Running workers:
    4

Starting workers:
    4

Resize pending:
    true
```

This is not a completed eight-worker pool
yet.

The existing management infrastructure can
observe the actual transition.

---

## 65. Worker Resizing Is Not Resource Management

The existing pool can change its number of
dedicated processing workers.

However, worker resizing does not independently
establish:

- Available machine-wide CPU capacity.
- CPU reservations for network processing.
- PostgreSQL CPU requirements.
- Historical Pipeline worker admission.
- Operating-system process priority.
- Memory budget changes.
- GPU allocation.
- Disk or network bandwidth allocation.

The current worker pool is an existing
execution resource owner.

The future global Resource Manager should
coordinate its allowed capacity.

Do not implement another thread pool merely
to support global resource allocation.

---

## 66. Processor Failure Handling

The worker executes processor turns inside
the applicable panic-catching boundary.

The existing failure model distinguishes:

```rust
ProcessorFailureKind::Error

ProcessorFailureKind::Panicked
```

An ordinary processor error can terminate
the corresponding registration.

A caught processor panic does not
automatically terminate the worker thread.

Conceptually:

```text
Worker executes Processor A.

Processor A returns error or panics.

Processor A is retired.

Worker remains available for other processors.
```

This is an important existing failure
isolation property.

---

## 67. Processor Destruction

Processor destruction can execute arbitrary
Rust destructor behavior.

The existing pool deliberately performs
processor destruction outside the central
scheduler lock.

This avoids retaining the scheduling lock
during potentially expensive or reentrant
destructor execution.

The implementation also catches applicable
destructor panics.

A destructor panic is retained as a
failure observation rather than automatically
being classified as a successful clean
retirement.

This is a substantial operational correctness
mechanism already present in the runtime.

---

## 68. Unexpected Worker Failure

A processor panic and a worker infrastructure
failure are different conditions.

An unexpected panic escaping the ordinary
worker loop causes:

```text
Unexpected worker exit observation

Pool shutdown state

Closure of applicable processor admission
```

The ProcessingService observes this condition
and fences its affected associations.

The current architecture does not silently
replace an unexpectedly failed infrastructure
worker and continue as though the internal
pool state were guaranteed valid.

### Future consideration

Automatic infrastructure recovery would require
a carefully established worker and scheduler
consistency contract.

The existing fail-closed behavior should be
preserved until such recovery is explicitly
designed and verified.

---

## 69. Retained Processor Failures

The pool retains failed registration evidence.

A new registration cannot automatically
reuse a processor identity while its previous
failure remains unacknowledged.

Retained failure ownership participates in
the corresponding registration capacity.

This prevents an unbounded population of
unacknowledged failed processor identities.

The service acknowledges the low-level
failure when it has established the
corresponding terminal processing report.

The failure evidence is therefore transferred
through an explicit ownership boundary.

---

## 70. Dependency Failure Handling

A processor depends on continuing validity
of its required upstream execution population.

The service checks applicable:

- Upstream runtime generation.
- Upstream lifecycle.
- Input subscription continuity.
- Processor publication authority.

For a Ready association, the inspected
service treats an upstream runtime state
other than Running as a loss of required
input authority.

This can cause terminal retirement of the
dependent processing association.

### Important consequence

A recoverable Source interruption can become
a terminal Derived processing failure.

For example:

```text
Source A:
    Running

Merge B:
    Running

Source A disconnects.

Source A:
    Recovering

Merge B:
    Required input authority lost.

Merge B:
    Failed
```

Source A may later recover successfully.

The existing Merge B registration does not
necessarily resume automatically.

The registry's ordinary reconciliation
deliberately avoids uncontrolled Failed
stream restart loops.

### Recommended remaining work

Establish the desired dependent recovery policy.

Possible behaviors include:

```text
Fail and require explicit retry.

Automatically restart from a new compatible
financial initialization boundary.

Suspend and resume only when retained
computational state remains provably valid.
```

The appropriate behavior depends on the
financial operation.

Do not automatically resume arbitrary
stateful processors after an upstream gap.

---

## 71. Coordinated Processor Retirement

The current service performs a retirement
transition through its existing fence
mechanism.

Conceptually:

```text
Revoke financial runtime publication authority
                    ↓
Fence calculated output admission
                    ↓
Close processor input admission
                    ↓
Release upstream subscriptions
                    ↓
Release Router producer
                    ↓
Request processor registration retirement
                    ↓
Wait for executing turn to settle
                    ↓
Construct terminal processing report
```

The financial authority is revoked before
potentially slow processor destruction.

This prevents an obsolete processor from
continuing to publish while cleanup is
still in progress.

Retirement does not assume that a running
computation can be forcibly stopped.

---

## 72. Startup Cancellation

The service tracks whether the startup
caller cancels its pending operation.

If an accepted startup loses its caller,
the service can retire the corresponding
association rather than leaving an
unowned processing registration.

The startup cancellation guard notifies
the existing service owner.

This establishes an explicit cleanup
contract.

### Construction limitation

If a blocking factory has already begun
executing, cancellation cannot independently
guarantee immediate termination of that
blocking computation.

The association must retain the applicable
ownership until construction and cleanup
settle.

This is another reason future expensive
initialization workloads require explicit
resource and cancellation contracts.

---

## 73. Stop Cancellation

A requested processor stop is owned by
the service after acceptance.

Dropping the caller's wait does not
independently restore the previous
publication authority.

The service continues the applicable
retirement operation.

The corresponding runtime generation
prevents stale stop completion from
modifying a replacement execution.

This is an important existing property
for administrative operations.

---

## 74. ProcessingReport

The current terminal report is:

```rust
ProcessingReport
```

It retains applicable:

```text
Stream identity

Runtime generation

Processor token

Terminal disposition

Failure reason

Low-level processor failure

Input accounting

Output accounting

Unprocessed input

Unpublished output

Retained processor input

Upstream input status

Router accepted output count

Rejected Router input evidence
```

This is substantially more detailed than
an ordinary terminal error string.

It establishes ownership of computational
work that could not complete normally.

---

## 75. Terminal Dispositions

The existing terminal classification includes:

```rust
pub enum TerminalDisposition {
    Stopped,
    Failed,
    Superseded,
    Abandoned,
}
```

These represent different execution
outcomes.

### Stopped

Coordinated retirement completed under
the applicable stop authority.

### Failed

The processing association encountered
a terminal execution or continuity failure.

### Superseded

The corresponding execution generation
was replaced or became obsolete.

### Abandoned

Applicable execution ownership was
cancelled or abandoned.

The terminal report preserves these
distinctions rather than treating every
processor exit as a successful stop.

---

## 76. Partial Financial Work Evidence

The existing terminal retained-input
representation contains:

```rust
RetainedProcessorInput
```

with an applicable:

```text
next_record_ordinal
```

This identifies the already consumed
prefix of a retained publication.

For example:

```text
Publication contains 100 trades.

Processor consumed records 0–39.

Failure occurs.

Retained publication remains available.

Next record ordinal:eports.

However, the inspected Live application
retrieves applicable processing reports
during failure handling and retirement
and invokes:

```rust
report.discard()
```

The discard method abandons the retained
unprocessed and unpublished payloads.

It releases their applicable accounting
ownership.

### Architectural distinction

```text
Detailed processing failure report exists.

Application retrieves report.

Application explicitly discards retained work.
```

This prevents indefinite retained payload
accumulation.

However, it does not independently establish
durable retention of the complete terminal
diagnostic report.

The runtime registry retains its applicable
bounded error information.

Some other metrics and integrity observations
also remain available.

### Recommended remaining work

Separate compact terminal diagnostic retention
from expensive retained financial payload
ownership.

For example:

```text
Retain bounded terminal metadata.

Release unprocessed financial payloads
according to explicit policy.
```

The exact diagnostic retention policy should
be established during the management and
observability reviews.

Do not retain unlimited failed processor
payloads merely for debugging.

---

## 79. Pool Shutdown

The existing pool exposes:

```rust
shutdown_until(deadline)
```

The shutdown path:

- Closes applicable managed admission.
- Stops ordinary scheduling.
- Requests worker shutdown.
- Retains actual worker ownership.
- Waits for supervisor completion until
  the supplied deadline.

The outcome is:

```rust
pub struct ShutdownOutcome {
    pub complete: bool,
    pub unfinished_workers: usize,
    pub unfinished_processors: usize,
    pub unexpected_worker_exits: usize,
}
```

A shutdown request is not automatically
reported as successful completed cleanup.

The worker supervisor retains actual
ownership of unfinished work.

---

## 80. Shutdown Deadline Limitation

Consider a processor executing a turn
that does not return.

The application requests shutdown.

The configured deadline expires.

The pool can report:

```text
complete = false

unfinished_workers > 0
```

The worker has not been safely terminated.

This is correct and conservative.

Rust cannot generally terminate an arbitrary
running thread while guaranteeing financial
state and memory consistency.

### Operational implication

Future expensive processors should support
appropriate cooperative cancellation and
bounded execution turns.

The process supervisor may require a separate
last-resort process termination policy.

Do not represent a timed-out shutdown as
successful computational cleanup.

---

## 81. ProcessingService Shutdown

The stream-facing service coordinates
retirement of its existing associations.

It also establishes the applicable pool
shutdown deadline.

The actual blocking pool shutdown wait is
performed through Tokio's blocking
execution facility.

If the deadline expires, the service can
return an incomplete shutdown outcome.

A subsequent shutdown observation can
continue establishing the actual final
completion.

The service's accepted shutdown lifecycle
does not simply detach every worker and
claim that resources have been released.

---

## 82. Aggregate Processing Memory Boundary

The existing BufferBudget is an important
foundation for future global resource
management.

However, it does not independently account
for the complete processing runtime memory
footprint.

Additional allocations can include:

```text
Processor algorithm state

Worker thread stacks

Planning structures

Processor factory allocations

Temporary conversion calculations

Ordering heap allocations

Per-origin sequence tracking

Metrics snapshots

Subscription objects

Router-owned input before extraction
```

The current budget primarily accounts for
applicable managed work ownership.

It is not a hard operating-system memory
ceiling.

### Future requirement

A new financial processor should establish
an explicit resource model for its retained
algorithmic state.

For Spectra, this may be particularly
important for:

- Order-book analytical state.
- Rolling windows.
- Historical initialization.
- Price-level statistics.
- Cross-market relationships.
- Intermediate feature populations.

Do not assume that the existing mailbox
budget automatically bounds all future
financial algorithm state.

---

## 83. Relationship With Source Execution

The existing dedicated processing pool
primarily executes Derived financial
operations.

The Source runtime currently performs its
ordinary normalization and financial integrity
work inside its asynchronous Source task.

Consequently:

```text
Increasing processing workers
```

does not independently increase dedicated
CPU capacity for:

- Native WebSocket parsing.
- Trade normalization.
- Source duplicate detection.
- Source depth reconstruction.
- REST snapshot reconciliation.

These remain separate workloads.

The future Resource Manager should
coordinate their combined CPU requirements.

It should not assume that every CPU-intensive
operation is already submitted through
ProcessingPool.

---

## 84. Relationship With Future Resource Manager

The current architecture already contains
several valuable local resource controls.

```text
ProcessingPool
    Dedicated worker population

ProcessingScheduler
    Registration and activation capacity

ProcessorMailbox
    Local input/output work limits

BufferBudget
    Aggregate managed work accounting

DerivedProcessingConfig
    Operation-specific retained-state limits
```

The future global Resource Manager should
coordinate these existing authorities.

Conceptually:

```text
Live Resource Manager
│
├── Source acquisition resources
├── ProcessingPool worker allocation
├── Processing retained-state budgets
├── Router memory budgets
├── PostgreSQL recording resources
├── Bootstrap child-process budgets
└── Future analytical workloads
```

The Resource Manager should answer:

```text
Which workload may receive resources?

How much may it receive?

Which reservations already exist?

What happens under resource pressure?
```

The processing pool should continue answering:

```text
Which registered processor executes next?

How are execution turns scheduled?

How is a processor retired?
```

These are different responsibilities.

---

## 85. Relationship With Bootstrap

Future Bootstrap preparation may require
substantial computational and memory
resources.

The current processing runtime provides:

- Reusable dedicated CPU execution.
- Processor readiness representation.
- Explicit input ownership.
- Retained state.
- Publication authority.
- Generation-fenced retirement.

However, it does not currently provide:

- Historical processor initialization contracts.
- Bootstrap session ownership.
- Durable state checkpoints.
- Large historical input preparation.
- Historical-to-live catch-up.
- Bootstrap process resource grants.
- Seamless historical-to-live processor handoff.

The existing processing runtime can potentially
participate in future initialized computation.

Bootstrap itself must not create an independent
global CPU scheduling authority.

Live remains the intended owner of complete
workload resource admission.

---

## 86. Relationship With Spectra

The existing processing architecture provides
much of the computational execution machinery
needed by future financial analytics.

Conceptually:

```text
Trade Source
      │
      ├────────────────┐
      │                ▼
Depth Source ────── SpectraProcessor
                       │
                       ▼
                ProcessingOutput
                       │
                       ▼
                  StreamRouter
```

A future Spectra processor could reuse:

```text
Processor registration

Dedicated CPU workers

Execution leases

Managed input mailboxes

Output admission

Aggregate work accounting

Lifecycle supervision

Failure handling
```

However, the existing processor and publication
interfaces currently operate around the
implemented trade, depth, Merge and Convert
contracts.

Spectra will still require its actual:

- Financial analytical representation.
- Algorithm implementation.
- Output schema.
- State ownership.
- Initialization policy.
- State resource accounting.
- Financial continuity requirements.

Do not interpret computational extensibility
as completed analytical functionality.

---

## 87. Existing Scheduler Verification

The scheduler contains tests including:

```text
notifications_are_coalesced

processor_cannot_execute_twice_concurrently

processors_execute_in_round_robin_order

registration_reserves_activation_capacity

cannot_unregister_running_processor

new_generation_requires_old_generation_to_stop

foreign_lease_cannot_complete_a_turn
```

These establish useful existing verification
of the generic execution contract.

The tests should be reused when introducing
additional financial processor families.

They were not freshly executed during this
review.

---

## 88. Existing Pool Verification

Representative pool tests include:

```text
partial_worker_startup_joins_started_workers

processor_requeues_until_work_is_finished

independent_processors_can_execute_concurrently

notification_during_execution_schedules_another_turn

processor_panic_does_not_kill_worker_thread

shutdown_waits_for_running_turn

processor_failure_requires_acknowledgment

retirement_waits_for_running_processor

retirement_suppresses_pending_rescheduling
```

These verify meaningful computational
ownership boundaries.

Additional regression tests cover:

```text
tracked_batch_keeps_aggregate_reservations_and_reports_unwind

aggregate_budget_is_shared_across_registrations_and_inflight_batches

retained_terminal_work_stays_charged_without_being_labeled_executing

destructor_panic_is_a_failed_retirement_not_a_clean_stop

shutdown_timeout_retains_workers_and_can_be_retried
```

The existing verification infrastructure is
substantial.

---

## 89. Existing Worker Resize Verification

Representative resize tests include:

```text
supervisor_does_not_consume_worker_activation_wakeups

repeated_growth_and_idle_retirement_preserve_registrations

failed_staged_growth_preserves_original_pool

shrink_waits_for_turns_and_shutdown_retains_ownership

retirement_during_turns_returns_state_and_execution_leases

growth_cannot_activate_workers_after_shutdown
```

These establish the intended dynamic worker
ownership behavior.

The application management path should
continue verifying the actual requested
versus achieved worker population.

No fresh resize test results were obtained
during this inspection.

---

## 90. Existing ProcessingService Verification

The main integration suite resides within:

```text
engine/tests/live/integration/processing/main.rs
```

Representative scenarios include:

```text
real_router_stateful_cpu_pipeline_preserves_identity_and_order

controlled_startup_input_establishes_readiness_before_public_ingress

canceled_stop_keeps_ownership_and_fences_before_executing_turn_finishes

automatic_panic_cleanup_marks_registry_failed_and_retains_inflight_accounting

factory_readiness_errors_and_panics_cleanup_without_false_running

input_saturation_fails_continuity_and_accounts_rejected_delivery

output_router_saturation_retains_original_without_reexecuting_processor

pending_output_limit_reports_operational_error_and_preserves_prior_output

repeated_cycles_release_registrations_subscriptions_and_bounded_reports

service_shutdown_timeout_is_observable_and_cleanup_remains_owned
```

These tests exercise the relationship between
the generic worker pool and actual financial
stream execution.

The remaining implementation should extend
these scenarios rather than construct a new
processing verification framework.

---

## 91. Existing Derived Runtime Hardening

The repository also contains:

```text
engine/tests/live/integration/derived/hardening.rs
```

Representative tests include:

```text
idle_arrival_merge_survives_computation_timeout

idle_identity_conversion_survives_computation_timeout

idle_event_time_merge_survives_computation_timeout

revoked_required_dependency_rejects_already_calculated_output_with_live_own_authority

native_book_invalidation_fences_merge_and_conversion_chain

short_data_stall_budget_does_not_expire_pending_startup
```

These establish useful boundaries between:

- Healthy inactivity.
- Computational stall.
- Startup readiness.
- Upstream financial discontinuity.
- Output publication authority.

The exact financial processing algorithms
will be reviewed in the next document.

---

## 92. Existing Performance Measurement

The repository contains an opt-in throughput
measurement:

```text
engine/tests/live/integration/derived/measurement.rs
```

The measurement includes:

```text
real_router_merge_throughput
```

It is explicitly marked as a local throughput
measurement rather than a correctness gate.

This is an appropriate distinction.

Performance should be measured separately
from deterministic financial correctness.

The existing measurement is a useful starting
point for evaluating:

- CPU worker scaling.
- Router interaction.
- Multi-input processing.
- Retained mailbox pressure.
- Output publication throughput.

No measurement was executed during this
inspection.

---

## 93. Principal Current Findings

### 93.1 Cooperative turn budget

The current `max_events_per_turn` setting
does not independently enforce one strict
combined financial work-unit or wall-clock
execution limit.

Production Derived processing uses separate
input admission and event processing loops.

### 93.2 Cold startup deadline relationship

The default Derived startup deadline is
shorter than the default Source readiness
deadline.

The complete cold dependency graph requires
compatible initialization deadlines.

### 93.3 Computational resource boundaries

Processor planning and factory construction
use Tokio blocking execution outside the
ordinary dedicated worker turn population.

### 93.4 Upstream recovery behavior

A Ready Derived association can fail when
its required Source enters Recovering.

Automatic compatible dependent
reinitialization is not established.

### 93.5 Terminal diagnostic retention

Detailed ProcessingReports exist, but the
normal application can retrieve and
explicitly discard them.

A compact retained terminal diagnostic
contract should be examined.

### 93.6 Complete state memory accounting

The existing aggregate managed work budget
does not account for every processor-owned
allocation.

### 93.7 Observation contention

Service status and deadline observation
can wait for the retained-state mutex
held during a computational turn.

Actual operational impact requires profiling.

### 93.8 Processing scalability

The service reconstructs applicable input
receive futures during its coordination
loop.

The scalability of large input and processor
populations requires measurement.

---

## 94. Current Implementation Status

These classifications describe inspected
source implementation rather than newly
executed verification.

| Capability | Current status |
|---|---|
| Dedicated operating-system CPU workers | Implemented |
| Shared pool handle | Implemented |
| Worker supervisor | Implemented |
| Processor registration | Implemented |
| Generation-specific processor token | Implemented |
| Bounded registration capacity | Implemented |
| FIFO ready scheduling | Implemented |
| Round-robin execution | Implemented |
| Notification coalescing | Implemented |
| Single execution lease per processor | Implemented |
| Independent processor parallelism | Implemented |
| Cooperative execution turns | Implemented |
| Strict wall-clock turn enforcement | Not implemented |
| Managed input mailbox | Implemented |
| Managed output mailbox | Implemented |
| Aggregate managed work budget | Implemented |
| In-flight work accounting | Implemented |
| Retained terminal work accounting | Implemented |
| Explicit work dispositions | Implemented |
| Router input adapter | Implemented |
| Router output forwarding | Implemented |
| Retry of temporarily busy Router output | Implemented |
| Reuse of calculated output during retry | Implemented |
| ProcessingService | Implemented |
| Dependency-aware processor readiness | Implemented |
| Startup deadline | Implemented |
| Retained-work stall deadline | Implemented |
| Dynamic worker growth | Implemented |
| Dynamic worker shrink | Implemented |
| Resize revision | Implemented |
| Processor panic isolation | Implemented |
| Destructor panic handling | Implemented |
| Unexpected worker failure supervision | Implemented |
| Coordinated retirement | Implemented |
| Detailed terminal reports | Implemented |
| Long-term terminal diagnostic retention | Requires review |
| Bounded shutdown observation | Implemented |
| Forced arbitrary thread cancellation | Not provided |
| Automatic dependent recovery | Incomplete |
| CPU affinity | Not implemented |
| Server-wide CPU reservations | Not implemented |
| Complete algorithm-state resource accounting | Not established |
| Bootstrap initialization integration | Deferred |
| Spectra execution implementation | Future capability |

---

## 95. Recommended Remaining Work

The existing processing runtime should be
preserved.

### Priority 1 — Dependent Recovery Policy

Establish explicit financial behavior when a
required upstream Source or book loses
continuity.

Determine which processors must restart,
which may suspend and which require a new
authoritative initialization boundary.

Do not automatically resume incompatible
retained computational state.

### Priority 2 — Startup Deadline Coordination

Establish compatible startup requirements
across cold dependency graphs.

Distinguish processor construction, Source
initialization and computational readiness.

### Priority 3 — Terminal Diagnostic Retention

Retain useful bounded failure metadata
without indefinitely retaining failed
financial payload populations.

### Priority 4 — Processing Work Units

Clarify the semantics of:

```text
Mailbox events

Financial events

Depth level operations

Execution turns
```

Measure actual computational turn duration.

Introduce stronger cooperative budgets only
where actual workloads justify them.

### Priority 5 — Resource Accounting

Integrate aggregate processing work budgets
with the future global Resource Manager.

Establish additional algorithm-state accounting
for future financial processors.

### Priority 6 — Construction Workloads

Account for blocking processor planning
and factory construction.

Establish appropriate cancellation and
resource admission for expensive future
initialization.
servation contention

Multi-processor throughput
```

Optimize demonstrated bottlenecks rather
than replacing the existing runtime.

### Priority 8 — Future Processor Integration

Extend the existing execution interfaces
when actual Spectra and analytical
requirements are established.

Do not implement speculative processing
families merely to complete the current
Live infrastructure milestone.

---

## 96. Inspection Limitations

This document is based on source inspection
of the specified GitHub revision.

No fresh Rust compilation was performed.

No processing scheduler tests were executed.

No worker resizing tests were executed.

No throughput benchmarks were executed.

No actual CPU affinity or operating-system
resource measurements were performed.

The identified configuration differences,
failure handling and accounting boundaries
are grounded in inspected implementation.

The potential performance consequences
require representative profiling.

The suggested dependent recovery and
future resource-allocation policies remain
architectural proposals.

---

## 97. Architectural Conclusion

MarketForge already contains a substantial
managed financial computation runtime.

Its established execution contract is:

```text
Authorized financial input
            ↓
Bounded managed mailbox
            ↓
Registered processor
            ↓
Cooperative execution scheduling
            ↓
Dedicated CPU worker
            ↓
Tracked computational work
            ↓
Bounded calculated output
            ↓
Authorized Router publication
```

The implementation already addresses many
important general computational concerns:

- Worker ownership.
- Single-owner mutable processor state.
- Parallel independent execution.
- Bounded work admission.
- In-flight accounting.
- Output retention.
- Publication retry.
- Dynamic worker resizing.
- Failure isolation.
- Retirement.
- Terminal accounting.
- Shutdown ownership.

The principal remaining work is not to
construct another computational runtime.

It is to establish compatible financial
recovery, operational resource policies,
complete diagnostic retention and verified
workload behavior.

Preserve the dedicated processing pool.

Preserve the existing scheduler.

Preserve managed work ownership.

Preserve independent financial publication
authority.

Coordinate future resource allocation through
Live.

Extend the actual financial processor
implementation only when the corresponding
financial requirements are established.
### Priority 7 — Operational Profiling

Measure:

```text
Worker utilization

Processor turn duration

Scheduling wait

Mailbox occupancy

Aggregate retained work

Output publication delay

Service coordination latency

Status ob
    40
```

This is valuable terminal evidence.

However, it does not independently
establish a durable resumable financial
checkpoint.

The output and financial state may have
additional partially completed effects.

The implementation explicitly warns
against blindly replaying terminal
original publications.

---

## 77. Terminal Report Resource Ownership

The report can retain complete queued and
unpublished financial work.

Its retained payload remains charged
against the existing managed buffer
budget.

The service also limits its combined
association and retained report population.

An unacknowledged report can prevent a
replacement association from starting
under the same stream identity.

This preserves explicit cleanup ownership.

It also prevents indefinite accumulation
of terminal processing state.

---

## 78. Confirmed Application Report Discard Behavior

The low-level ProcessingService provides
detailed terminal r
