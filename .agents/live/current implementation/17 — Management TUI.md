# 17 — Management TUI

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the existing standalone
MarketForge Live management terminal application.

It examines:

- Executable organization.
- Cargo feature boundaries.
- Terminal lifecycle.
- Application state.
- Screen architecture.
- Stream navigation.
- Financial integrity visualization.
- Source creation.
- Merge creation.
- Convert creation.
- Derived editing.
- Administrative action selection.
- Reviewed change plans.
- Runtime worker controls.
- Configuration editing.
- Temporary demand ownership.
- Asynchronous HTTP integration.
- Notification processing.
- Reconnection behavior.
- Cached observation consistency.
- Administrative operation tracking.
- Terminal safety.
- Resource ownership.
- Existing verification.
- Current implementation limitations.

The findings are based on source inspection.

No fresh compilation, interactive execution,
terminal rendering inspection or integration test
execution was performed.

---

## 2. Architectural Purpose

The management TUI provides an interactive
administrative interface to MarketForge Live.

Its intended responsibility is:

```text
Observe the running financial environment.

Inspect existing financial definitions.

Manage supported runtime behavior.

Execute reviewed administrative changes.

Inspect financial integrity.

Inspect runtime resources.
```

The TUI is not the financial execution owner.

It does not independently implement:

- Exchange connectivity.
- Financial normalization.
- Trade recovery.
- Order-book synchronization.
- Stream lifecycle reconciliation.
- Merge processing.
- Convert processing.
- Financial recording.

These responsibilities remain inside the Live
application.

The management TUI operates the existing runtime
through its administrative interface.

---

## 3. Architectural Position

The current architecture establishes:

```text
Management TUI
      │
      ▼
MarketForgeManagementClient
      │
      ▼
Authenticated management HTTP API
      │
      ▼
ManagementService
      │
      ▼
LiveApplication
      │
      ├── Source supervision
      ├── StreamRouter
      ├── ProcessingService
      ├── Recovery infrastructure
      └── Runtime observation
```

The TUI does not directly access the internal
StreamRouter.

It does not directly construct a processing worker
or mutate the runtime registry.

This is an important architectural property.

The same management authority remains available
to other administrative consumers.

---

## 4. Source Organization

The management TUI implementation resides within:

```text
engine/src/live/management/tui/
├── backend.rs
├── cli.rs
└── mod.rs
```

The standalone executable entrypoints are:

```text
engine/src/bin/marketforge-live-tui.rs

engine/src/bin/marketforge-tui.rs
```

The corresponding independent management client
resides within:

```text
engine/src/live/management/client/mod.rs
```

Existing TUI verification resides within:

```text
engine/tests/live/management/tui.rs
```

An additional HTTP-backed TUI integration scenario
resides within:

```text
engine/tests/live/management/main.rs
```

The current implementation is relatively compact.

Most application state, input handling, forms and
rendering are concentrated in `tui/mod.rs`.

---

## 5. Executable Naming

The canonical standalone executable is:

```text
marketforge-live-tui
```

Its entrypoint delegates to:

```rust
marketforge_engine::live::management::tui::run_cli()
```

The older executable name:

```text
marketforge-tui
```

remains available as a compatibility entrypoint.

It includes the canonical executable source.

Consequently, the two names do not represent
two independently implemented management TUIs.

The canonical name makes the relationship with
MarketForge Live explicit.

Future Forge build and launch commands should use
a consistent executable naming contract.

---

## 6. Cargo Feature Boundaries

The relevant feature relationship is:

```toml
management-tui = [
    "management-client",
    "monitor-tui"
]

management-client = [
    "dep:reqwest",
    "dep:tokio",
    "dep:futures-util"
]

monitor-tui = [
    "dep:ratatui",
    "dep:crossterm"
]
```

The standalone TUI does not require the complete
`live` feature.

It does not require PostgreSQL.

It does not require the financial `stream-client`
feature.

It requires the independent management client and
terminal rendering dependencies.

This allows the administrative application to remain
independent of the actual financial runtime process.

---

## 7. Independence From The Daemon

The TUI connects to an already running management
server.

Conceptually:

```text
Process A:

    marketforge-live

Process B:

    marketforge-live-tui
```

The daemon owns financial execution.

The TUI owns an administrative connection and
local interface state.

Starting the TUI does not independently start the
daemon.

Closing the TUI does not independently shut down
the daemon.

A separate administrator-authorized reviewed action
is required to request application shutdown.

This distinction is already implemented.

---

## 8. Command-Line Interface

The current TUI executable exposes:

| Argument | Responsibility |
|---|---|
| --endpoint | Management HTTP endpoint |
| --token-file | Read individual management token from file |
| --token-env | Read individual token from environment |

The default endpoint is:

```text
http://127.0.0.1:8080
```

The default token environment variable is:

```text
MARKETFORGE_MANAGEMENT_TOKEN
```

An explicitly supplied token file takes precedence
over environment-based token loading.

The TUI does not expose a command-line argument
containing the raw token itself.

This reduces accidental credential exposure through
process argument inspection.

---

## 9. Existing Launch Procedure

The standalone management TUI can be launched through
the existing Cargo target:

```bash
cargo run \
  --manifest-path engine/Cargo.toml \
  --locked \
  --no-default-features \
  --features management-tui \
  --bin marketforge-live-tui \
  -- \
  --endpoint http://127.0.0.1:8080 \
  --token-file /private/path/operator-token
```

The referenced token file must contain the individual
principal's token.

It is not the complete server credential JSON array.

The underlying management daemon must already be
running.

The command above illustrates the inspected executable
contract.

It was not executed during this review.

---

## 10. Separation From Forge TUI

The standalone Live management TUI and the existing
Forge data-engineering TUI serve different purposes.

Conceptually:

```text
Forge TUI

    Historical data workflows
    Configuration-driven orchestration
    Dataset inspection
    Pipeline execution

Live Management TUI

    Running financial streams
    Runtime lifecycle
    Processing workers
    Financial integrity
    Administrative operations
```

The current standalone Live TUI is implemented in
Rust using Ratatui.

Its actual management operations are performed
through the HTTP management client.

The historical data-engineering interface should
not become another independent authority for
the same running Live runtime.

Future navigation and launch integration can
provide a consistent operator experience while
preserving the separate execution responsibilities.

---

## 11. Terminal Libraries

The current TUI uses:

```text
Ratatui

Crossterm
```

Ratatui owns terminal layout and widget rendering.

Crossterm provides applicable:

- Terminal input.
- Raw terminal mode.
- Alternate-screen handling.
- Terminal event access.

The management HTTP client and its asynchronous
execution use Tokio.

These responsibilities remain separated.

The terminal rendering layer does not directly
perform financial computations or HTTP requests.

---

## 12. Terminal Lifecycle

The principal application execution function is:

```rust
run(client)
```

Its startup sequence is:

```text
Install panic hook
        ↓
Enable terminal raw mode
        ↓
Construct terminal cleanup guard
        ↓
Enter alternate screen
        ↓
Construct Ratatui terminal
        ↓
Start HTTP backend
        ↓
Construct local application state
        ↓
Enter input/render loop
```

The terminal guard attempts to restore normal
terminal mode when its lifetime ends.

The cleanup includes:

```rust
disable_raw_mode()

LeaveAlternateScreen
```

The implementation also installs a panic hook
that attempts terminal restoration before invoking
the previously installed panic hook.

This provides useful terminal cleanup foundations.

---

## 13. Terminal Lifecycle Limitations

The inspected implementation does not restore the
previous panic hook when the TUI exits normally.

The replacement hook remains installed for the
remaining process lifetime.

This has limited practical significance for the
standalone executable, which normally exits after
the TUI finishes.

However, the public `run(...)` function can also
be invoked by an embedding application.

In that context, the global panic hook modification
can outlive the terminal application.

### Recommended remaining work

Establish scoped terminal ownership that includes:

- Raw-mode restoration.
- Alternate-screen restoration.
- Panic-hook restoration.
- Signal handling.
- Repeated embedded TUI execution.

The current cleanup guard should be preserved.

Its ownership scope should be made complete where
required.

---

## 14. Signal Handling

The inspected TUI loop does not contain dedicated
SIGINT or SIGTERM handling.

Its ordinary exit path originates from application
input state.

The principal exit key is:

```text
q
```

The input handler examines key codes but does not
generally distinguish key modifiers.

Consequently, a key event representing Ctrl+C
may not receive an explicit interrupt disposition.

Its precise behavior depends on the terminal and
Crossterm event representation.

### Recommended remaining work

Define explicit normal and exceptional TUI exit
behavior.

The TUI should distinguish:

```text
Quit interface

Cancel current form

Cancel current modal

Interrupt interface process

Request daemon shutdown
```

These must remain separate actions.

---

## 15. Local Application State

The principal UI state owner is:

```rust
App
```

The current state includes:

```text
Current screen

Latest management overview

Selected stream identity

Filter text

Filter-editing state

Details visibility

Selected detail tab

Current modal

Connection status

Last overview update time

Notice text

Quit state

Management capabilities

Configuration observations

Client observations

Detailed integrity observations

Locally tracked demand leases

Recent administrative notifications

Local idempotency counter

Scroll position
```

This is a conventional local UI-state architecture.

The application state does not independently own
the actual financial runtime.

It stores observations and operator interaction
state.

---

## 16. Application State Versus Runtime State

The following distinction is central to the
management TUI.

```text
App.overview

    Latest cached management observation.

LiveApplication

    Current financial runtime authority.
```

A cached stream view may describe a previous
runtime generation.

A cached worker count may describe a previous
processing resize state.

A cached integrity view may describe a previous
financial observation.

The TUI must not interpret its own cached state
as an independent authority for administrative
execution.

The management API remains responsible for
authorization, revision validation and actual
runtime operations.

---

## 17. Initial Application State

The TUI initially starts with:

```text
Screen:
    Streams

Overview:
    Unavailable

Selected stream:
    None

Connection:
    Disconnected

Capabilities:
    Unavailable

Settings:
    Empty

Clients:
    Unavailable

Detailed integrity:
    Unavailable

Leases:
    Empty
```

The initial notice communicates that the application
is connecting and that viewing does not acquire
financial market demand.

This is consistent with the management architecture.

Simply opening the TUI must not independently
activate every financial stream.

---

## 18. Screen Architecture

The current TUI defines six principal screens.

```rust
pub enum Screen {
    Streams,
    Runtime,
    Integrity,
    Clients,
    Activity,
    Settings,
}
```

Their intended responsibilities are:

| Screen | Responsibility |
|---|---|
| Streams | Inspect and manage financial stream definitions |
| Runtime | Inspect processing workers and runtime observations |
| Integrity | Inspect Source-attributed financial integrity |
| Clients | Inspect consumers and temporary demand ownership |
| Activity | Inspect administrative operations and notifications |
| Settings | Inspect and change supported configuration |

The default screen is:

```text
Streams
```

The current screen navigation cycles through
these six entries.

---

## 19. Screen Navigation

The principal screen-navigation key is:

```text
Tab
```

The current sequence is:

```text
Streams
    ↓
Runtime
    ↓
Integrity
    ↓
Clients
    ↓
Activity
    ↓
Settings
    ↓
Streams
```

The implementation does not provide:

- Direct numbered screen shortcuts.
- A persistent sidebar navigation model.
- Reverse screen navigation through Shift+Tab.
- Mouse-based screen selection.

The existing six-screen organization is usable as
a foundation.

The interaction architecture remains relatively
basic.

---

## 20. General Navigation Keys

The current input handler supports applicable:

