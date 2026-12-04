# 06 — Publication and Recording

## 1. Status

Status: Architectural reference — deferred implementation.

This document defines the publication and recording architecture
for MarketForge Static.

Implementation must begin only after the preceding Dynamic Live,
Resource Management, Bootstrap and Forge integration milestones
have been completed and verified.

The following Static milestones establish the prerequisites for
this document:

- 00 — Architecture and Design Principles.
- 01 — Reusable Component Contracts.
- 02 — Pipeline Configuration and Compilation.
- 03 — Native Acquisition.
- 04 — Financial Processing Pipeline.
- 05 — Static Processing Graph.
- 05.1 — Dedicated Static TUI.

Static must reuse the completed MarketForge publication, streaming
and financial recording infrastructure wherever compatible.

The objective is not to implement another streaming protocol,
recording engine or persistence architecture.

The objective is to expose these capabilities as independently
selectable building blocks within the Static construction framework.

All configuration examples and execution interfaces in this
document are illustrative.

The actual implementation must follow the completed MarketForge
architecture available when Static development begins.

---

## 2. Objective

Static should allow users to determine how observations and
computational results leave their execution pipeline.

Potential outputs include:

- Original exchange-native observations.
- Classified native observations.
- Normalized financial observations.
- Integrity-accepted financial observations.
- Reconstructed financial state.
- Merged financial observations.
- Converted financial observations.
- Spectra feature observations.
- User-defined computational results.
- Machine learning inference results.
- Operational diagnostics.
- Recorded financial history.

Users should be able to select multiple independent output
destinations within the same Static execution plan.

For example:

```text
Native acquisition
        │
        ├── Native recording
        │
        ▼
Normalization
        │
        ├── Normalized publication
        │
        ▼
Financial integrity
        │
        ├── Canonical recording
        │
        ▼
Custom financial processor
        │
        ├── Feature recording
        │
        ▼
Machine learning inference
        │
        ▼
External consumer
```

Publication and recording must be independently configurable.

A pipeline that does not require recording must not instantiate
recording infrastructure.

A pipeline that performs recording without external publication
must not instantiate an unnecessary streaming server.

A pipeline that performs all its computations internally must
not require an external output merely to satisfy the execution
framework.

---

## 3. Fundamental Architectural Decisions

| Decision | Architecture |
|---|---|
| Output configuration | Declarative execution recipe |
| Output destinations | Fixed during execution-plan compilation |
| Publication implementation | Reuse completed MarketForge streaming infrastructure |
| Recording implementation | Reuse completed MarketForge recording infrastructure |
| Dynamic StreamRouter | Not instantiated |
| Output relationships | Direct or compiled communication |
| Native output | Supported through explicit native contracts |
| Canonical output | Supported through existing financial contracts |
| Custom output | Supported through registered compatible representations |
| Multiple destinations | Fixed fan-out |
| Recording | Optional |
| External publication | Optional |
| PostgreSQL | Required only where selected capabilities require it |
| Serialization | Performed only where required |
| Backpressure | Explicit per output relationship |
| Durability | Determined by the selected recording contract |
| External consumer sessions | May change without modifying the financial graph |
| Resource ownership | Explicit or centrally granted |
| Interactive configuration | Dedicated Static Ratatui TUI |
| Performance instrumentation | Optional and configurable |

These decisions establish the intended architectural direction.

Exact publication interfaces, output representations and persistence
mechanisms must be established through inspection of the completed
MarketForge implementation.

---

## 4. Publication as a Building Block

Publication should be represented as a selectable capability within
the Static pipeline constructor.

Potential publication building blocks include:

```text
Native publisher

Normalized financial publisher

Integrity-accepted financial publisher

Financial state publisher

Derived observation publisher

Feature publisher

Inference result publisher

Custom output publisher
```

These are conceptual capabilities rather than mandatory separate
implementations.

Where one existing publication component supports several compatible
representations, reuse that implementation.

Do not create a separate publisher merely because its input
contains a different financial observation type.

Publication components must declare their supported input contracts,
delivery semantics and resource requirements.

The execution-plan compiler must validate those contracts against
the selected upstream components.

---

## 5. Recording as a Building Block

Recording should also be represented as a selectable capability.

Potential recording arrangements include:

- Native market-data recording.
- Normalized financial recording.
- Integrity-accepted financial recording.
- Authoritative depth recording.
- Merged financial recording.
- Converted financial recording.
- Feature recording.
- Model output recording.
- Custom computational result recording.

Not every recording representation must necessarily be supported
by the initial Static implementation.

The available recording capabilities must follow the completed
MarketForge persistence infrastructure.

Where additional recording representations are required, establish
explicit storage and reconstruction contracts before advertising
them as available.

Do not force arbitrary custom observations into existing trade
or depth recording schemas.

---

## 6. Relationship With Dynamic Live

Dynamic Live establishes publication and recording through its
managed financial execution environment.

A representative architecture is:

```text
Source runtime
        │
        ▼
Dynamic StreamRouter
        │
        ├── Financial consumers
        ├── External streaming
        └── Financial recording
```

The StreamRouter manages relationships between dynamically existing
financial producers and consumers.

Static should instead establish those relationships during
execution-plan compilation.

```text
Financial processing component
        │
        ├── Fixed publication relationship
        └── Fixed recording relationship
```

The underlying publication and recording implementations should
remain reusable.

The mechanisms responsible for dynamically discovering and managing
their producer relationships are not required inside Static.

---

## 7. Elimination of Dynamic StreamRouter

Static must not instantiate the Dynamic Live StreamRouter to
perform publication or recording.

The execution-plan compiler already establishes:

- Which outputs exist.
- Which components produce their inputs.
- Which financial contracts apply.
- Which communication mechanisms are required.
- Which outputs are mandatory.
- Which outputs are optional.
- Which backpressure policies apply.
- Which failure relationships apply.

For example:

```text
Integrity-accepted trades
        │
        ├── Direct feature processor
        ├── Fixed recording queue
        └── Fixed publication component
```

The selected communication mechanisms may reuse independently
available primitives originating from StreamRouter.

However, reusing those primitives must not require constructing
the complete StreamRouter.

Do not introduce a universal output-routing subsystem that
recreates Dynamic Live behavior under another name.

---

## 8. Output Representation Contracts

Publication and recording components must understand the financial
or computational representation they consume.

Distinguish:

| Representation | Meaning |
|---|---|
| Original native payload | Exchange-native application-level message |
| Classified native observation | Native payload associated with an acquisition contract |
| Normalized observation | Native financial fields interpreted |
| Integrity-accepted observation | Applicable financial validation completed |
| Reconstructed state | Financial state established under its continuity contract |
| Derived observation | Computational output from declared inputs |
| Feature observation | Financial feature or feature population |
| Inference result | Computational result produced by a model |
| Custom representation | Registered user-defined output contract |
| Operational diagnostic | Non-financial execution information |

The representation contract should establish applicable:

- Data schema.
- Financial semantics.
- Financial units.
- Timestamp semantics.
- Validation level.
- Provenance.
- Ordering guarantees.
- Lifecycle requirements.
- Delivery guarantees.

The compiler must reject publication or recording relationships
where the selected output component cannot preserve the required
representation.

