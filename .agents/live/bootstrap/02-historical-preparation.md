# 02 — Historical Preparation and Pipeline Integration

## 1. Status

Status: Architectural reference — deferred implementation.

Bootstrap development must begin after Live PostgreSQL recording
has been implemented, verified and exercised using actual financial
market data.

The initial Bootstrap implementation must support the financial
processing capabilities available at the time of development.

Future operations, including Spectra and feature engineering,
are not prerequisites.

However, the architecture must allow additional compatible
Pipeline operations to participate without requiring a redesign
of Bootstrap.

---

## 2. Objective

Bootstrap must obtain the Historical financial data required to
initialize Live components by reusing the existing MarketForge
Pipeline.

Bootstrap must not independently orchestrate the individual
Historical financial operations.

Its responsibilities are limited to:

- Receiving initialization requirements from Live.
- Constructing the necessary Pipeline recipe.
- Invoking the existing Pipeline.
- Exporting recent PostgreSQL recordings.
- Reconciling Historical and recorded financial data.
- Providing compatible financial inputs where required.
- Accepting verified Pipeline results.
- Producing the initialization publication.
- Reporting preparation results to Live.

The Pipeline remains responsible for Historical processing.

Bootstrap remains responsible for bridging Historical and Live
financial data.

---

## 3. Fundamental Architectural Boundary

Bootstrap must interact with Historical processing exclusively
through the existing Pipeline.

```text
MarketForge Live
        │
        ▼
marketforge-bootstrap
        │
        ▼
Forge Pipeline
        │
        ├── Acquisition
        ├── Normalization
        ├── Merge
        ├── Convert
        └── Future processing operations
```

Bootstrap must not directly manage:

```text
marketforge-normalize
marketforge-merge
marketforge-convert
```

Nor should it directly manage future financial processing
executables.

The Pipeline already owns the orchestration of these operations.

Preserve this architectural separation.

---

## 4. Existing Pipeline Infrastructure

The repository inspection baseline for this document is:

```text
1386f43479618e7e565b0e96c06aff985bc67db9
```

Relevant implementation:

```text
forge/
├── cli/
│   └── commands/
│       └── pipeline.py
└── historical/
    ├── engine/
    │   └── pipeline_runtime.py
    └── pipelines/
        ├── config.py
        ├── planning.py
        ├── service.py
        ├── stage_worker.py
        ├── progress.py
        ├── dashboard.py
        └── terminal.py
```

Existing managed Pipeline recipe location:

```text
data/.config/workflows/data_engineering/pipeline/
```

Relevant documentation:

```text
docs/content/workflows/pipeline.md
docs/content/reference/cli/pipeline.md
docs/content/reference/configuration/pipeline.md
docs/content/reference/data-formats/prepared-forge.md
```

The existing Pipeline already provides:

- Recipe configuration.
- Recipe validation.
- Execution planning.
- Historical acquisition.
- Normalization.
- Merge.
- Optional conversion.
- Financial catalogue resolution.
- Processing configuration.
- Resource configuration.
- Publication verification.
- Publication registration.
- Completed-work reuse.
- Retained execution reports.
- Interruption and resumption.
- Machine-readable results.

Bootstrap must reuse these capabilities.

Do not recreate them within the Bootstrap subsystem.

Inspect the actual Pipeline implementation available when
Bootstrap development begins.

---

## 5. Responsibility Ownership

### 5.1 MarketForge Live

Live determines what must be initialized.

Its responsibilities include:

- Resolving the requested stream.
- Resolving required dependencies.
- Determining initialization requirements.
- Pinning relevant stream definitions.
- Creating and owning the Bootstrap session.
- Starting and supervising the Bootstrap executable.
- Coordinating continuous recording.
- Managing catch-up and final handoff.

### 5.2 Bootstrap

Bootstrap translates initialization requirements into a
compatible Historical Pipeline workload.

It performs the necessary PostgreSQL export and financial
history reconciliation.

It communicates preparation results to Live.

Bootstrap does not become the owner of Historical orchestration.

### 5.3 Forge Pipeline

The Pipeline remains responsible for:

- Historical execution planning.
- Configuration resolution.
- Instrument resolution.
- Archive acquisition.
- Normalization.
- Financial processing.
- Reference selection and resolution.
- Engine executable invocation.
- Processing resource management.
- Publication verification.
- Publication registration.
- Execution recovery and reuse.

### 5.4 Financial Processing Operations

Each financial processing operation remains responsible for
its own mathematical and computational behavior.

Bootstrap does not implement financial algorithms.

---

## 6. Initial Implementation Scope

The first Bootstrap implementation should target the existing
financial processing capabilities.

These are expected to include:

- Canonical trade streams.
- Canonical depth streams.
- Merged financial streams.
- Converted financial streams.

The exact supported scope must follow the implemented and
verified Live and Historical contracts.

Do not implement:

- Spectra.
- Financial indicators.
- Feature engineering.
- Machine learning pipelines.
- Trading strategies.

These are future MarketForge capabilities.

Bootstrap must remain architecturally extensible without
requiring their implementation during its initial development.

---

## 7. Initialization Requirements

Live supplies Bootstrap with the information necessary to
construct a Pipeline recipe.

Conceptually:

```text
Requested financial streams
Required instruments
Required data channels
Requested historical interval
Required initialization context
Required financial output
Applicable processing requirements
Pinned definition identity
```

For example:

```text
Exchange: Binance
Instrument: BTCUSDT
Instrument type: perpetual
Market category: linear

Required data:
    Trades
    Depth

History:
    Previous seven days

Required output:
    Merged and converted to USDT
```

The example is illustrative.

The actual representation must follow the existing Pipeline
recipe contract and Live stream definitions.

Bootstrap should receive financial requirements rather than
a complete copy of the orchestration configuration.

---

## 8. Minimal Pipeline Recipe

Bootstrap must construct only the information required to
describe the requested Pipeline workload.

Conceptually:

```text
Bootstrap requirements
          │
          ▼
Minimal Pipeline recipe
          │
          ▼
Existing Pipeline configuration resolution
          │
          ▼
Resolved Historical execution
```

The generated recipe should identify applicable:

- Required historical interval.
- Required exchange.
- Required instrument.
- Required instrument type.
- Required market category.
- Required data channel.
- Requested processing operations.
- Required financial output.
- Explicit financial settings necessary for compatibility
  with the requested Live stream.

Reuse the existing Pipeline recipe schema.

Do not introduce an independent Bootstrap configuration model
that duplicates every Pipeline configuration option.

Do not create a parallel recipe language.

Where the existing recipe contract requires extension, extend
the authoritative Pipeline contract rather than introducing
Bootstrap-specific orchestration semantics.

---

## 9. Configuration Ownership

The Pipeline must remain authoritative for resolving its
execution configuration.

Bootstrap should not independently load, interpret or resolve
the complete collection of Forge configuration files.

Examples of configuration responsibilities that remain with
Forge include:

- Acquisition configuration.
- Download concurrency.
- Exchange archive configuration.
- Normalization profiles.
- Normalization runtime settings.
- Merge runtime settings.
- Conversion runtime settings.
- Dataset storage configuration.
- Registry configuration.
- Historical execution resource limits.
- Publication configuration.
- Historical executable locations.
- Existing execution recovery policies.

Bootstrap must not reproduce these configuration models.

### 9.1 Financial Requirements Versus Execution Settings

Distinguish:

```text
Required financial behavior
```

from:

```text
How the Pipeline executes that behavior
```

For example:

| Setting | Authority |
|---|---|
| Required instrument | Bootstrap recipe requirement |
| Required history | Bootstrap recipe requirement |
| Target quote currency | Required financial behavior |
| Conversion reference compatibility | Required financial behavior |
| Normalization profile resolution | Pipeline |
| Parquet compression | Pipeline configuration |
| Historical worker allocation | Pipeline configuration |
| Acquisition concurrency | Pipeline configuration |
| Output file sizing | Pipeline configuration |

Bootstrap may supply explicit requirements when necessary for
financial compatibility.

