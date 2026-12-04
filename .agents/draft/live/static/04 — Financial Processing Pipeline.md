# 04 — Financial Processing Pipeline

## 1. Status

Status: Architectural reference — deferred implementation.

This document defines the financial processing architecture for
MarketForge Static.

Implementation must begin only after the preceding Dynamic Live,
Resource Management, Bootstrap and unified Forge TUI milestones
have been completed and verified.

The following Static milestones establish the prerequisites for
this document:

- 00 — Architecture and Design Principles.
- 01 — Reusable Component Contracts.
- 02 — Pipeline Configuration and Compilation.
- 03 — Native Acquisition.

Static financial processing must reuse the completed MarketForge
financial infrastructure.

The objective is not to implement separate financial algorithms
for Static.

The objective is to compose existing financial building blocks
into specialized execution paths without requiring the complete
Dynamic Live application.

All configuration examples and component interfaces in this
document are illustrative.

The actual implementation must follow the completed MarketForge
architecture available when Static development begins.

---

## 2. Objective

Static should allow users to construct financial processing
pipelines according to their individual computational and
financial requirements.

The user determines which financial building blocks are required.

Potential building blocks include:

- Native financial acquisition.
- Trade normalization.
- Depth normalization.
- Auxiliary financial data normalization.
- Trade integrity.
- Depth integrity.
- Financial recovery.
- Order-book reconstruction.
- Merge.
- Convert.
- Financial filtering.
- Financial aggregation.
- Spectra feature generation.
- Registered custom financial components.
- Registered machine learning inference components.

The framework must not impose a universal financial processing
sequence.

A researcher may require original native observations.

Another user may require normalized observations without
financial continuity verification.

Another pipeline may require authoritative reconstructed
order books, historical initialization and several computational
components.

Static must support these different execution contracts without
instantiating unnecessary functionality.

---

## 3. Fundamental Architectural Decisions

| Decision | Architecture |
|---|---|
| Financial algorithms | Reuse existing MarketForge implementations |
| Component selection | Declarative execution recipe |
| Component construction | Initialization-time |
| Financial processing topology | Immutable during execution |
| Financial interpretation | Authoritative MarketForge format contracts |
| Financial integrity | Required according to selected output contracts |
| Financial recovery | Required according to selected integrity contracts |
| Financial state ownership | Explicit |
| Dynamic Source runtime | Not required as a complete execution environment |
| Dynamic StreamRouter | Not instantiated |
| Custom processing | Registered reusable components |
| Communication | Direct invocation or compiled communication relationships |
| Optional functionality | Excluded when unnecessary |
| Historical initialization | Existing Bootstrap infrastructure |
| Financial verification | Equivalent to the corresponding existing implementation |
| Performance optimization | Evidence-driven |
| Interactive construction | Unified Forge TUI |

These decisions establish the intended architectural direction.

The exact component extraction and construction mechanisms must
follow the completed implementation.

---

## 4. Financial Processing as Building Blocks

Static must treat financial processing as a collection of reusable
capabilities.

Conceptually:

```text
COMPONENT LIBRARY

Acquisition
    Native WebSocket acquisition

Interpretation
    Trade normalization
    Depth normalization
    Open interest normalization
    Funding rate normalization

Financial integrity
    Trade integrity
    Depth integrity
    Financial continuity verification

Financial transformation
    Merge
    Convert
    Filtering
    Aggregation

Financial computation
    Spectra
    Statistical components
    Registered custom components
    Machine learning inference
```

Users select the required components and connect their compatible
inputs and outputs.

The resulting construction is validated by the execution-plan
compiler.

The component library must remain extensible.

The currently implemented MarketForge financial algorithms must
not define the limits of what users can construct.

---

## 5. Relationship With Dynamic Live

Dynamic Live establishes financial processing through managed
Source runtimes and dynamic stream relationships.

A representative architecture is:

```text
WebSocket acquisition
        │
        ▼
NativeMessageRouter
        │
        ▼
Source runtime
        │
        ├── Normalization
        ├── Financial integrity
        ├── Financial recovery
        └── Financial publication
                    │
                    ▼
              StreamRouter
                    │
                    ▼
            Downstream processors
```

The Source runtime establishes and coordinates several financial
responsibilities.

This construction is appropriate for dynamically managed financial
execution.

Static should reuse the individual financial capabilities without
necessarily constructing the complete Dynamic Live Source runtime.

The Static composition root should directly construct the required
financial building blocks and establish their relationships.

---

## 6. Elimination of Mandatory Source Runtime Construction

The Dynamic Live Source runtime may contain several independently
reusable financial operations.

Static must not require every financial acquisition to be represented
as a complete Dynamic Live Source.

For example:

```text
Native acquisition
        │
        ▼
Trade normalizer
        │
        ▼
Registered custom processor
```

does not inherently require:

- Dynamic stream registration.
- Source demand management.
- Dynamic consumer registration.
- Canonical StreamRouter publication.
- Financial recovery.
- Order-book reconstruction.
- Complete Source readiness coordination.

The actual reusable boundaries must be identified from the completed
Live implementation.

Where a financial algorithm is currently coupled to Source runtime
ownership, investigate separating its functional responsibilities
from its Dynamic Live construction requirements.

Do not duplicate the algorithm inside Static.

---

## 7. Relationship With StreamRouter

Static must not instantiate the Dynamic Live StreamRouter.

All financial producer-consumer relationships must be established
during execution-plan compilation.

For example:

```text
Normalizer
    ↓
Integrity
    ↓
Feature processor
```

may execute through direct component invocation.

A more sophisticated pipeline may contain:

```text
Trade integrity ──┐
                  ├── Feature processor
Depth integrity ──┘           │
                              ├── Recorder
                              └── Inference component
```

The compiler establishes these communication relationships before
continuous execution begins.

Required delivery guarantees must remain present through the
compiled communication mechanisms.

Reusable financial and delivery primitives originating from
StreamRouter may be reused independently.

Do not recreate the Dynamic Live StreamRouter under a different
name inside Static.

---

## 8. Financial Representation Levels

Static must preserve explicit distinctions between different
financial representation levels.

| Representation | Meaning |
|---|---|
| Original native payload | Exchange-native message received at the acquisition boundary |
| Classified native observation | Native payload associated with its applicable financial identity |
| Normalized observation | Native financial fields interpreted into a defined representation |
| Integrity-accepted observation | Applicable financial validation completed |
| Reconstructed financial state | Financial state established under the applicable continuity contract |
| Derived observation | Computational result produced from declared financial inputs |
| Published observation | Observation delivered according to its declared output contract |
| Recorded observation | Observation retained according to an applicable recording contract |

These representations are not necessarily mandatory successive stages.

A custom component may intentionally consume native messages.

Another component may require integrity-accepted trades.

Another may require an authoritative order book.

The execution-plan compiler must validate each component's actual
requirements rather than assume that all financial observations
are interchangeable.

---

## 9. Native-Only Processing

Static should support minimal financial execution paths that do
not use MarketForge normalization or integrity processing.

For example:

```text
Native WebSocket acquisition
        │
        ▼
Registered custom native processor
        │
        ▼
Custom output
```

This construction should not instantiate:

- MarketForge financial normalizers.
- MarketForge trade integrity.
- MarketForge depth integrity.
- Financial REST recovery.
- Canonical financial publication infrastructure.
- Unrequested recording.
- Unrequested Bootstrap coordination.

The custom component remains responsible for its own financial
interpretation and computational behavior.

Required native protocol handling and acquisition correctness
remain under the MarketForge acquisition infrastructure.

The output must remain explicitly distinguishable from
MarketForge-normalized or integrity-accepted financial observations.

---

## 10. Normalized-Only Processing

Users should be able to select financial normalization without
requiring financial integrity processing.

For example:

```text
Native acquisition
        │
        ▼
Financial normalization
        │
        ▼
Normalized output
```