---

## 9. Native Publication

Static should support publishing original native financial
observations without requiring financial normalization.

```text
Native WebSocket acquisition
        │
        ▼
Native identity validation
        │
        ▼
Native publisher
        │
        ▼
External consumer
```

The publisher should preserve the applicable:

- Native payload.
- Native message boundaries.
- Acquisition identity.
- Feed identity.
- Connection generation.
- Subscription scope.
- Receipt timestamps where required.
- Acquisition lifecycle information.

Native publication must remain distinguishable from normalized
financial publication.

A native consumer may implement its own:

- Parsing.
- Financial interpretation.
- Integrity processing.
- State reconstruction.
- Computational algorithms.

MarketForge must not imply that these external operations have
been performed merely because native publication succeeded.

---

## 10. Normalized Publication

Static should support publishing normalized financial observations
without requiring financial integrity processing.

```text
Native acquisition
        │
        ▼
Normalization
        │
        ▼
Normalized publisher
```

The publication contract must identify the actual financial
representation.

Applicable metadata should distinguish:

- Financial fields successfully interpreted.
- Financial continuity not independently established.
- Applicable acquisition generation.
- Native observation provenance.

Do not advertise normalized-only output as integrity-accepted
financial output.

The publisher must not silently add stronger financial guarantees
than those established by its upstream components.

---

## 11. Integrity-Accepted Publication

Static should support publishing observations accepted by the
applicable MarketForge financial integrity components.

For example:

```text
Native acquisition
        │
        ▼
Normalization
        │
        ▼
Financial integrity
        │
        ▼
Integrity-accepted publisher
```

Publication should reuse the completed MarketForge financial
streaming contracts.

Applicable guarantees may include:

- Accepted trade observations.
- Accepted depth updates.
- Financial generation authority.
- Depth state invalidation.
- Replacement state initialization.
- Trade coverage evidence.
- Recovery provenance.
- Explicit financial continuity uncertainty.

The publisher must preserve the actual guarantees established
by the selected integrity component.

Do not reduce integrity metadata merely to simplify the
Static publication path.

Where an integrity contract permits accepted observations while
retaining explicit coverage uncertainty, the output must preserve
that distinction.

---

## 12. Financial State Publication

Some consumers require financial state rather than only
individual financial observations.

For example:

```text
Depth integrity
        │
        ▼
Authoritative order book
        │
        ├── Accepted incremental changes
        └── Supported current-state publication
```

Potential state publication mechanisms include:

- Initial state snapshots.
- Incremental state updates.
- Explicit state replacement.
- Financial state invalidation.
- Versioned state observations.

The actual mechanisms must follow the completed MarketForge
financial state and streaming contracts.

A consumer joining an existing stateful output must not receive
incremental updates that it cannot correctly interpret without
the necessary baseline.

The publisher should reuse the authoritative state owner rather
than reconstruct another independent order book merely to serve
external consumers.

State publication must preserve applicable generation authority,
snapshot consistency and update ordering.

---

## 13. Auxiliary Financial Observation Publication

The publication architecture must accommodate observation types
beyond trades and depth.

Potential supported representations include:

- Open interest.
- Funding rates.
- Predicted funding rates.
- Liquidations.
- Mark prices.
- Index prices.
- Best bid and offer.
- Ticker observations.
- Other supported financial information.

Each observation type must retain its actual financial semantics.

For example, funding information may require separate observation
and effective timestamps.

Open interest may require explicit contract-count or financial
quantity units.

Do not force these observations through trade-specific or
depth-specific publication schemas.

Only observation types supported by the completed MarketForge
infrastructure may be advertised as available.

The output architecture must remain extensible to future financial
representations.

---

## 14. Derived and Custom Publication

Static should support publishing computational results produced
by built-in and registered custom components.

For example:

```text
Financial processing
        │
        ▼
Registered liquidity estimator
        │
        ▼
Liquidity feature publisher
```

A custom component may produce:

- Scalar observations.
- Structured financial observations.
- Feature vectors.
- Statistical distributions.
- Model predictions.
- State summaries.
- Research diagnostics.
- User-defined event representations.

The publisher must consume a compatible declared output contract.

The component's registration metadata may identify:

- Output representation.
- Output schema version.
- Field definitions.
- Data types.
- Financial units.
- Timestamp semantics.
- Missing-value behavior.
- Serialization requirements.

The exact custom output architecture belongs to the future
Research and Development framework.

Architectural reference:

```text
.agents/research-and-development/README.md
```

Static must consume compatible registered representations without
becoming responsible for implementing their financial algorithms.

---

## 15. Output Destination Selection

Users should be able to select output destinations according
to their workload.

Potential destinations include:

- Existing MarketForge Unix socket streaming.
- Compatible external streaming transports.
- PostgreSQL recording.
- Supported file-based recording.
- Native capture storage.
- Custom registered output components.
- Independent external applications.
- Research consumers.
- Other compatible local or remote execution environments.

The initial supported destination population must follow the
completed MarketForge implementation.

Do not introduce additional network protocols or storage
implementations solely to maximize the number of selectable
building blocks.

New output mechanisms should be introduced only where they
serve a demonstrated requirement.

---

## 16. Direct Internal Processing Versus External Publication

Communication between components inside one Static execution
graph is not necessarily external publication.

For example:

```text
Normalizer
        │
        ▼
Integrity
        │
        ▼
Custom processor
```

may use direct function calls or fixed in-process communication.

It must not require:

- A Unix socket server.
- Serialization.
- A streaming client.
- An external publication protocol.
- A general-purpose Router.

External publication becomes necessary when observations must
cross an actual external communication boundary.

For example:

```text
Static process
        │
        ▼
External publication component
        │
        ▼
Independent consumer process
```

Do not serialize financial observations merely because two
logical building blocks are separately represented in the TUI.

The logical component boundary does not independently require
an external communication boundary.

---

## 17. External Consumer Sessions

A fixed Static execution topology may still expose a configured
external publication endpoint.

The endpoint itself remains part of the immutable execution plan.

External consumers may connect or disconnect according to the
publication component's declared session contract.

For example:

```text
Fixed financial processor
        │
        ▼
Configured publication endpoint
        │
        ├── External client A
        ├── External client B
        └── External client C
```

Distinguish:

```text
Immutable internal producer-consumer graph

Mutable external transport session population
```

Allowing external clients to connect does not necessarily require
modifying the compiled financial execution topology.

However, external consumers must not be allowed to implicitly:

- Create new acquisition components.
- Add native subscriptions.
- Change selected feeds.
- Introduce new internal financial transformations.
- Modify component relationships.

A publisher may expose a fixed population of declared output
channels.

Selecting among those predeclared channels is a publication
operation, not arbitrary graph mutation.

---

## 18. External Publication Protocol Reuse

Static must reuse the completed MarketForge external streaming
protocol wherever compatible.

Applicable reusable infrastructure may include:

- Connection establishment.
- Protocol framing.
- Message serialization.
- Client identification.
- Protocol version negotiation.
- Financial representation negotiation.
- Output subscription contracts.
- Lifecycle notifications.
- Consumer queue management.
- Delivery continuity evidence.
- State initialization.
- External client libraries.

The actual protocol must be inspected when Static development
begins.