It should otherwise rely on the existing Pipeline configuration
resolution and defaults.

### 9.2 Financial Compatibility

Inherited defaults must not silently produce financially
incompatible Historical outputs.

For example, if a Live stream uses a specific conversion reference
configuration, its initialization workload must preserve the
required financial semantics.

Bootstrap should communicate that requirement through the
existing recipe contract.

The Pipeline resolves and executes it.

Bootstrap must not independently implement reference selection
or currency conversion planning.

### 9.3 Resource Coordination

Live may impose an overall resource budget on Bootstrap
preparation to protect continuous execution.

The Pipeline remains responsible for translating applicable
execution constraints into its existing operation-specific
resource configuration.

Do not duplicate Pipeline resource management inside Bootstrap.

---

## 10. Historical Availability

Historical coverage may differ between financial Sources.

```text
Required interval
[────────────────────────────────────────────]

Binance trades
[─────────────────────────────────────]

Bybit trades
[──────────────────────────────────]

Binance depth
[────────────────────────────────]

Bybit depth
[──────────────────────────────]
```

Recent observations unavailable from Historical providers may
be present in PostgreSQL.

Bootstrap must obtain the available Historical coverage through
the Pipeline.

The Pipeline remains responsible for:

- Archive discovery.
- Existing archive reuse.
- Missing archive acquisition.
- Local archive verification.
- Historical publication preparation.
- Reporting unavailable or blocked Historical inputs.

Bootstrap must not independently recreate exchange archive
availability logic.

The combined Bootstrap coverage is established later through
reconciliation with PostgreSQL recordings.

Unavailable archives must remain distinguishable from intervals
in which no market events occurred.

---

## 11. Existing Publication Reuse

The Pipeline already supports reuse of verified completed work.

Bootstrap must benefit from this existing functionality.

For example:

```text
Bootstrap request
        │
        ▼
Pipeline
        │
        ├── Compatible existing publications
        │       └── Reuse
        │
        └── Missing required publications
                └── Execute required work
```

Bootstrap must not independently build another:

- Historical dataset registry.
- Publication discovery system.
- Work-equivalence mechanism.
- Historical execution cache.
- Registration system.

The Pipeline determines whether existing work satisfies the
requested financial workload.

Bootstrap consumes the verified result.

---

## 12. Historical and PostgreSQL Integration Boundary

Bootstrap must reconcile Historical canonical data with
recent PostgreSQL recordings.

Conceptually:

```text
Forge Pipeline                 Bootstrap
      │                            │
      ▼                            ▼
Historical canonical data    PostgreSQL export
      │                            │
      └─────────────┬──────────────┘
                    ▼
           Source reconciliation
                    │
                    ▼
         Unified canonical history
                    │
                    ▼
              Forge Pipeline
                    │
                    ▼
         Requested financial output
```

The combined canonical histories should be processed through
the existing Pipeline wherever further financial transformations
are required.

This establishes an important architectural boundary.

Bootstrap prepares compatible financial inputs.

The Pipeline performs the requested financial processing.

### 12.1 Reconciliation Before Processing

Do not independently process Historical and recorded intervals
and concatenate their outputs without establishing financial
compatibility.

For example, the following is not generally correct:

```text
Historical data → Convert ────────┐
                                  ├── Concatenate
Recorded data   → Convert ────────┘
```

Independent conversion runs may use different reference
observations or initialization state.

The preferred general architecture is:

```text
Historical data ────┐
                    ├── Reconcile → Pipeline → Convert
Recorded data ──────┘
```

Compatible independently processed outputs may be reused when
their state and boundary equivalence have been established.

---

## 13. Required Pipeline Execution Boundary

The existing Pipeline currently executes a defined sequence:

```text
Acquire
   ↓
Normalize
   ↓
Merge
   ↓
Convert (optional)
```

Bootstrap requires a mechanism through which reconciled
canonical inputs can participate in the requested Pipeline
workload.

Conceptually:

```text
Pipeline preparation
        ↓
Canonical Historical inputs
        ↓
Bootstrap reconciliation
        ↓
Compatible canonical inputs
        ↓
Pipeline processing
```