This may be appropriate for:

- Financial data inspection.
- Research experiments.
- Independent integrity implementations.
- Custom state reconstruction.
- External financial processing.
- Workloads that do not require verified continuity.

Normalization establishes the applicable interpretation of
native financial fields.

It does not independently establish:

- Complete trade continuity.
- Absence of missing observations.
- Authoritative reconstructed depth state.
- Successful financial recovery.
- Complete historical coverage.

The output contract must accurately describe these limitations.

Do not advertise normalized-only output as integrity-accepted
financial output.

---

## 11. Integrity-Validated Processing

Users should be able to construct financial pipelines containing
the applicable integrity components.

For example:

```text
Native acquisition
        │
        ▼
Financial normalization
        │
        ▼
Financial integrity
        │
        ├── Required financial recovery
        │
        ▼
Integrity-accepted output
```

The selected integrity component determines the required
financial guarantees.

These may include:

- Native identity consistency.
- Trade sequence validation where available.
- Trade identity reconciliation.
- Duplicate detection.
- Financial continuity evidence.
- Depth sequence validation.
- Snapshot initialization.
- Incremental update validation.
- Financial generation authority.
- Explicit invalidation and recovery.

Static must preserve the completed MarketForge financial
integrity contracts.

Performance optimization must not weaken these contracts.

The actual guarantees depend on the selected exchange,
native feed and financial observation mechanism.

Do not claim stronger financial coverage than the native
feed and completed integrity infrastructure can establish.

---

## 12. Financial Normalization Reuse

Static must reuse the completed MarketForge financial
normalization implementations.

Applicable responsibilities may include:

- Native field extraction.
- Financial timestamp interpretation.
- Native symbol interpretation.
- Financial quantity interpretation.
- Price representation.
- Trade direction interpretation.
- Trade identity extraction.
- Native sequence extraction.
- Depth update interpretation.
- Snapshot interpretation.
- Canonical financial representation.

Static must not introduce independent exchange-specific
normalization implementations merely to avoid Dynamic Live
construction dependencies.

Where the existing normalizer already supports independent
invocation, reuse that interface directly.

Where adaptation is required, preserve its existing financial
behavior and verification evidence.

---

## 13. Authoritative Financial Format Configuration

Financial format definitions established by MarketForge remain
authoritative.

Static must not maintain a separate configuration catalogue for:

- Exchange-native financial fields.
- Native payload paths.
- Financial quantity semantics.
- Trade timestamp semantics.
- Depth timestamp semantics.
- Contract representations.
- Native sequence representations.
- Native trade direction.
- Snapshot and incremental semantics.

The execution-plan compiler must resolve the applicable financial
format configuration before component construction.

```text
Compiled acquisition contract
        │
        ▼
Applicable financial format
        │
        ▼
Compatible normalization component
```

The normalizer should receive the already resolved information
required for its financial operation.

Avoid repeatedly discovering immutable financial format
information during continuous processing.

---

## 14. Financial Representation Precision

Static must preserve the financial precision guarantees
established by MarketForge.

Applicable concerns include:

- Price precision.
- Quantity precision.
- Contract size.
- Contract count.
- Base asset quantities.
- Quote asset quantities.
- Settlement representation.
- Decimal representation.
- Timestamp precision.
- Native sequence precision.

Do not introduce a lower-precision representation solely
because it appears computationally cheaper.

For example, converting exact financial quantities into
floating-point values may be appropriate for a particular
statistical component.

However, that transformation must belong to the component's
declared financial input and output contracts.

It must not silently alter authoritative financial state.

Financial representation changes should remain explicit,
verifiable and reproducible.

---

## 15. Native Parsing and Normalization

The financial pipeline should cooperate with the native
acquisition representation established in milestone 03.

A potentially inefficient implementation is:

```text
Native payload
        │
        ▼
Parse for protocol handling
        │
        ▼
Parse for native classification
        │
        ▼
Parse again for normalization
```

Where compatible, investigate sharing an existing parsed
representation with the normalization component.

Potential approaches include:

- Borrowed native representations.
- Owned parsed values.
- Structured record views.
- Specialized native decoders.
- Direct financial field extraction.
- Reusable parsing buffers.

The chosen approach must preserve:

- Native message semantics.
- Financial field precision.
- Required native message boundaries.
- Applicable ownership guarantees.
- Financial error detection.

Avoid imposing an expensive parsed representation on
consumers that only require original native bytes.

Do not introduce a second normalization implementation
without a demonstrated performance and maintenance justification.

---

## 16. Trade Normalization

Trade normalization should remain an independently
constructible financial capability.

Conceptually:

```text
Native trade observations
        │
        ▼
Trade normalization
        │
        ▼
Normalized trade observations
```

The component must preserve applicable:

- Financial instrument identity.
- Native trade identity.
- Trade timestamp.
- Price.
- Quantity.
- Trade direction.
- Financial quantity semantics.
- Native batch provenance.
- Acquisition provenance.

The exact canonical trade representation must reuse the
completed MarketForge financial domain model.

Trade normalization must not silently aggregate individual
trades into a new financial observation.

Where a native feed already provides aggregate trades,
the corresponding observation semantics must remain explicit.

Individual trades and aggregate trades must not be treated
as equivalent financial populations without an explicit
compatible interpretation.

---

## 17. Depth Normalization

Depth normalization should remain an independently
constructible financial capability.

Conceptually:

```text
Native depth observation
        │
        ▼
Depth normalization
        │
        ▼
Normalized depth observation
```

The component must preserve applicable:

- Financial instrument identity.
- Native sequence information.
- Snapshot or incremental classification.
- Bid and ask representation.
- Financial quantity semantics.
- Price and quantity precision.
- Native timestamp semantics.
- Update boundaries.
- Acquisition provenance.

A normalized depth observation does not necessarily
represent an authoritative reconstructed order book.

The financial state represented by that observation depends
on the selected native feed and downstream integrity
processing.

Depth normalization must not silently convert incompatible
snapshot and incremental semantics into a single
indistinguishable representation.

---

## 18. Auxiliary Financial Observation Normalization

The financial pipeline must not assume that all acquired
observations are trades or depth updates.

The completed Live implementation may support additional
financial observations, including:

- Open interest.
- Funding rates.
- Predicted funding rates.
- Liquidations.
- Mark prices.
- Index prices.
- Ticker observations.
- Best bid and offer.

Each supported observation type should have an appropriate
financial representation and normalization contract.

For example:

```text
Native open interest observation
        │
        ▼
Compatible normalization
        │
        ▼
Normalized open interest observation
```

The architecture must not force open interest or funding
rates through trade-specific financial representations.

Only observation types genuinely supported by the completed
MarketForge infrastructure may be advertised as available.

The framework should remain extensible to future financial
observation types.

---

## 19. Open Interest Semantics

Open interest observations require explicit financial
interpretation.

Depending on the native exchange contract, an observation
may represent:

- Contract counts.
- Base asset exposure.
- Quote-denominated exposure.
- Another documented exchange-specific representation.

The normalization component must preserve the applicable
native and normalized unit semantics.

An open interest observation is generally a state measurement,
not an individual trade.

A change between two published open interest observations
does not independently identify every underlying position
opening or closing operation.

The financial processing framework must not infer information
that is not established by the available native observations.

Any conversion, aggregation or derived interpretation of
open interest must remain explicit.

---

## 20. Funding Rate Semantics

Funding rate observations require explicit representation of
their financial and temporal semantics.

Potential distinctions include:

- Current published funding rate.
- Predicted funding rate.
- Finalized funding rate.
- Funding observation time.
- Funding effective time.
- Applicable funding interval.

These distinctions depend on the actual native feed.

For example:

```text
Funding rate observed now
```

and:

```text
Funding rate applied at a future settlement boundary
```

must not be treated as equivalent temporal events.

A historical or continuous processor must not use a finalized
future funding value before that value was actually available.