| Key | Behavior |
|---|---|
| Tab | Cycle principal screens |
| Up / k | Select previous stream |
| Down / j | Select next stream |
| Enter | Open stream details |
| Left / Right | Change stream detail tab |
| Esc | Close applicable modal or details |
| / | Edit stream filter |
| : | Open administrative actions |
| c | Create definition |
| e | Edit selected Derived definition |
| r | Resize workers on Runtime or Settings |
| i | Edit observation interval on Settings |
| PageUp | Decrease scroll position |
| PageDown | Increase scroll position |
| ? | Display help |
| q | Quit from ordinary application navigation |

Additional context-specific keys exist inside
forms and administrative modals.

The applicable action depends on the current UI
state.

---

## 21. Input Routing

The current input handler processes interaction
in approximately the following order:

```text
Check observation freshness
        ↓
Handle active filter editor
        ↓
Handle active modal
        ↓
Handle ordinary navigation
```

This establishes a basic modal interface.

For example:

```text
Form active:

    Enter submits the form.

Review active:

    Enter confirms the reviewed plan.

Ordinary navigation:

    Enter opens stream details.
```

The existing implementation places most of this
routing logic inside one `App::input(...)` method.

As the interface develops, more explicit
interaction boundaries may become useful.

---

## 22. Main Terminal Layout

The current layout is divided vertically into:

```text
┌───────────────────────────────────────────┐
│ Header                                    │
│ Connection state and screen names         │
├───────────────────────────────────────────┤
│                                           │
│ Current screen or modal                   │
│                                           │
│                                           │
├───────────────────────────────────────────┤
│ Notice and keyboard shortcuts             │
└───────────────────────────────────────────┘
```

The layout uses:

```rust
Constraint::Length(3)

Constraint::Min(5)

Constraint::Length(3)
```

The main application body is rendered primarily
through a Ratatui `Paragraph`.

The current implementation does not use a complex
multi-panel workspace architecture.

---

## 23. Narrow Terminal Fallback

The TUI checks the available terminal size.

When the terminal is smaller than:

```text
45 columns

12 rows
```

the application renders a compact fallback.

The fallback displays:

- MarketForge identity.
- Connection state.
- Required terminal size.
- Quit information.

This prevents the normal interface from attempting
to render its complete layout into a very small
terminal area.

However, the fallback does not independently
reset modal state or ordinary input routing.

A previously active form or modal can still
affect which key presses are interpreted.

---

## 24. Current Visual Design

The inspected management TUI primarily uses:

```text
Block

Borders

Paragraph

Basic foreground styling
```

The connected header uses the default terminal
foreground.

The stale/disconnected header uses yellow.

The current implementation does not establish
a complete dedicated visual design system.

In particular, it does not contain a complete:

- Tokyo Night palette.
- Reusable styled table system.
- Severity color hierarchy.
- Focus styling system.
- Metric visualization component library.
- Responsive multi-column layout.
- Dedicated form rendering framework.

The current interface should be understood as
an operational management frontend with an early
presentation architecture.

It is not yet a polished financial workstation.

---

## 25. Streams Screen

The Streams screen presents the current cached
financial stream population.

The current display includes:

```text
STREAM

TYPE

POLICY

RUNTIME

READINESS

INTEGRITY
```

Applicable stream types include:

```text
Source

Merge

Convert
```

A textual marker identifies the selected stream.

The screen also displays available aggregate
Source-input and Derived-output throughput
observations.

Conceptually:

```text
Source input: .../s

Derived output: .../s

Streams

> btc_trades     Source   OnDemand   Running
  eth_trades     Source   AlwaysOn   Running
  merged         Merge    OnDemand   Stopped
  converted      Convert  OnDemand   Starting
```

The actual implementation also includes serialized
integrity information on each stream line.

---

## 26. Source And Derived Throughput

The Streams screen attempts to read throughput
observations from the management overview's
metrics representation.

The relevant keys are:

```text
source_events_per_second

derived_events_per_second
```

The current rendering formats available numeric
rates to one decimal place.

When the observation cannot be interpreted,
the screen displays:

```text
unavailable
```

This is preferable to fabricating a zero
throughput value.

Source input and Derived output must remain
separate measurements.

A Derived stream can produce a different output
population from its input.

Router delivery counts are also a separate
measurement.

The underlying metrics architecture will be
examined in document 18.

---

## 27. Stream Selection

The TUI stores its selection as:

```rust
Option<String>
```

The value represents the selected stream identity.

It does not permanently store a row index.

When a new overview arrives, the TUI attempts
to retain the selected stream if that identity
remains present in the filtered row population.

Otherwise, it selects the first available row.

This is a useful existing design.

For example:

```text
Selected stream:

    converted_btc

Overview refresh changes stream ordering.

Selection remains:

    converted_btc
```

The user does not automatically select another
financial definition merely because the server
changed the order of its returned observations.

---

## 28. Stream Filtering

The Streams screen provides a local substring filter.

The operator opens filter editing using:

```text
/
```

The filter applies to:

```text
stream_id
```

The current comparison is case-sensitive.

The filter text has an approximately bounded
length of 256 bytes, subject to the final
inserted UTF-8 character.

The current filter does not independently search:

- Exchange.
- Native symbol.
- Instrument category.
- Stream type.
- Activation policy.
- Runtime state.
- Integrity condition.
- Dependencies.

It is a local filter against the current
overview population.

It does not invoke the server's paginated
stream-search endpoint.

---

## 29. Confirmed Selection Consistency Limitation

The filter-editing branch changes the filter text.

However, it does not immediately reconcile the
selected stream identity against the new
filtered row population.

That reconciliation occurs when an applicable
overview update arrives or selection is otherwise
changed.

The `selected_stream()` method searches the
complete overview rather than the filtered rows.

Consequently, the following temporary state
is possible:

```text
Selected stream:

    btc_trades

Filter changed to:

    eth

Visible rows:

    eth_trades

Stored selection:

    btc_trades
```

An administrative action can still resolve the
stored BTC selection before the next overview
reconciles it.

This is an important UI correctness issue.

The management API can validate the resulting
administrative request, but it cannot know which
visible row the operator intended to select.

### Recommended correction

Reconcile selection immediately when the visible
row population changes.

Administrative actions should operate on the
explicit visible selection.

---

## 30. Stream List Rendering Limitations

The current stream list is constructed as a
formatted text population and rendered through
a `Paragraph`.

It does not use a dedicated Ratatui table
widget with structured column widths.

Consequently, long stream identities or detailed
integrity representations can make the apparent
columns difficult to inspect.

The current implementation does not establish:

- Sortable columns.
- Explicit column widths.
- Column hiding.
- Horizontal scrolling.
- Structured row highlighting.
- Automatic scroll-to-selected-row behavior.
- Page-based navigation.
- Virtualized visible-row rendering.

These are presentation and interaction limitations.

They do not imply that the underlying
management definitions are unavailable.

---

## 31. Stream Detail Architecture

Opening a selected stream exposes six detail tabs.

```text
Overview

Dependencies

Integrity

Metrics

Definition

Activity
```

The detail-tab navigation uses:

```text
Left

Right
```

The detail architecture is represented through
the local `details` flag and `detail_tab` index.

It does not construct a separate independently
owned financial stream session.

Inspecting details remains an administrative
observation.

---

## 32. Stream Overview Details

The Overview detail tab exposes applicable:

```text
Why running?

Why not ready?

Runtime state

Readiness state

Runtime generation

Persistent definition revision

Last-data age

Input streams

Reference streams

Direct demand owners
```

This is useful because financial stream execution
has several distinct ownership and readiness
boundaries.

For example:

```text
Enabled:
    true

Activation policy:
    OnDemand

Runtime:
    Stopped

Reason:
    No current activation requirement.
```

The TUI can communicate that this is an expected
state rather than automatically classifying it
as a financial failure.

---

## 33. Dependency Details

The dependency detail tab exposes:

```text
Data inputs

Reference inputs

Dependents
```

The operator can open upstream navigation using:

```text
u
```

Downstream navigation uses:

```text
d
```

The corresponding dependency modal presents a
selectable population of stream identities.

Selecting an identity changes the current
stream selection.

This provides a basic navigation mechanism
through the financial dependency graph.

The interface does not currently render a
complete interactive graph visualization.

---

## 34. Dependency Classification Qualification

The management `StreamView.inputs` population
comes from the graph's complete input
relationships.

The separate `reference_inputs` field identifies
conversion reference dependencies.

The current TUI renders these as:

```text
Data inputs

Reference inputs
```

However, the `inputs` population can already
include reference dependencies.

Therefore, the Data inputs label can describe a
broader population than ordinary financial data
inputs alone.

For example:

```text
Convert:

    Data input: merged_btc

    Reference input: btcusdt
```

The displayed complete inputs may contain both
identities, followed by the separately listed
reference identity.

### Recommended remaining work

Use the existing typed processing input roles
to present accurate dependency classification.

Do not infer that every entry in the complete
graph input list has the Data role.

---

## 35. Detailed Integrity View

When ordinary navigation receives Enter, the
TUI opens stream details and can emit:

```rust
Intent::Integrity(stream_id)
```

The backend invokes the corresponding management
client integrity endpoint.

The returned representation is stored in:

```rust
App.integrity
```

The Integrity detail tab renders that JSON
representation.

This provides access to the underlying bounded
Source-attributed integrity observations.

The current implementation does not transform
the integrity representation into a dedicated
structured incident or coverage visualization.

---

## 36. Confirmed Issue: Integrity Selection Attribution

The detailed integrity cache is stored as one
generic JSON value.

It does not retain a corresponding stream
identity in the local state.

The backend update is represented as:

```rust
Update::Integrity(serde_json::Value)
```

rather than an update containing the requested
stream identity.

Consider:

```text
Request detailed integrity for Source A.

Select Source B.

Source A's request completes.

App.integrity receives Source A's response.

Current details display Source B.
```

The Integrity detail tab can display the
previous Source's detailed integrity under
the current selection.

This is especially relevant because financial
integrity must remain correctly attributed.

### Additional inconsistency

Dependency navigation changes the selected
stream but does not automatically emit a new
integrity request.

### Recommended correction

Associate detailed integrity observations with
their actual requested stream identity and
daemon instance.

For example:

```text
Integrity observation
├── Daemon instance
├── Stream identity
├── Runtime generation
├── Observation revision
└── Integrity payload
```

Render only integrity applicable to the
currently selected identity.

Do not display the last arbitrary integrity
response as though it belongs to every
subsequent selection.

---

## 37. Detailed Integrity Freshness

The detailed integrity endpoint is queried when
the applicable Enter action emits a request.

The existing notification-driven overview refresh
does not independently refresh this detailed
integrity cache.

Consequently:

```text
New Source integrity observation

Overview summary updates

Detailed integrity tab retains an older response
```

can occur.

The current interface does not expose an
independent detailed integrity refresh timestamp.

### Recommended remaining work

Refresh the applicable selected integrity
observation when:

- Selection changes.
- The integrity detail tab becomes active.
- Relevant integrity notifications arrive.
- The operator explicitly requests a refresh.

Refresh work should be bounded and coalesced.

Do not issue a detailed integrity request for
every Source on every render frame.

---

## 38. Metrics Detail Tab

The Metrics detail tab currently renders the
management overview's metrics representation.

That representation is the overall application
metrics snapshot.

It is not filtered to the selected stream
identity by the inspected detail-rendering
implementation.

Consequently:

```text
Selected stream:
    btc_trades

Metrics tab:
    Complete available application metrics JSON
```

is the current behavior.

The tab does not yet establish a dedicated
per-stream metrics presentation.

This should remain explicit when interpreting
displayed throughput and resource observations.

---

## 39. Definition Detail Tab

The Definition detail tab renders the selected
persistent definition using pretty-printed JSON.

The current implementation exposes the underlying
definition representation rather than converting
it into a dedicated financial specification
view.

This is useful during development because the
operator can inspect the existing serialized
contract.