Do not implement an independent Static streaming protocol merely
because Static is a separate executable.

Existing consumers should be able to consume compatible Static
outputs using the established MarketForge client infrastructure.

Where a selected output introduces a genuinely new representation,
extend the shared protocol through an explicit compatibility
mechanism.

---

## 19. Static Instance Publication Identity

Each Static instance should establish explicit publication
identities.

Distinguish:

| Identity | Responsibility |
|---|---|
| Static instance ID | Logical execution instance |
| Execution generation | One execution lifetime |
| Component ID | Producing component |
| Output port ID | Declared component output |
| Publication identity | Identifiable external output |
| Publication generation | Current delivery authority |
| External session ID | Individual consumer connection |
| Publication sequence | Ordering within its declared scope |
| Financial generation | Applicable financial state authority |

These identities are not interchangeable.

An external consumer reconnecting does not necessarily change
the financial generation.

A financial state invalidation does not necessarily terminate
the complete Static process.

An instance restart must not silently reuse obsolete publication
authority.

The exact identity representation must reuse completed MarketForge
contracts wherever applicable.

---

## 20. Publication Ordering

Each publication component must preserve the ordering guarantees
required by its input and output contracts.

Applicable ordering domains include:

- Native message ordering.
- Financial record ordering.
- Integrity acceptance ordering.
- Component output ordering.
- Publication admission ordering.
- External delivery ordering.
- Financial generation transitions.

For example:

```text
Authoritative depth snapshot
        │
        ▼
Accepted incremental update A
        │
        ▼
Accepted incremental update B
```

must not be delivered in an incompatible order to a consumer
requiring continuous financial state.

Publication components must not introduce arbitrary reordering
merely to improve concurrent output throughput.

Where several independent outputs exist, do not claim a global
ordering relationship unless the selected execution contract
actually establishes one.

---

## 21. Publication Sequence and Continuity

Publication continuity must remain distinguishable from financial
continuity.

For example:

```text
Financial observations:
    Successfully accepted by integrity.

External consumer:
    Disconnected temporarily.
```

The underlying financial state may remain valid even though the
external consumer has missed observations.

Conversely, an external publication sequence may remain continuous
while the upstream financial component explicitly reports a
financial coverage discontinuity.

Distinguish:

```text
Native acquisition continuity

Financial integrity continuity

Component output continuity

External publication continuity

Durable recording continuity
```

These are separate guarantees.

The existing publication sequence and lifecycle contracts must
be reused wherever applicable.

The output consumer must be able to determine which guarantees
have actually been established.

---

## 22. Fixed Fan-Out to Output Components

A producer may publish its observations to several selected
output components.

For example:

```text
Feature processor
        │
        ├── External publisher
        ├── PostgreSQL recorder
        └── Registered diagnostic output
```

The complete output population is established during execution-plan
compilation.

The compiler must resolve:

- Which consumers require the same representation.
- Which consumers require independent ownership.
- Which consumers may share immutable observations.
- Which consumers require serialization.
- Which consumers require durable acknowledgment.
- Which consumers are mandatory.
- Which consumers may tolerate explicit omissions.

Avoid copying or serializing the same observation repeatedly
when compatible consumers can reuse an existing representation.

However, independent consumer ownership requirements must remain
correct.

---

## 23. Required and Optional Outputs

The user should be able to establish which outputs are essential
to the selected workload.

For example:

```text
Feature processor
        │
        ├── Required financial recorder
        ├── Required inference consumer
        └── Optional diagnostic publisher
```

Failure of the optional diagnostic publisher should not
necessarily terminate required financial execution.

Failure of the required recorder may require:

- Explicitly degraded execution.
- Suspension of upstream financial processing.
- Financial delivery invalidation.
- Instance termination.

The actual response depends on the selected output contract.

The compiler must establish these relationships before execution.

An output marked as optional must not silently weaken another
component's required financial or durability guarantees.

---

## 24. Delivery Acknowledgment

The framework must distinguish different delivery completion
boundaries.

For example:

```text
Observation produced
        │
        ▼
Accepted by output queue
        │
        ▼
Serialized
        │
        ▼
Written to transport
        │
        ▼
Received by external consumer
        │
        ▼
Processed by external consumer
```

These events do not establish equivalent delivery guarantees.

Similarly, recording may involve:

```text
Accepted by recorder
        │
        ▼
Included in recording batch
        │
        ▼
Submitted to storage
        │
        ▼
Transaction committed
        │
        ▼
Durability confirmed according to the recording contract
```

The selected output component must define the applicable
acknowledgment boundary.

Do not report an observation as durably recorded merely because
it was accepted into a recorder queue.

Do not report an external observation as processed merely because
the publisher successfully wrote its bytes to a socket.

---

## 25. Partial Output Failure

Fixed fan-out may produce partial delivery outcomes.

For example:

```text
Observation X

External publisher:
    Accepted

Required recorder:
    Failed

Diagnostic consumer:
    Accepted
```

The successful outputs cannot necessarily be rolled back.

The execution environment must preserve the actual delivery
outcomes.

Do not claim atomic delivery across several independent output
destinations unless an explicit transaction mechanism establishes
that guarantee.

The output policy should determine whether partial failure requires:

- Retrying a failed output.
- Suspending the producing component.
- Reporting incomplete output coverage.
- Invalidating affected delivery authority.
- Terminating the instance.

Retry behavior must account for observations that may already
have been accepted by another destination.

Avoid unintentionally duplicating successful outputs during
recovery from partial failure.

---

## 26. Financial Recording Infrastructure Reuse

Static must reuse the completed MarketForge financial recording
infrastructure wherever applicable.

Reusable responsibilities may include:

- Recording identity.
- Financial observation encoding.
- Database schema.
- Recording sequence.
- Durable commit handling.
- Recording continuity evidence.
- Financial generation handling.
- Depth state recording.
- Reconstruction of recorded depth state.
- Recording retention.
- Recording recovery.
- Recording inspection.

Static must not introduce an independent PostgreSQL financial
schema merely because its execution topology differs from
Dynamic Live.

Where the completed recorder depends on Dynamic Live ownership,
separate reusable recording behavior from dynamic producer
discovery only where necessary.

Preserve established recording semantics and verification
evidence.

---

## 27. Native Recording

Native recording should be supported where the selected recording
implementation can preserve the original observation contract.

For example:

```text
Physical WebSocket connection
        │
        ▼
Required protocol handling
        │
        ▼
Native recording
```

Native recording may be useful for:

- Microstructure research.
- Exchange protocol investigation.
- Native feed comparison.
- Financial normalization development.
- Custom financial algorithms.
- Acquisition performance analysis.
- Reproducible native message replay.

The recording contract should preserve applicable:

- Original native payload.
- Native message boundaries.
- Connection identity.
- Acquisition generation.
- Subscription population.
- Selected feed variants.
- Receipt timestamps.
- Native ordering.
- Connection interruptions.
- Explicit recording omissions.

Native recording must not claim canonical financial validity.

It must also distinguish original native payloads from parsed,
reconstructed or partitioned representations.

The exact native recording format remains deferred unless already
established by the completed MarketForge infrastructure.

---

## 28. Canonical Financial Recording

