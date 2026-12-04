# 07 — Live Handoff

## 1. Status

Status: Architectural reference — deferred implementation.

This document establishes the interface between completed Bootstrap
preparation and subsequent continuous Live execution.

The actual handoff mechanism belongs to MarketForge Live.

Detailed runtime implementation must be designed during the
corresponding Live development milestone.

---

## 2. Objective

Establish a coherent transition from prepared historical financial
data into continuous Live consumption.

The transition may involve:

- Historical Pipeline publications.
- PostgreSQL export publications.
- Reconciled financial publications.
- Temporary Live-generated Parquet segments.
- Compatible computational initialization artifacts.
- Buffered continuous Live observations.

These artifacts must form a coherent logical initialization history.

The transition must not introduce unexplained missing observations,
duplicate processing or incompatible financial state.

---

## 3. Responsibility Boundaries

| Responsibility | Authority |
|---|---|
| Historical preparation | Pipeline |
| PostgreSQL export | Bootstrap |
| Initial financial reconciliation | Bootstrap |
| Preparation integrity reporting | Bootstrap |
| Artifact reference organization | Bootstrap |
| Preparation boundary reporting | Bootstrap |
| Resource management | Live |
| Temporary segment production | Live |
| Segment retention | Live |
| Consumer initialization | Owning component |
| Incremental catch-up | Live |
| Final handoff | Live |
| Continuous execution | Live |

Bootstrap does not establish continuous publication authority.

It prepares and reports the available initialization history.

Live coordinates its subsequent consumption.

---

## 4. Complete Transition

```text
Historical Pipeline
         │
         ▼
Historical publications
         │
         ├──── PostgreSQL export
         │
         ▼
Initial reconciliation
         │
         ├──── Compatible committed Live segments
         │
         ▼
Bootstrap preparation result
         │
         ▼
MarketForge Live
         │
         ▼
Consumer initialization
         │
         ▼
Remaining segment consumption
         │
         ▼
Final handoff boundary
         │
         ▼
Continuous Live consumption
```

The standalone Bootstrap executable may terminate after
communicating its completed preparation result.

Live retains ownership of the remaining initialization session.

---

## 5. Finite Preparation Boundary

Bootstrap must establish a finite preparation boundary.

New financial observations continue arriving throughout preparation.

Bootstrap must not wait indefinitely for every newly produced
Live segment to become incorporated.

For example:

```text
Initial Historical publication
PostgreSQL export
Live segment 001
Live segment 002
Live segment 003
         │
         └── Preparation boundary

Live segment 004
Live segment 005
Live segment 006
         │
         └── Remaining catch-up
```

Bootstrap reports the exact financial population represented
by its preparation result.

Live retains responsibility for observations beyond that boundary.

---

## 6. Bootstrap Result

Bootstrap must provide a structured preparation result to Live.

The result must identify:

- Bootstrap session identity.
- Preparation execution outcome.
- Financial integrity outcome.
- Applicable financial configuration.
- Actual committed publication references.
- Incorporated segment references.
- Required initialization context.
- Available computational state.
- Preparation boundaries.
- Detected financial limitations.
- Remaining continuation requirements.

An illustrative result is:

```json
{
  "schema_version": 1,
  "type": "bootstrap_result",
  "session_id": "bootstrap-001",
  "execution": {
    "status": "completed"
  },
  "integrity": {
    "status": "verified",
    "policy": "report_only"
  },
  "artifacts": {
    "manifest": "/absolute/path/to/manifest.json",
    "coverage_report": "/absolute/path/to/coverage.json",
    "reconciliation_report": "/absolute/path/to/reconciliation.json"
  },
  "preparation_boundary": {
    "streams": [
      {
        "stream_id": "binance_btc_trades",
        "recording_epoch": 3,
        "last_recording_offset": 150000,
        "last_incorporated_segment": 42
      }
    ]
  },
  "handoff": {
    "status": "pending",
    "requires_catchup": true
  }
}
```

The schema is illustrative.

The actual result must reference existing committed artifacts
and use the verified recording and publication position contracts.

Do not include invented paths, positions or integrity conclusions.

---

## 7. Artifact Organization

Bootstrap should return an ordered logical inventory of compatible
initialization artifacts.

Conceptually:

```text
Initialization inventory
├── Historical publication reference
├── PostgreSQL export reference
├── Reconciled publication reference
├── Live segment 001 reference
├── Live segment 002 reference
├── Optional initialization state
└── Financial integrity evidence
```

Physical concatenation is not required when the appropriate
reader can consume the referenced artifacts coherently.

Bootstrap must not independently move, rename or delete
Live-owned segments.

Live must retain referenced artifacts for the authorized
lifetime of the initialization session.

---

## 8. Position Correspondence

The handoff must rely on authoritative financial and delivery
positions rather than timestamp proximity alone.