However, it is not ideal for ordinary
administrative operation.

A future structured definition view could
distinguish:

```text
Identity

Instrument metadata

Financial channel

Quantity interpretation

Desired state

Merge configuration

Conversion configuration

Dependencies

Persistent revision
```

The underlying portable definition model should
remain the source of truth.

---

## 40. Stream Activity Detail Tab

The stream Activity detail tab renders the
cached overview's administrative operation
population.

The current implementation does not filter
that population according to the selected
stream or affected dependency scope.

Consequently, unrelated administrative
operations can appear in a stream-specific
Activity detail tab.

A useful future operation view should distinguish:

```text
Operations directly targeting this stream

Operations affecting this stream through dependencies

Independent application operations

Global resource changes
```

Do not infer that every displayed administrative
operation affected the selected financial stream.

---

## 41. Runtime Screen

The Runtime screen exposes the dedicated
processing-pool observation.

Its current display includes:

```text
Saved startup default

Requested worker target

Live workers

Starting workers

Retiring workers

Executing turns

Registered processors

Ready processors

Retained payload events

Retained payload bytes

Resize progress

Resize failure
```

The screen also renders the available global
metrics representation.

This provides a useful administrative view of
the existing dynamically resizable processing
runtime.

It does not independently control the complete
operating-system resource population.

---

## 42. Worker Resizing Interface

The operator can open the worker form from
Runtime or Settings using:

```text
r
```

The form currently contains:

```text
Worker target

Save startup default: yes/no
```

The initial form values are:

```text
Worker target:
    4

Save:
    no
```

The form constructs:

```rust
Action::ResizeWorkers {
    workers,
    save,
}
```

The action is submitted to the existing
management preview interface.

The TUI does not directly construct, terminate
or resize CPU worker threads.

---

## 43. Worker Form Initialization Limitation

The inspected worker form initializes its
target to the fixed string:

```text
4
```

It does not automatically initialize the
field from the current requested or effective
processing worker target.

For example:

```text
Current requested target:
    16

Current live workers:
    16

Open resize form.

Initial proposed target:
    4
```

A reviewed plan still provides another
confirmation boundary.

Nevertheless, the form should normally begin
with the actual observed configuration.

### Recommended remaining work

Initialize editable values from their applicable
current observations.

Distinguish:

```text
Current effective value

Current requested value

Saved startup value

New proposed value
```

This reduces unnecessary configuration
mistakes during ordinary administration.

---

## 44. Integrity Screen

The principal Integrity screen currently iterates
the cached Source stream population.

It renders each Source's integrity summary and
its direct dependent identities.

Conceptually:

```text
Source A

    Coverage information

    Applicable integrity evidence

    Affected dependents

Source B

    Coverage information

    Applicable integrity evidence

    Affected dependents
```

This establishes a useful Source-attributed
integrity inspection direction.

The screen does not independently derive
financial continuity conclusions.

It displays the management service's existing
integrity representation.

---

## 45. Integrity Visualization Limitations

The current principal Integrity screen renders
integrity summaries as serialized text.

It does not yet establish a complete operational
financial integrity visualization.

Missing presentation capabilities include:

- Distinct coverage severity indicators.
- Source generation boundaries.
- Book generation boundaries.
- Gap observation timelines.
- Recovered-record attribution.
- Coverage completeness distinctions.
- Duplicate-count interpretation.
- Explicit evidence truncation indicators.
- Financial incident filtering.
- Transitive affected-stream visualization.

Some of this information already exists in the
underlying protocol and management integrity
representations.

The TUI should reuse the available evidence.

It should not independently invent:

```text
Complete recovery

Verified coverage

Exact missing trade count
```

when the underlying financial authorities report
that information as unavailable.

---

## 46. Clients Screen

The Clients screen renders:

```text
Management client observations

Financial streaming consumer observations

Temporary demand leases

This UI's locally tracked leases
```

The server-side consumer representation originates
from the management clients endpoint.

The current UI stores the result as:

```rust
serde_json::Value
```

The screen renders that value directly.

It also displays the local lease population using
its Debug representation.

This is an initial administrative consumer view.

It is not a complete interactive client-management
workspace.

---

## 47. Clients Screen Refresh Limitation

The backend requests the management clients
representation during its initial startup job.

The ordinary notification-driven refresh path
requests a new overview.

It does not independently request a new
clients representation.

The existing generic `Intent::Refresh` also
refreshes only the overview.

Consequently, the Clients screen can retain an
older server-side consumer population while the
Streams and Runtime screens receive newer
overview observations.

Examples of changes that may remain absent from
the cached Clients screen include:

- New Unix subscriptions.
- Released Unix subscriptions.
- New management observers.
- Expired leases.
- Changes in independent temporary demand.

### Recommended correction

Refresh the Clients observation through an
appropriate screen-specific or notification-driven
mechanism.

Display its own observation freshness.

Do not describe the initial clients response
as a continuously refreshed client inventory.

---

## 48. Activity Screen

The Activity screen renders two principal
observation families.

### Administrative operations

The latest applicable operations from the
management overview.

### Administrative notifications

A locally retained notification history.

The local notification history is bounded to:

```text
128 events
```

Older local events are removed as new events
arrive.

The displayed operation representation includes
applicable:

```text
Operation identity

State

Saved flag

Activation-requested flag

Runtime readiness

Diagnostic detail
```

This provides a useful initial operation
inspection surface.

---

## 49. Operation Tracking Limitations

The current UI does not provide a dedicated
selectable operation detail model.

It does not independently track the complete
lifetime of every accepted operation.

The backend's apply operation returns the
initial management operation response.

That response is typically an accepted
operation rather than its final result.

The UI displays a notice containing the
operation identity and state.

Subsequent overview refreshes can contain
updated operation observations.

However, the UI does not call:

```rust
wait_operation(...)
```

or perform dedicated retained operation
inspection for each accepted operation.

### Recommended remaining work

Provide explicit operation tracking for:

```text
Accepted

Executing

Waiting for readiness

Completed

Failed

Saved runtime failed

Incomplete cleanup
```

Do not remove the existing asynchronous
management operation architecture.

Make its actual completion boundaries visible
to the operator.

---

## 50. Activity History Limitations

The management overview contains a bounded
recent operation population.

The TUI also retains a bounded local event
population.

The current interface does not expose dedicated
pagination through the management operation
history endpoints.

Consequently, older retained administrative
operations may remain available through
management without being visible in the current
TUI overview.

The TUI is not a durable administrative audit
journal.

This is consistent with the underlying
management protocol's process-local operation
and notification history.

---

## 51. Settings Screen

The Settings screen renders the management
configuration observations.

The applicable settings include:

```text
Dedicated processing worker target

Management observation interval

Tokio worker configuration availability

Recording availability

Other general configuration mutability
```

Each returned setting can describe:

```text
Effective value

Desired value

Mutability

Saved state
```

The UI can therefore distinguish live-editable
settings from restart-required or unsupported
settings.

This is an important distinction for future
runtime administration.

---

## 52. Confirmed Issue: Settings Refresh

The backend loads settings during its initial
startup observation job.

However, the ordinary notification-driven
overview refresh does not reload the Settings
representation.

After a successful management configuration
change:

```text
Runtime worker target changes.

Management configuration changes.

Overview refreshes.

App.settings retains the previous response.
```

can occur.

The Settings screen can therefore continue
displaying older effective, desired or saved
values.

### Recommended correction

Refresh configuration observations after
applicable configuration operations and
configuration-related notifications.

Associate each settings observation with
its daemon instance and configuration
revision.

The Settings screen should not retain a
stale startup snapshot indefinitely.

---

## 53. Observation Interval Form

The operator can open the observation interval
form from Settings using:

```text
i
```

The form contains:

```text
Observation interval milliseconds

Save default: yes/no
```

The initial values are:

```text
1000

no
```

The form constructs:

```rust
Action::SetObservationInterval {
    milliseconds,
    save,
}
```

The management API performs authoritative
validation of the supported interval range.

The TUI does not independently change financial
publication frequency.

The setting controls management observation
notification behavior.

---

## 54. Confirmed Freshness Policy Inconsistency

The current TUI marks its overview stale when
the last update is older than:

```text
5 seconds
```

This threshold is hard-coded in both input
handling and ordinary rendering.

However, the management API supports observation
interval settings up to:

```text
60000 milliseconds
```

Consequently, a valid management configuration
can produce ordinary observation intervals
longer than the TUI's freshness threshold.

For example:

```text
Management observation interval:
    30 seconds

TUI stale threshold:
    5 seconds
```

The interface can mark a legitimately connected
daemon stale between expected observation
updates.

### Recommended correction

Separate:

```text
Transport connectivity

Observation freshness

Expected observation cadence

Financial data freshness
```

Do not use one fixed overview-age threshold as
the complete connection health policy.

The TUI should obtain or derive the expected
management observation cadence from the actual
configuration contract.

---

## 55. Modal Architecture

The current interface defines:

```rust
pub enum Modal {
    Dependencies { ... },

    Actions,

    CreateType,

    Form { ... },

    Review(ChangePlan),

    Help,
}
```

The modal state determines applicable input
handling.

For example:

```text
CreateType

    Choose Source, Merge or Convert.

Form

    Enter applicable operation parameters.

Review

    Inspect management-generated plan.

Actions

    Select an administrative operation.
```

This establishes a reusable basic interaction
structure.

However, most modal rendering and interaction
remain concentrated in the principal application
module.

---

## 56. Administrative Action Menu

The operator opens the action menu through:

```text
:
```

The current action menu includes:

| Key | Action |
|---|---|
| e | Toggle Enabled / Disabled |
| a | Toggle OnDemand / AlwaysOn |
| t | Acquire temporary 60-second hold |
| l | Release a locally tracked hold |
| r | Restart without cascade |
| R | Restart with explicit cascade |
| d | Delete definition |
| s | Request application shutdown |

Most disruptive actions produce:

```rust
Intent::Preview(Action)
```

Temporary demand acquisition and release use
their dedicated lease interfaces.

They do not pass through the ordinary reviewed
change-plan workflow.

This is consistent with the existing management
API's lease contract.

---

## 57. Role-Aware Action Presentation

The TUI obtains the management capabilities
representation.

That representation contains the authenticated
principal's role.

However, the current action menu does not
independently filter all action entries according
to that role.

For example, a Viewer can open an action menu
containing:

```text
Delete definition

Application shutdown
```

The management service still enforces its
authorization requirements.

This is not an authorization bypass.

However, it creates unnecessary rejected
requests and can misrepresent available
operator capabilities.

### Recommended remaining work

Use the authenticated role to present applicable
available actions.

Keep authoritative authorization inside the
management service.

The UI must not replace server authorization
with local presentation checks.

---

## 58. Confirmed Issue: Shutdown Requires Stream Selection

The `Modal::Actions` input branch first resolves
the currently selected financial stream.

If no stream is selected, it returns without
constructing any action.

The shutdown action is handled only after that
selection requirement.

However:

```text
Action::Shutdown
```

is an application-wide administrative action.

It does not require an existing financial
stream identity.

Consequently, an administrator operating the
TUI against an empty financial graph cannot
request shutdown through the inspected Actions
path.

### Recommended correction

Separate stream-specific administrative actions
from application-wide actions.

For example:

```text
Stream actions

    Enable
    Disable
    Restart
    Delete
    Temporary hold

Application actions

    Shutdown
    Runtime settings
    Administrative refresh
```

Application-wide operations must not depend on
the existence of a selected financial stream.

---

## 59. Enable And Disable Actions

The current enable/disable action constructs:

```rust
Action::SetDesired {
    stream_id,
    expected_revision,
    desired,
    cascade: false,
}
```

The enabled state is toggled.

The existing activation policy remains unchanged.