Static should support recording compatible canonical financial
observations using the existing recorder.

```text
Native acquisition
        │
        ▼
Normalization
        │
        ▼
Financial integrity
        │
        ▼
Canonical financial recorder
```

The recording contract must preserve applicable:

- Financial representation.
- Instrument identity.
- Financial units.
- Native provenance.
- Financial generations.
- Integrity acceptance.
- Recovery provenance.
- Coverage uncertainty.
- Recording continuity.

Normalized-only observations may also be recordable where an
explicit compatible storage contract exists.

However, their recording identity and metadata must not imply
integrity validation that was never performed.

The selected recording representation must remain distinguishable
during subsequent historical retrieval.

---

## 29. Depth State Recording

Depth recording must reuse the completed MarketForge depth
recording and reconstruction contracts.

Recording only incremental depth updates may be insufficient
to reconstruct an authoritative historical book.

Applicable recording information may include:

- Initial authoritative snapshots.
- Accepted incremental changes.
- Financial generation boundaries.
- State invalidation.
- Replacement snapshots.
- Native sequence information.
- Recording continuity evidence.

For example:

```text
Book generation 1
        │
        ├── Authoritative snapshot
        ├── Accepted delta
        ├── Accepted delta
        └── Invalidation

Book generation 2
        │
        ├── Replacement snapshot
        └── Accepted delta
```

The recorder must preserve the information required by its
declared reconstruction guarantees.

Do not merge incompatible financial generations into one
apparently uninterrupted depth history.

Any recording optimization must preserve the ability to
reconstruct financial state according to the completed
MarketForge recording contract.

---

## 30. Derived Observation Recording

Static should eventually support recording outputs produced
by Spectra and registered custom processing components.

For example:

```text
Accepted financial observations
        │
        ▼
Custom feature processor
        │
        ▼
Feature recording
```

Potential recorded representations include:

- Financial feature vectors.
- Statistical observations.
- Microstructure indicators.
- Model inference outputs.
- Custom financial bars.
- Research-specific computational results.

The recording contract should preserve applicable:

- Component identity.
- Implementation version.
- Effective component configuration.
- Output schema.
- Financial units.
- Timestamp semantics.
- Input provenance.
- Initialization identity.
- Model artifact identity.

Do not store arbitrary custom outputs in canonical trade
or depth tables merely because those tables already exist.

The exact derived observation storage architecture must be
established through the completed Spectra and Research and
Development infrastructure.

---

## 31. Custom Recording Components

Research and Development may eventually allow users to implement
and register their own recording components.

For example:

```text
Registered custom processor
        │
        ▼
Registered custom recorder
```

A custom recorder may implement a specialized storage
representation appropriate to its workload.

The component must declare:

- Supported input representations.
- Storage configuration.
- Delivery acknowledgment semantics.
- Durability guarantees.
- Resource requirements.
- Failure behavior.
- Shutdown requirements.

Static must resolve the component through the authoritative
component catalogue.

Database registration alone must not establish that the recorder
provides durable storage or correct financial reconstruction.

The component must remain responsible for its declared storage
behavior.

Do not duplicate the custom component development infrastructure
inside Static.

---

## 32. Recording Identity and Provenance

Recording identities must remain compatible with the authoritative
MarketForge persistence architecture.

Potential distinctions include:

- Financial instrument identity.
- Native acquisition identity.
- Feed identity.
- Static instance identity.
- Component output identity.
- Recording identity.
- Recording generation.
- Financial generation.
- Recording sequence.
- Durable storage position.

These identities must not be treated as interchangeable.

For example, two Static instances may independently acquire
the same instrument using different native feed variants.

Their recordings may represent different observation contracts.

The recording catalogue must preserve these distinctions.

A new Static instance must not silently append incompatible
observations to an existing recording merely because its
instrument symbol matches.

---

## 33. Multiple Instances and Shared PostgreSQL Infrastructure

Multiple Static instances and Dynamic Live may operate
simultaneously against the same PostgreSQL infrastructure.

```text
PostgreSQL
        ▲
        │
        ├── Dynamic Live recorder
        ├── Static recorder A
        ├── Static recorder B
        └── Static recorder C
```

This does not imply that every recorder may independently
write to the same logical recording identity.

The completed recording architecture must establish:

- Writer ownership.
- Concurrent recording compatibility.
- Recording sequence authority.
- Transaction boundaries.
- Duplicate prevention.
- Recording generation ownership.
- Conflict detection.
- Resource allocation.

Potential valid arrangements include:

- Separate recording identities.
- Independently owned recording partitions.
- An explicitly coordinated shared writer.
- Another compatible ownership model established by the recorder.

Do not allow several independent processes to claim exclusive
ownership of the same recording sequence.

Shared database access is not equivalent to shared financial
recording authority.

---

## 34. Recording Resource Ownership

Recording may consume substantial resources independently of
financial computation.

Applicable resources include:

- Database connections.
- Recording workers.
- Pending recording batches.
- Retained financial payloads.
- Transaction capacity.
- Disk bandwidth.
- Storage capacity.
- Database write throughput.
- Temporary recording buffers.

Static should expose meaningful recording resource requirements
to the completed Resource Manager.

A recording-heavy Static instance must not independently assume
unrestricted database or disk capacity.

The system must distinguish:

- Configured recording limits.
- Authorized recording resources.
- Actual recording resource consumption.
- Database-level constraints.

Resource accounting must preserve the distinction between local
application buffers and actual storage-system usage.

Detailed resource coordination belongs to milestone 08.

---

## 35. Relationship With Existing Data Infrastructure

The established MarketForge `data/` directory must remain in
its current location.

Introducing Static publication and recording must not require
relocating existing:

- Raw financial archives.
- Normalized datasets.
- Merged publications.
- Converted publications.
- Configuration infrastructure.
- Catalogue infrastructure.
- Existing recording-related artifacts.

Static recipes may eventually reside within:

```text
workspace/pipelines/static/
```

Research and Development artifacts may reside within the dedicated
workspace.

However, authoritative financial storage must continue following
the existing MarketForge storage architecture.

Do not create a second independent Static data catalogue.

Do not duplicate existing datasets merely to make them accessible
to Static recording consumers.

---

## 36. Recording Catalogue Integration

Static recordings should become discoverable through the
authoritative MarketForge catalogue.

Potential catalogue information includes:

- Recording identity.
- Recording representation.
- Financial instrument.
- Native feed provenance.
- Producing component.
- Recording interval.
- Recording continuity evidence.
- Financial validation level.
- Recording generation.
- Storage location.
- Recording status.
- Available retrieval mechanisms.

This should allow compatible recordings to participate in:

- Historical data inspection.
- Research.
- Replay.
- Bootstrap.
- Feature development.
- Future Historical pipeline operations.

The catalogue must accurately describe what has been recorded.

A native capture must not be presented as a reconstructed
canonical financial dataset.

A derived feature recording must not be presented as an
authoritative source of original market observations.

---

## 37. Relationship With Bootstrap

Static recording and Bootstrap must remain compatible with the
completed MarketForge historical initialization architecture.

For example:

```text
Previous Static recording
        │
        ▼
Authoritative recording catalogue
        │
        ▼
Bootstrap preparation
        │
        ▼
Stateful component initialization
```