The Pipeline must remain responsible for coordinating its
own stages.

Bootstrap must not compensate for a missing Pipeline execution
boundary by directly invoking individual operation executables.

If the current Pipeline cannot express the necessary workflow,
extend the Pipeline itself.

Possible integration directions include:

- A Pipeline-owned preparation boundary.
- A supported reconciled canonical input contract.
- A Pipeline continuation from explicitly validated inputs.
- A Pipeline recipe supporting the required input and output
  boundaries.

The final mechanism must be established during implementation.

Prefer the smallest extension that preserves existing Pipeline
ownership and execution contracts.

Do not introduce a general-purpose workflow engine solely
for Bootstrap.

Do not mutate the inputs of an existing retained Pipeline run
without validating the resulting execution intent.

A Source-only initialization workload should not be forced to
execute unnecessary Merge or Convert stages.

---

## 14. PostgreSQL Export

PostgreSQL export is a direct Bootstrap responsibility.

```text
PostgreSQL
    │
    ▼
Bootstrap exporter
    │
    ▼
Compatible canonical Parquet publication
```

The exporter converts accepted recorded financial observations
into a representation compatible with the required reconciliation
and Pipeline input contracts.

The exporter must preserve applicable:

- Financial identity.
- Trade identity.
- Depth event boundaries.
- Book generations.
- Source generations.
- Recording positions.
- Financial quantities.
- Integrity evidence.
- Reconstruction context.

Recorded observations are already canonical.

Do not perform native exchange normalization again.

The detailed export and reconciliation architecture belongs to:

```text
03-recording-export-and-reconciliation.md
```

---

## 15. Pipeline Invocation

During managed operation, the invocation hierarchy remains:

```text
MarketForge Live
        │
        ▼
marketforge-bootstrap
        │
        ▼
Forge Pipeline
```

Bootstrap should invoke the Pipeline using an explicitly
supported noninteractive interface.

The existing Pipeline CLI provides operations including:

```text
mf pipeline validate
mf pipeline plan
mf pipeline run
mf pipeline status
mf pipeline resume
```

These demonstrate the existing orchestration interface.

They do not establish the final Bootstrap-specific invocation
contract.

### 15.1 Machine-Readable Results

Bootstrap must communicate with the Pipeline using structured
inputs and results.

Do not parse:

- Terminal tables.
- Interactive dashboards.
- Ratatui output.
- Colored summaries.
- Human-readable progress bars.

The current Forge JSON result infrastructure should be reused
where appropriate.

### 15.2 Execution Environment

A managed Bootstrap process must not depend on:

- Interactive shell aliases.
- Shell initialization scripts.
- An attached terminal.
- A desktop environment.
- An interactive TUI.

Resolve the actual Forge executable or supported invocation
interface explicitly.

Do not assume that the user's interactive `mf` alias is available
to a supervised Rust process.

The Pipeline remains responsible for resolving its application
configuration and execution environment.

Ordinary Live operation must remain independent of Python.

Bootstrap preparation may require Forge and its associated
dependencies.

### 15.3 Temporary Recipes

Bootstrap-generated Pipeline recipes should be owned by the
applicable preparation session.

Do not permanently modify existing user-managed recipes merely
to initialize a Live component.

The exact recipe submission mechanism must follow the Pipeline
interface available during implementation.

---

## 16. Pipeline Result Acceptance

A successful subprocess exit does not independently establish
successful Historical preparation.

Bootstrap must inspect the structured Pipeline result.

Verify applicable:

- Execution identity.
- Required completion state.
- Required financial output availability.
- Verified publication references.
- Required processing configuration.
- Applicable coverage evidence.
- Initialization context.
- Reported blockers or limitations.

The Pipeline remains responsible for verifying its own operation
outputs and publication integrity.

Bootstrap verifies that the returned result satisfies the
initialization request.

Do not independently repeat the complete Pipeline publication
verification process without a demonstrated requirement.

Distinguish:

```text
Pipeline execution completed
```

from:

```text
Required Bootstrap history is financially complete
```