Relevant identities may include:

- Recording stream identity.
- Recording epoch.
- Recording offset.
- Runtime generation.
- Router publication sequence.
- Record ordinal.
- Segment identity.
- Consumer-applied position.

These identifiers have different scopes.

Do not assume that equal numerical values establish
equivalent financial positions.

The actual recording-to-publication correspondence must be
established by the completed Live recording infrastructure.

Bootstrap reports the positions represented by its result.

Live establishes their relationship with subsequent delivery.

---

## 9. Multiple Input Boundaries

A downstream component may depend on multiple financial streams.

For example:

```text
Binance BTC trades
Bybit BTC trades
Binance BTC depth
Bybit BTC depth
Conversion reference trades
```

Each required input may have an independent preparation boundary.

Conceptually:

```text
Binance trades:   position A
Bybit trades:     position B
Binance depth:    position C
Bybit depth:      position D
Reference trades: position E
```

The preparation result must preserve the applicable boundary
for every required input.

Do not invent a universal recording position when the actual
position domains are independently scoped.

The final handoff must account for all required input boundaries.

---

## 10. Derived Stream Continuation

A Source recording boundary does not automatically establish
a Derived output boundary.

For example:

```text
Source A ─────┐
              ├── Merge ─── Convert
Source B ─────┘
```

Merge may retain pending observations.

Convert may retain market observations while awaiting
eligible reference prices.

Consequently, the latest accepted Source positions may not
correspond directly to the latest published Derived output.

A Historical processed publication may only be followed
directly by Live Derived segments when their financial
correspondence has been established.

Relevant compatibility requirements include:

- Financial representation.
- Processing configuration.
- Input membership.
- Ordering contract.
- Computational state.
- Original provenance.
- Output frontier.

Where direct compatibility cannot be established, use an
appropriate processing continuation mechanism.

Do not silently concatenate incompatible Derived histories.

The corresponding financial operation and Live own the
continuation mechanism.

Bootstrap must not implement another processing engine.

---

## 11. Incremental Catch-Up

Live continues producing temporary segments while downstream
components consume their initialization history.

Conceptually:

```text
Initial Bootstrap publication
             ↓
Temporary segment 001
             ↓
Temporary segment 002
             ↓
Temporary segment 003
             ↓
Remaining committed segments
             ↓
Final buffered observations
             ↓
Continuous Live
```

The complete Historical Pipeline should not be repeatedly
executed merely because additional observations have arrived.

Reuse previously accepted financial observations and their
existing integrity evidence.

The catch-up process primarily requires:

- Position continuity.
- Correct artifact ordering.
- Compatible financial representation.
- Valid generation ownership.
- Required processing-state continuity.

Live owns catch-up and convergence monitoring.

Bootstrap does not remain active indefinitely to coordinate it.

---

## 12. Final Handoff Principle

Live must establish an explicit boundary between recorded
catch-up and continuous delivery.

Conceptually:

```text
Committed segments
[─────────────────────────────]
                              │
                       Handoff boundary
                              │
Buffered Live observations
                              [───────────]

Continuous delivery
                                          [────────────►]
```

Before releasing temporary segment capture, Live must establish
that subsequent required observations remain available through
an authorized continuous delivery mechanism.

Do not stop segmentation before establishing the replacement
delivery path.

The exact implementation of the handoff barrier belongs
to Live development.

---

## 13. Consumer Acknowledgment

A consumer must acknowledge the actual initialization boundary
it has successfully applied.

Distinguish:

```text
Artifact available
Artifact delivered
Artifact read
Financial observations applied
Computational state initialized
Consumer ready
```

These are different states.

Receiving a Parquet file does not prove that its financial
contents have been successfully processed.

The owning component must establish its computational
readiness.

Live coordinates the applicable acknowledgments and verifies
that they correspond to authorized delivery boundaries.

A generic completion notification alone is insufficient
to establish continuous financial execution.

---

## 14. Integrity Acceptance

Bootstrap reports the actual quality of the prepared history.

Different consumers may tolerate different Historical
coverage limitations.

For example:

```text
Consumer A:
Accepts a known gap in older trade history.

Consumer B:
Requires uninterrupted depth reconstruction.
```

The applicable initialization policy determines whether the
prepared history is acceptable.

Preserve the configurable preparation integrity policies
defined in:

03-recording-export-and-reconciliation.md

Distinguish accepted Historical coverage limitations from
new delivery failures introduced during catch-up.

Accepting an existing Historical gap does not authorize
silently losing newly accepted Live observations.

Live remains responsible for the final initialization
acceptance decision.

---

## 15. Generation Changes

Runtime generations may change during long-running
initialization.

Possible causes include:

- Source failure.
- Explicit restart.
- Financial recovery.
- Derived processor replacement.
- Stream definition changes.