A compatible recording may contribute to the historical
observations required by a later execution instance.

However, the fact that a recording exists does not independently
establish Bootstrap compatibility.

Bootstrap must validate applicable:

- Financial representation.
- Required observation types.
- Native feed compatibility.
- Financial coverage.
- Recording continuity.
- Depth reconstruction capability.
- Timestamp semantics.
- Required initialization interval.

Static must reuse the existing Bootstrap preparation and
reconciliation mechanisms.

Temporary Bootstrap catch-up storage must remain distinguishable
from ordinary user-selected financial recording.

Do not enable permanent financial recording automatically merely
because a component requires temporary initialization buffering.

Detailed Bootstrap integration belongs to milestone 09.

---

## 38. Recording Retention

Static should reuse the completed recording retention architecture.

Retention requirements may differ according to the selected
recording workload.

For example:

```text
Native market-data capture:
    Retain for protocol analysis.

Canonical financial recording:
    Retain for historical preparation.

Feature recording:
    Retain for model evaluation.
```

The implementation should support meaningful retention controls
where available.

However, deletion must preserve applicable:

- Active recording ownership.
- Durable recording consistency.
- Catalogue accuracy.
- Existing Bootstrap dependencies.
- Research artifact references.
- Financial reconstruction requirements.

Deleting a required depth snapshot while retaining only dependent
incremental updates may invalidate the corresponding reconstruction
contract.

Retention must remain aware of the representation's actual
storage dependencies.

Do not implement a separate Static retention authority that
conflicts with the established MarketForge recording infrastructure.

---

## 39. Recording Batching

Recording may benefit from batching observations.

Potential benefits include:

- Reduced database transaction overhead.
- Reduced serialization overhead.
- Improved write throughput.
- Reduced external I/O operations.

Potential costs include:

- Increased recording latency.
- Increased retained memory.
- Larger uncommitted observation populations.
- Greater exposure to process interruption before commit.

Users should be able to configure meaningful recording batching
parameters supported by the existing recorder.

Potential controls include:

- Maximum records per batch.
- Maximum retained bytes.
- Maximum batch waiting duration.
- Maximum pending batches.
- Database write concurrency.

The actual configuration must follow the completed recording
implementation.

Do not change native financial batch boundaries merely because
several observations are written in one storage transaction.

Recording batching and financial observation atomicity are
different concepts.

---

## 40. Publication Batching

Publication may also support batching.

For example:

```text
Feature observations
        │
        ▼
Configured publication batch
        │
        ▼
External consumer
```

Potential trade-offs include:

| Strategy | Potential benefit | Potential cost |
|---|---|---|
| Immediate publication | Lower output waiting time | More transport operations |
| Record-count batching | Reduced per-record overhead | Delay while filling batch |
| Time-based batching | Predictable maximum batching interval | Additional publication delay |
| Byte-based batching | Controlled output size | More complex resource accounting |

These are conceptual strategies.

The actual supported publication mechanisms must follow the
completed MarketForge streaming implementation.

Do not force low-latency Static workloads to use unnecessary
publication batching.

Do not advertise immediate publication as zero-latency external
delivery.

---

## 41. Serialization Boundaries

Serialization should occur only where an actual communication
or storage boundary requires it.

For example:

```text
Financial processor
        │
        ▼
Direct in-process component
```

does not inherently require serialization.

By contrast:

```text
Financial processor
        │
        ▼
External Unix socket publisher
```

may require the established MarketForge streaming representation.

The implementation should avoid:

- Repeated serialization of the same immutable output.
- Unnecessary JSON conversion.
- Unnecessary intermediate message construction.
- Redundant financial field transformations.
- Serialization followed immediately by deserialization within
  the same execution context.

Where multiple external consumers use the same compatible
representation, reuse encoded output where appropriate.

However, consumer-specific sequence metadata, negotiation and
delivery semantics must remain correct.

Do not claim that one encoded representation is universally
compatible with every consumer.

---

## 42. Publication Data Ownership

Publication and recording components should establish efficient
ownership relationships with their upstream producers.

Potential strategies include:

- Borrowed observations.
- Owned observation transfer.
- Shared immutable financial batches.
- Reusable serialization buffers.
- Owned encoded payloads.
- Bounded retained observation populations.

For example:

```text
Accepted financial batch
        │
        ├── Direct custom processor
        └── Independent recorder
```

The direct processor may borrow the batch.

The independent recorder may require owned or shared immutable
data that remains valid after the producing component resumes
execution.

The compiler must establish compatible ownership boundaries.

Avoid copying complete financial observations unnecessarily.

Do not introduce unsafe ownership or lifetime behavior solely
to eliminate copying.

---

## 43. Output Backpressure

Every publication and recording relationship must establish
explicit backpressure behavior.

For example:

```text
Feature processor
        │
        ▼
Publication queue
        │
        ▼
Slow external consumer
```

When the configured resource boundary is reached, potential
outcomes include:

- Bounded waiting.
- Consumer disconnection.
- Explicit delivery failure.
- Output suspension.
- Upstream processing suspension.
- Financial invalidation where applicable.
- Instance termination.
- Explicitly reported loss-tolerant delivery.

The selected behavior must remain compatible with the output
contract.

A required recorder must not silently lose accepted financial
observations while continuing to advertise complete recording
coverage.

An optional diagnostic output may use a loss-tolerant policy
provided that the omissions remain explicit.

---

## 44. Output Isolation

Slow or failed output destinations should be isolated where
the selected execution relationships permit.

For example:

```text
Financial processor
        │
        ├── Required inference component
        ├── Required recorder
        └── Optional external monitoring client
```

The monitoring client should not necessarily block financial
processing or recording.

Potential isolation mechanisms include:

- Independent bounded publication queues.
- Separate output execution contexts.
- Per-consumer resource limits.
- Explicit consumer disconnection policies.
- Shared immutable output representations.

However, a required output may legitimately propagate
backpressure upstream.

Isolation must not silently turn a required delivery contract
into best-effort delivery.

The compiler must establish the actual delivery and failure
relationships before execution.

---

## 45. Output Configuration

Users should be able to configure meaningful publication and
recording parameters.

Potential parameters include:

- Output representation.
- Output destination.
- External endpoint.
- Supported protocol options.
- Required delivery guarantees.
- Consumer limits.
- Queue capacities.
- Byte-based retained payload limits.
- Serialization configuration.
- Publication batching.
- Recording batching.
- Storage configuration.
- Recording identity.
- Retention configuration.
- Output failure policy.
- Optional instrumentation.

The actual parameters must follow the completed MarketForge
implementations.

Every exposed configuration setting must have:

- Defined semantics.
- Validation.
- An actual execution effect.
- A documented default.
- Known resource implications.
- Inspectable effective behavior.

Do not expose unsupported configuration merely because it
appears useful for future performance tuning.

---

## 46. Example Publication and Recording Recipe

The following example illustrates how output building blocks
might participate in a declarative Static recipe.

It does not establish the final configuration schema.