The operation participates in the management
preview and confirmation workflow.

This preserves the persistent definition revision
contract.

However, the current TUI action menu does not
provide a separate explicit cascade-disable
option.

The management API supports reviewed cascade
semantics where applicable.

Consequently, the current interface cannot
directly express every disable operation
available through the underlying protocol.

---

## 60. Activation Policy Actions

The current policy action toggles between:

```text
OnDemand

AlwaysOn
```

It preserves the selected definition's other
desired-state field.

Conceptually:

```text
Enabled + OnDemand

    Runtime starts when required.

Enabled + AlwaysOn

    Runtime remains independently required.
```

The action is a persistent desired-state
change.

It is not equivalent to acquiring a temporary
lease.

The TUI correctly uses the existing
`SetDesired` management action rather than
implementing a separate permanent activation
mechanism.

---

## 61. Restart Actions

The TUI exposes two restart choices:

```text
r

    Restart without cascade.

R

    Restart with explicit dependent cascade.
```

The resulting request uses the existing:

```rust
Action::Restart
```

representation.

Both actions participate in reviewed-plan
confirmation.

The management API determines the actual
affected dependency population.

The TUI does not independently decide which
runtime generations must retire.

The existing limitation identified in document
16 remains applicable:

A successful cascaded restart operation can
currently reflect readiness of the requested
root rather than complete readiness of every
affected dependent.

The TUI must not present stronger completion
guarantees than the management service
actually establishes.

---

## 62. Delete Action

The delete action constructs:

```rust
Action::Delete {
    stream_id,
    expected_revision,
}
```

The operation requires management preview
and explicit confirmation.

The management service determines whether:

- The principal is authorized.
- The definition revision matches.
- Dependent definitions remain.
- Independent demand prevents deletion.

The current TUI does not independently delete
financial database rows.

Deletion remains an authoritative management
operation.

This architectural separation should be
preserved.

---

## 63. Definition Creation Interface

The operator opens definition creation through:

```text
c
```

The interface presents:

```text
1 Source

2 Merge

3 Convert
```

Each choice opens its corresponding form.

The forms construct the existing portable
management action representations.

The TUI does not create a separate persistent
configuration schema.

This is valuable for maintainability.

The same Source and Derived definitions remain
usable through:

- Management API.
- Management client.
- Management TUI.
- Persistent repository.
- Live application.

---

## 64. Source Creation Form

The current Source form contains:

```text
New stream ID

Authoritative template index

Financial channel

Catalogue symbol filter
```

The default template index is:

```text
0
```

The default channel is:

```text
trades
```

The supported channel choices are:

```text
trades

depth
```

The Source form obtains its financial instrument
metadata from the current capabilities
template population.

The operator does not manually supply every
financial instrument specification.

This reduces accidental construction of
incorrect contract metadata.

---

## 65. Catalogue Lookup

The Source form supports:

```text
F2
```

to request applicable instrument templates.

The backend performs:

```text
Fetch management capabilities

Search instrument catalogue using filter

Replace template population

Return updated capabilities
```

The available templates are displayed with
applicable:

```text
Numeric index

Exchange

Native symbol

Instrument identity

Quantity type
```

The operator supplies the corresponding
template index.

The selected template is subsequently copied
into the new Source request.

The requested financial channel can then be
changed to trades or depth.

---

## 66. Missing Instrument Metadata Handling

If the selected template index cannot be
resolved, the form returns an explicit error.

The error explains that authoritative
instrument metadata is unavailable.

The TUI does not fabricate:

- Instrument IDs.
- Exchange identities.
- Base assets.
- Quote assets.
- Contract multipliers.
- Quantity denominations.

This is an important existing financial
correctness decision.

The correct source of these values remains
the existing instrument catalogue and
management definition infrastructure.

---

## 67. Confirmed Issue: Template Selection Identity

The current Source form identifies its chosen
template by a numeric index into the latest
capabilities template population.

That population can be replaced asynchronously.

For example:

```text
Template index 0 initially represents BTCUSDT.

Operator prepares a Source form.

Catalogue lookup completes.

Template index 0 now represents ETHUSDT.

Operator submits the existing index.
```

The form resolves the index against the
currently retained template population.

It does not retain a stable selected
instrument identity at the time the
operator makes the selection.

### Consequence

A Source creation form can construct an
otherwise valid request for a different
instrument from the one originally intended.

The management plan exposes the actual
submitted action, which provides another
review boundary.

Nevertheless, the UI should not rely on
operators catching asynchronous selection
replacement in the final plan text.

### Recommended correction

Select catalogue entries by stable instrument
identity.

Bind the selected instrument metadata to
the current form.

Changes to the surrounding search results
must not silently replace the selected
financial instrument.

---

## 68. Source Creation Usability Limitations

The current Source form is functional but
limited.

It does not provide a complete interactive
market catalogue.

Missing presentation capabilities include:

- Exchange filtering.
- Market-category filtering.
- Instrument-type filtering.
- Structured symbol selection.
- Template pagination.
- Sortable catalogue columns.
- Explicit instrument detail inspection.
- Stable highlighted template selection.
- Display of all applicable contract metadata.

The underlying management template endpoint
also has the bounded lookup limitations
identified in document 16.

The TUI should reuse and extend that
authoritative interface.

Do not introduce another independently
maintained financial catalogue.

---

## 69. Merge Creation Form

The current Merge form contains:

```text
Name

Ordered input IDs

Ordering mode

Lateness milliseconds
```

Input stream IDs are supplied as comma-separated
text.

The supported ordering choices are:

```text
arrival_order

event_time
```

For event-time ordering, the supplied lateness
value is converted from milliseconds to
nanoseconds using checked multiplication.

For arrival-order processing, the lateness
value is omitted.

The form constructs:

```rust
Action::CreateDerived
```

with:

```text
DerivedOperation::Merge
```

The management service performs the actual
financial definition validation.

---

## 70. Merge Input Ordering

The form preserves the operator's entered
input sequence.

For example:

```text
btc_trades,eth_trades,sol_trades
```

becomes:

```text
Input 0:
    btc_trades

Input 1:
    eth_trades

Input 2:
    sol_trades
```

The TUI does not sort the selected input
population alphabetically.

This is important because declared input
position can participate in deterministic
processing semantics.

The existing form preserves this ordering.

However, the current interface requires
manual text entry.

A future structured selector should preserve
explicit ordering while allowing easier
inspection and rearrangement.

---

## 71. Merge Form Limitations

The current Merge form does not provide:

- Interactive input selection.
- Selected-input reordering controls.
- Dependency compatibility previews.
- Structured input-role presentation.
- Financial event-type summaries.
- Existing stream search inside the form.

These are mostly interface limitations.

The management API still performs
authoritative validation of:

- Required input count.
- Duplicate inputs.
- Graph membership.
- Financial operation compatibility.
- Processing resource limits.

The TUI should make these existing contracts
easier to use rather than reproduce all
financial validation locally.

---

## 72. Convert Creation Form

The current Convert form contains:

```text
Name

Data input ID

Reference input IDs

Target asset

Maximum staleness milliseconds
```

Default target asset:

```text
USDT
```

Default maximum staleness:

```text
1000 milliseconds
```

The resulting action constructs a Derived
definition using:

```text
DerivedOperation::Convert
```

The supplied data input becomes the
applicable single ordinary financial input.

The reference inputs remain explicitly
separated.

The maximum staleness value is converted
to nanoseconds using checked multiplication.

---

## 73. Convert Configuration Exposure

The current Convert form explicitly changes:

```rust
max_staleness_ns
```

The remaining conversion settings are populated
through:

```rust
..Default::default()
```

Consequently, the current creation interface
does not expose every supported conversion
configuration field.

For example, advanced conversion planning
and ordering settings are not individually
presented in the form.

The existing Derived editing JSON form can
expose the broader request representation.

However, this is not equivalent to a complete
guided Convert configuration interface.

### Recommended remaining work

Expose the applicable supported conversion
settings through structured form fields.

Retain reasonable defaults.

Do not introduce unsupported financial
conversion settings merely because equivalent
historical options exist elsewhere.

---

## 74. Duration Conversion

The form parsing implementation converts
whole milliseconds to nanoseconds through:

```rust
checked_mul(1_000_000)
```

This prevents integer overflow.

For example:

```text
10 milliseconds

10,000,000 nanoseconds
```

Invalid numeric values return a form error.

This is an existing correctness property.

The TUI does not silently wrap an excessively
large duration into a different financial
ordering or staleness value.

The corresponding test verifies overflow
rejection.

---

## 75. Initial Desired State Of Created Definitions

Source, Merge and Convert creation use:

```rust
DesiredStreamState::default()
```

The existing default desired-state contract is:

```text
Enabled:
    true

Activation policy:
    OnDemand
```

Consequently, creating a definition does not
automatically establish permanent AlwaysOn
execution.

The operator can subsequently change the
activation policy or acquire temporary
demand.

This is a conservative existing behavior.

However, the creation forms do not currently
allow the operator to choose the initial
activation policy directly.

---

## 76. Derived Editing Form

The operator can open editing through:

```text
e
```

For an existing Derived definition, the TUI
serializes the complete request to JSON.

The form contains:

```text
Derived request JSON

Cascade dependents: yes/no
```

The resulting action is:

```rust
Action::EditDerived
```

The current selected stream identity and
expected persistent revision are included.

The management API performs authoritative
definition and dependency validation.

The TUI does not execute arbitrary code from
the JSON field.

---

## 77. Source Editing Restriction

The TUI does not provide arbitrary Source
identity editing.

Attempting to edit a Source definition
produces a notice explaining that its
instrument identity cannot be edited through
that form.

The operator must create a new definition.

This is consistent with the existing
management protocol.

A financial Source identity must remain
associated with its applicable instrument
registration and potential recorded history.

The TUI should not bypass this restriction
through an alternative form.

---

## 78. Confirmed Issue: Derived Edit Revision Capture

The Derived edit form captures the current
serialized definition when the form opens.

However, the form does not retain the
corresponding expected definition revision.

When the form is submitted, the implementation
obtains the expected revision from the
currently selected stream observation.

Consider:

```text
Operator opens Derived revision 1.

Form contains revision-1 request values.

Another operator saves revision 2.

TUI receives refreshed overview.

First operator submits the old form.

Expected revision is obtained from the
new revision-2 overview.
```

The submitted request can contain older
financial configuration while claiming the
newer expected revision.

The management service can therefore receive
an apparently current revision paired with
a stale form payload.

This defeats the intended edit-conflict
boundary in that scenario.

### Recommended correction

Capture the complete edit context when the
form opens:

```text
Daemon instance

Stream identity

Expected definition revision

Original request

Editable proposed request
```

Submitting the form must retain that original
revision expectation.

If the definition changes during editing,
the operator should receive a conflict or
explicit rebase workflow.

Do not silently update an edit's expected
revision while retaining its previous
editable contents.

---

## 79. General Form Editing Architecture

The current form representation contains:

```rust
kind: String

fields: Vec<(String, String)>

focus: usize
```

The form stores labels and editable values
as strings.

The input handler supports:

- Tab to select another field.
- Up and Down to move focus.
- Backspace to remove the final character.
- Character entry.
- Enter to parse and submit.
- Esc to cancel.

This provides a simple reusable form
representation.

However, it does not establish a complete
terminal text editor.

---

## 80. Form Editing Limitations

The current form fields do not provide:

- Cursor movement inside a field.
- Word navigation.
- Selection.
- Structured completion.
- Dedicated numeric widgets.
- Boolean toggles.
- Explicit dropdown selection.
- Multiline structured editing.
- External editor integration.

This is particularly limiting for the
Derived request JSON field.

A long serialized request can be difficult
to modify using only append and Backspace
behavior.

The existing management action schemas are
already sufficiently structured to support
better form representations.