Funding normalization and downstream processing must preserve
the information required to prevent temporal leakage during
research and model evaluation.

---

## 21. Trade Integrity

Static must reuse the completed MarketForge trade integrity
implementation.

Potential responsibilities include:

- Native trade identity validation.
- Duplicate detection.
- Sequence validation where applicable.
- Acquisition generation validation.
- Coverage assessment.
- Recovery coordination.
- Explicit continuity uncertainty.
- Accepted financial publication.

The actual trade integrity guarantees depend on the completed
exchange-specific financial contracts.

For example:

```text
Normalized trades
        │
        ▼
Trade integrity
        │
        ├── Accepted observations
        ├── Duplicate observations
        ├── Coverage evidence
        └── Recovery requirements
```

Static must preserve these distinctions.

A trade rejected as a duplicate must not be accidentally
reintroduced into the accepted financial path because
Static uses a different communication mechanism.

---

## 22. Trade Identity State

Trade integrity may require retained financial identity
state.

Applicable state may include:

- Recently observed native trade identifiers.
- Relevant sequence information.
- Coverage boundaries.
- Current acquisition generation.
- Recovery-related identity state.
- Duplicate detection history.

The state must have explicit ownership and resource limits.

Static should reuse the existing trade integrity resource
controls wherever applicable.

Do not introduce an unbounded identity history merely
because Static prioritizes performance.

Conversely, do not reduce identity history arbitrarily
without preserving the corresponding financial uncertainty
and coverage reporting.

A bounded identity history must not be described as proof
that duplicate detection is universally complete.

---

## 23. Trade Recovery

Trade recovery should be instantiated only where required
by the selected financial processing contract.

For example:

```text
Normalized trade observations
        │
        ▼
Trade integrity
        │
        ├── Ordinary accepted observations
        │
        └── Recovery requirement
                    │
                    ▼
              Recovery executor
```

Static must reuse the completed MarketForge recovery
mechanisms.

Applicable responsibilities include:

- Identifying recoverable financial coverage gaps.
- Constructing authorized recovery requests.
- Applying exchange quota restrictions.
- Obtaining compatible recovery observations.
- Reconciling recovered and continuous observations.
- Preventing duplicate publication.
- Preserving acquisition and financial generation authority.
- Reporting unresolved coverage uncertainty.

Static must not independently implement a second exchange
trade recovery algorithm.

Where recovery cannot establish the required financial
continuity, the output contract must reflect that limitation.

---

## 24. Depth Integrity

Static must reuse the completed MarketForge depth integrity
implementation.

Applicable responsibilities may include:

- Initial snapshot handling.
- Native incremental update validation.
- Sequence continuity.
- Checksum validation where required.
- Snapshot bridging.
- Atomic order-book updates.
- Depth synchronization.
- Financial generation authority.
- State invalidation.
- Recovery coordination.

Conceptually:

```text
Normalized depth observations
        │
        ▼
Depth integrity
        │
        ├── Initialization
        ├── Sequence validation
        ├── State synchronization
        ├── Recovery
        └── Accepted financial state
```

The actual synchronization strategy depends on the selected
native feed and exchange-specific financial contract.

Do not apply one universal order-book reconstruction
strategy to every supported depth feed.

---

## 25. Order-Book Reconstruction

Order-book reconstruction should be available as a reusable
financial state capability.

However, the implementation must follow the ownership
boundaries established by the completed Live infrastructure.

If authoritative order-book reconstruction already belongs
to the depth integrity component, do not create another
independent order-book implementation merely to expose
a separate selectable building block.

The construction framework may expose several useful
capabilities derived from one authoritative financial
state owner.

For example:

```text
Depth integrity
        │
        ▼
Authoritative order-book state
        │
        ├── Accepted depth changes
        ├── Current state access
        ├── Supported book snapshots
        └── Financial lifecycle evidence
```

These capabilities may be connected to different compatible
consumers without reconstructing the same order book
independently for every consumer.

---

## 26. Financial State Access

Downstream components may require different forms of access
to reconstructed financial state.

Potential access contracts include:

- Accepted incremental changes.
- Current best bid and offer.
- Current depth state.
- Selected depth levels.
- Immutable state snapshots.
- Borrowed state views.
- Explicitly versioned state references.

For example:

```text
Authoritative order book
        │
        ├── Liquidity estimator
        ├── Order-flow imbalance estimator
        └── Custom execution model
```

The framework must establish:

- Which component owns the mutable state.
- When downstream observations are valid.
- Whether state access is synchronous or asynchronous.
- Whether an immutable snapshot is required.
- Which generation the state belongs to.
- How state invalidation is propagated.

Do not copy the complete order book for every downstream
component by default.

However, avoid unsafe or inconsistent shared state access
merely to reduce copying.

---

## 27. Depth Initialization

Depth integrity may require an authoritative initialization
mechanism before producing valid reconstructed state.

Depending on the completed native feed contract, initialization
may require:

- A WebSocket snapshot.
- A REST snapshot.
- Buffered incremental observations.
- Snapshot sequence bridging.
- Checksum verification.
- Exchange-specific synchronization behavior.

A representative sequence is:

```text
Native depth acquisition established
        │
        ▼
Buffer applicable incremental observations
        │
        ▼
Obtain required snapshot
        │
        ▼
Validate snapshot compatibility
        │
        ▼
Bridge retained incremental observations
        │
        ▼
Establish authoritative financial state
```

The exact initialization sequence must reuse the completed
MarketForge depth integrity implementation.

A successful native subscription does not independently
establish authoritative order-book state.

---

## 28. Depth Recovery

Static must preserve the required depth recovery behavior.

A financial synchronization failure may require:

```text
Detect discontinuity
        │
        ▼
Invalidate affected financial state
        │
        ▼
Notify dependent components
        │
        ▼
Obtain compatible initialization data
        │
        ▼
Establish replacement financial generation
        │
        ▼
Resume integrity-accepted output
```

The implementation must preserve:

- Explicit invalidation.
- Required recovery ownership.
- Native acquisition authority.
- Financial generation authority.
- Bounded recovery buffers.
- Snapshot compatibility.
- Incremental sequence validation.
- Downstream readiness transitions.

Do not allow a downstream processor to continue treating
an invalidated order book as authoritative merely because
its component relationship is fixed.

Immutable topology does not imply uninterrupted financial
state validity.

---

## 29. Financial Recovery as a Supporting Service

Financial recovery may be an internal dependency of
a selected integrity component rather than an independently
selected transformation.

For example:

```text
User selects:
    Depth integrity

Compiler resolves:
    Compatible depth synchronization strategy
    Required snapshot acquisition
    Required recovery capabilities
```

The user should not necessarily need to manually connect
every internal recovery operation through the pipeline
constructor.

However, required supporting services must remain inspectable
and configurable where meaningful.

The execution plan should identify:

- Which integrity component requires recovery.
- Which recovery mechanism is used.
- Which REST capabilities are required.
- Which resources are reserved.
- Which exchange quotas apply.
- Which operational policies are configured.

Do not automatically instantiate financial recovery for
pipelines that do not require it.

---

## 30. REST Infrastructure Reuse

Financial recovery must reuse the completed MarketForge
REST and rate-limiting infrastructure.

Static must not introduce independent implementations of:

- Exchange REST endpoints.
- Native request parameters.
- Financial recovery pagination.
- Snapshot requests.
- Native response decoding.
- Rate-limit handling.
- Cooldown handling.
- Temporary exchange restriction handling.
- Recovery retry policies.

REST is primarily a supporting financial initialization
and recovery mechanism within this architecture.

It should not introduce unnecessary processing into
the ordinary WebSocket financial hot path.

Where possible, ordinary continuous financial processing
should remain independent of inactive recovery operations.

Required recovery work must remain bounded and authorized.

---

## 31. Financial Generation Authority