```toml
[[components]]
id = "features"
kind = "user.liquidity_estimator"
version = "1.2.0"

[components.config]
window_seconds = 60

[[components]]
id = "publisher"
kind = "marketforge.unix_publisher"

[components.config]
endpoint = "workspace/runtime/liquidity.sock"

[[components]]
id = "recorder"
kind = "marketforge.feature_recorder"

[components.config]
recording = "btc-liquidity-features"

[components.config.batching]
maximum_records = 1000
maximum_wait_ms = 100

[[connections]]
from = "features.output"
to = "publisher.input"

[[connections]]
from = "features.output"
to = "recorder.input"
```

The compiler must resolve:

- Whether the registered feature implementation is available.
- Whether the publisher supports the feature representation.
- Whether the recorder supports the feature schema.
- Whether the output endpoint is valid.
- Whether the recording identity is compatible.
- Whether the required resources can be authorized.
- Whether the delivery relationships are compatible.

A registered feature recorder must not be assumed available
unless its implementation actually exists.

---

## 47. Optional Output Elimination

Unused publication and recording components must remain
uninstantiated.

For example:

```text
Native acquisition
        │
        ▼
Custom in-process processor
```

must not automatically construct:

- External streaming servers.
- PostgreSQL connection pools.
- Recording workers.
- Serialization tasks.
- Publication queues.
- Recording buffers.
- Retention tasks.
- Output monitoring tasks.

These resources should exist only where the compiled execution
plan requires them.

Similarly:

```text
Acquisition → Recorder
```

does not inherently require an external streaming server.

The execution-plan inspection interface should explicitly identify
excluded output capabilities.

---

## 48. Output Startup

Output components must be initialized according to the compiled
execution dependencies.

Applicable startup operations include:

- Resolve output configuration.
- Validate the input representation.
- Acquire required resources.
- Reserve output endpoints.
- Establish recording ownership.
- Construct communication relationships.
- Initialize applicable storage connections.
- Establish output readiness.
- Begin accepting financial observations.

External endpoint conflicts should be detected before ordinary
financial execution begins wherever possible.

Required recording ownership must be established before the
recorder begins accepting observations under that identity.

A configured output must not be reported as operational merely
because its component instance has been constructed.

---

## 49. Output Readiness

Output readiness is distinct from financial readiness.

For example:

```text
Financial processor:
    Ready

External publisher:
    Listening

External consumers:
    None connected

Recorder:
    Ready

Pending durable writes:
    None
```

Another instance may report:

```text
Financial processor:
    Ready

External publisher:
    Operational

Required recorder:
    Unavailable

Instance:
    Degraded or suspended according to its output policy
```

The execution environment must distinguish applicable:

- Component construction.
- Financial readiness.
- Output availability.
- External consumer availability.
- Recording ownership.
- Recording durability.
- Required output readiness.

The absence of an external consumer does not automatically
mean the publisher has failed.

The selected output contract determines whether consumer
availability is required.

---

## 50. Output Failure and Recovery

Publication and recording failures must produce explicit
operational outcomes.

Potential failure categories include:

- Invalid output representation.
- Serialization failure.
- Endpoint unavailable.
- External connection failure.
- Consumer backpressure.
- Recording ownership conflict.
- Database connection failure.
- Transaction failure.
- Storage exhaustion.
- Recording continuity failure.
- Custom output component failure.

The execution environment must distinguish recoverable and
terminal output conditions.

Where retry is supported, it must preserve applicable:

- Observation identity.
- Publication sequence.
- Recording identity.
- Recording generation.
- Previously acknowledged output state.

Do not blindly retry operations when the previous outcome is
uncertain and duplication could violate the selected contract.

Reuse the completed MarketForge publication and recording
recovery mechanisms wherever compatible.

---

## 51. Output Shutdown

Static must coordinate orderly termination of output components.

Applicable shutdown responsibilities include:

- Stop admitting new output work.
- Complete or explicitly reject pending output observations.
- Complete applicable recording transactions.
- Finalize recording continuity information.
- Terminate external publication sessions.
- Release recording ownership.
- Release output endpoints.
- Release database connections.
- Release retained buffers.
- Terminate background output tasks.
- Report final delivery and durability state.

The selected shutdown policy must preserve actual output
guarantees.

For example, a required recorder may need a bounded opportunity
to complete previously accepted recording work.

If the shutdown deadline expires before that work becomes
durable, the resulting incomplete recording must remain explicit.

Do not report complete recording merely because the operating
system process terminated successfully.

Detailed instance shutdown coordination belongs to milestone 07.

---

## 52. Publication and Recording Instrumentation

Output components should consume the completed MarketForge
performance instrumentation infrastructure.

Potential measurements include:

- Output observations received.
- Output observations accepted.
- Output observations delivered.
- Serialized bytes.
- Serialization latency.
- Queue residence time.
- Publication admission latency.
- External write duration.
- Recording batch size.
- Recording batch waiting duration.
- Database transaction duration.
- Durable recording latency.
- Pending output bytes.
- Connected consumer population.
- Backpressure events.
- Explicitly omitted observations.
- Failed deliveries.
- Recording failures.

Instrumentation must distinguish actual delivery completion
boundaries.

Where detailed measurements are disabled, avoid unnecessary:

- Clock observations.
- Histogram updates.
- Per-observation diagnostics.
- Metric aggregation.
- Diagnostic serialization.
- Background sampling.

Required financial and recording continuity evidence must remain
independent of optional performance diagnostics.

---

## 53. Output Timing Boundaries

Publication and recording latency must be measured according
to their actual asynchronous execution relationships.

A representative publication timing chain is:

```text
T0
Financial output produced
        │
        ▼
T1
Publication queue admission
        │
        ▼
T2
Publication processing begins
        │
        ▼
T3
Serialization completes
        │
        ▼
T4
External transport write completes
```

Potential measurements include:

| Measurement | Definition |
|---|---|
| Output admission duration | T1 - T0 |
| Publication queue residence | T2 - T1 |
| Serialization duration | T3 - T2 |
| External transport write duration | T4 - T3 |
| Observed publication path | T4 - T0 |

A representative recording timing chain is:

```text
T0
Financial output produced
        │
        ▼
T1
Recorder admission
        │
        ▼
T2
Recording batch becomes ready
        │
        ▼
T3
Database operation begins
        │
        ▼
T4
Recording commitment confirmed
```

The actual durability boundary must follow the completed
recording contract.

Do not equate transport write completion with external
application receipt.

Do not equate database operation completion with stronger
durability guarantees than the selected storage configuration
provides.

The complete performance architecture belongs to milestone 10.

---

## 54. Distinguishing Computational and Output Bottlenecks

A financial processing pipeline may be computationally fast
while its publication or recording components remain slow.

For example:

```text
Normalization:
    Low processing latency

Integrity:
    Low processing latency

Feature processor:
    Low processing latency

Recorder:
    Growing pending batch population

External publisher:
    Slow consumer queue accumulation
```

The inspection infrastructure should make these conditions
distinguishable.

Potential bottlenecks include:

- Expensive serialization.
- Slow external consumers.
- Excessive publication batching.
- Database transaction latency.
- Recording worker saturation.
- Disk pressure.
- Database connection contention.
- Large retained output populations.
- Excessive output fan-out.

Do not attribute all downstream waiting time to the financial
processor that produced the observation.

The purpose of output instrumentation is to identify where
the execution path actually becomes constrained.