A future interface should avoid forcing
ordinary operators to manually edit long
serialized financial configurations when
guided fields are available.

---

## 81. Reviewed Plan Workflow

Disruptive management actions participate in
the existing reviewed-plan workflow.

Conceptually:

```text
Operator selects action
          ↓
TUI constructs typed Action
          ↓
Backend sends Preview request
          ↓
ManagementService validates proposal
          ↓
ChangePlan returned
          ↓
TUI opens Review modal
          ↓
Operator explicitly confirms
          ↓
Backend sends Apply request
```

This is one of the most important existing
TUI correctness properties.

The TUI does not immediately restart or delete
a financial definition merely because the
operator selected an action.

The management-generated impact must first
be reviewed.

---

## 82. Plan Review Presentation

The Review modal displays:

```text
Plan identity

Action

Affected stream identities

Transitions

Financial continuity impact

Persistence behavior

Warnings

Expiration value

Confirmation instructions
```

The operator confirms using:

```text
Enter
```

The operator can cancel using:

```text
Esc
```

The confirmation generates a new applicable
local idempotency key.

The management service validates the plan
again during apply.

The review representation does not replace
the management revision and authorization
checks.

---

## 83. Reviewed Plan Rendering Limitations

The current review is rendered as a text
paragraph.

The action is formatted through its Debug
representation.

Affected stream identities and transitions
are joined into textual lines.

The current interface does not establish a
structured review layout with dedicated:

- Before and after values.
- Financial continuity warnings.
- Dependency impact tables.
- Persistence outcome explanation.
- Remaining plan lifetime.
- Explicit focused confirmation controls.

Long actions or affected stream populations
can exceed the visible terminal width.

The current review path is operational.

Its presentation is not yet sufficient for
comfortable review of every complex financial
graph transition.

---

## 84. Confirmed Issue: Modal Scrolling

The ordinary input handler supports PageUp
and PageDown through one shared scroll
position.

However, the modal-specific input branches
consume input before ordinary navigation.

The Review and Form branches do not expose
the same scrolling controls.

Consequently, a long reviewed plan or a
long form can contain content that the
operator cannot conveniently scroll through
while the modal remains active.

This is particularly important for:

```text
Large affected dependency scopes

Long Derived request JSON

Large catalogue search result populations
```

### Recommended correction

Give scrollable forms and review modals their
own viewport state.

Ensure that all material continuity warnings
can be inspected before confirmation.

Do not allow critical plan information to
become inaccessible solely because the
terminal is small.

---

## 85. Local Idempotency Key Generation

The current TUI generates applicable keys using:

```rust
format!(
    "tui-{}-{}",
    std::process::id(),
    self.counter
)
```

The counter is local to the application
state.

This provides increasing keys within one
ordinary TUI execution.

It does not establish a globally unique
client-instance identity.

For example, operating-system process IDs
can eventually be reused.

An embedding application can also recreate
the local App state while retaining the same
process identity.

If the management daemon still retains the
corresponding previous key for the same
principal, a collision is possible.

### Recommended remaining work

Use a unique TUI-session identity together
with a checked local operation sequence.

Retain the exact generated key for every
unresolved administrative mutation.

The management service's existing owner-scoped
idempotency contract should remain authoritative.

---

## 86. Confirmed Gap: Unknown Mutation Resolution

The standalone management client provides:

```rust
ClientError::UnknownMutation {
    key,
}
```

However, the TUI backend converts request
errors into:

```rust
Update::Error(e.to_string())
```

The current interface does not retain a
structured pending-mutation context containing:

```text
Reviewed plan

Idempotency key

Requested action

Acceptance uncertainty
```

When the operator loses an apply response,
the interface displays the error text.

It does not provide an explicit recovery
action for resolving the previously
submitted mutation using the same key.

### Consequence

A user may manually initiate a new preview
and apply the same intended action again
with a new key.

The management revision contract may reject
the new action, but the TUI has not itself
resolved the original uncertainty.

### Recommended correction

Treat an unknown mutation outcome as a
distinct UI state.

Preserve the original plan and idempotency
key.

Expose an explicit outcome-resolution
operation instead of requiring a new
administrative mutation.

---

## 87. Asynchronous Backend Architecture

The current backend is:

```rust
HttpBackend
```

Relevant implementation:

```text
management/tui/backend.rs
```

The backend owns:

```text
Intent command sender

Update receiver

Shutdown notification

Owned asynchronous task
```

The application rendering state does not
directly perform HTTP requests.

Conceptually:

```text
Keyboard input
       ↓
App::input
       ↓
Intent
       ↓
HttpBackend
       ↓
Management client
       ↓
Management API
       ↓
Update
       ↓
App::update
       ↓
Render
```

This separation is already established.

It should be preserved as the interface
becomes more sophisticated.

---

## 88. Intent Representation

The backend accepts:

```rust
pub enum Intent {
    Preview(Action),

    Apply(ChangePlan, String),

    Acquire(LeaseRequest),

    Release(String),

    Integrity(String),

    Refresh,

    Metadata(String),
}
```

The intents describe applicable requested
administrative or observation operations.

The TUI does not send raw HTTP route
strings from its rendering code.

The backend maps each intent to the
appropriate management client method.

This is a useful existing integration
boundary.

Additional future intents should remain
typed and narrowly scoped.

---

## 89. Update Representation

The backend returns:

```rust
pub enum Update {
    Event(ManagementEvent),

    Overview(Overview),

    Disconnected,

    Error(String),

    Plan(ChangePlan),

    Operation(Operation),

    Capabilities(Capabilities),

    Settings(Vec<SettingView>),

    Clients(serde_json::Value),

    Integrity(serde_json::Value),

    Lease(DemandLease),

    Released(String),
}
```

The UI applies these updates to its local
state.

The update representation provides the
foundation for asynchronous observation
handling.

However, several update variants lack
sufficient request identity or applicability
metadata.

This is particularly important for responses
that can arrive after the operator changes
selection or opens another form.

---

## 90. Backend Resource Limits

The current backend uses:

| Resource | Capacity |
|---|---:|
| Pending UI intents | 16 |
| Pending UI updates | 32 |
| Concurrent backend jobs | 8 |
| Local notification history | 128 |

The standalone management notification client
has its own bounded channel.

The backend does not retain an unlimited
population of ordinary spawned request jobs.

When the applicable job capacity is
exhausted, a new intent can be rejected.

The UI displays a capacity notice.

These bounds provide a useful starting
point for responsive local administration.

They do not establish a complete total
TUI memory budget.

---

## 91. Initial Backend Observations

When the backend starts, it creates an
initial observation job.

That job obtains applicable:

```text
Management capabilities

Instrument templates

Configuration settings

Client observations
```

The backend also starts the management
notification reader.

The initial auxiliary observation job and
the notification reader are independently
asynchronous.

Consequently, the initial overview can become
available before every auxiliary observation
has been collected.

The UI should treat these independently
available observations accordingly.

---

## 92. Initial Observation Failure Handling

The initial auxiliary observation job uses
success-only branches for several requests.

For example:

```text
If capabilities request succeeds:

    Send capabilities update.

If settings request succeeds:

    Send settings update.

If clients request succeeds:

    Send clients update.
```

Some initial failures do not produce a
corresponding explicit Update::Error.

The associated local UI field may remain
empty or unavailable.

This can make it difficult to distinguish:

```text
Observation not requested

Observation still loading

Observation request failed

Observation genuinely empty
```

### Recommended remaining work

Represent loading, unavailable and failed
states independently for each observation
family.

An empty settings population should not
automatically be interpreted as a successful
empty server response.

---

## 93. Notification-Driven Refresh

The backend consumes the existing management
notification client.

When an administrative notification arrives,
the backend:

1. Attempts to retain the notification locally.
2. Starts a new overview request when job
   capacity is available.
3. Returns the refreshed overview to the UI.

Conceptually:

```text
Management event
       ↓
Backend receives notification
       ↓
Fetch latest overview
       ↓
Update application state
       ↓
Render current observations
```

The notification itself is not treated as a
complete runtime state replacement.

This is consistent with the management
notification contract.

---

## 94. Confirmed Issue: Concurrent Overview Ordering

Multiple notification events can initiate
concurrent overview requests.

The backend does not establish an explicit
single-flight overview refresh contract.

The application accepts each completed overview
as its latest observation.

It does not compare the incoming response's
applicable observation revision or local
request sequence against previously accepted
responses.

Consequently:

```text
Overview request A starts.

Overview request B starts later.

B completes first.

A completes afterward.

A replaces B in the UI.
```

is a possible asynchronous completion order.

Depending on when the server sampled each
response, the UI can regress to an older
observation.

This also updates the local freshness time.

### Recommended correction

Establish explicit overview refresh ordering.

A practical direction is:

```text
At most one overview refresh in flight.

Coalesce further refresh requests.

Accept only observations belonging to the
current applicable connection/daemon epoch.
```

The exact implementation remains a design
choice.

Do not allow arbitrary HTTP completion order
to determine authoritative UI freshness.

---

## 95. Refresh Amplification

The current backend can initiate a complete
overview request for every applicable
management notification while job capacity
remains available.

For example:

```text
Operation accepted

Operation progressing

Lifecycle changed

Integrity changed

Operation completed
```

can generate several complete overview
requests.

The existing job capacity limits the number
of retained concurrent jobs.

However, the refresh architecture does not
independently coalesce all notifications
into one pending refresh requirement.

This may become inefficient for large
financial graphs or frequent administrative
updates.

No actual production performance bottleneck
was measured during this review.

### Recommended remaining work

Measure representative notification workloads.

Coalesce observation refreshes according to
actual information requirements.

Do not fetch the complete financial graph
repeatedly merely because several related
administrative notifications arrived together.

---

## 96. Full Overview Dependency

The Streams screen obtains its population
from:

```rust
App.overview
```

The management overview includes the
complete available stream-view population.

The TUI does not currently use the
paginated stream-listing endpoint for
its main stream inventory.

As established in document 16, a complete
overview can exceed the configured response
capacity.

Consequently, a sufficiently large financial
graph can interfere with normal TUI
initialization and observation refresh.

### Recommended architectural direction

Separate applicable:

```text
Compact application overview

Paginated stream inventory

Selected stream details

Detailed integrity observations

Operation history

Client observations
```

The current management client already exposes
several of these endpoint families.

Reuse them where practical.

Do not simply remove server response limits
to make a large overview fit.

---

## 97. Connection State

The current UI stores:

```rust
connected: bool
```

A received overview sets:

```text
connected = true
```

It also updates the local observation time.

A Disconnected update sets:

```text
connected = false
```

and produces a stale-state notice.

The header displays an applicable:

```text
Connected

STALE / disconnected
```

status.

The existing implementation therefore provides
basic stale observation awareness.

However, transport connectivity and cached
overview freshness are represented through
closely coupled state.

---

## 98. Reconnection Architecture

The TUI reuses:

```rust
MarketForgeManagementClient::notifications()
```

The management notification reader performs
automatic administrative observation
reconnection with bounded backoff.

When an applicable notification reader ends,
the TUI backend can create a replacement
notification reader.

A new connection cycle fetches another
overview.

This is appropriate for an administrative
observation interface.

It does not imply restoration of financial
market-data continuity.

The management TUI is not a financial
streaming consumer.

---

## 99. Daemon Instance Replacement

When the UI receives an overview from a
different daemon instance, it clears:

```text
Locally retained administrative notifications

Locally tracked demand leases
```

It also reports that the previous temporary
holds were not restored.

This is an important existing recognition of
the daemon-instance boundary.

Management leases, plans and idempotency
records are process-local.

A restarted daemon does not inherit those
temporary administrative identities.

However, the current instance-transition
cleanup remains incomplete.

