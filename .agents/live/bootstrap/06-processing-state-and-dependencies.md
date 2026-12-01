# 06 — Processing State and Dependencies

## 1. Status

Status: Architectural reference — deferred implementation.

This document establishes the relationship between Bootstrap,
Historical financial processing and stateful Live components.

The initial Bootstrap implementation must support existing
verified financial operations.

Future Spectra, feature-engineering and machine-learning
capabilities are not prerequisites.

The architecture must allow these capabilities to participate
later without substantially redesigning Bootstrap.

---

## 2. Objective

Allow stateful financial components to initialize their
computational state using Historical Pipeline results and
subsequently continue processing Live observations.

The principal objective is to avoid unnecessarily repeating
expensive historical computations.

Bootstrap must remain independent of the mathematical
implementation of individual financial operations.

---

## 3. Responsibility Boundaries

| Responsibility | Authority |
|---|---|
| Dependency resolution | Live |
| Initialization requirements | Owning financial component |
| Historical recipe generation | Bootstrap |
| Historical configuration | Forge Pipeline |
| Historical financial processing | Pipeline |
| PostgreSQL export | Bootstrap |
| Financial history reconciliation | Bootstrap |
| Computational state representation | Owning financial operation |
| Computational state validation | Owning financial operation |
| Computational state restoration | Owning Live component |
| Resource allocation | Live |
| Temporary segment production | Live |
| Catch-up coordination | Live |
| Component readiness | Owning component, coordinated by Live |
| Final handoff | Live |

Bootstrap must not become responsible for managing the
internal computational state of every financial processor.

---

## 4. Initial Implementation Scope

The initial Bootstrap implementation should target the
financial operations available at the time of development.

These are expected to include:

- Canonical trade streams.
- Canonical depth streams.
- Merge.
- Convert.

Do not implement future financial processing operations
merely to establish Bootstrap extensibility.

In particular, do not introduce:

- Placeholder Spectra implementations.
- Speculative feature-engineering interfaces.
- Unused machine-learning configuration.
- A universal financial operation plugin framework.

Clear responsibility boundaries and Pipeline integration
should provide the necessary initial extensibility.

---

## 5. Future Processing Architecture

MarketForge is expected to grow into a substantially larger
financial processing platform.

Conceptually:

```text
Source
   ↓
Merge
   ↓
Convert
   ↓
Spectra
   ↓
Feature engineering
   ↓
ML inference
   ↓
Trading strategy
```

Individual components may have different:

- Financial input requirements.
- Historical initialization requirements.
- Computational costs.
- Processing states.
- Output schemas.
- Resource requirements.
- Readiness conditions.

Bootstrap must not assume that every downstream component
has identical initialization semantics.

The future processing graph may contain multiple independent
branches and shared dependencies.

The architecture must accommodate these relationships without
requiring Bootstrap to implement component-specific mathematics.

---

## 6. Historical and Live Execution

Financial processing operations may have two execution
implementations.

```text
              Shared financial semantics
                         │
            ┌────────────┴────────────┐
            ▼                         ▼
 Historical execution           Live execution

 Batch processing               Incremental processing
 Parquet inputs                 Continuous inputs
 High throughput                Low latency
 Finite workloads               Stateful execution
```

Historical execution may use substantially more efficient
algorithms and computational strategies than Live execution.

Examples include:

- Columnar processing.
- Vectorized calculations.
- Batch-oriented algorithms.
- Parallel processing.
- Partition-based execution.
- Efficient historical state reconstruction.

Live execution prioritizes continuous incremental processing
and low publication latency.

The execution implementations do not need to be identical.

Their financial semantics must remain compatible wherever
state continuation or direct output equivalence is required.

---

## 7. Computational State Versus Financial Output

A calculated financial output is not necessarily sufficient
to continue the corresponding financial calculation.

For example, a future support and resistance indicator may
publish:

```text
Support level:  60000
Resistance:     65000
Confidence:    0.87
```

However, its internal computational state may include:

- Previously detected zones.
- Historical liquidity observations.
- Zone interaction counts.
- Absorption statistics.
- Invalidation history.
- Rolling statistical observations.
- Internal confidence accumulators.

The published output alone may be insufficient to initialize
the Live implementation.

Distinguish:

```text
Financial output
```

from:

```text
Computational continuation state
```

Both may be useful Bootstrap initialization artifacts.

The owning financial operation determines which artifacts
are required.

---

## 8. Historical Computational State

Where appropriate, future Historical financial operations
should support exporting compatible initialization state.

Conceptually:

```text
Historical financial operation
              │
              ├── Financial output publication
              │
              └── Computational initialization state
```