---

## 55. Output Security and Authorization

External publication and recording may expose financial data,
custom computational results or proprietary research artifacts.

The implementation must preserve applicable:

- Endpoint access controls.
- Existing publication authorization.
- Database access restrictions.
- Credential protection.
- Artifact access restrictions.
- Output destination validation.
- Custom component trust requirements.

Independent Static instances must not automatically expose
their outputs to unrelated consumers.

An output endpoint must be associated with the selected
instance and publication contract.

Protected credentials must not appear in:

- TOML inspection output.
- Effective configuration reports.
- Compiled plan representations.
- Diagnostic logs.
- TUI inspection views.

The actual security and authorization mechanisms must reuse
the completed MarketForge infrastructure.

Do not introduce an independent authentication framework
exclusively for Static without a demonstrated requirement.

---

## 56. Dedicated Static Ratatui Integration

The dedicated Static Ratatui TUI should expose publication and
recording components through the interactive construction framework.

Architectural reference:

```text
05.1 — Dedicated Static TUI.md
```

The interface should allow users to:

- Select compatible publishers.
- Select compatible recorders.
- Select registered custom output components.
- Connect component outputs to output destinations.
- Configure publication endpoints.
- Configure recording identities.
- Configure batching.
- Configure output resource limits.
- Configure required and optional outputs.
- Configure backpressure policies.
- Configure output instrumentation.
- Inspect output compatibility.
- Inspect effective output configuration.

A conceptual interface:

```text
OUTPUT COMPONENTS

Available
──────────────────────────────────────────
Native publisher
Canonical publisher
Financial state publisher
Feature publisher
PostgreSQL recorder
Registered custom recorder

Selected output
──────────────────────────────────────────
Component: liquidity_recorder
Input:     liquidity_features
Required:  Yes
Storage:   PostgreSQL
Batching:  1000 records / 100 ms
Status:    Compatible

[Configure] [Connect] [Validate] [Inspect]
```

The actual available output population must reflect the
components supported by the selected Static executable.

The central Python Forge TUI should launch the dedicated
Static interface.

Neither interface should participate in continuous financial
publication or recording.

---

## 57. Running Output Inspection

The dedicated Static TUI should provide inspection of
instantiated output components.

For example:

```text
PUBLICATION INSPECTION

Output:
    liquidity_publisher

Representation:
    Feature observations

Connected consumers:
    2

Output policy:
    Optional

Pending observations:
    Measured population

Serialization latency:
    p50 / p95 / p99 / p99.9

Publication queue residence:
    Measured distribution

Backpressure:
    None observed
```

Recording inspection may include:

```text
RECORDING INSPECTION

Output:
    liquidity_recorder

Recording identity:
    btc-liquidity-features

Storage:
    PostgreSQL

Output policy:
    Required

Recording ownership:
    Established

Pending batch population:
    Measured population

Durable position:
    Current confirmed position

Recording latency:
    Measured distribution

Recording continuity:
    Available evidence
```

Inspection must distinguish:

- Requested configuration.
- Effective configuration.
- Output availability.
- Actual delivery behavior.
- Durable recording state.
- Disabled instrumentation.
- Unavailable measurements.

Opening an inspection view must not introduce unnecessary
financial hot-path processing.

---

## 58. Reuse of Existing Verification Infrastructure

Static publication and recording must reuse the completed
MarketForge verification resources.

Potential resources include:

- Streaming protocol tests.
- External client tests.
- Publication lifecycle tests.
- Consumer backpressure tests.
- Recording schema tests.
- Recording transaction tests.
- Recording continuity tests.
- Financial recording fixtures.
- Depth reconstruction tests.
- Recording retention tests.
- Bootstrap recording integration tests.

Do not establish an independent duplicate verification framework
merely because Static is a separate executable.

Static-specific tests should establish that the existing
guarantees remain preserved through fixed execution relationships.

---

## 59. Publication Verification

Representative publication verification should include:

- Original native publication.
- Normalized-only publication.
- Integrity-accepted publication.
- Financial state initialization.
- Financial state invalidation.
- Derived observation publication.
- Multiple output destinations.
- Fixed output fan-out.
- External consumer connection.
- External consumer disconnection.
- External consumer reconnection.
- Publication ordering.
- Publication sequence continuity.
- Consumer resource limits.
- Consumer backpressure.
- Output failure.
- Controlled publication shutdown.

Tests should exercise the actual compiled Static execution
path wherever practical.

Do not establish publication correctness solely through isolated
serialization tests.

The complete consumer delivery contract must also be verified.

---

## 60. Recording Verification

Representative recording verification should include:

- Independent recorder construction.
- Recording identity resolution.
- Recording ownership.
- Compatible financial representation.
- Recording batch handling.
- Durable recording acknowledgment.
- Recording continuity evidence.
- Financial generation transitions.
- Depth state reconstruction.
- Database interruption.
- Transaction failure.
- Recording recovery.
- Multiple independent Static recorders.
- Shared database resource ownership.
- Recording shutdown.
- Recording catalogue discoverability.

Actual PostgreSQL verification must follow the completed
MarketForge persistence testing conventions.

Where recording is intended to support Bootstrap, verify the
required historical retrieval and initialization compatibility.

Do not claim complete recording correctness based solely on
successful database insertion.

---

## 61. Negative Verification

Representative invalid constructions and runtime conditions
include:

- Unsupported output representation.
- Incompatible publisher input.
- Incompatible recorder input.
- Missing required serialization capability.
- Unknown registered output component.
- Missing required component artifact.
- Incompatible output schema version.
- Output endpoint conflict.
- Recording identity conflict.
- Unauthorized recording ownership.
- Incompatible recording continuation.
- Missing required financial baseline.
- Obsolete publication generation.
- Obsolete financial generation.
- External consumer resource exhaustion.
- Recording queue exhaustion.
- Database failure.
- Partial required output delivery.
- Unsupported backpressure policy.

The compiler should reject incompatible output relationships
before execution wherever possible.

Runtime failures must remain explicit where the relevant
condition cannot be established during initialization.

---

## 62. Performance Benchmarking

Static publication and recording should be compared against
equivalent completed Dynamic Live output workloads.

Representative scenarios include:

| Scenario | Purpose |
|---|---|
| Direct native publication | Measure minimal external output overhead |
| Canonical publication | Measure financial output delivery |
| Fixed publication fan-out | Measure multiple-consumer delivery |
| Direct recorder communication | Measure removal of dynamic routing |
| Independent recording context | Measure acquisition and storage isolation |
| Immediate publication | Measure minimum batching delay |
| Batched publication | Measure throughput trade-offs |
| Recording batch variations | Measure transaction and latency trade-offs |
| Shared encoded output | Measure serialization reuse |
| Multiple independent recorders | Measure shared storage contention |
| Slow optional consumer | Measure output isolation |
| Instrumentation enabled | Measure diagnostic overhead |
| Instrumentation disabled | Measure minimal optional overhead |

Benchmarks must identify applicable:

- Input observation representation.
- Output representation.
- Required delivery guarantees.
- Required durability guarantees.
- Consumer population.
- Recording batch configuration.
- Publication batch configuration.
- Resource allocation.
- Offered input rate.
- Successfully delivered input rate.
- Successfully recorded input rate.
- Rejected or omitted observations.