The final Bootstrap coverage decision also depends on recorded
data and reconciliation evidence.

---

## 17. Progress and Cancellation

Bootstrap should communicate preparation progress to Live.

The Pipeline remains responsible for reporting its own execution
progress.

Bootstrap should relay relevant structured observations without
reimplementing operation-specific progress mechanisms.

Do not require Bootstrap to understand every internal Pipeline
processing stage.

Conceptually:

```text
Live
  │
  ▼
Bootstrap progress
  │
  ├── Pipeline progress
  ├── PostgreSQL export progress
  ├── Reconciliation progress
  └── Publication status
```

When Live cancels a Bootstrap preparation:

```text
Live
  ↓
Bootstrap cancellation
  ↓
Pipeline cancellation
  ↓
Owned Historical subprocess cleanup
```

Reuse existing interruption and retained execution mechanisms.

Verified Historical publications must not be deleted merely
because the requesting Bootstrap session was cancelled.

Preserve reusable committed work.

The complete process ownership contract belongs to:

```text
05-bootstrap-coordination.md
```

---

## 18. Future Pipeline Extensibility

The initial Bootstrap implementation must not depend on
unimplemented financial processing operations.

However, future Pipeline growth should require minimal changes
to Bootstrap.

Conceptually:

```text
Current Pipeline
├── Acquisition
├── Normalization
├── Merge
└── Convert
```

Future extension:

```text
Future Pipeline
├── Acquisition
├── Normalization
├── Merge
├── Convert
├── Spectra
├── Feature Engineering
└── Additional operations
```

Bootstrap should continue interacting with the Pipeline through
its supported recipe and execution contracts.

It should not need to understand the mathematical implementation
of newly introduced financial operations.

### 18.1 Adding New Operations

The intended extension path is:

```text
Implement new financial operation
             ↓
Integrate operation into Pipeline
             ↓
Establish compatible Live operation
             ↓
Declare applicable initialization requirements
             ↓
Available for compatible Bootstrap workloads
```

Adding a new operation may require extending the authoritative
Pipeline recipe or initialization contract.

It must not require duplicating the operation within Bootstrap.

### 18.2 Avoid Premature Abstractions

Do not implement a speculative universal plugin framework.

Do not introduce placeholder Spectra configurations.

Do not introduce unused feature-engineering or ML interfaces.

Do not add operation-specific Bootstrap configuration for
functionality that does not yet exist.

Extensibility should originate from clear architectural boundaries
and reuse of the Pipeline, rather than from prematurely implementing
every possible future integration.

---

## 19. Future Computational State

Future Historical processing operations may support exporting
computational initialization state.

For example:

```text
Historical Spectra
        │
        ├── Calculated financial outputs
        │
        └── Compatible computational state
```

A corresponding Live operation may restore that state and
continue processing subsequent observations.

This is particularly valuable when Historical batch execution
is substantially more efficient than incremental Live execution.

Bootstrap should eventually be capable of transporting compatible
initialization artifacts without interpreting their internal
financial implementation.

The financial operation remains responsible for:

- State representation.
- State compatibility.
- Algorithm version compatibility.
- State validation.
- State restoration.

The Pipeline remains responsible for executing the Historical
operation and producing its applicable artifacts.

Bootstrap coordinates their availability.

Live coordinates their application and subsequent execution.

Computational-state export for future Spectra and feature
engineering is not a requirement of the initial Bootstrap
implementation.

The general processing-state and continuation architecture
belongs to:

```text
06-processing-state-and-dependencies.md
```

---

## 20. Preparation Output

Bootstrap preparation produces a verified initialization result.

Depending on the requested workload, it may include:

- Canonical Source history.
- Reconciled Historical and recorded observations.
- Merged financial history.
- Converted financial history.
- Required reconstruction context.
- Financial coverage evidence.
- Preparation boundaries.
- Verified publication references.

Future workloads may additionally include operation-specific
financial outputs and compatible initialization state.

Reuse established MarketForge publication formats wherever
appropriate.

Do not introduce another representation for existing financial
outputs without a demonstrated compatibility requirement.

The committed result must identify the financial observations
and preparation boundary it actually represents.