---

## 100. Confirmed Issue: Incomplete Daemon State Reset

The `Update::Overview` handling clears the
local activity and lease populations when
the daemon identity changes.

It does not independently clear:

```text
Existing reviewed plan

Current edit form

Capabilities

Settings

Clients

Detailed integrity cache
```

Consequently, observations and interaction
state from the previous daemon can remain
visible after reconnection to a replacement
daemon.

A previous reviewed plan cannot normally be
applied to the replacement management
instance because the server validates plan
identity and revisions.

Nevertheless, the TUI can present obsolete
information as part of the newly connected
interface.

### Recommended correction

Establish a complete daemon-instance
transition boundary.

Invalidate applicable instance-local:

- Plans.
- Operation selections.
- Lease identities.
- Detailed observations.
- Pending requests.
- Editable revision contexts.

Reload the applicable observation population
from the new daemon.

---

## 101. Confirmed Issue: Asynchronous Response Attribution

The backend's ordinary response variants do
not consistently retain:

```text
Request identity

Requested stream identity

Form identity

Observation generation

Daemon instance
```

For example:

```text
Update::Plan(plan)

Update::Integrity(value)

Update::Capabilities(value)
```

are applied directly to the current App
state.

A delayed response can therefore arrive after
the operator:

- Changes selection.
- Cancels a form.
- Opens another modal.
- Starts another search.
- Changes daemon instance.

The UI has limited means of determining
whether that response remains applicable to
the current interaction.

### Recommended remaining work

Introduce explicit request correlation at
the UI/backend boundary.

Responses should update only the applicable
current observation or interaction owner.

This is a local UI consistency requirement.

It does not require modifying the underlying
financial algorithms.

---

## 102. Confirmed Issue: Delayed Plan Reopens Review

Submitting a valid form returns a Preview
intent.

The backend executes that request
asynchronously.

When the result arrives:

```rust
Update::Plan(plan)
```

unconditionally sets:

```rust
self.modal = Some(Modal::Review(plan))
```

The current implementation does not retain
a specific pending-preview interaction token.

Consequently, a delayed plan response can
replace another interaction that the operator
opened while the preview was executing.

It can also introduce a review after the
operator has moved away from the original
administrative context.

### Recommended correction

Associate preview requests with a particular
operator interaction.

Display a corresponding pending-preview
state.

A cancelled or obsolete interaction must not
silently replace an unrelated active modal.

---

## 103. Stale Mutation Restrictions

The input handler checks the last overview
update time.

If the overview is too old, it marks the
UI disconnected.

Several mutation entrypoints require:

```rust
self.connected
```

This includes applicable:

- Opening action selection.
- Opening creation.
- Submitting ordinary forms.
- Confirming reviewed plans.
- Opening runtime configuration forms.

These checks provide a useful conservative
interface safeguard.

However, they do not currently cover every
mutation-producing path consistently.

---

## 104. Confirmed Issue: Stale Lease Mutation Admission

The Actions modal handles temporary lease
acquisition and release through early return
branches.

For example:

```rust
return Some(Intent::Acquire(...));
```

These branches do not apply the same final
`self.connected` filter used for the ordinary
preview-producing actions.

Consider:

```text
TUI is connected.

Operator opens Actions.

Connection becomes stale.

Actions modal remains open.

Operator selects temporary demand acquisition.
```

The input handler can emit an Acquire intent
despite having already marked the UI
disconnected.

A similar issue applies to the local Release
intent.

The management API still performs its own
authorization and mutation validation.

This is not an authorization bypass.

However, it violates the TUI's stated
stale-mutation restriction.

### Recommended correction

Apply one consistent mutation-admission
boundary to every relevant UI intent.

Distinguish explicitly between:

```text
Read-only observation

New administrative mutation

Resolution of an existing mutation

Best-effort ownership cleanup
```

---

## 105. Temporary Demand Ownership

The TUI provides temporary activation through
management demand leases.

The default temporary hold is:

```text
60 seconds
```

The applicable lease acquisition request
contains:

```text
Stream identity

Lease duration

Idempotency key
```

The TUI does not directly modify the
DemandRegistry.

The management service establishes the
corresponding Manual demand owner.

The actual runtime activation remains the
responsibility of LiveApplication.

---

## 106. Lease Renewal

The backend owns a periodic renewal timer.

Its configured local interval is:

```text
20 seconds
```

For each locally retained lease identity,
the backend requests renewal for:

```text
60 seconds
```

Conceptually:

```text
Acquire temporary hold
          ↓
Backend retains lease identity
          ↓
Renew periodically
          ↓
TUI remains active
```

When renewal fails, the backend attempts
to display a notice explaining that lease
expiration may release the temporary hold.

This is preferable to creating permanent
activation ownership merely because the
operator opened the interface.

---

## 107. Lease Ownership Representation

The current implementation maintains two
local lease populations.

### Application state

```rust
App.leases: Vec<DemandLease>
```

This population is used for presentation
and ordinary UI release selection.

### Backend state

```rust
Vec<String>
```

This population stores lease identities
for automatic renewal and backend cleanup.

Both populations are updated when applicable
lease-acquisition or release responses
arrive.

This creates a duplicated local ownership
representation.

The management service remains the actual
lease authority.

However, the two UI populations can diverge.

---

## 108. Confirmed Issue: Backend Lease State Across Restart

The application state clears its displayed
lease population when the daemon instance
changes.

The backend maintains its own lease identity
vector.

The inspected backend does not clear that
vector when a new daemon overview arrives.

Consequently:

```text
Daemon A:
    TUI owns lease L.

Daemon A restarts.

Daemon B:
    Does not contain lease L.

App:
    Clears old lease display.

Backend:
    Continues retaining lease L.
```

The backend can continue attempting to renew
an obsolete lease identity.

The management API rejects the obsolete
identity.

However, the local backend has not reconciled
its ownership state.

### Recommended correction

Establish one authoritative local lease
ownership model associated with the daemon
instance.

Discard or explicitly retire obsolete
instance-local lease identities.

Do not continue renewal attempts for leases
known to belong to a previous daemon.

---

## 109. Confirmed Issue: Expired Lease Retention

When a renewal fails, the backend emits an
error notice.

It does not independently classify terminal
lease outcomes such as:

```text
Lease expired

Lease released

Lease not retained

Daemon replaced
```

The backend does not remove the corresponding
identity merely because the server establishes
that it no longer exists.

The application lease population also does
not independently reconcile every expired
lease through the server's current lease
inventory.

Consequently, obsolete leases can remain
locally tracked.

### Resource consequence

The server's maximum active lease population
does not independently bound the number of
obsolete identities that the client can
retain across a long execution.

The local lease vectors have no explicit
separate capacity limit.

### Recommended correction

Reconcile local lease ownership against
authoritative management outcomes.

Terminally expired or released leases should
not remain in the renewal population.

Keep unresolved communication outcomes
distinct from confirmed lease termination.

---

## 110. Lease Expiration Presentation

The local UI retains a `DemandLease` response
containing:

```text
remaining_seconds
```

The backend's successful renewal path does
not send a refreshed Lease update to the
App.

Consequently, the displayed local lease
representation can retain an older
remaining-duration value.

It does not establish a continuously updated
lease countdown.

### Recommended remaining work

Track confirmed renewal outcomes and the
applicable local observation time.

Present:

```text
Lease active

Renewal pending

Renewal failed

Expiration approaching

Lease expired

Ownership uncertain
```

without inventing a guaranteed remaining
lifetime after lost communication.

---

## 111. Repeated Temporary Holds

The current temporary hold action generates
a new acquisition request with a new
idempotency key.

The UI does not prevent multiple temporary
holds from being acquired for the same
stream by the same interface.

The server can represent these as distinct
Manual demand owners.

The Release action selects the first
locally tracked lease matching the selected
stream identity.

Consequently, releasing one hold may leave
another hold from the same interface active.

This is consistent with independent demand
ownership.

However, the current UI does not provide a
dedicated selectable lease-management table
to make that distinction clear.

### Recommended remaining work

Decide the intended TUI hold model.

If one temporary hold per stream is sufficient,
reuse its existing lease rather than repeatedly
creating independent local holds.

If multiple holds are required, expose their
individual identities and ownership explicitly.

---

## 112. Backend Lease Renewal Blocking

The renewal timer branch iterates the
retained backend lease identities.

It awaits each renewal request sequentially.

During that branch, the central backend
selection loop is not simultaneously
processing its other normal branches.

Consequently, slow renewal requests can delay:

- New UI intents.
- Notification handling.
- Overview updates.
- Completed request delivery.
- Backend shutdown handling.

The ordinary request jobs remain independent
asynchronous tasks.

However, the backend coordinator itself
can remain occupied in the renewal branch.

### Recommended remaining work

Move lease renewal into appropriately
bounded owned work.

Coalesce or schedule renewal operations
according to actual expiration requirements.

Do not introduce an unbounded task population
for lease renewal.

Preserve exact ownership and idempotency
boundaries.

---

## 113. Local Quit Behavior

The ordinary TUI exit action is:

```text
q
```

It sets:

```rust
app.quit = true
```

It does not construct:

```rust
Action::Shutdown
```

This is an important existing architectural
property.

The operator can close the interface while
the daemon continues executing its financial
workloads.

Streams that retain:

- AlwaysOn activation.
- Other independent demand leases.
- Financial streaming subscriptions.
- Required downstream dependencies.

can remain active.

---

## 114. Quit Behavior Inside Modal State

The ordinary quit action is processed only
after active filter and modal handling.

Consequently, `q` is not a universal global
quit action in every application state.

For example:

```text
Form active:

    q can be inserted into the current field.

Review active:

    q does not independently terminate the UI.
```

This is a normal possible modal interaction
policy.

However, the interface should document the
applicable escape and quit behavior accurately.

The narrow-terminal fallback currently
advertises `q` exit without independently
accounting for active modal state.

A consistent global exit or cancel sequence
would improve usability.

---

## 115. TUI Cleanup Sequence

After the ordinary application loop exits,
the TUI performs:

```text
Iterate locally displayed leases
          ↓
Attempt release of each lease
          ↓
Close HttpBackend
          ↓
Close management client
          ↓
Return from application
          ↓
Restore terminal
```

The first lease-release pass applies an
individual timeout of:

```text
2 seconds
```

to each tracked lease.

The backend subsequently performs its own
best-effort release pass.

The backend cleanup pass has an overall
timeout of two seconds after its normal
loop has exited.

The daemon remains independently owned.

---

## 116. Confirmed Cleanup Duplication

The application and backend both attempt
lease cleanup.

For example:

```text
App releases lease L.

Backend still retains lease L.

Backend shutdown releases lease L again.
```

The management lease release contract can
handle applicable repeated releases within
its retained history.

Therefore, duplication does not necessarily
establish an incorrect financial outcome.

However, the duplicated cleanup reflects
the duplicated local lease ownership model.

A clearer architecture would assign one
local owner responsibility for:

- Acquiring leases.
- Retaining lease identity.
- Renewing leases.
- Releasing leases.
- Reconciling expiry.
- Performing final cleanup.

The presentation layer should observe that
owner rather than independently repeat
its cleanup.

---

## 117. Potential Issue: Backend Shutdown With Full Update Queue

The backend sends several updates through:

```rust
tx.send(update).await
```

These sends occur inside the backend's
central asynchronous execution loop.

The update channel is bounded.

Consider:

```text
Operator quits TUI.

Rendering loop stops receiving updates.

Backend attempts to send another update.

Update channel is full.

Backend waits for available capacity.

TUI calls backend.close().

Backend close waits for task completion.
```

The backend may remain awaiting the full
update channel instead of returning to
its shutdown-selection branch.

The update receiver remains owned by
HttpBackend while close awaits the task.

