# 08 — Bootstrap Communication Protocol

## 1. Status

Status: Architectural reference — deferred implementation.

This document describes the intended communication contract
between MarketForge Live and the standalone Bootstrap executable.

The detailed implementation must be established after the
Live recording infrastructure has been completed and verified.

Communication between Live and its downstream processing
components belongs to Live development and is outside the
implementation scope of the Bootstrap executable.

---

## 2. Objective

Establish a simple, structured and reliable communication
interface through which MarketForge Live can:

- Start Bootstrap preparation.
- Supply initialization requirements.
- Supply authorized resource constraints.
- Communicate committed segment references.
- Observe preparation progress.
- Request cancellation.
- Receive preparation results.
- Receive financial integrity reports.
- Terminate the Bootstrap process when appropriate.

Bootstrap must not establish an independent public API,
runtime authority or communication network.

---

## 3. Communication Architecture

The intended communication hierarchy is:

```text
Downstream components
         │
         ▼
MarketForge Live
         │
         ▼
marketforge-bootstrap
         │
         ▼
Forge Pipeline
```

Each boundary has a distinct responsibility.

### Live to Bootstrap

Supervised preparation control and result exchange.

### Bootstrap to Pipeline

Historical recipe submission and structured execution results.

### Downstream components to Live

Initialization requests, financial data delivery, readiness
and continuous execution coordination.

Bootstrap must not communicate directly with downstream
components during managed execution.

---

## 4. Communication Transport

For the initial implementation, prefer a simple child-process
communication mechanism.

```text
MarketForge Live
       │
       ├── stdin  ──► Bootstrap commands
       ├── stdout ◄── Bootstrap protocol messages
       └── stderr ◄── Bootstrap diagnostic logs
```

Structured JSON is the proposed initial message representation.

Possible framing mechanisms include:

- Newline-delimited JSON.
- Length-prefixed JSON.
- Existing compatible MarketForge message framing.

Select the simplest mechanism that provides reliable bounded
message delivery.

Do not introduce:

- A dedicated Bootstrap HTTP server.
- A dedicated Bootstrap Unix socket server.
- A separate networking framework.
- A distributed message broker.
- An independent Bootstrap authentication service.

The parent-child process relationship should provide the initial
communication boundary.

---

## 5. Control and Financial Data Separation

The Bootstrap communication channel is a control channel.

It must not be used to transfer large financial datasets.

Financial observations remain stored in:

- Historical Pipeline publications.
- PostgreSQL export publications.
- Reconciled canonical publications.
- Live-generated Parquet segments.
- Compatible initialization artifacts.

Communication messages reference those artifacts.

```text
Control message:
    Segment committed at /path/to/segment.parquet

Financial payload:
    Stored in segment.parquet
```

Do not serialize millions of financial observations into JSON
merely to transfer them between Live and Bootstrap.

Use the existing financial publication formats.

---

## 6. Process Ownership

MarketForge Live owns the Bootstrap process lifecycle.

```text
Live
├── Spawn Bootstrap
├── Submit preparation request
├── Exchange structured messages
├── Observe process status
├── Accept preparation result
└── Reap child process
```

Bootstrap must not detach itself and become an independently
managed background process.

During managed execution, Bootstrap must remain associated with
the requesting Live session.

Any Forge Pipeline subprocesses started by Bootstrap must remain
within the applicable supervised execution scope.

The detailed process supervision, cancellation deadlines and
termination mechanisms belong to Live development.

---

## 7. Message Envelope

Every structured communication message should contain sufficient
information to identify its purpose and execution scope.

An illustrative envelope:

```json
{
  "protocol_version": 1,
  "type": "prepare",
  "session_id": "bootstrap-001",
  "request_id": "request-001",
  "payload": {}
}
```

Applicable envelope fields may include:

- Protocol version.
- Message type.
- Session identity.
- Request identity.
- Preparation attempt identity.
- Message sequence or correlation information.
- Structured payload.

The exact schema remains deferred.