The corresponding Live operation may restore this state
instead of replaying the entire Historical input interval.

This capability may significantly reduce initialization
cost for complex financial calculations.

However, computational-state export must be implemented
by the corresponding financial operation.

Bootstrap must not independently extract, reinterpret or
reconstruct arbitrary operation-specific internal state.

The Historical Pipeline remains responsible for executing
the financial operation and producing its supported artifacts.

---

## 9. Initialization Artifacts

A Bootstrap result may contain multiple types of artifacts.

Conceptually:

```text
Bootstrap result
├── Canonical financial history
├── Processed financial publications
├── Initialization context
├── Optional computational state
├── Coverage evidence
├── Integrity evidence
└── Preparation boundaries
```

Not every Bootstrap workload requires every artifact type.

A trade consumer may require only historical trade
observations.

A depth consumer may additionally require sufficient
book reconstruction context.

A future Spectra processor may benefit from a compatible
computational initialization state.

Bootstrap should organize these artifacts and return their
actual committed locations to Live.

Do not require Bootstrap to deserialize operation-specific
computational state merely to reference it in a report.

---

## 10. Initialization Requirements

Every stateful financial component must be capable of
establishing the history required for its own initialization.

For example:

| Component | Potential initialization requirements |
|---|---|
| Trade consumer | Required trade history |
| Depth consumer | Initial book state and subsequent observations |
| Merge | Input ordering and dependency context |
| Convert | Eligible conversion reference observations |
| Spectra | Historical market observations and analytical state |
| Feature engineering | Rolling windows and upstream features |
| ML inference | Compatible model and required feature history |

These examples describe architectural considerations.

They do not establish required future component interfaces.

The initial implementation should use only the requirements
of existing supported financial operations.

Bootstrap receives the resolved initialization requirements
from Live and translates them into the necessary Pipeline
recipe.

It must not independently determine the mathematical
initialization requirements of downstream components.

---

## 11. Dependency Initialization

Live remains responsible for resolving the applicable
dependency graph.

For example:

```text
Requested component
        │
        ▼
Required upstream processor
        │
        ├── Primary financial inputs
        ├── Reference financial inputs
        └── Initialization context
```

Different components may require different historical
intervals.

Consider a future workload:

```text
Feature processor requires 7 days of Spectra outputs.

Spectra requires an additional 30 days of market history
to initialize its calculations.
```

Obtaining seven days of raw market observations may
therefore be insufficient.

The required Historical workload must account for upstream
initialization dependencies.

These requirements belong to Live and the corresponding
financial operations.

Bootstrap must not introduce a competing dependency graph
or independently determine operation-specific lookback
requirements.

---

## 12. Existing Merge and Convert Considerations

The initial Bootstrap implementation must account for
the stateful behavior of existing financial operations.

### 12.1 Merge

A continuous event-time Merge may retain:

- Pending financial observations.
- Per-input ordering state.
- Observed timestamps.
- Watermarks.
- Emitted ordering frontier.

A finite Historical Merge may complete by exhausting
its available inputs.

A continuous Live Merge does not necessarily have the
same completion boundary.

Therefore, a completed Historical Merge publication
must not automatically be treated as a compatible
continuation checkpoint.

### 12.2 Convert

A continuous Convert processor may require:

- Conversion reference observations.
- Reference timestamps.
- Conversion path configuration.
- Reference staleness state.
- Pending market observations.
- Applicable reference integrity evidence.

The last converted output alone may be insufficient
to reconstruct the processor's current state.

Historical and Live reference eligibility contracts
must remain compatible for the selected continuation
mechanism.

### 12.3 Depth

A depth consumer may require an authoritative initial
book and all subsequent applicable updates.

An interval containing valid incremental updates is
not necessarily sufficient if the required initialization
snapshot is missing.

A replacement snapshot may restore current book state
without reconstructing missing historical observations.

Preserve this distinction.

---

## 13. Supported Initialization Approaches

Different financial operations may support different
initialization approaches.

### 13.1 Historical Replay

```text
Historical publication
          ↓
Live component
          ↓
Computational state established
```

The component processes the required historical observations
using its existing execution semantics.

This may be sufficient for relatively inexpensive operations.

### 13.2 Historical State Restoration

```text
Historical Pipeline
          ↓
Computational initialization artifact
          ↓
Live component restores state
          ↓
Incremental processing
```

This may be substantially more efficient for complex
financial calculations.

### 13.3 Compatible Processed History

```text
Historical processed publication
          ↓
Downstream consumer initialization
          ↓
Compatible subsequent Live output
```