The backend's final two-second lease
cleanup timeout is reached only after
the main backend loop exits.

It does not independently bound this
earlier blocked-send state.

### Recommended correction

Make backend update delivery responsive to
shutdown.

Ensure that stopping the UI releases or
drains the applicable update receiver.

Verify backend close while:

- Update capacity is exhausted.
- Overview delivery is pending.
- A completed request is awaiting delivery.
- Lease renewal is executing.
- Notification reception is stalled.

No actual blocked TUI shutdown was reproduced
during this review.

The described scenario follows from the
inspected asynchronous ownership boundaries.

---

## 118. TUI Exit Duration

The initial application cleanup iterates
locally retained leases sequentially.

Each lease receives its own two-second
release timeout.

Consequently, the normal quit operation
does not establish one overall two-second
exit deadline.

For example:

```text
Multiple leases.

Management endpoint unavailable.

Every release attempt reaches its timeout.
```

The accumulated exit delay can increase
with the retained local lease population.

The terminal remains in its owned mode
until the applicable cleanup returns and
the terminal guard is dropped.

The backend cleanup also has its own
additional ownership and timing boundaries.

### Recommended remaining work

Define a bounded overall UI cleanup policy.

Preserve best-effort lease release.

Rely on the authoritative lease-expiry
mechanism for unresolved abnormal-exit
ownership where appropriate.

Do not indefinitely delay restoration of
the operator's terminal merely because the
management server is unavailable.

---

## 119. Pending Mutations During Quit

The backend aborts its retained request
jobs after leaving its ordinary execution
loop.

However, aborting the local HTTP request
does not necessarily cancel an administrative
operation already accepted by ManagementService.

This is consistent with the management
ownership contract established in document 16.

For example:

```text
Operator confirms restart.

Server accepts restart.

TUI quits.

Restart remains owned by the daemon.
```

The TUI must preserve this distinction.

Closing the user interface is not an
administrative operation cancellation
mechanism.

### Recommended remaining work

When applicable, communicate that accepted
operations continue after interface exit.

Do not introduce implicit server cancellation
for ordinary client disconnection.

---

## 120. Terminal Rendering Safety

The current implementation provides:

```rust
safe_text(...)
```

It removes applicable:

- Terminal control characters.
- Bidirectional override controls.
- Bidirectional isolation controls.

The sanitized output is limited to 16384
characters per invocation.

The rendering path uses an additional
line-oriented sanitation helper.

This reduces the risk of allowing remotely
supplied names or diagnostics to inject
terminal control sequences.

The existing verification contains a
representative terminal control-character
test.

---

## 121. Terminal Sanitization Scope

The principal body is sanitized line by
line.

This means the current length restriction
applies per sanitized line rather than
establishing a complete maximum rendered
body size.

Ordinary overview, response and history
limits constrain the underlying observation
populations separately.

The existing sanitation mechanism is useful.

It should not be interpreted as:

- Complete process-memory accounting.
- Complete terminal spoofing prevention.
- A formal Unicode security policy.
- A complete structured formatting
  framework.

Future widget components should continue
sanitizing untrusted names and diagnostics.

---

## 122. Rendering And Input Scheduling

The principal application loop uses:

```rust
tokio::time::interval(
    Duration::from_millis(30)
)
```

At each applicable input tick, it polls
up to 16 terminal events.

It also receives backend updates through
an asynchronous selection loop.

After an applicable iteration, the
terminal is rendered.

This provides a straightforward responsive
application loop.

However, rendering is not currently
conditioned on whether the visible UI
state actually changed.

The application can render repeatedly
during ordinary idle operation.

### Recommended verification

Measure idle and active TUI resource use.

The administration process should not
consume disproportionate CPU resources
relative to its actual observation and
interaction workload.

Do not optimize the rendering cadence
without representative measurements.

---

## 123. Shared Scroll State

The current App contains one shared:

```rust
scroll: u16
```

This scroll position is applied to the
main rendered paragraph.

The inspected screen transitions and modal
transitions do not consistently reset or
independently retain viewport state.

Consequently, scrolling deeply in one
screen can affect the visible position
of another screen.

For example:

```text
Scroll through Activity.

Switch to Settings.

Previous scroll offset remains.
```

The new screen can initially display
little or no useful content.

### Recommended correction

Establish screen-specific and modal-specific
viewport ownership.

Reset or restore appropriate scroll state
when changing observation context.

Ensure selected rows remain visible during
navigation.

---

## 124. Screen And Details Interaction

The current screen field and details flag
are independently retained.

The Tab key changes the principal screen.

However, it does not automatically clear
the current stream-details flag.

Rendering gives priority to active details
before rendering the selected principal
screen.

Consequently, changing the screen while
details remain open can leave the stream
details visible under a different screen
label.

The existing interaction should be
clarified.

A future UI state model should make the
current navigation context explicit:

```text
Principal screen

Selected row

Optional detail view

Optional modal
```

Navigation transitions should preserve only
the interaction state that remains
applicable.

---

## 125. Current Module Maintainability

The current implementation concentrates most
UI behavior inside:

```text
management/tui/mod.rs
```

This includes:

- Screen declarations.
- Modal declarations.
- App state.
- Update handling.
- Navigation.
- Form construction.
- Form parsing.
- Rendering.
- Terminal execution.

This is manageable for a relatively small
initial interface.

However, extending the current application
with more detailed administration, financial
integrity visualization and resource
management will increase the coupling
between unrelated responsibilities.

The existing HTTP backend separation
provides a useful foundation for further
organization.

---

## 126. Possible Future UI Organization

A future organization could separate the
existing responsibilities more clearly.

Illustrative structure:

```text
management/tui/
├── mod.rs
├── app.rs
├── backend.rs
├── cli.rs
├── terminal.rs
├── navigation.rs
├── theme.rs
│
├── state/
│   ├── observations.rs
│   ├── operations.rs
│   ├── requests.rs
│   └── leases.rs
│
├── screens/
│   ├── streams.rs
│   ├── runtime.rs
│   ├── integrity.rs
│   ├── clients.rs
│   ├── activity.rs
│   └── settings.rs
│
├── forms/
│   ├── source.rs
│   ├── merge.rs
│   ├── convert.rs
│   ├── desired.rs
│   └── runtime.rs
│
└── widgets/
    ├── table.rs
    ├── status.rs
    ├── detail.rs
    ├── review.rs
    └── help.rs
```

This is an illustrative future organization.

It is not the current repository structure.

The exact module boundaries should be chosen
during implementation according to actual
state and rendering responsibilities.

Avoid restructuring solely to increase the
number of files.

---

## 127. Recommended Visual Design Direction

The current management TUI should retain
Ratatui.

A future presentation architecture can
introduce a consistent financial workstation
design system.

Useful shared presentation components
include:

```text
Navigation

Status indicators

Sortable tables

Selected-row highlighting

Structured detail panels

Forms

Dependency selectors

Integrity indicators

Operation progress

Context-sensitive shortcuts
```

The existing MarketForge Tokyo Night design
direction can be reused.

However, visual consistency must remain
separate from financial correctness.

A better-looking integrity indicator does
not independently establish better financial
integrity.

---

## 128. Relationship With Global Resource Management

The Runtime screen currently exposes the
dedicated processing worker pool.

It does not expose an authoritative global
Resource Manager because that capability
does not currently exist.

Future resource administration may need
to distinguish:

```text
Available CPU resources

Dedicated processing workers

Acquisition activity

Recovery workload

Publication resource usage

Recording resources

Historical workloads

Bootstrap resource grants

Process memory

Resource pressure
```

The TUI should consume the future Resource
Manager's actual observations.

It must not independently infer resource
allocation authority from process CPU
or memory observations.

The existing worker controls should remain
available as part of that broader
administrative interface.

---

## 129. Relationship With Financial Recording

The current TUI can display available
recording-related configuration and
metrics observations.

However, automatic financial recording
is not integrated into the Live
application.

The TUI does not currently provide
complete administrative recording
workflows.

Future recording administration may need
to expose:

```text
Recording enabled state

Recorded streams

Durable coverage

Commit progress

Recording failures

Storage consumption

Retention configuration

Export operations
```

These capabilities must correspond to the
actual completed recording infrastructure.

Do not present recording as operational
merely because a configuration field or
metrics structure exists.

---

## 130. Relationship With Bootstrap

Bootstrap is not currently integrated into
the Live application or management API.

Consequently, the current TUI does not
provide:

- Bootstrap creation.
- Historical coverage requests.
- Preparation progress.
- Resource grant inspection.
- Reconciliation progress.
- Manifest inspection.
- Continuous handoff status.
- Bootstrap cancellation.

Future Bootstrap administration should reuse
the existing management operation and
observation architecture.

For example:

```text
Operator requests initialization
          ↓
Management operation reviewed
          ↓
Live admits workload
          ↓
Bootstrap executes under granted resources
          ↓
Progress becomes observable
          ↓
Final result and handoff become inspectable
```

The TUI should present the underlying
operation.

It should not become the Bootstrap
execution owner.

---

## 131. Relationship With Forge Integration

The standalone TUI already provides an
independent executable.

Future Forge integration can provide
consistent executable discovery and launch
behavior.

For example:

```text
mf engine build live-tui

mf live tui
```

These represent the previously planned
integration direction.

The exact Forge implementation is outside
this TUI source inspection.

A useful Forge integration should:

- Discover the installed executable.
- Resolve the applicable management endpoint.
- Use the existing credential configuration.
- Launch the standalone management TUI.
- Preserve the daemon's independent lifetime.

It should not duplicate the existing Rust
management application inside Python.

---

## 132. Existing TUI Verification

The repository declares:

```text
management_tui
```

as a Cargo integration test target.

Its required feature is:

```text
management-tui
```

The corresponding implementation resides
within:

```text
engine/tests/live/management/tui.rs
```

The existing tests use Ratatui's:

```rust
TestBackend
```

This allows deterministic inspection of
rendered terminal buffers without starting
an interactive production terminal.

The presence of these tests provides a
useful UI verification foundation.

---

## 133. Existing Layout Verification

The existing test includes:

```text
layouts_narrow_fallback_worker_progress_and_stale_state
```

It exercises applicable:

- Ordinary Streams rendering.
- Runtime worker count rendering.
- Resize progress display.
- Narrow-terminal fallback.
- Stale connection display.
- Rejection of opening ordinary actions
  while disconnected.

This establishes a useful intended rendering
and stale-state contract.

However, the test does not independently
exercise every existing modal interaction
or asynchronous backend response.

---

## 134. Existing Selection Verification

The existing test includes:

```text
selection_is_stable_and_quit_is_not_shutdown
```

It verifies that:

```text
Stream selection remains associated with
its identity after overview reordering.
```

It also verifies that the ordinary `q`
action sets local quit state without
constructing a daemon shutdown action.

These are important architectural
properties.

The test should be extended to cover:

- Selection after filtering.
- Selection after definition removal.
- Selection during pending detailed requests.
- Selection during daemon replacement.
- Selection while editing.

---

## 135. Existing Reviewed Action Verification

The existing test includes:

```text
disruptive_actions_require_review_and_explicit_confirmation
```

It constructs an applicable Review modal
and verifies that Enter produces an Apply
intent.

It also checks ordinary stale-state
interaction restrictions.

This establishes the intended reviewed
administrative action workflow.

Additional scenarios should verify:

- Preview cancellation.
- Delayed preview response.
- Plan replacement.
- Plan expiry.
- Daemon-instance change during review.
- Stale lease mutation admission.
- Unknown mutation resolution.

---

## 136. Existing Form Verification

The current test includes:

```text
form_parsing_checks_duration_overflow_and_missing_metadata
```

It verifies applicable:

- Duration multiplication overflow rejection.
- Source creation rejection when authoritative
  instrument metadata is unavailable.