Static must preserve explicit financial generation ownership.

Distinguish:

| Identity | Responsibility |
|---|---|
| Static execution generation | One instance execution lifetime |
| Native acquisition identity | Fixed acquisition relationship |
| Connection generation | Current physical connection authority |
| Subscription generation | Current subscription authority |
| Financial generation | Current applicable financial state authority |
| Book generation | Applicable reconstructed depth state authority |
| Processing generation | Applicable downstream computational state |

These identities are not interchangeable.

For example:

```text
Depth financial generation 1
        │
        ▼
Synchronization failure
        │
        ▼
Financial generation 1 invalidated
        │
        ▼
Recovery
        │
        ▼
Depth financial generation 2 established
```

Observations associated with an obsolete financial generation
must not silently modify replacement financial state.

The implementation must reuse the applicable completed
MarketForge generation contracts.

---

## 32. Financial Readiness

Financial readiness must remain distinct from:

- Process availability.
- Physical connection availability.
- Subscription confirmation.
- Native observation delivery.
- Component construction.

For example:

```text
WebSocket acquisition:
    Connected

Subscription:
    Confirmed

Trade normalization:
    Operational

Depth integrity:
    Waiting for snapshot

Feature processor:
    Waiting for authoritative depth state
```

A component may be constructed and operational while
its required financial input remains unavailable.

The execution environment must distinguish these states.

Dependent components must not produce outputs claiming
financial readiness before their required financial
contracts have been established.

---

## 33. Financial Lifecycle Events

Financial processing components must receive applicable
lifecycle information.

Potential lifecycle events include:

- Acquisition established.
- Acquisition interrupted.
- Financial generation established.
- Financial state invalidated.
- Recovery started.
- Recovery completed.
- Recovery failed.
- Coverage uncertainty established.
- Financial readiness established.
- Financial readiness lost.

The selected component contract determines which lifecycle
information is required.

For example:

```text
Trade integrity
        │
        ├── Accepted trade batch
        └── Coverage lifecycle information
                    │
                    ▼
            Feature processor
```

The feature processor may require both the financial
observations and the corresponding continuity information.

Do not deliver financial observations while silently
discarding required lifecycle evidence.

---

## 34. Financial Discontinuity Propagation

A discontinuity in one financial component may affect
multiple downstream components.

For example:

```text
Depth integrity
        │
        ├── Liquidity estimator
        ├── Absorption estimator
        └── Custom order-book processor
```

If the authoritative depth state becomes invalid, the
affected downstream components must receive the applicable
financial invalidation.

The execution plan already establishes which downstream
components depend on that state.

Do not require runtime dependency discovery merely to
propagate a financial discontinuity.

However, each affected component must determine its own
appropriate state response according to its declared
financial contract.

---

## 35. Component Reset Policies

Different financial processing components may require
different discontinuity responses.

Potential responses include:

- Preserve state where sufficient continuity remains established.
- Suspend output temporarily.
- Mark output as degraded.
- Reset affected state.
- Discard an incomplete observation window.
- Request historical reinitialization.
- Request financial recovery.
- Terminate execution.

For example:

```text
A rolling trade statistic
```

may legitimately behave differently from:

```text
An estimator requiring uninterrupted order-book state
```

The framework must not impose a universal reset policy.

Each component should declare the financial assumptions
under which its state remains valid.

Any configurable reset policy must preserve the component's
declared output semantics.

---

## 36. Merge as a Reusable Building Block

Static should expose compatible Merge functionality as
a reusable financial processing capability.

For example:

```text
Acquisition A
        │
        ▼
Financial processing A ──┐
                         │
                         ├── Merge
                         │
Financial processing B ──┘
        ▲
        │
Acquisition B
```

Static must reuse the completed MarketForge Merge algorithms
and financial ordering contracts.

The Static execution-plan compiler establishes the fixed
Merge input relationships.

The Merge component remains responsible for the actual
runtime coordination of its financial inputs.

Do not assume that compiling the graph removes the need
for financial ordering across independently arriving
observations.

The complete fixed graph execution architecture belongs
to milestone 05.

---

## 37. Merge Input Compatibility

The compiler must validate the applicable financial
compatibility of Merge inputs.

Potential compatibility requirements include:

- Financial observation type.
- Instrument identity.
- Market identity.
- Financial units.
- Timestamp semantics.
- Native observation provenance.
- Ordering requirements.
- Coverage requirements.
- Validation level.

Merge must not silently treat incompatible financial
observations as one homogeneous population.

For example, individual trades and aggregate trades
may require different financial interpretations.

Similarly, two depth feeds with different publication
cadences and coverage may represent different observation
mechanisms.

The selected Merge contract must preserve the relevant
source identities and financial semantics.

---

## 38. Convert as a Reusable Building Block

Static should expose compatible Convert functionality as
a reusable financial processing capability.

For example:

```text
Primary financial observations ──┐
                                  ├── Convert
Reference financial observations ─┘
                                       │
                                       ▼
                               Converted observations
```

Static must reuse the completed MarketForge conversion
algorithms and financial representation contracts.

The compiler should resolve:

- Target financial representation.
- Required reference relationships.
- Compatible reference instruments.
- Conversion route requirements.
- Applicable freshness constraints.
- Required financial validation.

Reference acquisition and communication relationships
must be established before continuous execution.

The actual runtime reference prices remain dynamic
financial state.

---

## 39. Conversion Route Resolution

Where the completed conversion architecture permits,
resolve invariant conversion relationships during
execution-plan compilation.

For example:

```text
Requested conversion:
    ETHBTC observations → USDT valuation

Resolved reference relationship:
    BTCUSDT
```

The compiled plan establishes the required reference
component.

The runtime applies the relevant reference observations
according to the existing conversion contract.

Do not repeatedly resolve an unchanged conversion topology
merely because reference prices change continuously.

However, do not freeze financial values that are required
to evolve during execution.

If an existing conversion strategy requires dynamic
route selection, its use within Static must be explicitly
compatible with the immutable execution topology.

Runtime selection among predeclared compatible alternatives
must not silently create additional acquisition relationships.

---

## 40. Reference Financial State

Financial processors may depend on additional market
information.

Examples include:

- Reference prices.
- Mark prices.
- Index prices.
- Open interest.
- Funding rates.
- Cross-exchange financial observations.

A processor may consume the latest known reference value
while processing higher-frequency primary observations.

For example:

```text
Trades ────────────────┐
                       │
Depth ─────────────────┼── Financial processor
                       │
Latest open interest ──┤
                       │
Latest funding rate ───┘
```

The component must define the applicable reference semantics.

These may include:

- Maximum acceptable reference age.
- Required initialization.
- Missing reference behavior.
- Timestamp alignment.
- Reference invalidation.
- Reference replacement.
- Output suspension.

Do not automatically treat the latest received reference
as financially appropriate for every primary observation.

---

## 41. Financial Temporal Semantics

Financial processing must distinguish applicable time
domains.

Potential time domains include:

- Exchange event time.
- Exchange publication time.
- Local application receipt time.
- Financial processing time.
- Reference observation time.
- Financial effective time.
- Output publication time.

Different processors may use different time domains.

For example:

```text
Trade arrival intensity
```

may require a different timestamp contract from:

```text
Funding settlement analysis
```

The selected financial time semantics must remain explicit
in the component configuration and output provenance.

Do not silently substitute processing time for exchange
event time.

Do not treat timestamp precision as proof of equivalent
observation frequency or timestamp accuracy.

---

## 42. Multi-Input Financial Processing

Static must support financial processors with multiple
independent inputs.

For example:

```text
Binance trades ───────────┐
Binance depth ────────────┤
Bybit open interest ──────┼── Registered financial processor
OKX funding rates ────────┤
Reference prices ─────────┘
```

The execution-plan compiler establishes the fixed
relationships.

The processor determines how observations from those
relationships affect its computational state.

Potential processing strategies include:

- Process on every compatible observation.
- Process on designated primary input changes.
- Maintain reference state.
- Process when required inputs become available.
- Process according to a financial time window.
- Process according to an explicitly configured alignment policy.

Do not impose a universal synchronization or emission policy
on every multi-input financial component.

---

## 43. Financial Ordering

The financial processing framework must preserve the
ordering guarantees required by each component.

Distinguish:

- Native message ordering.
- Record ordering within a native message.
- Acquisition ordering.
- Exchange event-time ordering.
- Merge ordering.
- Processing admission ordering.
- Publication ordering.

These are not necessarily equivalent.

For example, observations from different exchanges may
arrive in an order that differs from their native event
timestamps.

The selected processor must define how those observations
are interpreted.

Static must not claim universal chronological ordering
merely because its execution graph has been compiled.

Required ordering mechanisms must remain present wherever
the selected financial contract requires them.

---

## 44. Atomic Financial Observation Boundaries

Applicable financial observation boundaries must remain
explicit throughout the processing pipeline.

For example:

```text
One native depth message
        │
        ├── Bid update A
        ├── Bid update B
        ├── Ask update C
        └── Ask update D
```

The completed financial interpretation may require these
changes to be applied as one atomic update.

A downstream processor must not observe an invalid
intermediate financial state merely because Static
executes components through direct function calls.

The implementation must preserve applicable:

- Native message boundaries.
- Normalized batch boundaries.
- Integrity acceptance boundaries.
- Atomic financial state transitions.
- Publication boundaries.

Performance optimization must not silently change when
a financial observation becomes visible to downstream
components.

---

## 45. Financial State Ownership

Mutable financial state must have explicit ownership.

Potential state owners include:

- Trade integrity components.
- Depth integrity components.
- Conversion reference components.
- Merge processors.
- Rolling statistical processors.
- Spectra processors.
- Registered custom components.
- Inference components.

The compiled execution plan must establish the applicable
communication and state access relationships.

Avoid unnecessary shared mutable state.

For a simple linear processing context, exclusive component
ownership may eliminate the need for additional synchronization.

For independently executing components, appropriate
communication or synchronization may remain necessary.

Do not remove synchronization without establishing that
the resulting state ownership remains correct.

---

## 46. Direct Financial Component Invocation

Where component contracts permit, Static should execute
financial processing through direct component invocation.

For example:

```text
Native observation
        │
        ▼
Normalize
        │
        ▼
Validate
        │
        ▼
Update financial state
        │
        ▼
Invoke feature processor
        │
        ▼
Publish result
```

This execution strategy may reduce:

- Queue handoffs.
- Task scheduling.
- Dynamic destination resolution.
- Intermediate allocation.
- Synchronization overhead.
- Repeated ownership transfer.

The actual implementation should reuse compatible
financial component interfaces.

Direct invocation must not violate:

- Required financial ordering.
- Atomic update boundaries.
- Acquisition responsiveness.
- Financial generation authority.
- Component resource requirements.

Use direct execution where appropriate, not as a universal
replacement for necessary concurrent processing.

---

## 47. Financial Processing Isolation

Some financial components may require independent
execution contexts.

Potential reasons include:

- Expensive feature computation.
- Large financial state.
- Computationally expensive inference.
- Multiple independent acquisition inputs.
- Blocking external operations.
- Recording pressure.
- Burst traffic.

For example:

```text
Acquisition and normalization context
        │
        ▼
Bounded financial communication
        │
        ▼
Dedicated computational context
```

The communication relationship must be established during
execution-plan compilation.

The selected isolation strategy should protect applicable
acquisition, integrity and processing requirements.

Do not force all components into one execution context
merely because Static is intended to minimize latency.

---

## 48. Financial Communication Contracts

The compiled financial pipeline may require communication
mechanisms including:

- Direct function calls.
- Borrowed financial observations.
- Owned financial observations.
- Shared immutable observations.
- Bounded channels.
- Fixed fan-out.
- Fixed fan-in.
- Dedicated processing contexts.
- Explicit financial state access.

These relationships must follow the actual component
contracts.

For example:

```text
Integrity-accepted trade batch
        │
        ├── Feature processor
        ├── Recorder
        └── External publisher
```

may require a shared immutable representation rather than
three independently allocated copies.

However, a consumer requiring ownership or independent
mutation may require a different representation.

Do not impose one universal communication mechanism on
all financial building blocks.

---

## 49. Financial Backpressure

Financial processing must retain explicit backpressure
behavior.

For example:

```text
Acquisition
        │
        ▼
Normalization
        │
        ▼
Integrity
        │
        ▼
Slow computational component
```

The implementation must establish what happens when
the downstream component cannot keep up.

Potential outcomes include:

- Bounded waiting.
- Consumer suspension.
- Explicit delivery failure.
- Financial state invalidation.
- Recovery.
- Component failure.
- Instance termination.

The selected behavior must remain compatible with
the financial output contract.

A component requiring complete accepted financial
observations must not silently omit those observations
while continuing to advertise valid uninterrupted state.

An explicitly loss-tolerant diagnostic consumer may
use a different delivery contract.

Its losses must not silently affect unrelated required
financial processing.

---

## 50. Financial Memory Ownership

Financial processing may retain substantial state.

Potential retained resources include:

- Trade identity history.
- Reconstructed order books.
- Recovery observations.
- Merge buffers.
- Conversion reference state.
- Rolling feature windows.
- Historical initialization buffers.
- Model input state.
- Pending output batches.

The execution environment must establish applicable:

- Component resource limits.
- Retained state limits.
- Queue capacities.
- Byte-based accounting.
- Aggregate resource ownership.
- Resource exhaustion behavior.

The implementation must reuse the completed MarketForge
resource accounting mechanisms where compatible.

Do not assume that removing Dynamic Live infrastructure
automatically establishes a complete memory bound.

Static-specific memory optimizations must preserve
financial state ownership and explicit resource limits.

---

## 51. Financial Processing Configuration

Users should be able to configure meaningful financial
and computational parameters.

Potential parameters include:

- Selected financial representation.
- Financial validation requirements.
- Trade identity history limits.
- Depth state resource limits.
- Recovery configuration.
- Reference freshness requirements.
- Merge ordering policies.
- Conversion target representation.
- Financial observation windows.
- Feature emission policies.
- Component reset policies.
- Processing resource limits.

The actual controls must follow the completed component
implementations.

Do not expose internal implementation constants merely
to increase apparent configurability.

Each configuration parameter must have:

- Defined semantics.
- Validation.
- A documented default.
- An actual execution effect.
- Known financial implications.
- Inspectable effective behavior.

---

## 52. Required Financial Guarantees Versus Optional Processing

Users may intentionally exclude financial processing
components from their pipelines.

For example:

```text
Normalization:
    Enabled

Trade integrity:
    Not instantiated

Financial recovery:
    Not instantiated

Output:
    Normalized observations with unverified continuity
```

This is a valid construction when the downstream consumer
accepts the corresponding financial contract.

However, the following construction is not valid:

```text
Trade integrity:
    Disabled

Output:
    Claimed integrity-accepted trade observations
```

The distinction is fundamental.

Static allows users to choose the required financial
representation and guarantees.

It must not allow the claimed guarantees to remain
unchanged when their required implementation has been
excluded.

---

## 53. Auxiliary Financial Integrity

Additional financial observation types may require
integrity mechanisms different from trade or depth
integrity.

For example, open interest and funding observations may
require applicable validation of:

- Financial identity.
- Financial units.
- Timestamp semantics.
- Observation freshness.
- Duplicate or replacement semantics.
- Native sequence information where provided.
- Applicable financial validity.

The exact requirements must follow the completed Live
implementation and native exchange contracts.

Do not force auxiliary financial observations through
trade deduplication or order-book synchronization
merely because those integrity components already exist.

The framework must support observation-specific financial
validation mechanisms.