Do not confuse communication message identities with financial
recording or publication positions.

A communication sequence is not a financial event sequence.

---

## 8. Communication Operations

The initial communication contract should remain small.

### Commands from Live

| Command | Purpose |
|---|---|
| prepare | Begin finite historical preparation |
| segment_committed | Announce a newly available committed segment |
| inventory_update | Supply or refresh available segment references |
| status | Request current preparation status |
| cancel | Request cancellation |
| shutdown | Request orderly termination |

An explicit preparation boundary command may also be required
to establish the finite segment population included in the result.

### Responses from Bootstrap

| Response | Purpose |
|---|---|
| accepted | Preparation request accepted |
| progress | Current preparation observations |
| status | Current execution state |
| inventory_acknowledged | Segment inventory information accepted |
| result | Structured preparation outcome |
| error | Protocol or request failure |

These message names are illustrative.

Do not introduce unnecessary communication operations before
their actual requirements are established.

---

## 9. Protocol Initialization

Before beginning managed preparation, Live and Bootstrap must
establish compatible communication expectations.

Relevant compatibility information may include:

- Supported protocol version.
- Bootstrap executable version.
- Supported preparation capabilities.
- Supported publication representations.

An incompatible protocol must produce an explicit error.

Do not silently interpret an unsupported message schema.

The initial implementation does not require sophisticated
distributed protocol negotiation.

A simple versioned compatibility contract should be sufficient.

---

## 10. Preparation Request

Live supplies Bootstrap with the resolved initialization
requirements.

Bootstrap must not independently resolve the entire Live
processing graph or inspect unrelated runtime configuration.

An illustrative preparation request:

```json
{
  "protocol_version": 1,
  "type": "prepare",
  "session_id": "bootstrap-001",
  "payload": {
    "requirements": {
      "streams": [
        {
          "exchange": "binance",
          "instrument_type": "perpetual",
          "market_category": "linear",
          "symbol": "BTCUSDT",
          "channels": ["trades", "depth"]
        }
      ],
      "interval": {
        "start": "2026-11-18T00:00:00Z",
        "end": "2026-11-25T00:00:00Z"
      },
      "output": {
        "operation": "convert",
        "target_quote": "USDT"
      }
    },
    "integrity_policy": {
      "mode": "report_only"
    },
    "workspace": "/absolute/path/to/session-workspace"
  }
}
```

This example is illustrative and intentionally incomplete.

The final request must follow the existing Live financial
definitions and Pipeline recipe contract.

Bootstrap receives the information necessary to construct
the required Pipeline recipe.

It must not receive a duplicate representation of every
Forge configuration file.

---

## 11. Resource Constraints

MarketForge Live remains the resource allocation authority.

Before starting managed Bootstrap execution, Live determines
the applicable workload budget.

Relevant constraints may include:

- CPU capacity.
- Worker allocation.
- Memory budget.
- Temporary disk budget.
- PostgreSQL connection allowance.
- Execution deadline.
- Applicable Pipeline resource overrides.

Live supplies the authorized constraints to Bootstrap.

Conceptually:

```json
{
  "resource_budget": {
    "allocation_id": "allocation-001",
    "cpu_capacity": 2,
    "memory_limit_bytes": 4294967296,
    "temporary_disk_limit_bytes": 21474836480
  }
}
```

The values and schema above are illustrative.

Bootstrap must respect its granted budget.

The Pipeline remains responsible for applying the authorized
operation-specific execution overrides.

Bootstrap must not independently:

- Assess server-wide resource availability.
- Allocate CPU capacity to unrelated workloads.
- Resize Live workers.
- Establish workload priorities.
- Modify persistent global Pipeline configuration.

Resource enforcement belongs to Live and the applicable
operating-system mechanisms.

A communicated resource budget is not independently proof
that the corresponding operating-system limits are enforced.

---

## 12. Pipeline Communication

Bootstrap communicates with the existing Historical Pipeline
through its supported noninteractive interface.