This approach may avoid reconstructing upstream computations
when the downstream consumer only requires their outputs.

However, it requires a verified correspondence between the
Historical output boundary and subsequent Live publications.

### 13.4 Initial Implementation

Do not require every existing financial operation to
implement computational-state serialization immediately.

Use the simplest financially correct initialization
mechanism supported by the existing implementation.

Introduce additional state-restoration capabilities when
their requirements and benefits have been established.

---

## 14. Computational State Compatibility

Where computational initialization state is supported,
its compatibility must be established by the owning
financial operation.

Relevant compatibility information may include:

- Financial operation identity.
- Algorithm version.
- State schema version.
- Processor configuration.
- Original input identities.
- Instrument specifications.
- Consumed input boundaries.
- Financial output frontier.
- Applicable integrity evidence.

Do not serialize arbitrary processor memory and assume
that it can safely initialize another execution environment.

A compatible state must identify precisely which financial
observations have already been applied.

Otherwise, subsequent catch-up may duplicate computations
or omit required observations.

The exact representation remains an operation-specific
implementation decision.

---

## 15. Processing State Continuity

The transition between initialization data and continuous
Live data must preserve computational state.

```text
Initial Bootstrap history
             │
             ▼
    Component state
             ▲
             │
Temporary Live segments
             ▲
             │
Continuous Live publications
```

The input delivery mechanism changes.

The component's financial state must continue coherently.

Do not automatically reset computational state when changing
from:

- Historical Parquet publications.
- PostgreSQL export publications.
- Temporary Parquet segments.
- Buffered Live publications.
- Continuous Live delivery.

Physical file boundaries must not independently introduce
financial processing resets.

An explicit financial invalidation or incompatible state
transition may require reconstruction or reinitialization.

That decision belongs to the owning operation and Live.

---

## 16. Source and Derived Output Boundaries

A Source recording position and a Derived publication
position represent different execution boundaries.

Consider:

```text
Source:
Accepted through position 1000

Merge:
Processed through position 950

Convert:
Published through a corresponding earlier frontier
```

The numerical values are illustrative.

A confirmed Source recording boundary does not automatically
establish a corresponding Derived output boundary.

Derived processors may retain pending financial observations
or wait for required reference progress.

Bootstrap must not blindly append a Derived segment to
a Historical processed publication.

Direct incorporation requires compatible:

- Financial representation.
- Processing configuration.
- Original financial membership.
- Ordering.
- Computational state.
- Output frontier.

Where direct compatibility cannot be established, Live
must use an appropriate processing continuation mechanism
or report the limitation.

Do not implement a second Derived processing engine inside
Bootstrap to compensate for incompatible boundaries.

---

## 17. Initialization Integrity

Different components may tolerate different financial
history limitations.

For example:

```text
Component A:
Can initialize using incomplete long-term trade history.

Component B:
Requires uninterrupted native depth reconstruction.
```

Bootstrap should report the available financial history,
its integrity evidence and detected limitations.

Live and the requesting component determine whether
the result satisfies the actual initialization requirements.

Preserve the configurable preparation integrity policy
described in:

```text
03-recording-export-and-reconciliation.md
```

A successfully prepared publication does not automatically
establish that every downstream component can initialize
from it.

Do not fabricate computational state or hide missing
financial context to satisfy readiness requirements.

---

## 18. Component Readiness

Financial history availability and computational readiness
are different conditions.

```text
Bootstrap publication committed
              ↓
Financial history available
              ↓
Component consumes initialization data
              ↓
Component establishes required state
              ↓
Component catches up
              ↓
Component becomes ready
```

The standalone Bootstrap executable is responsible for
preparation, not downstream readiness.

Different downstream components may complete initialization
at different times.

A component becoming ready does not establish readiness
of all its dependents.

Live owns the corresponding runtime coordination.

The detailed readiness and dependency lifecycle must be
specified during Live development.

---

## 19. Resource Management

Complex financial processing may consume substantial:

- CPU capacity.
- Memory.
- Disk bandwidth.
- Temporary storage.
- Database capacity.
- Future accelerator resources.

Live remains the central runtime resource authority.

Bootstrap must respect the resource allocation supplied
by Live.

Forge remains responsible for applying the authorized
Pipeline execution overrides using its existing configuration
and resource-management mechanisms.

Bootstrap must not independently:

- Schedule server-wide resources.
- Allocate resources to downstream components.
- Modify global Pipeline configuration.
- Manage unrelated Live workers.
- Establish workload priorities.

Resource admission, allocation, enforcement and dynamic
adjustment belong to Live development.

---

## 20. Future Extensibility

The intended extension path for a new financial operation
is:

```text
Implement Historical operation
              ↓
Integrate into existing Pipeline
              ↓
Implement compatible Live operation
              ↓
Establish initialization requirements
              ↓
Support appropriate state continuation
              ↓
Available for Bootstrap workloads
```

Bootstrap should benefit from the additional Pipeline
capabilities through the existing recipe and preparation
contracts.

Adding a new Spectra calculation must not require writing
the same calculation inside Bootstrap.

Adding feature engineering must not require implementing
another feature-processing engine inside Bootstrap.

The necessary integration should primarily concern:

- Pipeline recipe compatibility.
- Initialization requirements.
- Financial artifact references.
- State compatibility.
- Financial preparation boundaries.

Do not introduce future operation-specific Bootstrap
configuration before the corresponding functionality
exists.

---

## 21. Future Spectra Development Principle

When Spectra development begins, consider Historical
execution, Live execution and state continuation from
the beginning.

Conceptually:

```text
Spectra
├── Financial algorithms
├── Historical execution
├── Live execution
└── Compatible state continuation
```

Historical Spectra may use substantially more efficient
processing techniques for large financial datasets.

Where mathematically valid, its initialization results
should be reusable by Live Spectra.

This can avoid hours of unnecessary incremental computation
during Bootstrap initialization.

This principle should also apply to future feature
engineering and other stateful financial processing
capabilities.

It does not require implementing Spectra or its state
interfaces during initial Bootstrap development.

---

## 22. Bootstrap Result Responsibilities

The Bootstrap result should identify the actual artifacts
available for initialization.

Conceptually:

```json
{
  "session_id": "bootstrap-001",
  "execution": {
    "status": "completed"
  },
  "artifacts": {
    "financial_publication": "/absolute/path/to/manifest.json",
    "initialization_state": null,
    "coverage_report": "/absolute/path/to/coverage.json"
  },
  "continuation": {
    "status": "pending"
  }
}
```

This schema is illustrative.

The result must not imply that computational state is
available when the corresponding operation does not
support state export.

Bootstrap returns references to actual committed artifacts.

Live determines how those artifacts participate in component
initialization and continuous execution.

---

## 23. Deferred Live Development

The following mechanisms belong to future Live development:

- Bootstrap process supervision.
- Runtime resource management.
- Component initialization lifecycle.
- Dependency readiness coordination.
- Computational-state restoration.
- Consumer progress tracking.
- Incremental catch-up.
- Processing continuation.
- Derived output frontier coordination.
- Final continuous handoff.

This document establishes their architectural relationship
with Bootstrap.

It does not prescribe their detailed implementation.

Inspect the actual Live infrastructure when those
capabilities are developed.

---

## 24. Future Verification

When implementing Bootstrap and its Live integration,
verify that:

- Existing supported financial operations can initialize.
- Required reconstruction context is preserved.
- Historical and Live financial semantics remain compatible.
- Initialization boundaries identify the actual consumed
  financial population.
- Compatible computational states can be restored where
  supported.
- Subsequent observations do not repeat already applied
  computations.
- Required observations are not silently omitted.
- Physical file boundaries do not reset financial state.
- Incompatible configurations and states are reported.
- Existing Live consumers remain unaffected.

Where computational-state restoration is supported,
compare subsequent execution against an uninterrupted
reference execution.

Do not treat successful state deserialization as proof
of financial continuation correctness.

Future operation-specific verification belongs to the
corresponding financial subsystem.

---

## 25. Scope Restrictions

Do not implement within Bootstrap:

- Financial indicators.
- Spectra algorithms.
- Feature-generation algorithms.
- ML algorithms.
- Operation-specific checkpoint mathematics.
- Independent dependency management.
- Server-wide resource management.
- Live component lifecycle management.
- Continuous execution scheduling.
- A competing Historical Pipeline.
- A competing Live processing runtime.

Bootstrap prepares initialization artifacts.

The Pipeline executes Historical financial operations.

Live coordinates continuous execution.

The corresponding financial components own their
computational state.

---

## 26. Final Architectural Principle

Historical processing should exploit efficient batch
execution.

Live processing should exploit efficient incremental
execution.

Compatible initialization results should bridge these
execution environments without unnecessarily repeating
expensive computations.

Bootstrap should remain independent of individual financial
algorithms.

Future MarketForge capabilities should participate through
the existing Pipeline and their appropriate initialization
contracts.

Do not implement future processing capabilities prematurely.

Keep Bootstrap focused on preparation, serialization,
reconciliation and artifact organization.

Keep runtime ownership within Live.

Keep financial state ownership within the corresponding
financial operation.