---

## 54. Spectra Integration

Spectra should be available as a reusable financial
feature engineering capability.

A representative construction may be:

```text
Trades
    │
    ▼
Trade integrity ──────────┐
                          │
Depth                     ├── Spectra
    │                     │
    ▼                     │
Depth integrity ──────────┘
                               │
                               ▼
                        Feature observations
```

Spectra components may require different financial inputs
and state guarantees.

Potential requirements include:

- Accepted trade observations.
- Accepted depth updates.
- Authoritative reconstructed books.
- Financial observation history.
- Reference market information.
- Open interest.
- Funding rates.
- Historical initialization.

The execution-plan compiler must validate the actual
requirements of the selected Spectra component.

Do not automatically instantiate the entire Spectra
component population when a user selects one feature.

---

## 55. Individual Feature Components

Where the completed Spectra architecture permits, feature
calculations should be independently selectable.

For example:

```text
Available features:

    Order-flow imbalance

    Absorption estimator

    Liquidity replenishment

    Liquidity lifetime

    Cancellation-related statistics

    Trade arrival intensity

    Market impact

    Entropy measurements
```

A user should be able to select only the calculations
required by the workload.

However, several features may legitimately share:

- Financial state.
- Intermediate calculations.
- Rolling statistics.
- Native observation preparation.

The compiler and reusable components should investigate
sharing compatible intermediate results where this avoids
redundant computation.

Do not introduce duplicate feature calculations merely
because several selected components require the same
intermediate financial representation.

Shared computation must preserve each component's actual
configuration and financial semantics.

---

## 56. Registered Custom Financial Components

Custom components should be developed through the dedicated
Research and Development environment.

Architectural reference:

```text
.agents/research-and-development/README.md
```

The corresponding workflow is:

```text
Research
    ↓
Custom component development
    ↓
Verification and benchmarking
    ↓
Component build
    ↓
Database registration
    ↓
Component catalogue
    ↓
Static pipeline construction
```

Static consumes registered component implementations.

It must not independently implement the development,
building and registration infrastructure.

Registered custom components should be selectable alongside
compatible built-in MarketForge and Spectra components.

---

## 57. Custom Financial Processing Composition

Users should be able to combine registered custom
components with existing MarketForge financial building
blocks.

For example:

```text
Native acquisition
        │
        ▼
MarketForge normalization
        │
        ▼
MarketForge integrity
        │
        ▼
Registered custom liquidity estimator
        │
        ▼
Registered custom feature transformation
        │
        ▼
Publication
```

Alternatively:

```text
Native acquisition
        │
        ▼
Registered custom normalization
        │
        ▼
Registered custom financial processing
```

The framework must not restrict users to built-in
financial interpretation and processing.

However, custom components must establish the financial
input and output contracts required for compatible
composition.

Database registration alone must not establish a claim
of financial correctness.

---

## 58. Custom Component Financial Contracts

Registered custom components may declare requirements
concerning:

- Financial observation types.
- Financial units.
- Native or normalized representations.
- Required integrity guarantees.
- Financial state availability.
- Timestamp semantics.
- Observation ordering.
- Historical initialization.
- Reference freshness.
- Financial discontinuity behavior.
- Output representation.

The execution-plan compiler must validate these requirements
against the selected upstream components.

For example:

```text
Custom component requires:
    Authoritative reconstructed order book

Configured upstream provides:
    Normalized incremental depth
```

The compiler must reject the incompatible relationship
or require an explicitly configured compatible state
establishment component.

The framework must not assume that arbitrary user-defined
code can be safely connected to every available financial
representation.

---

## 59. Machine Learning Inference

Static should eventually support registered machine
learning inference components.

A representative pipeline is:

```text
Financial acquisition
        │
        ▼
Financial integrity
        │
        ▼
Feature generation
        │
        ▼
Feature transformation
        │
        ▼
Registered inference component
        │
        ▼
Model output
```

The inference component may require:

- A registered model artifact.
- Exact feature identities.
- Feature ordering.
- Feature units.
- Feature normalization parameters.
- Missing-value behavior.
- Required feature population.
- Historical initialization.
- Computational resource allocation.

The compiler must establish compatibility between the
feature output contract and the selected inference
component.

Do not silently reorder, replace or reinterpret model
inputs merely to satisfy structural compatibility.

The complete Research and Development model management
architecture remains deferred.

---

## 60. Model Artifact Ownership

A selected inference component should resolve its model
artifact before continuous execution begins.

Applicable information may include:

- Model identity.
- Model version.
- Artifact location.
- Artifact digest.
- Feature contract.
- Required inference implementation.
- Resource requirements.

Registering a replacement model must not automatically
change the behavior of an already executing Static
instance.

The selected model implementation and artifact identity
must remain bound to the compiled execution plan.

Mutable model state may evolve only where explicitly
supported by the component's declared execution contract.

Do not introduce unrestricted runtime model replacement
through the Static management interface.

---

## 61. Relationship With Bootstrap

Financial processing components may require historical
initialization.

Examples include:

- Rolling financial statistics.
- Stateful feature estimators.
- Financial reference state.
- Regime classifiers.
- Stateful inference components.
- Custom computational components.

A component should declare its applicable initialization
requirements.

Conceptually:

```text
Compiled financial pipeline
        │
        ▼
Determine required historical observations
        │
        ▼
Bootstrap preparation
        │
        ▼
Initialize financial processing state
        │
        ▼
Catch up with continuous observations
        │
        ▼
Establish computational readiness
```

Static must reuse the completed Bootstrap infrastructure.

Do not introduce an independent historical preparation
implementation inside an individual financial component.

Detailed Bootstrap integration belongs to milestone 09.

---

## 62. Bootstrap Versus Financial Recovery

Historical initialization and financial recovery are
distinct responsibilities.

### Financial recovery

Attempts to establish or restore the applicable financial
continuity or authoritative financial state.

For example:

```text
Depth snapshot recovery
```

### Bootstrap

Prepares the historical observation population required
to initialize a computational component.

For example:

```text
Twenty-four hours of historical depth observations
for a rolling liquidity estimator
```

A pipeline may require both capabilities.

Another pipeline may require financial recovery without
Bootstrap.

A minimal native pipeline may require neither.

The compiler must not treat all initialization mechanisms
as interchangeable.

---

## 63. Historical and Continuous Component Reuse

Financial processing should preserve the possibility
of reusing the same compatible component implementation
during historical and continuous execution.

For example:

```text
Historical financial observations ──┐
                                    │
                                    ├── Feature component
                                    │
Continuous financial observations ──┘
```

This is particularly valuable for Research and Development.

A user should be able to verify a component against
historical financial observations and later select that
implementation within a Static pipeline.

However, historical and continuous execution may establish
different operational conditions.

Applicable differences include:

- Observation availability.
- Arrival timing.
- Recovery behavior.
- Reference availability.
- Initialization.
- Publication timing.

The component must declare which execution environments
it supports.

Do not assume historical compatibility merely because a
component can process normalized financial observations.

---

## 64. Prevention of Temporal Leakage

Financial processing used for historical research and
continuous inference must preserve applicable information
availability boundaries.

A component must not use financial information before
that information could have been available under its
declared execution contract.

Examples of potentially invalid behavior include:

- Using future reference prices.
- Using a finalized funding rate before publication.
- Applying later recovery observations retroactively
  without an explicit historical correction contract.
- Using a completed financial window before the window
  becomes available.
- Applying model transformation parameters derived from
  future evaluation data.

The actual temporal validation requirements belong to
the selected financial and research contracts.

Static must preserve the information required to identify
when observations and derived results became available.

---

## 65. Derived Observation Provenance

Derived financial observations must preserve sufficient
provenance to identify their applicable computational
origin.

Potential provenance includes:

- Component identity.
- Component implementation version.
- Effective component configuration.
- Input financial observation identities.
- Applicable financial generations.
- Relevant native feed identities.
- Financial validation level.
- Model artifact identity.
- Initialization identity.
- Timestamp semantics.

Not all provenance must be copied into every individual
observation.

Immutable configuration and implementation metadata may
be referenced through appropriate execution identities.

The selected representation should preserve reproducibility
without introducing unnecessary unbounded lineage
populations.

Do not discard important financial provenance solely
to reduce message size.

---

## 66. Financial Output Contracts

Every financial processing component must establish its
output contract.

Potential output types include:

- Normalized trade observations.
- Normalized depth observations.
- Integrity-accepted trade observations.
- Integrity-accepted depth updates.
- Reconstructed financial state.
- Converted observations.
- Merged observations.
- Statistical results.
- Feature observations.
- Model outputs.
- Custom derived financial representations.

The contract must describe applicable:

- Financial representation.
- Financial units.
- Validation level.
- Timestamp semantics.
- Ordering guarantees.
- State validity requirements.
- Observation boundaries.
- Discontinuity behavior.

The output representation must remain compatible with
the selected downstream consumer.

Publication and recording integration belong to milestone 06.

---

## 67. Financial Failure Classification

Financial processing failures should remain distinguishable
from ordinary acquisition failures.

Potential failure categories include:

- Native financial format error.
- Invalid financial quantity.
- Invalid financial identity.
- Unsupported financial representation.
- Invalid native sequence.
- Financial discontinuity.
- Failed snapshot initialization.
- Failed recovery.
- Reference state unavailable.
- Reference state stale.
- Invalid computational input.
- Financial state resource exhaustion.
- Custom component failure.
- Model inference failure.
- Financial output failure.

The execution environment must preserve meaningful
diagnostics and the applicable financial consequences.

Do not collapse every financial failure into a generic
WebSocket connection error.

---

## 68. Failure Propagation

The compiled execution plan establishes financial
dependency relationships.

For example:

```text
Trade acquisition ── Trade integrity ──┐
                                       ├── Feature processor
Depth acquisition ── Depth integrity ──┘
```

A depth synchronization failure may invalidate the
feature processor's required state.

It does not necessarily invalidate the independent
trade acquisition.

Another processor consuming only accepted trades may
continue operating.

Failure propagation must follow:

- The fixed dependency topology.
- Component financial requirements.
- Configured failure policies.
- Applicable state validity contracts.

Do not automatically terminate all financial processing
when one independent component fails.

Conversely, do not allow dependent components to continue
advertising valid output after a required financial
input becomes invalid.

---

## 69. Optional Financial Processing Instrumentation

Financial components should consume the completed
MarketForge instrumentation infrastructure.

Potential measurements include:

- Native parsing duration.
- Normalization duration.
- Trade integrity processing duration.
- Depth integrity processing duration.
- Order-book update duration.
- Financial recovery duration.
- Merge processing duration.
- Convert processing duration.
- Feature computation duration.
- Inference duration.
- Financial state access duration.
- Output preparation duration.

Instrumentation should be configurable.

When detailed measurements are disabled, avoid unnecessary:

- Clock observations.
- Histogram updates.
- Diagnostic allocations.
- Metric aggregation.
- Per-observation logging.

Required financial timestamps and correctness evidence
must remain independent of optional performance diagnostics.

---

## 70. Financial Processing Timing Boundaries

The financial processing pipeline should expose meaningful
measurement boundaries.

For example:

```text
T0
Native consumer receives observation
        │
        ▼
T1
Normalization completes
        │
        ▼
T2
Financial integrity processing completes
        │
        ▼
T3
Financial state update completes
        │
        ▼
T4
Derived processing completes
        │
        ▼
T5
Output handoff completes
```

Potential measurements include:

| Measurement | Definition |
|---|---|
| Normalization duration | T1 - T0 |
| Integrity processing duration | T2 - T1 |
| Subsequent state update duration | T3 - T2 |
| Derived processing duration | T4 - T3 |
| Output handoff duration | T5 - T4 |
| Complete processing duration | T5 - T0 |

The actual timing boundaries must reflect the component
implementation.

For example, depth integrity may already include the
authoritative order-book state update.

In that case, do not report the same operation as two
independent sequential latency measurements.

Buffered, asynchronous and recovery-dependent processing
may require additional correlation and timing semantics.

The complete performance architecture belongs to
milestone 10.

---

## 71. Financial Processing Throughput

Where instrumentation is enabled, measure applicable:

- Native observations consumed.
- Native financial records consumed.
- Normalized observations produced.
- Accepted observations.
- Duplicate observations.
- Rejected observations.
- Financial state updates.
- Recovered observations.
- Derived observations produced.
- Output observations delivered.
- Explicitly omitted observations.

These populations are not interchangeable.

For example:

```text
One native message
    Contains 100 trade records.

One derived feature observation
    Summarizes 1,000 accepted trade records.
```

Throughput measurements must identify the applicable
observation unit.

Do not claim a processing improvement based solely on
reducing the number of financial observations emitted
under a different output contract.

---

## 72. Financial Processing Inspection

The compiled pipeline should expose an inspectable
description of its effective financial processing topology.

For example:

```text
STATIC FINANCIAL PIPELINE

Trade normalization:
    Instantiated

Trade integrity:
    Instantiated

Trade recovery:
    Available
    Currently inactive

Depth normalization:
    Instantiated

Depth integrity:
    Instantiated
    Synchronized

Authoritative order-book state:
    Available

Merge:
    Not instantiated

Convert:
    Not instantiated

Custom liquidity estimator:
    Version 1.2.0
    Ready

Inference:
    Not instantiated

Bootstrap:
    Completed

Dynamic Source runtime:
    Not instantiated

Dynamic StreamRouter:
    Not instantiated
```

Inspection must distinguish:

- Configured components.
- Instantiated components.
- Operational components.
- Financially ready components.
- Components waiting for required inputs.
- Components undergoing recovery.
- Disabled or excluded capabilities.

The inspection mechanism must not introduce unnecessary
financial hot-path processing.

---

## 73. Example Minimal Normalized Pipeline

The following example illustrates a normalized-only
execution recipe.

It does not establish the final configuration schema.

```toml
version = 1

[recipe]
id = "btc-normalized-trades"

[[components]]
id = "acquisition"
kind = "marketforge.websocket"

[components.config]
profile = "binance_spot"
symbols = ["BTCUSDT"]
channels = ["trades"]

[[components]]
id = "normalizer"
kind = "marketforge.trade_normalization"

[[components]]
id = "publisher"
kind = "marketforge.normalized_publisher"

[[connections]]
from = "acquisition.trades"
to = "normalizer.input"

[[connections]]
from = "normalizer.output"
to = "publisher.input"

[performance]
instrumentation = "off"
```

The resulting execution should instantiate only the selected
components and their required supporting infrastructure.

Financial integrity and REST recovery should remain
uninstantiated unless required by the actual component
contracts.

The publisher must identify the output as normalized
observations without verified financial continuity.

---

## 74. Example Integrity-Validated Financial Pipeline

A representative integrity-validated construction may be:

```text
Binance trades
        │
        ▼
Trade normalization
        │
        ▼
Trade integrity ─────────────┐
                             │
Binance depth                │
        │                    │
        ▼                    ├── Financial processor
Depth normalization          │
        │                    │
        ▼                    │
Depth integrity ─────────────┘
        │
        ├── Authoritative book state
        └── Required financial recovery
```

The compiler establishes:

- Native acquisition relationships.
- Applicable normalization contracts.
- Required integrity guarantees.
- Recovery dependencies.
- Financial state ownership.
- Fixed processor inputs.
- Financial failure propagation.                               Registered ML inference
                                             │
                                      ┌──────┴──────┐
                                      ▼             ▼
                                 Publication     Recording