```text
Bootstrap
    │
    ├── Minimal Pipeline recipe
    ├── Authorized execution constraints
    ├── Required canonical input references
    │
    ▼
Forge Pipeline
    │
    ├── Structured progress
    ├── Execution result
    └── Verified publication references
```

The Pipeline remains authoritative for its internal execution.

Bootstrap must not independently orchestrate:

- Acquisition.
- Normalization.
- Merge.
- Convert.
- Future Spectra operations.
- Future feature-engineering operations.

Do not parse interactive terminal output.

Reuse the Pipeline's machine-readable interfaces and
retained execution reports.

When additional financial operations become available,
their execution must remain behind the Pipeline boundary.

---

## 13. Segment Notifications

During preparation, Live may continuously produce temporary
Parquet segments.

Live notifies Bootstrap when a segment has been committed.

An illustrative notification:

```json
{
  "protocol_version": 1,
  "type": "segment_committed",
  "session_id": "bootstrap-001",
  "payload": {
    "capture_id": "capture-001",
    "inventory_revision": 42,
    "segment_id": 42,
    "stream_id": "binance_btc_trades",
    "runtime_generation": 7,
    "path": "/absolute/path/to/segment-000042.parquet",
    "positions": {
      "domain": "recording",
      "epoch": 3,
      "first_offset": 100001,
      "last_offset": 150000
    },
    "event_count": 50000
  }
}
```

The final position representation must follow the actual
recording and publication contracts.

Bootstrap receives references to committed segments.

It does not receive the complete financial payload through
the control channel.

Live retains ownership of the referenced files.

Bootstrap must not independently rename, move or delete them.

---

## 14. Concurrent Communication

Bootstrap may spend a substantial amount of time executing
the Historical Pipeline.

It must remain capable of receiving control messages while
that work is progressing.

Conceptually:

```text
Bootstrap process
├── Preparation execution
│   └── Historical Pipeline
└── Control communication
    ├── Receive segment references
    ├── Report progress
    └── Receive cancellation
```

A long-running Pipeline invocation must not prevent Bootstrap
from receiving a cancellation request.

Likewise, temporary segment notifications must not require the
Historical Pipeline to stop and restart.

Keep communication and preparation execution sufficiently
independent.

Do not introduce unbounded background tasks or message queues.

---

## 15. Notification and Inventory Reliability

A segment notification is an availability observation.

The authoritative committed segment inventory remains owned
by Live.

Communication must tolerate:

- Duplicate notifications.
- Delayed notifications.
- Missed notifications.
- Multiple notifications for the same inventory revision.
- Notifications arriving during expensive preparation work.

Bootstrap must not incorporate the same financial segment
multiple times merely because its notification was repeated.

Where necessary, Live should supply a current inventory
reference or a bounded inventory update.

Bootstrap may acknowledge the inventory revision it has
observed.

Do not require an unlimited queue containing every segment
notification produced during a long-running preparation.

The detailed segment inventory contract belongs to:

```text
04-segmented-stream-buffer.md
```

---

## 16. Preparation Progress

Bootstrap reports structured preparation progress to Live.

An illustrative progress message:

```json
{
  "protocol_version": 1,
  "type": "progress",
  "session_id": "bootstrap-001",
  "payload": {
    "stage": "postgres_export",
    "status": "running",
    "observations": {
      "exported_events": 12500000,
      "written_bytes": 850000000
    }
  }
}
```

Relevant progress observations may include:

- Pipeline execution state.
- Historical publication availability.
- PostgreSQL export progress.
- Reconciliation progress.
- Detected financial limitations.
- Observed segment inventory revision.
- Publication commitment.
- Applicable resource observations.

Bootstrap should relay Pipeline progress without requiring
operation-specific knowledge of every financial processor.

Do not fabricate progress percentages when the total workload
cannot be established.

Progress notifications are observational.

They are not authoritative preparation completion evidence.

---

## 17. Financial Integrity Notifications