These are important financial configuration
correctness properties.

Additional form verification should cover:

- Stable selected instrument identity.
- Asynchronous catalogue result replacement.
- Derived expected revision capture.
- Duplicate input handling.
- Advanced Convert parameter exposure.
- Long form editing.
- Applicable field bounds.

The underlying management service should
remain the authoritative financial
validation owner.

---

## 137. Existing Terminal Safety Verification

The repository includes:

```text
terminal_controls_cannot_reach_rendered_output
```

This verifies representative terminal
control-character sanitation.

It checks that applicable untrusted text
does not introduce an escape character
into the rendered terminal output.

Future structured widgets must continue
passing externally supplied names and
diagnostics through the applicable
sanitation mechanisms.

Do not lose this existing safety property
during a visual redesign.

---

## 138. Actual HTTP Integration Verification

The management integration suite includes:

```text
tui_intent_uses_real_http_client_and_quit_leaves_daemon_running
```

This test is gated by the applicable
management TUI feature.

The test exercises:

```text
App

HttpBackend

Actual management client

Actual HTTP server

ManagementService

LiveApplication

Dedicated processing pool
```

It submits a reviewed worker resize through
the backend.

The UI confirms the returned plan.

The test observes actual processing worker
resize completion.

It then closes the UI backend and checks
that the daemon remains serving.

This is valuable because it verifies
the actual administrative integration
rather than only a simulated response.

---

## 139. Existing Verification Limitations

The inspected TUI-specific verification
does not independently establish complete
coverage of:

- Actual terminal raw-mode lifecycle.
- Alternate-screen restoration after
  every failure.
- SIGINT and SIGTERM handling.
- Interactive terminal usability.
- Long-running lease renewal.
- Daemon replacement during editing.
- Stale detailed integrity attribution.
- Concurrent overview response ordering.
- Full update-channel shutdown.
- Unknown administrative mutation recovery.
- Large catalogue navigation.
- Large graph presentation.
- Long-running UI memory use.

No additional executable verification was
performed during this review.

The existing tests should be expanded
around the actual identified ownership and
state-management boundaries.

---

## 140. Current Implementation Status

The following classifications describe the
inspected implementation.

| Capability | Current status |
|---|---|
| Standalone Rust management TUI | Implemented |
| Canonical marketforge-live-tui executable | Implemented |
| Compatibility executable alias | Implemented |
| Independent daemon operation | Implemented |
| Management HTTP client integration | Implemented |
| Terminal raw-mode handling | Implemented |
| Alternate-screen handling | Implemented |
| Terminal cleanup guard | Implemented |
| Scoped panic-hook restoration | Incomplete |
| Dedicated signal handling | Not established |
| Six principal screens | Implemented |
| Stable stream selection | Implemented with filtering inconsistency |
| Local stream-ID filtering | Implemented |
| Structured sortable stream table | Not implemented |
| Paginated stream inventory | Not implemented |
| Stream details | Implemented |
| Dependency navigation | Implemented |
| Detailed integrity request | Implemented |
| Correct detailed integrity attribution | Incomplete |
| Continuous detailed integrity refresh | Not implemented |
| Dedicated stream-specific metrics view | Incomplete |
| Dedicated stream-specific activity view | Incomplete |
| Source creation | Implemented |
| Instrument catalogue lookup | Implemented |
| Stable selected instrument identity | Incomplete |
| Merge creation | Implemented |
| Merge input ordering | Implemented |
| Guided Merge input selection | Not implemented |
| Convert creation | Implemented |
| Complete guided Convert settings | Incomplete |
| Derived editing | Implemented |
| Derived edit revision capture | Requires correction |
| Source identity editing | Intentionally unsupported |
| Reviewed administrative plans | Implemented |
| Explicit plan confirmation | Implemented |
| Complete plan review visibility | Incomplete |
| Role-aware action presentation | Incomplete |
| Desired-state editing | Implemented |
| Explicit cascade restart | Implemented |
| Explicit cascade-disable UI | Not implemented |
| Definition deletion | Implemented |
| Application shutdown action | Implemented with selection restriction |
| Dedicated processing worker resize | Implemented |
| Observation interval editing | Implemented |
| Continuous Settings refresh | Incomplete |
| Continuous Clients refresh | Incomplete |
| Temporary demand acquisition | Implemented |
| Temporary demand renewal | Implemented |
| Temporary demand release | Implemented |
| Local lease reconciliation | Incomplete |
| Daemon-instance lease reset | Partial |
| Stale mutation restrictions | Partial |
| Automatic administrative reconnection | Implemented |
| Complete daemon-instance state invalidation | Incomplete |
| Bounded ordinary request jobs | Implemented |
| Request correlation | Incomplete |
| Overview refresh coalescing | Not implemented |
| Unknown mutation resolution | Not implemented at UI level |
| Administrative operation inspection | Partial |
| Terminal control sanitation | Implemented |
| Bounded notification history | Implemented |
| Bounded complete backend shutdown | Not established |
| Tokyo Night visual design system | Not implemented in inspected TUI |
| Recording management | Not implemented |
| Global Resource Manager interface | Not implemented |
| Bootstrap administration | Not implemented |

---

## 141. Principal Confirmed Findings

The current management TUI contains several
source-level inconsistencies requiring
correction.

### Financial observation attribution

- Detailed integrity responses are not
  associated with their requested stream.
- Stream-specific Metrics displays global
  metrics.
- Stream-specific Activity displays global
  operations.
- Dependency labels do not completely
  distinguish Data and Reference inputs.

### Administrative correctness

- Derived edit forms do not retain the
  original expected definition revision.
- Catalogue selection is based on mutable
  template indices.
- Unknown mutation outcomes lose their
  structured recovery context.
- Shutdown incorrectly depends on selected
  stream availability.
- Some stale lease actions bypass the
  ordinary connected-state restriction.

### Observation freshness

- Settings are not continuously refreshed.
- Clients are not continuously refreshed.
- Concurrent overview completion can
  replace newer observations.
- The fixed stale threshold conflicts
  with supported management observation
  intervals.

### Lease ownership

- App and backend maintain duplicated
  lease populations.
- Old backend lease identities can remain
  after daemon replacement.
- Expired leases can remain in local
  renewal state.
- Successful renewal does not refresh
  the displayed lease representation.

These findings should receive targeted
regression verification.

---

## 142. Potential Failure Scenarios

The following scenarios are derived from
the inspected asynchronous ownership paths.

Their complete operational consequences
have not been reproduced during this
review.

### Backend shutdown

A full update channel can prevent the
backend from reaching its shutdown branch.

### Lease renewal coordination

Sequential slow renewals can delay other
backend command and notification handling.

### Concurrent observation replacement

A delayed overview can replace a newer
observation.

### Pending interaction replacement

A delayed preview can replace an unrelated
current modal.

### Lease cleanup

Multiple sequential release attempts can
extend local interface exit duration.

These should be verified using controlled
asynchronous test scenarios.

Do not classify every potential scheduling
scenario as an already observed production
failure.

---

## 143. Recommended Development Priorities

The existing TUI architecture should be
preserved.

The principal recommended development
sequence is:

### Priority 1 — Administrative correctness

Correct:

- Derived edit revision capture.
- Stable instrument selection.
- Stale mutation admission.
- Unknown mutation recovery.
- Application-wide shutdown selection.

### Priority 2 — Observation consistency

Establish:

- Stream-attributed detailed integrity.
- Ordered and correlated responses.
- Complete daemon-instance invalidation.
- Appropriate Settings refresh.
- Appropriate Clients refresh.
- Separate connectivity and freshness state.

### Priority 3 — Lease ownership

Consolidate local lease ownership.

Reconcile expired, released and obsolete
daemon-instance lease identities.

Bound renewal and cleanup execution.

### Priority 4 — Backend lifecycle

Establish cancellation-aware update delivery.

Verify bounded backend shutdown.

Preserve accepted server-side operation
ownership after client exit.

### Priority 5 — Interface structure

Introduce reusable screen, form and widget
boundaries where justified.

Improve navigation and viewport ownership.

Avoid an unnecessarily broad application
rewrite.

### Priority 6 — Financial workstation presentation

Improve:

- Stream tables.
- Catalogue selection.
- Dependency visualization.
- Integrity presentation.
- Operation tracking.
- Runtime resource visualization.
- Reviewed plan readability.

Apply the consistent MarketForge visual
design system.

### Priority 7 — Future runtime integration

Extend the interface alongside completed:

- Automatic financial recording.
- Global Resource Manager.
- Bootstrap.
- Additional supported administrative
  capabilities.

Do not create speculative UI controls for
unimplemented runtime behavior.

---

## 144. Architectural Decisions To Preserve

Several existing decisions are important.

### Standalone administrative process

The TUI remains independent of the daemon.

### Existing management API ownership

Administrative actions use the management
service rather than direct runtime
mutation.

### Typed action representation

The UI constructs the existing portable
management action models.

### Reviewed disruptive operations

Administrative impact is reviewed before
explicit confirmation.

### Asynchronous HTTP execution

Rendering does not directly perform
network or financial execution.

### Read-only observation

Opening and navigating the TUI does not
acquire market demand.

### Temporary activation ownership

Short-lived runtime activation uses
management leases.

### Independent interface exit

Closing the TUI does not shut down the
financial daemon.

### Existing financial metadata authority

Source creation uses authoritative
instrument catalogue information.

### Terminal sanitation

Externally supplied names and diagnostics
are sanitized before rendering.

These properties should remain intact
during usability and architecture
improvements.

---

## 145. Inspection Limitations

This document was produced against the
specified GitHub revision.

The following were not performed:

- Fresh Rust compilation.
- Management TUI unit or integration tests.
- Actual terminal application execution.
- Interactive usability testing.
- Terminal screenshot verification.
- PTY lifecycle testing.
- Long-running lease renewal testing.
- Backend saturation reproduction.
- Daemon replacement reproduction.
- Concurrent administrative edit reproduction.
- Large financial graph measurements.
- TUI CPU or memory measurements.

The identified inconsistencies originate
from inspected source paths.

The potential asynchronous failure scenarios
require targeted executable verification.

The proposed module organization and
development priorities are recommendations.

They are not an already approved
implementation plan.

---

## 146. Architectural Conclusion

MarketForge already contains a functional
standalone management TUI architecture.

The existing implementation establishes:

```text
Operator input
      ↓
Local application state
      ↓
Typed administrative intent
      ↓
Asynchronous HTTP backend
      ↓
MarketForgeManagementClient
      ↓
Authenticated ManagementService
      ↓
LiveApplication
      ↓
Authoritative runtime execution
```

The most important underlying architectural
boundaries are already present.

The TUI can:

- Inspect financial streams.
- Navigate dependencies.
- Create Sources.
- Create Merge definitions.
- Create Convert definitions.
- Edit Derived definitions.
- Review administrative changes.
- Modify desired activation state.
- Request stream restart.
- Request definition deletion.
- Acquire temporary activation ownership.
- Resize dedicated processing workers.
- Modify supported configuration.
- Observe administrative notifications.
- Request daemon shutdown.

However, the current TUI remains an early
administrative interface compared with the
underlying financial infrastructure.

Its principal weaknesses concern:

```text
Asynchronous UI state consistency

Administrative interaction identity

Observation freshness

Temporary lease ownership

Operation completion presentation

Visual usability
```

The appropriate development direction is not
to recreate the management client, management
API or Live runtime.

It is to make the existing TUI a reliable,
structured and visually consistent
administrative frontend.

Preserve Ratatui.

Preserve the existing management authority.

Correct financial observation attribution.

Correct administrative state ownership.

Complete bounded UI lifecycle behavior.

Then improve the presentation architecture
and extend it alongside genuinely completed
Live capabilities.