```

The actual selected auxiliary financial channels must
be supported by the completed exchange acquisition
infrastructure.

The feature processor must establish how observations
with different cadences and timestamp semantics are
combined.

Historical initialization may be established through
Bootstrap if required by the selected components.

This construction demonstrates the intended flexibility
of the financial building block architecture.

---

## 76. Unified TUI Financial Constructor

The unified Forge TUI should expose financial processing
through selectable building blocks.

A conceptual interface:

```text
FINANCIAL PIPELINE CONSTRUCTOR

Available Components
─────────────────────────────────────────
Normalization
    Trade normalization
    Depth normalization
    Auxiliary financial normalization

Financial Integrity
    Trade integrity
    Depth integrity

Financial Transformation
    Merge
    Convert

Financial State
    Authoritative order-book access
    Compatible reference state

Spectra
    Available feature components

Registered Components
    Custom liquidity estimator
    Custom feature transformation
    Regime classifier

Machine Learning
    Registered inference components
```

After selecting a component, the TUI should display
its compatible configuration and input/output relationships.

For example:

```text
Selected component:
    Custom liquidity estimator

Required inputs:
    Integrity-accepted depth observations

Optional inputs:
    Integrity-accepted trades

Output:
    Liquidity feature observations

Bootstrap:
    Required

Configuration:
    Window duration
    Minimum observations
    Reset policy
```

The TUI should facilitate selecting and connecting
compatible components.

Authoritative financial compatibility validation remains
within the Rust execution-plan compiler.

Detailed TUI integration belongs to milestone 11.

---

## 77. Reuse of Financial Verification Infrastructure

Static financial processing must reuse the completed
MarketForge financial verification resources.

Applicable resources may include:

- Native WebSocket fixtures.
- REST recovery fixtures.
- Native feed variant fixtures.
- Normalization regression tests.
- Trade integrity regression tests.
- Depth integrity regression tests.
- Financial recovery tests.
- Historical publications.
- Merge verification datasets.
- Convert verification datasets.
- Spectra verification resources.
- Deterministic processing replay.

Do not collect duplicate financial fixture populations
solely because existing components are now constructed
through Static.

Static-specific fixtures should be added only where
required to verify a new composition, communication
relationship or execution condition.

---

## 78. Independent Component Verification

Reusable financial components should remain independently
verifiable.

Applicable verification includes:

- Independent construction.
- Configuration validation.
- Native financial interpretation.
- Financial quantity semantics.
- Financial timestamp semantics.
- Financial identity.
- Financial sequence validation.
- State initialization.
- State updates.
- Financial state invalidation.
- Recovery.
- Output contract correctness.
- Resource bounds.
- Failure handling.

Where a component has been extracted from Dynamic Live
construction dependencies, verify that its existing
financial behavior remains unchanged.

Do not replace established financial correctness tests
with Static-specific integration tests.

Both verification levels are necessary.

---

## 79. Financial Equivalence Verification

Equivalent Dynamic Live and Static financial pipelines
should produce equivalent financial results when supplied
with equivalent inputs and execution conditions.

For example:

```text
Identical native fixture population
        │
        ├── Dynamic Live financial processing
        │
        └── Static financial processing
                    │
                    ▼
            Financial equivalence verification
```

Applicable comparison properties include:

- Normalized financial fields.
- Financial quantities.
- Native identities.
- Accepted trade population.
- Duplicate handling.
- Reconstructed order-book state.
- Financial invalidation.
- Recovery results.
- Financial coverage evidence.
- Derived output semantics.

For algorithms using floating-point computations, establish
appropriate numerical comparison requirements.

Do not claim financial equivalence merely because the
resulting output types match.

---

## 80. Composition Verification

The framework must verify representative financial
component relationships.

Potential scenarios include:

- Native acquisition followed by normalization.
- Normalization followed by trade integrity.
- Normalization followed by depth integrity.
- Integrity with required financial recovery.
- Integrity with direct registered custom processing.
- Several financial inputs feeding one component.
- Authoritative state feeding several consumers.
- Merge followed by Convert.
- Financial processing with Bootstrap initialization.
- Feature generation followed by compatible inference.
- Independent financial processing branches.
- Optional financial component elimination.

Tests should exercise the actual compiled Static
construction path wherever practical.

Do not establish composition correctness solely by
testing components individually.

---

## 81. Negative Verification

Representative negative cases include:

- Incorrect native financial format.
- Unsupported financial quantity representation.
- Invalid financial identity.
- Incompatible normalization contract.
- Missing required integrity component.
- Missing required recovery dependency.
- Unsupported financial feed semantics.
- Obsolete financial generation.
- Invalid native depth sequence.
- Incompatible snapshot.
- Failed financial synchronization.
- Missing required reference state.
- Stale reference state.
- Invalid feature input contract.
- Incompatible registered component.
- Incompatible model artifact.
- Missing historical initialization.
- Financial state resource exhaustion.
- Required financial output backpressure.

The implementation must reject incompatible
constructions before execution wherever those
incompatibilities can be determined during compilation.

Runtime financial failures must remain explicit.

---

## 82. Performance Benchmarking

Static financial processing must be benchmarked against
equivalent completed Dynamic Live financial workloads.

Representative comparison scenarios include:

| Scenario | Purpose |
|---|---|
| Native-only processing | Establish minimal acquisition and consumption cost |
| Normalized-only processing | Isolate normalization cost |
| Trade integrity processing | Measure trade validation and state maintenance |
| Depth integrity processing | Measure synchronization and reconstruction cost |
| Direct financial invocation | Measure removal of intermediate handoffs |
| Dedicated processing context | Measure execution isolation trade-offs |
| Fixed financial fan-out | Measure multi-consumer delivery |
| Shared financial state | Measure state access and copying |
| Registered custom processing | Measure extension framework overhead |
| Instrumentation enabled | Measure diagnostic overhead |
| Instrumentation disabled | Measure minimal optional overhead |

Benchmarks must identify the actual financial guarantees
provided by each compared workload.

Do not compare native-only processing against complete
integrity-validated processing and describe the difference
as an equivalent-operation optimization.

---

## 83. Financial Processing Optimization Priorities

Investigate optimization opportunities in the following
areas.

### Financial interpretation

- Repeated native parsing.
- Repeated financial metadata resolution.
- Repeated invariant calculations.
- Temporary representation construction.

### Financial integrity

- Unnecessary ownership transfer.
- Avoidable financial state copying.
- Redundant identity lookups.
- Unnecessary synchronization.
- Unnecessary publication reconstruction.

### Derived processing

- Repeated intermediate calculations.
- Duplicate financial state reconstruction.
- Excessive temporary allocation.
- Unnecessary feature transformations.

### Communication

- Intermediate queue handoffs.
- Dynamic destination resolution.
- Unnecessary serialization.
- Unnecessary reference counting.
- Excessive task scheduling.

### Optional instrumentation

- Per-observation clock overhead.
- Diagnostic formatting.
- Histogram aggregation.
- Unused metric state.

Optimization must follow measured evidence.

Correct demonstrated inefficiencies in shared implementations
where appropriate.

Avoid maintaining separate slow and fast financial algorithms
when one efficient implementation can preserve the required
contracts.

---

## 84.
- Resource requirements.

The complete Dynamic Live Source and StreamRouter
infrastructure must not be required.

---

## 75. Example Sophisticated Research Pipeline

A user may construct a more sophisticated financial
pipeline using registered components.

For example:

```text
Binance trades
        │
        ▼
Trade normalization and integrity ───┐
                                     │
Binance depth                        │
        │                            │
        ▼                            │
Depth normalization and integrity ───┤
                                     │
Bybit open interest                  ├── Custom feature processor
        │                            │
        ▼                            │
Compatible normalization ────────────┤
                                     │
OKX funding rates                    │
        │                            │
        ▼                            │
Compatible normalization ────────────┘
                                             │
                                             ▼
                                    Feature transformation
                                             │
                                             ▼
     