Bootstrap may detect financial limitations before preparation
has completed.

Examples include:

- Missing Historical coverage.
- Missing recording ranges.
- Conflicting trade observations.
- Missing depth initialization context.
- Incompatible financial representations.
- Segment position discontinuities.

Relevant observations should become available to Live.

For example:

```json
{
  "protocol_version": 1,
  "type": "integrity_observation",
  "session_id": "bootstrap-001",
  "payload": {
    "stream_id": "bybit_btc_depth",
    "kind": "coverage_gap",
    "severity": "warning",
    "details": {
      "missing_event_count": null
    }
  }
}
```

Unknown values must remain unknown.

Do not report an unknown missing event count as zero.

Bootstrap applies the configured preparation integrity policy
described in:

```text
03-recording-export-and-reconciliation.md
```

Under an applicable permissive policy, preparation may continue
using valid available financial observations.

If a configured stop condition is reached, Bootstrap must
communicate the reason and return its available structured
preparation result.

Live remains the final initialization acceptance authority.

---

## 18. Finite Preparation Boundary

Live continuously produces new financial observations.

Bootstrap must not remain active indefinitely waiting to
incorporate every newly committed segment.

Establish a finite preparation boundary.

Conceptually:

```text
Live segment inventory

001  002  003  004  005  006  007  008
                   │
                   └── Preparation boundary

Included:
    001–004

Subsequent Live-managed catch-up:
    005–008 and later observations
```

The finite selection must be coordinated between Live and
Bootstrap.

Once established, new segments must not silently extend the
required preparation workload.

Bootstrap reports the actual incorporated inventory and
financial positions.

Live retains responsibility for subsequent observations.

The Bootstrap process is not required to wait until the
consumer has caught up with real time.

---

## 19. Structured Preparation Result

The final Bootstrap result must be machine-readable.

It must identify actual committed artifacts and the financial
population represented by them.

An illustrative result:

```json
{
  "protocol_version": 1,
  "type": "bootstrap_result",
  "session_id": "bootstrap-001",
  "payload": {
    "execution": {
      "status": "completed",
      "duration_ms": 3600000
    },
    "integrity": {
      "status": "incomplete",
      "policy": "report_only",
      "gaps_detected": 1,
      "conflicts_detected": 0
    },
    "artifacts": {
      "manifest": "/absolute/path/to/manifest.json",
      "coverage": "/absolute/path/to/coverage.json",
      "reconciliation": "/absolute/path/to/reconciliation.json",
      "initialization_state": null
    },
    "preparation_boundary": {
      "inventory_revision": 42,
      "streams": [
        {
          "stream_id": "binance_btc_trades",
          "last_incorporated_segment": 42,
          "recording_position": {
            "epoch": 3,
            "offset": 150000
          }
        }
      ]
    },
    "continuation": {
      "requires_catchup": true,
      "status": "pending"
    }
  }
}
```

This is an illustrative schema, not a finalized protocol.

Actual results must identify the complete applicable population
and all required stream boundaries.

Large inventories and detailed financial evidence should remain
in referenced manifests and reports.

Do not embed every financial event or file-level observation
inside the final communication message.

---

## 20. Result Semantics

Distinguish three independent conclusions.

| Conclusion | Meaning |
|---|---|
| Execution outcome | Whether Bootstrap performed its assigned work |
| Financial integrity | Quality and completeness of the prepared history |
| Continuation status | Whether further Live initialization or catch-up is required |

For example:

```text
Execution: completed
Integrity: incomplete
Continuation: pending
```

This may be a valid preparation result under a permissive
integrity policy.

A completed preparation is not necessarily financially complete.

An incomplete financial history does not necessarily mean that
Bootstrap failed to execute its assignment.

Live determines whether the result satisfies the requesting
component's initialization requirements.

Bootstrap must not independently declare a downstream
component ready for continuous execution.

---

## 21. Failure Results

Bootstrap should return structured failure information whenever
controlled execution permits.

Applicable execution outcomes may include:

```text
completed
stopped_by_policy
failed
cancelled
```

Failure reports should identify:

- Responsible preparation stage.
- Failure classification.
- Relevant financial observations.
- Applicable resource limitation.
- Valid committed artifacts already available.
- Incomplete or unavailable required outputs.

Do not advertise unfinished temporary files as committed
financial publications.

Where Bootstrap terminates unexpectedly before returning a
structured result, Live must detect the abnormal process exit.

A missing result is not a successful preparation.

---

## 22. Result Persistence

The final preparation report should be retained as a committed
session-owned artifact.

Conceptually:

```text
Bootstrap workspace
├── preparation-result.json
├── manifest.json
├── coverage.json
├── reconciliation.json
└── Applicable publication files
```

Bootstrap may communicate a compact result containing the
actual report and artifact references.

The retained result allows Live to inspect the preparation
outcome independently of transient communication messages.

The result must describe a finite committed preparation.

Do not continuously modify the committed result as additional
Live segments become available.

Subsequent catch-up belongs to the Live session.

The exact persistence and atomic commitment mechanisms should
reuse existing MarketForge publication conventions.

---

## 23. Cancellation

Live may request cancellation at any applicable preparation
stage.

An illustrative command:

```json
{
  "protocol_version": 1,
  "type": "cancel",
  "session_id": "bootstrap-001",
  "payload": {
    "reason": "operator_requested"
  }
}
```

Bootstrap must propagate cancellation to applicable owned work.

```text
Live cancellation
        │
        ▼
Bootstrap
        │
        ▼
Forge Pipeline
        │
        ▼
Owned Historical execution
```

Cancellation must preserve valid committed Historical
publications where applicable.

Release session-owned temporary resources according to their
ownership contract.

Live remains responsible for supervising cancellation and
terminating processes that do not respond within the applicable
deadline.

Do not assume that issuing a cancellation message proves that
all subprocesses have terminated.

---

## 24. Process Completion

Bootstrap preparation and the complete initialization session
have different lifetimes.

```text
Bootstrap process
[ Preparation ][ Result ] EXIT

Live Bootstrap session
[ Preparation ][ Consumption ][ Catch-up ][ Handoff ]
```

After returning its committed preparation result, Bootstrap may
terminate.

It does not need to remain active while downstream components
consume historical data or catch up with current observations.

Live owns:

- Result acceptance.
- Continued segmentation.
- Consumer progress.
- Resource reservation release.
- Final handoff.
- Session cleanup.

A preparation result must remain accessible for its authorized
lifetime after the Bootstrap process terminates.

---

## 25. Communication Bounds

The communication interface must remain bounded.

Account for:

- Maximum message size.
- Pending command count.
- Pending progress observations.
- Retained segment notifications.
- Error message size.
- Diagnostic log volume.
- Communication deadlines.

Do not allow frequent progress observations to prevent essential
control messages or terminal results from being delivered.

Progress messages may be coalesced where appropriate.

Committed segment availability must remain recoverable from the
authoritative inventory.

Cancellation and terminal outcomes must not be silently lost
because an ordinary progress queue is full.

Live must drain the applicable child-process communication
channels sufficiently to prevent unintended pipe blockage.

---

## 26. Artifact Reference Validation

Structured messages may contain filesystem paths.

Live and Bootstrap must validate artifact references against
their authorized execution scope.

Verify applicable:

- Artifact ownership.
- Actual committed file availability.
- Authorized workspace.
- Publication identity.
- Applicable integrity evidence.
- Segment inventory membership.

Do not allow arbitrary paths supplied through a communication
message to grant access to unrelated files.

Do not execute received paths as shell commands.

Do not include database passwords, authentication secrets or
unnecessary environment information in progress messages,
reports or diagnostics.

The protocol assumes an authorized local process relationship.

Remote or untrusted Bootstrap execution is outside the initial
architecture.

---

## 27. Diagnostic Output

Preserve a clear distinction between structured communication
and human-readable diagnostics.