The preparation result must retain the applicable generation
and financial configuration evidence.

Live determines whether subsequent execution remains
compatible with the prepared history.

Do not assume that a generation change always invalidates
the entire Historical dataset.

Conversely, do not assume that observations from different
generations can be joined without revalidation.

Preserve applicable financial discontinuities.

---

## 16. Non-Converging Initialization

Catch-up is not guaranteed to complete.

A downstream component may consume financial observations
more slowly than Live produces them.

The architecture must support explicit:

- Catch-up progress.
- Backlog observations.
- Resource limits.
- Non-convergence detection.
- Cancellation.
- Failure reporting.

Resource allocation and dynamic workload management belong
to Live.

Do not discard required observations merely to establish
apparent convergence.

Bootstrap is not responsible for server-wide resource
scheduling.

---

## 17. Existing Consumer Isolation

A Bootstrap session must not interfere with unrelated
continuous consumers.

```text
                  Existing Live stream
                          │
          ┌───────────────┼───────────────┐
          ▼               ▼               ▼
     Consumer A      Consumer B      Consumer C
        LIVE            LIVE         INITIALIZING
```

Consumer C's Historical initialization must not cause
Consumers A and B to receive previously processed
observations again.

Initialization belongs to an explicitly owned private
consumer session or compatible processing continuation.

Do not inject Historical observations into an existing
public Live stream.

---

## 18. Segment Release

Temporary segments remain owned by Live.

Completing Bootstrap preparation does not authorize
their deletion.

A segment may become eligible for cleanup only when
the applicable:

- Preparation references.
- Consumer references.
- Active readers.
- Catch-up requirements.
- Handoff requirements.
- Retention protections.

have been released.

Live remains responsible for segment cleanup.

Permanent PostgreSQL recording continues independently
of Bootstrap completion.

---

## 19. Failure Reporting

Bootstrap must report preparation failures and limitations
through its structured result contract whenever possible.

Live owns subsequent runtime failures, including:

- Missing required segments.
- Incompatible runtime generations.
- Consumer initialization failure.
- Consumer disconnection.
- Catch-up resource exhaustion.
- Non-convergence.
- Handoff failure.

Do not treat Bootstrap process completion as proof
of successful continuous execution.

A failed handoff must not be represented as a successful
initialization.

Preserve valid committed artifacts where they remain
eligible for reuse.

---

## 20. Completion Boundaries

Distinguish the following independent milestones.

| Milestone | Meaning |
|---|---|
| Preparation completed | Bootstrap produced its finite result |
| Preparation accepted | Live accepted the applicable result |
| History consumed | Required initialization observations were applied |
| State initialized | Component established its required computational state |
| Catch-up completed | Component reached the established transition boundary |
| Handoff completed | Continuous delivery was established |
| Component ready | Component satisfies its own execution requirements |

These milestones must not be conflated.

The Bootstrap executable may terminate before the other
milestones are reached.

Live retains ownership of the remaining session lifecycle.

---

## 21. Deferred Live Implementation

The following detailed mechanisms belong to Live development:

- Bootstrap session management.
- Bootstrap child-process supervision.
- Global resource management.
- Temporary segment production.
- Consumer progress tracking.
- Catch-up convergence monitoring.
- Processing-state restoration.
- Runtime generation coordination.
- Handoff barrier implementation.
- Consumer acknowledgment protocol.
- Continuous delivery transition.
- Retention and cleanup.

Do not implement these responsibilities inside the standalone
Bootstrap executable.

Inspect the actual Live implementation before establishing
their concrete designs.

---

## 22. Verification Principles

Future integrated verification must establish that:

- Preparation boundaries describe the actual committed history.
- Artifact references remain valid during initialization.
- Required observations are not omitted.
- Previously applied observations are not applied twice.
- Financial limitations remain visible.
- Computational state continues correctly.
- Incompatible generation transitions are handled explicitly.
- Multiple independent inputs remain coherent.
- Temporary segments are released only when appropriate.
- Existing continuous consumers remain unaffected.
- Permanent recording remains operational.
- Non-converging sessions fail or terminate explicitly.

Use actual PostgreSQL recordings and controlled concurrent
Live execution for integrated verification.

Do not claim successful handoff solely from matching
timestamp ranges or event counts.

---

## 23. Final Architectural Principle

Bootstrap prepares a finite initialization history.

Bootstrap returns actual committed artifact references,
financial integrity evidence and preparation boundaries.

MarketForge Live owns every subsequent runtime transition.

Downstream components own their computational state.

Temporary segments bridge preparation and consumption delays.

The final handoff must establish a coherent transition
into continuous execution.

Keep Bootstrap independent of runtime scheduling,
resource allocation and downstream lifecycle management.

Do not create competing continuous execution authorities.