Do not compare queued recording admission against durable
recording completion as though they represent equivalent
operations.

Do not claim higher publication throughput when the improvement
results from silently disconnecting or losing required consumers.

---

## 63. Implementation Tasks

When this milestone begins:

1. Inspect the completed MarketForge streaming infrastructure.
2. Inspect the completed MarketForge recording infrastructure.
3. Identify reusable publication and recording boundaries.
4. Identify dependencies specific to Dynamic Live ownership.
5. Establish independent publication component construction.
6. Establish independent recording component construction.
7. Integrate publication and recording into compiled execution plans.
8. Establish compatible output representation contracts.
9. Support native publication where compatible.
10. Support normalized publication where compatible.
11. Support integrity-accepted publication.
12. Preserve financial state publication requirements.
13. Integrate supported auxiliary financial representations.
14. Integrate compatible derived output representations.
15. Establish registered custom output component contracts.
16. Reuse the completed external streaming protocol.
17. Establish fixed external publication endpoints.
18. Preserve publication identities and generations.
19. Preserve publication ordering and continuity.
20. Establish fixed fan-out to output components.
21. Establish required and optional output relationships.
22. Establish applicable delivery acknowledgment boundaries.
23. Preserve explicit partial delivery failure.
24. Reuse the existing financial recorder.
25. Integrate supported native recording contracts.
26. Preserve canonical financial recording semantics.
27. Preserve depth reconstruction requirements.
28. Integrate supported derived recording representations.
29. Preserve recording identity and provenance.
30. Establish multiple-instance recording ownership.
31. Reuse authoritative catalogue integration.
32. Preserve existing storage infrastructure.
33. Establish compatible Bootstrap recording relationships.
34. Reuse recording retention mechanisms.
35. Integrate configurable publication batching.
36. Integrate configurable recording batching.
37. Minimize unnecessary serialization.
38. Establish efficient output data ownership.
39. Establish explicit output backpressure.
40. Establish compatible output isolation.
41. Integrate output resource accounting.
42. Establish output startup and readiness.
43. Establish output failure and recovery behavior.
44. Establish controlled output shutdown.
45. Integrate optional output instrumentation.
46. Establish effective output inspection.
47. Prepare required interfaces for the dedicated Ratatui TUI.
48. Reuse existing publication and recording verification.
49. Establish deterministic Static output integration tests.
50. Establish negative verification.
51. Benchmark equivalent Dynamic Live and Static output workloads.
52. Document supported and deferred output capabilities.

Do not implement the complete Research and Development framework
inside this milestone.

Do not introduce another general-purpose financial routing
subsystem.

Do not relocate existing MarketForge storage infrastructure.

Complete instance lifecycle belongs to milestone 07.

Resource coordination belongs to milestone 08.

Bootstrap integration belongs to milestone 09.

Comprehensive performance instrumentation belongs to milestone 10.

Dedicated Ratatui and Forge integration belong to milestone 11.

---

## 64. Acceptance Criteria

This milestone is complete when:

- Static can construct compatible publication components
  independently of the Dynamic Live daemon.
- Static can construct compatible recording components
  independently of the Dynamic Live daemon.
- Existing MarketForge streaming implementations are reused.
- Existing MarketForge recording implementations are reused.
- Dynamic Live StreamRouter is not instantiated.
- Publication and recording remain independently selectable.
- Unused output components remain uninstantiated.
- Native output remains distinguishable from canonical output.
- Normalized-only output retains its actual validation level.
- Integrity-accepted output preserves applicable financial evidence.
- Supported auxiliary financial observations can be published.
- Compatible derived observations can be published.
- Registered custom outputs can participate when their
  implementations are available.
- Fixed output fan-out is supported.
- Required and optional output relationships are explicit.
- External consumer sessions do not mutate the internal graph.
- Required publication ordering is preserved.
- Publication continuity remains distinguishable from financial
  continuity.
- Recording identities and ownership remain authoritative.
- Multiple Static recorders cannot silently claim incompatible
  ownership of the same recording.
- Durable recording acknowledgment remains explicit.
- Applicable depth reconstruction guarantees are preserved.
- Existing recording catalogue infrastructure is reused.
- Compatible recordings can participate in Bootstrap preparation.
- Existing `data/` infrastructure remains unchanged.
- Output buffering and resource ownership remain bounded.
- Required backpressure policies remain enforced.
- Partial delivery failures remain observable.
- Publication and recording can be started and stopped predictably.
- Optional instrumentation remains genuinely optional.
- Output bottlenecks can be measured independently.
- Effective output configuration is inspectable.
- Required interfaces are available for the dedicated Static TUI.
- Verification exercises actual compiled execution relationships.
- Performance comparisons preserve equivalent output guarantees.
- Existing Dynamic Live behavior remains intact.

The final acceptance criteria must be adapted to the completed
MarketForge implementation.

---

## 65. Deferred Decisions

The following decisions remain intentionally unresolved:

- Exact independently reusable publisher interfaces.
- Exact independently reusable recorder interfaces.
- Native recording representation.
- Custom output schema representation.
- Derived observation storage architecture.
- External publication protocol extensions.
- Component output serialization interfaces.
- Fixed output ownership representation.
- Publication session implementation.
- Output sequence representation.
- Recording writer ownership across independent processes.
- Shared database resource coordination.
- Recording artifact registration.
- Feature recording catalogue integration.
- Output resource accounting.
- Output batching implementation.
- Shared serialization strategy.
- Output failure recovery policies.
- Custom output component isolation.
- Bootstrap compatibility with additional recording representations.
- Output instrumentation specialization.
- Output benchmark implementation.
- Exact publication and recording recipe schemas.
- Dedicated Ratatui output configuration and inspection layout.

These decisions must be established using the completed
MarketForge architecture and representative operational evidence.

Do not introduce speculative output infrastructure solely to
satisfy this architectural reference.

---

## 66. Final Architectural Principle

Publication and recording should be reusable output building
blocks rather than mandatory responsibilities of every Static
execution environment.

```text
Reusable financial components
        │
        ▼
User-selected computational components
        │
        ├── Direct internal consumer
        │
        ├── Selected external publisher
        │
        ├── Selected financial recorder
        │
        └── Registered custom output
```

The user determines which observations should be exposed and
which destinations should receive them.

The execution-plan compiler establishes those relationships
before continuous execution begins.

The Static executable constructs only the required output
components and their supporting dependencies.

Existing MarketForge publication and recording implementations
remain authoritative.

The Dynamic Live StreamRouter must not be instantiated.

Internal component communication must not require unnecessary
external publication.

Serialization must occur only where necessary.

Recording must remain optional.

External publication must remain optional.

Financial representation, delivery and durability guarantees
must remain explicit.

Multiple independent Static instances must preserve shared
resource and recording ownership requirements.

Research and Development should extend the available output
building blocks without requiring modification of the core
financial execution architecture.

The dedicated Ratatui TUI should make output configuration
intuitive and effective execution behavior inspectable.

Static must allow users to select precisely how their financial
observations and computational results are consumed, published
and preserved without imposing the overhead of capabilities
they do not require.