For a stdin/stdout-based protocol:

```text
stdin
    Structured Live commands

stdout
    Structured Bootstrap messages

stderr
    Human-readable diagnostics and logs
```

Do not allow ordinary progress bars or child-process terminal
output to corrupt the Bootstrap protocol stream.

Forge Pipeline execution output must be captured or routed
appropriately.

Bootstrap should remain independently executable for development
and debugging.

Its independent execution mode may expose appropriate
human-readable output without changing the managed communication
contract.

---

## 28. Future Extensibility

Future Historical Pipeline operations should not require
operation-specific Bootstrap communication protocols.

For example:

```text
Current operations:
    Normalize
    Merge
    Convert

Future operations:
    Spectra
    Feature engineering
    Additional financial processing
```

The communication contract should primarily describe:

- Preparation requirements.
- Pipeline execution.
- Progress.
- Financial artifacts.
- Integrity conclusions.
- Preparation boundaries.

Where a future operation produces a compatible computational
initialization state, Bootstrap should be able to reference
that artifact without interpreting its internal mathematics.

Do not introduce unused Spectra, feature-engineering or
machine-learning message types during initial Bootstrap
development.

Extend the communication contract only when actual
capabilities require it.

---

## 29. Deferred Live Responsibilities

The following mechanisms belong to Live development:

- Public Bootstrap request admission.
- Global resource management.
- Child-process supervision.
- Downstream component communication.
- Consumer acknowledgment protocol.
- Session readiness.
- Incremental catch-up.
- Component dependency coordination.
- Final continuous handoff.
- Segment retention and cleanup.
- Ratatui administration.

The standalone Bootstrap executable must not implement these
runtime responsibilities.

It communicates with Live through its supported preparation
control interface.

---

## 30. Verification Requirements

When implementing Bootstrap communication, verify:

- Compatible protocol initialization.
- Structured preparation request acceptance.
- Unsupported protocol rejection.
- Invalid message rejection.
- Bounded message framing.
- Concurrent preparation and command reception.
- Structured Pipeline progress reporting.
- Committed segment reference reception.
- Duplicate notification handling.
- Inventory reconciliation.
- Finite preparation boundary establishment.
- Structured successful results.
- Structured incomplete integrity results.
- Structured policy-stop results.
- Structured cancellation results.
- Unexpected process termination handling.
- Actual committed artifact references.
- Authorized resource constraint propagation.
- Separation of protocol output and diagnostic logs.
- Correct child-process termination.

Verify that communication remains functional during a
long-running Historical Pipeline execution.

Do not introduce future financial processing operations
solely to test communication extensibility.

---

## 31. Deferred Implementation Decisions

Resolve the following when Bootstrap development begins:

- Exact JSON message framing.
- Protocol envelope schema.
- Version compatibility mechanism.
- Message correlation requirements.
- Preparation attempt identity.
- Pipeline invocation interface.
- Segment inventory update mechanism.
- Preparation boundary negotiation.
- Progress coalescing.
- Structured result schema.
- Cancellation behavior.
- Process exit conventions.
- Communication resource limits.
- Artifact reference validation.
- Retained preparation report format.

These decisions must follow the actual Live, recording and
Pipeline contracts available at implementation time.

Prefer the simplest correct communication mechanism.

---

## 32. Final Architectural Principle

MarketForge Live owns Bootstrap execution.

Bootstrap receives initialization requirements and authorized
execution constraints.

Bootstrap invokes the existing Pipeline.

Live produces and owns temporary financial segments.

Bootstrap receives committed artifact references.

Bootstrap reports preparation progress, financial limitations
and actual committed results.

Live determines initialization acceptance and coordinates
continuous execution.

Downstream components communicate exclusively with Live.

Do not create an independent Bootstrap runtime authority.

Do not transfer large financial datasets through the control
channel.

Do not duplicate financial processing or orchestration.

Keep the communication contract simple, structured,
bounded and extensible.