Additional observations arriving after that boundary belong to
the Live-managed catch-up process.

---

## 21. Long-Running Preparation

Historical preparation may require a substantial amount of time.

```text
Pipeline preparation
[──────────────────────────────────]

Live recording
[──────────────────────────────────────────────────────►]

Temporary segments
[──────────────────────────────────────────────────────►]
```

Bootstrap must not repeatedly execute the entire Pipeline merely
because additional Live observations have arrived.

The initial Pipeline workload establishes a finite preparation
boundary.

Subsequent observations are handled through:

- PostgreSQL recording ranges.
- Temporary committed segments.
- Compatible incremental processing.
- Live-managed catch-up.
- Final coordinated handoff.

The initial historical computation should normally execute once.

New observations must not cause the complete Historical workload
to restart unnecessarily.

---

## 22. Verification Requirements

When implementing this integration, establish that:

1. Bootstrap constructs a valid minimal Pipeline recipe.
2. Live supplies the necessary financial initialization requirements.
3. Bootstrap communicates exclusively with the Pipeline for
   Historical preparation and processing.
4. Existing Pipeline configuration remains authoritative.
5. Bootstrap does not duplicate Forge configuration resolution.
6. Existing Historical publication reuse remains functional.
7. Historical acquisition uses the existing Pipeline.
8. Historical normalization uses the existing Pipeline.
9. PostgreSQL exports preserve the required financial representation.
10. Reconciled canonical inputs can participate in the required
    Pipeline workload.
11. Unnecessary financial operations are not executed.
12. Compatible financial processing remains delegated to the Pipeline.
13. Structured Pipeline results are accepted correctly.
14. Failed or incomplete preparation is reported accurately.
15. Preparation progress remains observable through Live.
16. Cancellation releases all applicable owned subprocesses.
17. Existing verified publications remain reusable.
18. Ordinary Live execution remains independent of Python.
19. Initial Bootstrap functionality does not depend on future
    financial processing operations.
20. Architectural boundaries permit later Pipeline extensions.

Use actual recorded financial data for integrated verification.

Do not treat source inspection as executed verification.

---

## 23. Scope Restrictions

Bootstrap must not directly implement or orchestrate:

- Historical acquisition operations.
- Native exchange normalization.
- Merge execution.
- Currency conversion execution.
- Spectra execution.
- Feature-engineering execution.
- ML execution.
- Financial catalogue management.
- Historical dataset registration.
- Historical processing configuration resolution.
- Operation-specific resource management.

These responsibilities belong to the existing Pipeline and
its underlying financial processing infrastructure.

Do not introduce a second Historical orchestration system.

Do not introduce future financial processing functionality
as part of Bootstrap development.

Do not duplicate the entire universe of Forge configuration
inside Bootstrap.

---

## 24. Deferred Implementation Decisions

Resolve the following when Bootstrap development begins:

- Minimal Bootstrap initialization request.
- Compatible Pipeline recipe submission.
- Required Pipeline input and output boundaries.
- Reconciled canonical publication acceptance.
- Partial Historical coverage reporting.
- Structured preparation result handling.
- Session-owned recipe lifecycle.
- Pipeline cancellation integration.
- Preparation resource coordination.
- Compatible financial initialization artifacts.

Future operation-specific requirements should be addressed
when the corresponding financial operations are developed.

Do not delay the initial Bootstrap implementation until
Spectra or feature engineering exists.

---

## 25. Final Architectural Principle

Bootstrap must know what financial history is required.

The Pipeline must know how to prepare and process it.

Bootstrap exports PostgreSQL recordings and reconciles financial
history.

The Pipeline resolves configuration and executes Historical
financial operations.

Live manages initialization sessions, catch-up and continuous
execution.

As the Pipeline becomes more capable, Bootstrap should benefit
from its compatible processing capabilities without becoming
another orchestration or financial processing engine.

Keep Bootstrap focused.

Keep configuration ownership within Forge.

Keep Historical execution within the Pipeline.

Keep runtime coordination within Live.

Do not implement future capabilities prematurely.
