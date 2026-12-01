# 16 — Management API

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the existing MarketForge Live
administrative control plane.

It examines:

- Management service architecture.
- HTTP transport.
- Authentication.
- Authorization.
- Administrative protocol.
- Runtime observation.
- Stream definition management.
- Instrument catalogue integration.
- Reviewed change plans.
- Revision-based concurrency control.
- Idempotency.
- Administrative operation ownership.
- PostgreSQL persistence.
- Dynamic graph transitions.
- Temporary demand leases.
- Processing worker resizing.
- Runtime configuration editing.
- Server-Sent Events.
- Standalone Rust management client.
- Resource limits.
- Failure handling.
- Shutdown coordination.
- Existing verification.
- Current implementation limitations.

The findings are based on source inspection.

No fresh compilation, test execution, database connection
or actual management server execution was performed.

---

## 2. Architectural Purpose

The management subsystem provides administrative access
to the existing MarketForge Live application.

It allows operators to inspect and modify supported
runtime behavior without directly owning the underlying
financial execution infrastructure.

Conceptually:

```text
Operator
    │
    ├── Management TUI
    ├── Rust management client
    └── Other HTTP client
             │
             ▼
       Management API
             │
             ▼
       ManagementService
             │
             ▼
       LiveApplication
             │
             ├── Stream registry
             ├── Demand registry
             ├── StreamRouter
             ├── Source supervision
             └── Processing service
```

The management subsystem does not independently implement:

- Exchange connectivity.
- Financial normalization.
- Trade recovery.
- Order-book synchronization.
- Merge.
- Convert.
- Financial publication.

It invokes the existing runtime authorities.

---

## 3. Source Organization

The principal implementation resides within:

```text
engine/src/live/management/
├── mod.rs
│
├── protocol/
│   ├── mod.rs
│   └── definitions/
│       ├── derived.rs
│       ├── identity.rs
│       ├── model.rs
│       ├── persisted.rs
│       ├── validation.rs
│       └── mod.rs
│
├── service/
│   ├── auth.rs
│   ├── config_file.rs
│   ├── planning.rs
│   ├── storage.rs
│   ├── views.rs
│   └── mod.rs
│
├── http/
│   ├── connection.rs
│   └── mod.rs
│
├── client/
│   └── mod.rs
│
└── tui/
```

Application composition resides within:

```text
engine/src/live/application/managed.rs
```

Persistent definition operations reside within:

```text
engine/src/live/stream/persistence/repository.rs
```

Existing management verification resides within:

```text
engine/tests/live/management/
├── client.rs
├── main.rs
├── support.rs
└── tui.rs
```

The management TUI will be examined separately
in document 17.

---

## 4. Architectural Ownership

The management architecture contains several
distinct authorities.

| Component | Responsibility |
|---|---|
| Management protocol | Portable administrative contracts |
| Credentials | Authenticate configured identities |
| Principal | Represent authenticated administrative authority |
| ManagementService | Own accepted administrative operations |
| ManagementHandle | Expose service operations and observations |
| DefinitionStore | Persist supported definition changes |
| ManagementHttpServer | Authenticated HTTP transport |
| LiveApplication | Own actual financial runtime transitions |
| Management client | Invoke administrative interfaces |
| Management TUI | Present observations and operator actions |

The management HTTP adapter does not directly
operate on PostgreSQL or processing workers.

It delegates through the management service.

This is already an important architectural
separation.

---

## 5. Data Plane Versus Administrative Control Plane

MarketForge currently exposes two independent
communication interfaces.

```text
Financial data plane

    Unix domain socket
    CBOR
    Financial publications
    Financial integrity evidence

Administrative control plane

    Loopback HTTP
    JSON
    Administrative requests
    Runtime observations
    Server-Sent Events
```

The financial interface is intended for market-data
consumers.

The management interface is intended for operators
and administrative applications.

Management SSE does not replace financial
streaming.

For example:

```text
Management notification:
    Source runtime changed.

Financial publication:
    Accepted BTCUSDT trade.
```

These belong to different communication contracts.

Do not route continuous high-volume financial
observations through the management notification
interface.

---

## 6. Cargo Feature Boundaries

The existing Cargo feature declarations include:

```toml
management-api = [
    "live",
    "dep:axum",
    "dep:tokio-stream",
    "dep:toml_edit"
]

management-client = [
    "dep:reqwest",
    "dep:tokio",
    "dep:futures-util"
]

management-tui = [
    "management-client",
    "monitor-tui"
]
```

The management protocol remains available independently
of the complete Live runtime.

The management client does not require:

- Exchange acquisition.
- PostgreSQL.
- Financial recovery.
- Dedicated processing workers.
- Historical processing.

The management HTTP server requires the Live
runtime and its applicable Unix platform support.

This provides a useful separation between the
server and external administrative applications.

---

## 7. Public Interfaces

The principal management client is available through:

```rust
marketforge_engine::live::management::client
```

A shorter re-export is also available:

```rust
marketforge_engine::client::management
```

Portable protocol representations are exposed through:

```rust
marketforge_engine::management_protocol
```

The server-side management service exposes applicable:

```rust
ManagementService

ManagementHandle

Principal

Credentials

DefinitionStore

PostgresDefinitionStore

MemoryDefinitionStore

UnavailableDefinitionStore
```

These interfaces provide the foundation for
independent administrative integrations.

A management application does not need to import
the complete internal financial execution graph.

---

## 8. ManagedLiveApplication

The principal application composition is:

```rust
pub struct ManagedLiveApplication {
    http: ManagementHttpServer,
    management: ManagementService,
    runtime: LiveApplication,
}
```

The managed owner combines:

- Existing financial runtime.
- Administrative operation service.
- HTTP transport.

Conceptually:

```text
ManagedLiveApplication
│
├── LiveApplication
│       Financial execution
│
├── ManagementService
│       Administrative authority
│
└── ManagementHttpServer
        External administrative transport
```

The managed application does not create another
StreamRouter, another processing pool or another
financial acquisition runtime.

---

## 9. Management Service

The principal service owner is:

```rust
ManagementService
```

Its shared access interface is:

```rust
ManagementHandle
```

The service owns applicable:

- Administrative plans.
- Accepted operations.
- Idempotency records.
- Demand leases.
- Notification history.
- Configuration revisions.
- Definition persistence access.
- Runtime mutation coordination.
- Shutdown coordination.

The HTTP interface and trusted Rust embedders
can access the same service authority.

The management service remains responsible for
authorization even when a request does not originate
from HTTP.

---

## 10. Daemon Instance Identity

Each management service creates a daemon-instance
identity from a randomly generated 128-bit value.

The identity is represented as hexadecimal text.

Administrative plans, operations and leases use
identities associated with that instance.

For example:

```text
<instance>-plan-1

<instance>-op-2

<instance>-lease-3
```

The corresponding internal counter uses checked
progression.

The daemon-instance identity distinguishes:

```text
Administrative state from the current daemon

Administrative state from a previous daemon
```

Administrative plans, operations, idempotency records
and leases are process-local.

They are not restored from PostgreSQL during
ordinary daemon restart.

---

## 11. HTTP Transport

The management HTTP server is implemented using Axum.

Relevant implementation:

```text
management/http/mod.rs

management/http/connection.rs
```

The server binds through:

```rust
ManagementHttpServer::bind(
    address,
    management_handle,
    credentials,
)
.await
```

The HTTP adapter is responsible for:

- Connection admission.
- Request admission.
- Bearer authentication.
- Request-body limits.
- Request deadlines.
- Response serialization.
- HTTP error mapping.
- SSE delivery.
- Listener shutdown.

Financial and administrative execution remains
inside the existing service owners.

---

## 12. Loopback-Only Management Interface

The current management server explicitly requires
a loopback IP address.

Examples:

```text
127.0.0.1:8080

[::1]:8080
```

An ephemeral local listener can also be configured
using port zero, subject to the previously identified
general configuration validation inconsistency.

Non-loopback addresses are rejected.

The current interface does not provide:

- Native remote administrative deployment.
- HTTPS termination.
- TLS client authentication.
- OAuth.
- External identity-provider integration.
- Multi-tenant remote access.

These are explicit deployment boundaries.

The current intended operation is authenticated
local administration.

Do not expose the interface remotely without
establishing an appropriate security architecture.

---

## 13. Authentication Configuration

The management service supports startup credentials
from an environment variable or a credential file.

The default environment variable is:

```text
MARKETFORGE_MANAGEMENT_CREDENTIALS
```

An explicit credential-file path takes precedence.

For example:

```toml
[control.management]
credentials_file = "/private/path/credentials.json"
```

The credential representation is a JSON array.

Illustrative structure:

```json
[
  {
    "identity": "local-operator",
    "role": "operator",
    "token": "<random-private-token>"
  },
  {
    "identity": "local-administrator",
    "role": "administrator",
    "token": "<different-random-private-token>"
  }
]
```

The placeholders above are not valid production
credentials.

Actual secrets must be generated and stored securely.

---

## 14. Credential Validation

The existing credential loader enforces:

| Resource | Current limit |
|---|---:|
| Credential document | 64 KiB |
| Credential entries | 128 |
| Principal identity | 128 bytes |
| Token minimum length | 24 bytes |
| Token maximum length | 256 bytes |

The credential population must not be empty.

Duplicate tokens are rejected.

Duplicate principal identities are rejected.

Principal identities must be nonempty and must
not contain control characters.

The loader rejects invalid credential documents
rather than starting an unauthenticated management
server.

---

## 15. Credential File Security

On Unix platforms, the credential loader checks
the supplied file metadata.

The file must be:

- A regular file.
- Within the configured size bound.
- Inaccessible to group and other users through
  its permission bits.

A symbolic link at the credential filename is
rejected by the regular-file check.

A typical credential-file permission mode is:

```text
0600
```

The implementation does not independently establish
a complete filesystem security policy for every
ancestor directory and concurrent filesystem mutation.

Credential storage and daemon deployment must still
use appropriately controlled filesystem locations.

---

## 16. Bearer Authentication

Every protected management HTTP request uses:

```text
Authorization: Bearer TOKEN
```

The HTTP guard extracts the supplied token and
authenticates it against the startup credential
population.

Successful authentication produces:

```rust
Principal
```

The authenticated principal is supplied to the
corresponding service operation.

The implementation performs a fixed-width
comparison over the supported maximum token
length for each examined credential.

However, it returns when a matching credential
is found.

This should not be described as a formally
verified constant-time authentication implementation.

The current design avoids ordinary direct
credential-string comparison and redacts
credentials from standard authentication errors.

---

## 17. Administrative Roles

The management protocol defines:

```rust
pub enum Role {
    Viewer,
    Operator,
    Administrator,
}
```

The role model is ordered.

Higher roles satisfy applicable lower-role
requirements.

### Viewer

Can inspect administrative observations.

### Operator

Can inspect observations and execute supported
non-administrator administrative mutations.

### Administrator

Can additionally perform destructive and
daemon-wide administrative operations.

The role model does not currently provide
custom permission sets or per-stream access
policies.

---

## 18. Authorization Matrix

The current implemented authorization contract
includes:

| Operation | Minimum role |
|---|---|
| Read overview | Viewer |
| Read streams | Viewer |
| Read integrity | Viewer |
| Read runtime | Viewer |
| Read clients | Viewer |
| Read configuration | Viewer |
| Read operations | Viewer |
| Read notifications | Viewer |
| Search instrument templates | Viewer |
| Create Source | Operator |
| Create Derived | Operator |
| Edit Derived | Operator |
| Change desired state | Operator |
| Restart stream | Operator |
| Resize processing workers | Operator |
| Change observation interval | Operator |
| Acquire lease | Operator |
| Renew own lease | Operator |
| Release own lease | Operator |
| Force-release another owner's lease | Administrator |
| Delete stream definition | Administrator |
| Shut down daemon | Administrator |

Additional ownership and revision requirements
apply to individual operations.

The role requirement alone does not authorize
an otherwise invalid mutation.

---

## 19. Trusted In-Process Principals

The service exposes:

```rust
Principal::trusted(...)
```

This supports trusted Rust application embedding.

For example:

```text
Application embeds ManagementService directly.

Application establishes its own trusted identity
boundary.

Application constructs a Principal.
```

This interface is not intended as an unauthenticated
network access mechanism.

The HTTP adapter establishes the principal through
credential authentication.

Authorization checks remain inside the management
service.

This separation allows service-level verification
without requiring every test to construct HTTP
transport.

---

## 20. Authentication Limitations

The current credential architecture is initialized
at startup.

It does not establish:

- Live credential rotation.
- Individual token expiration.
- Credential revocation without restart.
- Password authentication.
- Session management.
- Fine-grained permission policies.
- Persistent authentication audit history.

The current management requests are authenticated
stateless requests.

There is no durable administrative login session
associated with an HTTP connection.

These limitations are acceptable for some local
deployment models.

They require further development only when the
actual operational requirements demand it.

---

## 21. HTTP API Version

The management interface is exposed through:

```text
/api/v1/
```

The protocol uses structured JSON requests and
responses.

It does not accept arbitrary administrative
scripts or shell commands.

Administrative actions are represented by typed
Rust request models with corresponding Serde
serialization.

The protocol version is primarily represented
through the HTTP route namespace.

The current implementation does not provide
multiple simultaneously maintained management
API versions.

---

## 22. Implemented HTTP Endpoints

### Observation endpoints

| Method | Path |
|---|---|
| GET | /api/v1/overview |
| GET | /api/v1/capabilities |
| GET | /api/v1/instruments |
| GET | /api/v1/streams |
| GET | /api/v1/streams/{id} |
| GET | /api/v1/streams/{id}/integrity |
| GET | /api/v1/runtime |
| GET | /api/v1/clients |
| GET | /api/v1/activity |
| GET | /api/v1/config |
| GET | /api/v1/operations |
| GET | /api/v1/operations/{id} |
| GET | /api/v1/events |

### Reviewed change endpoints

| Method | Path |
|---|---|
| POST | /api/v1/change-plans |
| GET | /api/v1/change-plans/{id} |
| POST | /api/v1/change-plans/{id}/apply |

### Temporary demand endpoints

| Method | Path |
|---|---|
| POST | /api/v1/demand-leases |
| POST | /api/v1/demand-leases/{id}/renew |
| DELETE | /api/v1/demand-leases/{id} |

The administrative mutation architecture deliberately
avoids introducing a separate endpoint for every
individual financial operation.

Most persistent and disruptive changes participate
in the reviewed-plan workflow.

---

## 23. Management Error Representation

The principal error representation is:

```rust
pub struct ManagementError {
    pub code: String,
    pub detail: String,
    pub correlation_id: String,
}
```

The service generates a correlation identity.

Diagnostic text is bounded and control characters
are removed.

The HTTP response also exposes the correlation
identity through:

```text
x-correlation-id
```

This provides a useful foundation for associating
administrative failures with diagnostic observations.

The correlation ID is not a durable operation
identity.

It is also not a complete distributed tracing
implementation.

---

## 24. HTTP Error Mapping

Representative HTTP status mappings include:

| Error code | HTTP status |
|---|---:|
| unauthorized | 401 |
| forbidden | 403 |
| not_found | 404 |
| capacity | 429 |
| too_large | 413 |
| stale_plan | 409 |
| revision_conflict | 409 |
| idempotency_conflict | 409 |
| config_conflict | 409 |
| shutting_down | 503 |
| request_timeout | 408 |

Other service errors generally become HTTP 400.

The adapter also converts applicable ordinary
route and extraction errors into the management
error representation.

This allows consumers to inspect structured error
codes instead of relying exclusively on HTTP
status numbers.

---

## 25. HTTP Connection Management

The server uses a custom bounded listener.

Each admitted connection retains a semaphore
permit for its applicable lifetime.

The default maximum connection population is:

```text
128
```

When connection capacity is exhausted, the
listener does not retain an unlimited population
of waiting application-owned connections.

The accepted socket can be discarded.

This means a rejected connection may observe
transport failure rather than a structured
HTTP error response.

The connection wrapper also requests:

```text
TCP_NODELAY

Socket send buffer:
    65536 bytes
```

The operating system determines the actual
resulting socket-buffer allocation.

The configured send-buffer request should not
be interpreted as an exact process-memory
reservation.

---

## 26. Request Admission

The HTTP guard uses a separate semaphore for
concurrent request execution.

The default maximum concurrent request
population is:

```text
64
```

This is distinct from the maximum number of
retained HTTP connections.

For example:

```text
128 HTTP connections

64 concurrently admitted request handlers
```

An available connection does not independently
guarantee that another request can be admitted.

Request-capacity exhaustion produces an
explicit capacity response.

SSE observers additionally have their own
admission population.

---

## 27. Request And Response Limits

The default management request-body limit is:

```text
64 KiB
```

The default JSON response limit is:

```text
4 MiB
```

The HTTP guard reads the request body within
the configured size limit.

Administrative action validation also checks the
serialized action size.

JSON responses are serialized through a bounded
writer.

An oversized response fails explicitly rather
than indefinitely extending the response buffer.

### Qualification

The bounded response writer constrains the encoded
JSON output.

It does not independently constrain every intermediate
view allocation constructed before serialization.

For example, a complete overview can allocate a
substantial stream-view population before the
response writer rejects its encoded size.

This distinction matters for future global
resource accounting.

---

## 28. HTTP Deadlines

The default request timeout is:

```text
10000 milliseconds
```

The HTTP middleware applies an applicable
deadline to:

- Request body reading.
- Request extraction.
- Handler execution.

The custom connection wrapper separately
implements socket read and write-progress
deadlines.

A blocked network writer cannot indefinitely
retain ordinary management delivery ownership.

However, an HTTP request timeout does not
automatically cancel an already accepted
administrative operation.

This is an important distinction in the current
management architecture.

---

## 29. Read-Only Observation Contract

Reading administrative views does not acquire
financial market-data demand.

For example:

```text
GET /api/v1/streams

GET /api/v1/overview

GET /api/v1/streams/btc/integrity
```

must not independently start an OnDemand Source.

Opening a management notification stream also
does not acquire market-data demand.

Conceptually:

```text
Observe stream
    No activation ownership.

Acquire demand lease
    Explicit activation ownership.

Subscribe to financial stream
    Explicit consumer ownership.
```

This behavior is particularly important for the
management TUI.

Simply navigating the TUI must not accidentally
start a large financial workload.

---

## 30. Overview Representation

The principal overview response contains:

```rust
pub struct Overview {
    pub daemon_instance: String,
    pub observation_unix_ms: String,
    pub graph_revision: String,
    pub config_revision: String,
    pub event_cursor: String,
    pub serving: bool,
    pub shutting_down: bool,
    pub streams: Vec<StreamView>,
    pub pool: PoolView,
    pub metrics: Option<serde_json::Value>,
    pub operations: Vec<Operation>,
    pub consistency: String,
}
```

The overview combines observations from several
existing runtime services.

It includes the most recent applicable 32
retained administrative operations.

It does not independently recalculate financial
market observations.

Metrics originate from the existing completed
application metrics collector.

---

## 31. Overview Consistency

The overview captures its notification cursor
before independently sampling the corresponding
runtime views.

The response explicitly describes its consistency as:

```text
Independently sampled services.
```

This is important.

The management overview is not one globally atomic
snapshot of every runtime subsystem.

For example:

```text
Graph observation:
    Revision N

Processing pool observation:
    Current worker state

Metrics observation:
    Last completed collection interval
```

These observations can originate from slightly
different execution boundaries.

Consumers must inspect applicable:

- Observation timestamps.
- Runtime generations.
- Graph revisions.
- Configuration revisions.
- Metrics availability.

Do not infer globally synchronized financial
state from one management overview response.

---

## 32. Stream Inspection

The management stream view includes:

```rust
pub struct StreamView {
    pub stream_id: String,
    pub definition: PersistedStreamDefinition,
    pub runtime: String,
    pub generation: String,
    pub readiness: String,
    pub reason: Option<String>,
    pub inputs: Vec<String>,
    pub reference_inputs: Vec<String>,
    pub dependents: Vec<String>,
    pub direct_owners: Vec<String>,
    pub why_running: Vec<String>,
    pub last_data_age_ms: Option<String>,
    pub integrity: serde_json::Value,
}
```

This representation combines applicable:

- Persistent financial definition.
- Runtime lifecycle.
- Runtime generation.
- Financial readiness.
- Failure diagnostics.
- Dependency relationships.
- Demand ownership.
- Integrity summary.

The management view does not introduce another
authoritative runtime state machine.

It projects existing runtime and financial
observations.

---

## 33. Runtime Readiness Reasons

The stream view attempts to explain why a stream
is not ready.

Applicable reasons include:

```text
Definition disabled.

No current demand or AlwaysOn requirement.

Required input is not ready.

Required reference is not ready.

Source is awaiting financial data.

Source runtime failed.

Replacement execution is starting.
```

This is more useful than exposing only:

```text
Running

Not running
```

For example, a Convert operation may remain
unready because its reference stream has not
established an applicable financial price.

The view can identify the corresponding dependency.

However, its observations remain independently
sampled.

They are not an atomic proof of complete dependency
health.

---

## 34. Why A Stream Is Running

The management view exposes applicable activation
reasons.

For example:

```text
Always on

Direct demand owners

Required by merged_btc

Required by converted_btc
```

The view retains up to 32 direct owner descriptions,
with an explicit indication when additional owners
are omitted.

The underlying activation authority remains:

```text
DemandRegistry

StreamGraph

LifecyclePlanner
```

The displayed explanation is a bounded observation.

It must not become a second independent mechanism
for deciding whether a stream should run.

---

## 35. Integrity Inspection

The management interface exposes dedicated
financial integrity inspection.

Relevant endpoint:

```text
GET /api/v1/streams/{id}/integrity
```

The response includes applicable:

- Current integrity view.
- Retained Source observations.
- History truncation.
- Scope information.
- Runtime generation evidence.

The ordinary stream view contains a smaller
integrity summary.

That summary retains at most 16 Source entries
and reports applicable scope truncation.

The dedicated integrity endpoint provides a
more detailed bounded observation.

Neither interface establishes a complete durable
financial incident archive.

The existing Router remains the financial
integrity observation authority.

---

## 36. Missing Last-Data Age

The stream view contains:

```rust
last_data_age_ms: Option<String>
```

However, the inspected implementation currently
constructs this field as:

```rust
last_data_age_ms: None
```

This is a confirmed observation limitation.

The management interface therefore does not
currently establish an authoritative per-stream
last-data-age measurement through this field.

### Recommended remaining work

Define the applicable measurement boundary.

Potential meanings include:

```text
Time since last native exchange observation

Time since last normalized observation

Time since last accepted financial publication

Time since last delivered consumer event
```

These are not equivalent.

The management interface should expose the actual
measured quantity rather than an invented generic
data-age value.

---

## 37. Runtime And Processing Pool View

The management runtime endpoint exposes:

```rust
PoolView
```

Its applicable information includes:

- Resize revision.
- Requested worker target.
- Actual live workers.
- Starting workers.
- Retiring workers.
- Executing processor turns.
- Resize progress.
- Resize failure.
- Saved startup worker target.
- Registered processors.
- Ready processors.
- Retained payload events.
- Retained payload bytes.

This is an existing administrative interface to
the dedicated processing runtime.

It does not represent the complete process
thread population.

For example:

```text
Dedicated processing workers:
    8
```

does not independently establish that the
entire MarketForge process contains eight
operating-system threads.

---

## 38. Client And Consumer Inspection

The management clients endpoint exposes applicable:

- Router consumer descriptions.
- Temporary demand leases.
- Management HTTP connection count.
- SSE observer count.

The Router consumer view is bounded to 128
returned entries.

Additional consumers are represented through
a truncation indicator.

The endpoint distinguishes management HTTP
connections from financial streaming ownership.

For example:

```text
Management HTTP connection
    Administrative observation.

Unix streaming subscription
    Financial consumer demand.

Manual lease
    Temporary activation ownership.
```

These are different runtime entities.

---

## 39. Pagination

The principal management pagination request is:

```rust
pub struct PageRequest {
    pub after: Option<String>,
    pub limit: Option<usize>,
    pub filter: Option<String>,
}
```

The response contains:

```rust
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}
```

Current general pagination limits include:

```text
Default page size:
    64

Maximum page size:
    128

Maximum after-key length:
    4096 bytes

Maximum filter length:
    256 bytes
```

The generic page helper orders entries by their
string identity.

The filter performs substring matching against
that identity.

The continuation key is exclusive.

Pagination does not establish a historical
immutable snapshot across several requests.

Concurrent graph and operation changes can
affect subsequent pages.

---

## 40. Management Numeric Representation

The management interface preserves applicable
large integer identities using decimal strings.

Examples include:

```text
Runtime generations

Graph revisions

Pool revisions

Configuration revisions

Notification cursors

Observation timestamps
```

The generic metrics and integrity conversion
helper recursively converts applicable integer
JSON numbers into strings.

The portable definition request structures still
contain their existing typed integer and decimal
representations.

Consequently, not every numeric field in every
management response is a string.

Cross-language consumers must follow the
individual protocol field contracts.

Do not convert financial decimal values or large
integer positions through ordinary floating-point
representations unnecessarily.

---

## 41. Capability Discovery

The management capabilities response contains:

```rust
pub struct Capabilities {
    pub daemon_instance: String,
    pub role: Role,
    pub actions: Vec<String>,
    pub source_templates: Vec<CreateSourceStreamRequest>,
    pub limitations: Vec<String>,
}
```

The response identifies the authenticated role
and supported action families.

The current action list is not filtered
individually according to the principal's role.

For example, a Viewer can receive a capability
description that includes administrative action
names.

The corresponding service authorization checks
still prevent unauthorized execution.

### Consumer requirement

Do not interpret the returned action-name list as
a principal-specific authorization grant.

The authenticated role and actual operation
validation remain authoritative.

---

## 42. Source Template Discovery

The management interface provides two related
Source template mechanisms.

### Existing restored definitions

The capabilities response can expose templates
from up to 128 existing Source definitions.

### Instrument catalogue lookup

The dedicated endpoint:

```text
GET /api/v1/instruments
```

queries the configured definition store for
authoritative Source templates.

These mechanisms serve different purposes.

The first describes already known runtime
definitions.

The second supports constructing new Source
definitions using the existing instrument
catalogue.

---

## 43. PostgreSQL Instrument Catalogue Integration

The production template lookup delegates to:

```rust
StreamDefinitionRepository::management_templates(...)
```

The inspected query combines:

```text
catalog.instruments

catalog.exchanges

catalog.instrument_specs
```

It obtains applicable:

- Instrument ID.
- Native symbol.
- Exchange identity.
- Market category.
- Instrument type.
- Base asset.
- Quote asset.
- Settlement asset.
- Quantity denomination.
- Contract value.
- Contract denomination asset.

The query filters using the instrument symbol
and orders the resulting population.

The maximum returned population is 128.

The resulting request is validated using the
existing Source definition contract.

The default template channel is:

```text
trades
```

A consumer can subsequently select the supported
desired financial channel.

The management subsystem does not independently
invent missing contract specifications.

---

## 44. Catalogue Lookup Limitations

The dedicated instrument lookup is a bounded
search operation.

It does not currently provide the complete Forge
catalogue browsing and filtering architecture.

The inspected HTTP handler uses:

```text
filter

limit
```

but does not consume the general pagination
`after` field.

The response is a bounded template vector rather
than a `Page<Template>` containing a continuation
key.

Consequently, the endpoint does not provide full
cursor-based browsing of a large catalogue.

The current PostgreSQL implementation also validates
each returned row as a supported Source request.

An unsupported catalogue row can cause the
complete lookup result to fail instead of
returning only supported rows.

### Recommended remaining work

Establish catalogue discovery behavior for:

- Multiple exchanges.
- Multiple market categories.
- Unsupported instrument types.
- Missing specifications.
- Large symbol populations.
- Compiled exchange profile availability.

Reuse the existing authoritative instrument
catalogue.

Do not create a second independently maintained
financial instrument registry inside management.

---

## 45. DefinitionStore Abstraction

Administrative persistence is represented through:

```rust
pub trait DefinitionStore {
    fn durable(&self) -> bool;

    fn templates(...);

    fn save(...);
}
```

The service does not independently implement
PostgreSQL transactions.

It delegates to the configured definition store.

The existing implementations include:

```text
PostgresDefinitionStore

MemoryDefinitionStore

UnavailableDefinitionStore
```

This separation supports deterministic testing
and application embedding while preserving
production persistence ownership.

---

## 46. Production Definition Store

The production implementation is:

```rust
PostgresDefinitionStore
```

It wraps the existing:

```rust
StreamDefinitionRepository
```

The store reuses the established persistent
definition and Source registration infrastructure.

Database errors are translated into bounded
management error representations.

For example:

```text
revision_conflict

already_exists

not_found

has_dependents

source_registration_mismatch

persistence_failed
```

Unexpected database failures use redacted
diagnostics.

The management service does not require HTTP
consumers to understand internal SQL errors.

---

## 47. Non-Durable Definition Store

The existing:

```rust
MemoryDefinitionStore
```

supports explicit test and embedding scenarios.

It maintains an in-memory population of
persistent-definition representations.

It also supports injected storage failure.

This allows tests to verify:

```text
Storage fails.

Runtime graph must not be incorrectly replaced.

Operation must report failure.
```

The memory store explicitly reports:

```text
durable = false
```

It is not an automatic production fallback.

An operation's `saved` flag therefore needs to
be interpreted together with the actual
configured persistence backend.

Saving to a test memory store does not establish
durable PostgreSQL persistence.

---

## 48. Unavailable Definition Store

The daemon's explicit empty-definition diagnostic
mode can use:

```rust
UnavailableDefinitionStore
```

This store rejects definition writes.

It does not silently persist new definitions
inside a temporary in-memory catalogue.

The implementation returns:

```text
persistence_unavailable
```

when attempting a save.

### Observation limitation

The unavailable store inherits the default
template lookup implementation, which returns
an empty vector.

Consequently, diagnostic-mode catalogue lookup
does not independently distinguish:

```text
No matching instruments
```

from:

```text
Instrument catalogue persistence unavailable
```

through that result alone.

A future catalogue observation contract should
make that availability distinction explicit.

---

## 49. Administrative Action Representation

The existing administrative protocol defines:

```rust
pub enum Action {
    CreateSource { ... },

    CreateDerived { ... },

    EditDerived { ... },

    SetDesired { ... },

    Restart { ... },

    Delete { ... },

    ResizeWorkers { ... },

    SetObservationInterval { ... },

    Shutdown,
}
```

The serialized action uses a textual discriminator.

For example:

```json
{
  "action": "resize_workers",
  "workers": 8,
  "save": false
}
```

Actions use typed administrative contracts.

The server does not execute arbitrary expressions
supplied by the caller.

Unknown action fields are rejected by the
applicable strict deserialization model.

---

## 50. Reviewed Change Plans

One of the most important architectural properties
of the existing management subsystem is its
reviewed-plan workflow.

Conceptually:

```text
Administrative intent
          ↓
Preview
          ↓
Validated ChangePlan
          ↓
Operator review
          ↓
Explicit apply
          ↓
Accepted operation
          ↓
Owned execution
          ↓
Final operation outcome
```

The preview operation does not independently
persist a financial definition or start a
runtime transition.

It constructs and retains a bounded proposed
change plan.

The apply operation subsequently verifies that
the reviewed plan remains applicable.

This separates administrative intent from
actual execution.

---

## 51. ChangePlan Representation

The principal representation is:

```rust
pub struct ChangePlan {
    pub id: String,
    pub daemon_instance: String,
    pub action: Action,
    pub graph_revision: String,
    pub pool_revision: String,
    pub config_revision: String,
    pub demand_revision: Option<String>,
    pub affected_streams: Vec<String>,
    pub transitions: Vec<String>,
    pub continuity_impact: String,
    pub persistence: String,
    pub warnings: Vec<String>,
    pub expires_in_seconds: u64,
}
```

The plan preserves:

- The exact proposed action.
- Relevant runtime revision boundaries.
- Affected financial streams.
- Expected runtime transition behavior.
- Financial continuity implications.
- Persistence behavior.
- Applicable warnings.
- Expiration policy.

The plan is not a completed administrative
operation.

It is a reviewed proposal tied to the current
daemon and runtime state.

---

## 52. Preview Validation

The preview process performs applicable:

- Role authorization.
- Mutation availability checks.
- Action size validation.
- Definition validation.
- Dependency validation.
- Current revision observation.
- Affected-stream resolution.
- Runtime compatibility validation.
- Demand compatibility validation.
- Resource capacity validation.

For persistent changes, it constructs the
candidate replacement graph.

The candidate graph is checked before being
retained as an administrative plan.

For example:

```text
Create Merge
    Inputs must exist.
    Operation settings must be valid.
    Dependency graph must remain acyclic.
    Processing limits must permit the operation.
```

The management service reuses the existing
financial definition validation.

It does not maintain a second independent
Merge or Convert request schema.

---

## 53. Plan Ownership And Expiration

Each retained plan has:

```text
Plan identity

Preview owner

Creation time

Reviewed action
```

The default plan lifetime is:

```text
60 seconds
```

The default retained plan capacity is:

```text
128
```

Expired plans are removed when preview admission
performs its cleanup.

A retained expired plan cannot be applied.

The plan owner normally controls retrieval and
application.

An administrator can inspect another principal's
retained plan.

However, initial apply still requires the
original preview owner.

### Qualification

The returned `expires_in_seconds` field contains
the configured plan lifetime.

Retrieving an existing plan does not recalculate
this field as its actual remaining lifetime.

Consumers should not treat it as a precise
remaining-time countdown.

---

## 54. Revision-Based Concurrency Control

The management plan captures applicable:

```text
Daemon instance

Graph revision

Processing pool revision

Management configuration revision

Demand revision
```

These revisions participate in stale-plan
detection.

Consider:

```text
Operator A previews a Derived edit.

Operator B changes the financial graph.

Operator A attempts to apply the earlier plan.
```

The earlier reviewed assumptions may no longer
be valid.

The service rejects the applicable stale plan.

This prevents an operator from blindly applying
a previously reviewed change against materially
different runtime state.

The operator must preview the new applicable
change again.

---

## 55. Demand Revision Significance

A financial definition may remain unchanged while
its runtime demand changes.

For example:

```text
Administrator previews deleting Source A.

No consumers currently require Source A.

A financial consumer subscribes to Source A.

Administrator applies the old deletion plan.
```

The graph revision may remain unchanged.

The demand revision has changed.

Disruptive administrative plans therefore capture
the applicable demand revision.

The earlier plan must not silently invalidate
newly established consumer ownership.

This is a particularly important correctness
property of the existing management architecture.

---

## 56. Conservative Revision Invalidation

The existing revision checker compares graph,
pool and management configuration revisions for
all applicable plans.

Consequently, an unrelated worker resize can
invalidate a previously reviewed definition plan.

Likewise, an unrelated graph modification can
invalidate a previously reviewed configuration
operation.

This is a conservative concurrency policy.

It simplifies administrative consistency.

However, it may produce unnecessary plan
invalidation under highly concurrent operation.

No actual operational bottleneck was established.

More granular revision dependencies should be
considered only if representative workloads
demonstrate a need.

---

## 57. Apply Admission

The apply request contains:

```rust
pub struct ApplyRequest {
    pub idempotency_key: String,
}
```

The action itself originates from the retained
reviewed plan.

The caller does not resubmit an arbitrary
replacement action while applying that plan.

The service checks applicable:

- Authentication and authorization.
- Preview ownership.
- Plan expiration.
- Current revisions.
- Idempotency compatibility.
- Active operation capacity.
- Retained operation history capacity.
- Command admission capacity.

A successfully accepted operation is retained
before its corresponding execution job is
dispatched.

The HTTP adapter returns:

```text
202 Accepted
```

This establishes administrative operation
acceptance.

It does not establish completion.

---

## 58. Administrative Idempotency

Idempotency is scoped by:

```text
Principal identity

Idempotency key
```

The key is bounded to 128 bytes and must not
contain control characters.

The service associates the key with:

```text
Reviewed plan

Action

Accepted operation identity
```

For example:

```text
Operator applies plan P with key K.

Operation O is accepted.

Operator loses the HTTP response.

Operator applies the same plan using key K.

Service returns operation O.
```

The operation is not executed twice merely
because the original response was lost.

Reusing the same key with incompatible parameters
produces an idempotency conflict.

The implementation can also recognize an
equivalent retained action associated with
another plan.

---

## 59. Idempotency Retention Boundary

The operation and idempotency histories are bounded.

When completed operations are evicted from the
retained history, their associated keys are
also removed.

Consequently, the current implementation does not
provide permanent exactly-once administrative
execution.

The idempotency contract is limited to:

```text
Current daemon instance

Retained operation and key history
```

Daemon restart establishes a new administrative
identity domain.

A consumer resolving a previously unknown mutation
must first establish whether it is communicating
with the same daemon instance.

Do not reuse a forgotten key and assume the
original administrative operation remains
discoverable indefinitely.

---

## 60. Operation Representation

The existing administrative operation model is:

```rust
pub struct Operation {
    pub id: String,
    pub owner: String,
    pub action: Action,
    pub state: String,
    pub cleanup_complete: bool,
    pub saved: bool,
    pub activation_requested: bool,
    pub runtime_ready: Option<bool>,
    pub detail: Option<String>,
}
```

This is an important architectural distinction
from a simple success Boolean.

For example:

```text
saved = true

activation_requested = true

runtime_ready = false
```

can describe a definition that was saved but
has not established runtime readiness.

The actual operation state must be interpreted
together with the applicable completion fields.

---

## 61. Operation States

The inspected implementation uses applicable
textual operation states including:

```text
accepted

executing

waiting_for_readiness

completed

failed

saved_runtime_failed

incomplete_cleanup
```

The states describe different execution
boundaries.

### accepted

The administrative work has been admitted.

### executing

The operation owner is executing the applicable
change.

### waiting_for_readiness

The requested runtime change has progressed and
the service is observing its readiness outcome.

### completed

The applicable operation execution has returned
successfully.

### failed

The operation returned an error.

### saved_runtime_failed

A save occurred, but subsequent execution failed.

### incomplete_cleanup

The operation was interrupted by, or remains
associated with, applicable unfinished cleanup.

The `cleanup_complete` field must be considered
separately from the state string.

---

## 62. Accepted Operation Ownership

The service dispatches accepted operations into
its owned asynchronous task population.

The corresponding caller does not own the
operation's execution lifetime.

For example:

```text
HTTP client disconnects.

Accepted PostgreSQL save continues.

Runtime graph operation subsequently executes.

Final operation result remains available.
```

The service does not automatically cancel an
accepted reviewed operation when its HTTP response
can no longer reach the caller.

This is one of the most useful properties of
the current administrative design.

It provides a strong foundation for:

- CLI operations.
- TUI operations.
- External administrative automation.
- Lost-response recovery.

---

## 63. Operation Capacity

The management service defaults include:

```text
Command capacity:
    32

Active operations:
    16

Retained operation history:
    256
```

Operations that have not completed cleanup are
not eligible for ordinary history eviction.

This prevents unfinished work from losing its
administrative ownership record solely because
the retained history becomes full.

Completed operations can be removed to admit
new work.

Associated idempotency records are removed when
their retained operation is removed.

These are administrative resource limits.

They do not directly establish the number of
active financial processors.

---

## 64. Reserved Shutdown Admission

The service reserves additional command admission
capacity for administrator shutdown.

Ordinary operation admission preserves the
applicable final command slot.

Shutdown can also exceed the ordinary active
operation limit.

The plan and operation-history paths allow an
additional shutdown-related entry.

The intention is:

```text
Ordinary management operations saturated.

Administrator can still request daemon shutdown.
```

This is an important operational safeguard.

However, it does not independently guarantee
admission through every subsequent application
command boundary.

The distinction is examined later in this
document.

---

## 65. Mutation Serialization

The management service maintains an asynchronous
mutation mutex.

Most reviewed operations execute under this
coordination boundary.

Lease acquisition also participates in the
same mutation gate.

Worker resizing and daemon shutdown use separate
execution paths and do not acquire that gate.

Conceptually:

```text
Definition mutation A
          ↓
Owned mutation gate
          ↓
Persistence and graph transition

Definition mutation B
          ↓
Wait for applicable mutation ownership
```

This simplifies consistency of administrative
changes.

However, the gate can remain held while an
operation waits for financial readiness.

A slow Source activation can therefore delay
otherwise unrelated administrative mutations.

This is an operational characteristic of the
current implementation.

Its practical significance requires representative
concurrency testing.

---

## 66. Create Source

The `CreateSource` action contains:

```rust
CreateSource {
    stream_id,
    request,
    desired,
}
```

The preview validates the Source request using
the existing financial definition validation.

The proposed persistent definition initially
contains:

```text
revision = 1

recording_stream_key = -1
```

The negative recording key acts as a temporary
planning placeholder.

The application candidate validator substitutes
an acceptable temporary value for Source
preparation validation.

The production PostgreSQL store subsequently
creates or validates the actual Source registration.

The real persisted registration key is used
when constructing the installed graph.

The planning placeholder is not a durable
recording identity.

---

## 67. Create Derived

The `CreateDerived` action contains:

```rust
CreateDerived {
    request,
    desired,
}
```

The stream identity originates from the Derived
request name.

The current supported operation families are:

```text
Merge

Convert
```

The proposed definition starts with revision one.

Derived definitions do not receive a Source
recording registration key.

The candidate graph must satisfy the existing:

- Operation request validation.
- Dependency membership.
- Dependency ordering.
- Financial conversion compatibility.
- Processing capacity.
- Cycle rejection.

The management service does not perform the
financial computation during preview.

It validates the proposed execution graph.

---

## 68. Edit Derived

The current administrative interface supports
editing Derived definitions.

The corresponding request includes:

```rust
EditDerived {
    stream_id,
    expected_revision,
    request,
    cascade,
}
```

The expected revision must match the current
persistent definition.

The replacement request must retain the same
stream identity.

A successful proposed change increments the
definition revision.

The affected dependency population is identified
before execution.

This is a runtime generation transition rather
than an unrestricted modification of existing
in-flight financial calculations.

Affected runtime owners retire before the
replacement graph is installed.

---

## 69. Source Identity Editing

The current management interface does not
support arbitrary Source identity editing.

For example, it does not allow an existing
BTCUSDT Source definition to be silently
transformed into an ETHUSDT Source while retaining
the same financial registration.

The implemented contract requires a new
definition for a changed Source identity.

This protects the association between:

```text
Persistent stream identity

Instrument identity

Source registration

Financial channel

Potential recorded history
```

A Source identity change has financial
consequences beyond ordinary configuration
editing.

The existing restriction should be preserved
unless an explicit migration contract is
developed.

---

## 70. Desired-State Changes

The management interface supports:

```rust
SetDesired {
    stream_id,
    expected_revision,
    desired,
    cascade,
}
```

The persistent desired state contains:

```rust
pub struct DesiredStreamState {
    pub enabled: bool,
    pub activation_policy: ActivationPolicy,
}
```

The activation policy can be:

```text
OnDemand

AlwaysOn
```

These fields have different meanings.

### Enabled

Permission for the corresponding definition to run.

### Activation policy

Whether independent runtime demand is required.

For example:

```text
Enabled + OnDemand
    Can remain stopped until needed.

Enabled + AlwaysOn
    Independently required.

Disabled
    Cannot be activated normally.
```

Changing desired state participates in persistent
definition revision management.

---

## 71. Cascade Review

Disruptive changes can require an explicit
dependent scope review.

For example:

```text
Source A
    ↓
Merge B
    ↓
Convert C
```

Restarting or modifying an upstream definition
can affect downstream financial execution.

The management service traverses applicable
reverse dependencies.

If dependents exist and cascade has not been
authorized, the action can be rejected with:

```text
cascade_required
```

An explicit cascade acknowledges the applicable
runtime continuity consequences.

It does not automatically authorize arbitrary
persistent changes to every dependent definition.

Persistent dependent-policy changes require
their own applicable reviewed operations.

---

## 72. Disable Restrictions

The management service validates applicable
demand ownership before disabling a definition.

Independent Manual and Recording ownership
cannot simply be discarded because an operator
requested a persistent change.

Explicit cascade can permit affected Unix and
Direct consumer retirement in the supported
disable path.

However, required persistent dependency closures
must still remain valid.

For example:

```text
AlwaysOn Convert requires Source A.

Operator attempts to disable Source A.
```

A cascade flag does not automatically rewrite
the Convert definition or disable its persistent
AlwaysOn policy.

The candidate graph must satisfy the applicable
activation requirements.

This is an important financial and operational
safety boundary.

---

## 73. Delete Definition

Deletion requires the Administrator role.

The action contains:

```rust
Delete {
    stream_id,
    expected_revision,
}
```

The service rejects deletion when other
definitions still depend on the target.

It also validates applicable active independent
demand.

The current operation deletes the persistent
stream definition.

It does not independently authorize deletion of:

- Existing financial recordings.
- Instrument catalogue entries.
- Historical datasets.
- Unrelated Source registrations.

Financial history ownership remains separate
from administrative definition ownership.

---

## 74. PostgreSQL Transaction Ownership

Persistent definition changes use the existing
repository transaction boundaries.

For updates and deletion, the repository obtains
the applicable previous definition under a row
lock.

It compares the retained complete previous
definition with the expected definition.

A conflicting durable change is rejected.

Applicable updates preserve:

- Stream identity.
- Supported Source identity restrictions.
- Definition revision progression.
- Desired-state changes.
- Derived dependency edges.

The definition and applicable dependency rows
are updated within the same database transaction.

The management service does not hold a Router
state lock while performing asynchronous
PostgreSQL execution.

---

## 75. Persistent Save And Runtime Installation

The principal persistent change flow is:

```text
Validate reviewed plan
          ↓
Reserve affected runtime admission
          ↓
Revalidate applicable dynamic ownership
          ↓
Save definition transaction
          ↓
Construct authoritative persisted graph
          ↓
Submit application graph replacement
          ↓
Retire affected runtime generations
          ↓
Install replacement graph
          ↓
Reconcile required execution
          ↓
Observe readiness
```

The database save and runtime graph installation
are separate completion boundaries.

A successful database transaction does not
independently prove that the runtime transition
will succeed.

The operation model explicitly retains this
distinction.

---

## 76. Saved Runtime Failure

The current management architecture recognizes
the possibility:

```text
Persistent definition:
    Saved successfully.

Runtime graph:
    Replacement failed.
```

The corresponding operation can report:

```text
saved_runtime_failed
```

This is important.

The persistent database may already contain
the new desired definition.

The running application may still contain
the previous installed graph.

The current management implementation does not
provide a general automatic rollback transaction
covering both database persistence and live
runtime execution.

### Remaining operational requirement

Provide an explicit reconciliation procedure
for persistent/runtime divergence.

Possible actions may include:

- Inspect actual persistent definition.
- Inspect actual installed graph.
- Retry a safe runtime installation.
- Apply another reviewed persistent change.
- Restart the application where required.

The correct disposition must depend on the
actual operation boundary reached.

Do not silently claim that the durable change
never occurred.

---

## 77. Restart Operation

The existing management restart action contains:

```rust
Restart {
    stream_id,
    cascade,
}
```

It requires:

- Existing stream definition.
- Current activation requirement.
- Applicable dependency impact review.
- Valid runtime revisions.

The service records the current runtime generation.

It reserves the affected transition scope and
invokes:

```rust
LiveApplicationHandle::retry_stream(...)
```

The application owns the actual retirement and
replacement lifecycle.

The management service subsequently observes
the requested stream's replacement generation.

A restart is not transparent financial
continuity.

Existing affected streaming consumers may need
to establish new subscriptions.

---

## 78. Confirmed Limitation: Cascade Restart Completion

The restart planning path resolves the complete
affected dependent population.

The actual application retry also retires the
applicable dependent scope.

However, the inspected management restart
completion loop observes the requested root
stream's replacement generation and readiness.

It does not invoke the corresponding
`affected_ready(...)` helper used by persistent
graph change operations.

Consider:

```text
Source A
    ↓
Merge B
    ↓
Convert C
```

The operator requests:

```text
Restart Source A with cascade.
```

The following outcome is possible:

```text
Source A:
    Replacement generation ready.

Merge B:
    Still starting.

Convert C:
    Still waiting for inputs.
```

The restart management operation can return
success based on Source A's readiness.

It does not independently establish that every
required affected dependent is ready.

### Recommended remaining work

Define explicit restart completion semantics.

Distinguish:

```text
Root replacement ready

Affected retirement complete

Required dependent graph ready
```

The appropriate management result should
communicate which of these boundaries was
actually established.

Do not describe root readiness as verified
completion of an entire cascaded financial
workload.

---

## 79. Restart When Demand Disappears

A restart can terminate an external financial
consumer's previous subscription.

If that subscription was the only reason an
OnDemand stream was required, the replacement
may no longer have an activation requirement.

The current restart completion path recognizes
a newer stopped generation with no remaining
demand.

It can complete with an explanation that the
stream was retired and no longer requires
activation.

This is different from:

```text
Replacement runtime ready.
```

The `runtime_ready` field must remain
distinguishable from administrative operation
completion.

A restart operation does not independently create
a permanent Manual demand owner merely to force
the stream to remain running.

---

## 80. Temporary Demand Leases

The management service implements explicit
temporary activation ownership.

The principal representation is:

```rust
pub struct DemandLease {
    pub id: String,
    pub owner: String,
    pub stream_id: String,
    pub remaining_seconds: u64,
}
```

A lease establishes an applicable temporary
Manual demand owner.

Conceptually:

```text
Operator acquires lease
          ↓
ManagementService
          ↓
Manual DemandOwner
          ↓
DemandRegistry
          ↓
LiveApplication reconciliation
          ↓
Required stream activation
```

A management lease does not independently become
a financial streaming subscription.

It establishes runtime activation intent.

---

## 81. Lease Acquisition

The acquisition request contains:

```rust
pub struct LeaseRequest {
    pub stream_id: String,
    pub seconds: u64,
    pub idempotency_key: String,
}
```

The operation requires the Operator role.

The duration must be positive and must not
exceed the configured maximum.

The default maximum lease duration is:

```text
300 seconds
```

The default simultaneous lease population is:

```text
128
```

The service allocates a unique lease identity
and establishes the corresponding Manual owner.

The underlying owner identity includes the
management daemon instance and lease identity.

A successful lease acquisition does not establish
immediate Source or Derived financial readiness.

It establishes temporary activation ownership.

---

## 82. Lease Idempotency

Lease acquisition uses an owner-scoped
idempotency key.

Reusing a retained acquisition key with the
same stream and requested duration returns
the corresponding retained lease.

Reusing the key with incompatible parameters
produces an explicit conflict.

The service also retains completed acquisition
keys within a bounded history.

This prevents every repeated request from
automatically creating another demand owner.

The lease idempotency history is process-local.

It is not restored after daemon restart.

---

## 83. Lease Renewal

The renewal request contains:

```rust
pub struct RenewLease {
    pub idempotency_key: String,
    pub seconds: u64,
}
```

Renewal requires the existing lease owner.

Even an Administrator does not automatically
renew another principal's lease through the
ordinary renewal path.

The lease must not already be expired or
undergoing release.

The new expiration is calculated relative to
the current monotonic time.

It does not simply accumulate additional time
onto the previous expiration.

---

## 84. Renewal Idempotency

Each active lease retains a bounded history of
renewal keys.

The current limit is:

```text
32 renewal keys per lease
```

For example:

```text
Renew lease using key K for 60 seconds.

Response is lost.

Repeat renewal using key K for 60 seconds.
```

The repeated request does not extend the
expiration a second time.

Reusing key K with another duration produces
a conflict.

After an older renewal key leaves the retained
history, the implementation no longer provides
the same duplicate-recognition guarantee for
that key.

This is an explicitly bounded idempotency
contract.

---

## 85. Lease Expiration

The management service periodically evaluates
lease expiration.

The service timer operates at:

```text
100 milliseconds
```

Expiration uses monotonic time.

This avoids ordinary wall-clock adjustments
directly altering lease lifetime calculations.

When an applicable lease expires, the service
attempts to release its Manual demand owner.

The stream may subsequently retire if no
other activation requirement remains.

Expiration is a runtime scheduling operation.

It does not guarantee release at an exact
wall-clock instant.

A blocked or delayed management service can
delay expiry processing.

---

## 86. Lease Release

The normal release operation requires the
lease owner.

An Administrator can explicitly request
forced release.

The HTTP interface represents this through:

```text
DELETE /api/v1/demand-leases/{id}?force=true
```

The release result contains:

```rust
pub struct LeaseRelease {
    pub released: bool,
    pub stream_still_required: bool,
    pub explanation: String,
}
```

This is an important existing distinction.

For example:

```text
Lease A released.

Lease B still requires the stream.

Stream remains running.
```

The service must not stop the stream merely
because one activation owner disappears.

The existing demand registry determines the
remaining complete required workload.

---

## 87. Lease Release Idempotency

Completed acquisition records can retain the
association between a released lease and its
original owner.

A repeated authorized release can therefore
return an already-released outcome.

It does not necessarily report that the lease
identity is unknown.

The service can recalculate whether the
corresponding stream remains required.

This supports safe repeated cleanup within
the retained history boundary.

Once the completed lease-key record has been
evicted, the same historical release result
may no longer be available.

---

## 88. Lease Cancellation Ownership

Unlike reviewed administrative operations,
lease acquisition and release are executed
directly through asynchronous service methods.

They do not currently use the same retained
ApplyJob operation architecture.

The acquisition path:

```text
Retain lease record
          ↓
Submit application demand command
          ↓
Await application response
```

The release path:

```text
Mark lease releasing
          ↓
Submit application demand-release command
          ↓
Await application response
          ↓
Remove lease record
```

The Live application can retain an accepted
command even if the requesting future is
cancelled.

Consequently, cancellation can occur between
the administrative lease-state update and
the actual demand-ownership outcome.

The existing expiry processing contains
some reconciliation logic for cancelled
release callers.

However, the lease lifecycle is not represented
as a fully explicit owned asynchronous
state machine.

---

## 89. Potential Issue: Lease Acquisition And Expiration Race

The inspected acquisition implementation inserts
the lease record and its expiration before
awaiting confirmation of the underlying
application demand command.

The expiration and release paths can inspect
that record independently.

A possible execution sequence is:

```text
Lease record inserted.

Application demand command pending.

Lease expiration reached.

Expiry processing observes no corresponding
Manual demand owner.

Lease record removed.

Previously accepted demand command executes.
```

The resulting Manual demand owner could outlive
the management lease record that was intended
to control it.

This is a source-derived race scenario.

It was not reproduced through executable
testing during this inspection.

### Recommended remaining work

Establish explicit lease lifecycle states.

For example:

```text
Acquiring

Active

Releasing

Released

Failed
```

Expiration must coordinate with the actual
acquisition outcome.

An accepted acquisition command must not
establish an orphaned activation owner after
its lease record has been retired.

Reuse the existing application command ownership
contract.

---

## 90. Potential Issue: Cancelled Lease Release

The release path marks the lease as:

```text
releasing = true
```

before awaiting the application demand-release
result.

If the requesting future is cancelled, the
normal result-handling path may not execute.

The periodic expiry logic checks releasing
leases and removes their records if the
underlying Manual demand owner has disappeared.

This handles an accepted release that
subsequently completed successfully.

However, if cancellation occurs and the
underlying application release fails while
demand remains present, the lease can remain
marked as releasing.

Further ordinary release attempts reject an
already-releasing lease.

### Consequence

The inspected reconciliation logic does not
establish recovery for every possible failed
or cancelled release outcome.

No actual permanently stuck lease was
demonstrated.

### Recommended remaining work

Exercise cancellation at every lease release
boundary.

Establish authoritative outcomes for:

- Command not admitted.
- Command admitted.
- Demand released.
- Demand release failed.
- Caller cancelled.
- Lease expired.
- Application shutting down.

Do not remove an active lease merely because
its requesting HTTP connection disappeared.

---

## 91. Processing Worker Resizing

The management service already supports dynamic
dedicated processing worker resizing.

The administrative action is:

```rust
ResizeWorkers {
    workers,
    save,
}
```

The minimum worker target is one.

The default management upper bound is:

```text
64
```

The configuration permits an upper bound of
up to 1024.

The preview can warn when the requested worker
target exceeds available CPU parallelism.

The warning does not automatically reject
that target.

The existing processing runtime remains
responsible for actual worker construction
and retirement.

---

## 92. Worker Resize Execution

The management operation invokes the existing
processing pool:

```rust
set_workers(
    target,
    expected_revision,
)
```

The operation observes applicable:

- Requested target.
- Actual live workers.
- Resize pending state.
- Resize error.
- Shutdown state.

It completes successfully when the applicable
resize has settled and the actual live
worker count matches the requested target.

The operation does not restart the complete
financial graph.

Existing processor registrations, applicable
financial state, mailboxes and stream
generations remain managed by the existing
processing runtime.

This is already a substantial operational
capability.

---

## 93. Worker Resize Limitations

The management worker resize action affects
the dedicated CPU processing pool.

It does not resize:

- Tokio runtime workers.
- PostgreSQL workers.
- Historical Pipeline workers.
- WebSocket connection populations.
- Financial publication queue budgets.
- Recovery job concurrency.
- Operating-system CPU affinity.

It is not a complete server-wide resource
allocation operation.

Future global resource management should
reuse this existing worker resize capability.

It should not replace it with another
independent processing pool.

---

## 94. Apply Now Versus Apply And Save

The worker resize action supports:

```text
save = false

save = true
```

With `save = false`, the operation changes
the applicable running processing target.

The general configuration file is not
intentionally modified.

With `save = true`, the current implementation
first saves the startup worker target to
the owned general configuration file.

It then invokes the running processing
pool resize operation.

Conceptually:

```text
Save startup configuration
          ↓
Apply live worker target
          ↓
Observe actual resize completion
```

The file save and runtime application can
have different outcomes.

A successfully saved target does not guarantee
that the live resize subsequently succeeds.

---

## 95. Management Observation Interval

The existing interface supports:

```rust
SetObservationInterval {
    milliseconds,
    save,
}
```

The supported interval range is:

```text
100–60000 milliseconds
```

The setting controls the management service's
periodic observation notification interval.

The runtime implementation stores the
applicable value in an atomic counter.

The operation does not change:

```text
Financial market-data publication interval

Exchange WebSocket update interval

Application reconciliation interval

Application metrics collection interval
```

These are distinct configuration domains.

Do not confuse management observation frequency
with financial acquisition or processing
frequency.

---

## 96. Configuration Inspection

The management configuration endpoint currently
exposes a restricted collection of setting
views.

The representation is:

```rust
pub struct SettingView {
    pub name: String,
    pub effective: serde_json::Value,
    pub desired: serde_json::Value,
    pub mutability: String,
    pub saved: bool,
}
```

The inspected settings include:

```text
processing.workers

control.management.overview_interval_ms

tokio.workers

recording

other_general_configuration
```

The view distinguishes:

- Effective running value.
- Requested value.
- Saved startup state.
- Live-editable configuration.
- Restart-required configuration.
- Unsupported configuration.

The current configuration endpoint is not
a complete arbitrary TOML editing interface.

---

## 97. Supported Live Configuration Fields

The implemented live-editable configuration
fields are:

```text
runtime.processing.workers

control.management.overview_interval_ms
```

The management view uses the shorter
`processing.workers` display name for the
first setting.

Other general configuration fields are not
automatically editable through management.

Examples of currently unsupported dynamic
changes include:

- Socket publication path.
- Exchange profile replacement.
- REST concurrency.
- Financial normalization precision.
- Recording enablement.
- Recovery configuration.
- Router capacity.
- Processing mailbox capacities.

These require appropriate subsystem support
before becoming live-editable.

---

## 98. Configuration File Ownership

The management service can receive an owned
general configuration file path.

The corresponding implementation is:

```rust
ConfigFile
```

Relevant source:

```text
management/service/config_file.rs
```

The file must be a bounded regular file.

The maximum supported initial configuration
file size is:

```text
1 MiB
```

The editor retains the expected file contents.

This establishes a basis for identifying
external changes before applying a
management-originated edit.

---

## 99. Atomic Configuration Editing

The existing configuration editor performs:

```text
Acquire configuration ownership
          ↓
Read current file
          ↓
Compare expected contents
          ↓
Parse with toml_edit
          ↓
Apply supported field change
          ↓
Validate complete proposed configuration
          ↓
Create temporary file
          ↓
Write proposed configuration
          ↓
Synchronize temporary file
          ↓
Recheck original file contents
          ↓
Rename temporary file into place
          ↓
Synchronize parent directory
          ↓
Update retained expected contents
```

The temporary file is created with private
Unix permissions.

The implementation preserves unrelated TOML
structure and comments where supported by
`toml_edit`.

This is considerably safer than directly
overwriting the complete configuration file
with an unvalidated replacement.

---

## 100. External Configuration Changes

If the current configuration contents differ
from the retained expected contents, the
management editor rejects the save.

The corresponding error can be:

```text
config_conflict
```

This prevents ordinary management configuration
editing from silently overwriting previously
observed external changes.

The current implementation does not automatically
reload those external changes.

It does not establish a general filesystem
watcher or configuration synchronization
service.

### Qualification

The expected-content check and rename are
separate filesystem operations.

This is not a complete atomic compare-and-swap
mechanism against every possible concurrent
external file writer.

Operators should maintain one authoritative
configuration editing workflow.

---

## 101. Configuration Save Failure After Replacement

The configuration editor synchronizes the
parent directory after renaming the temporary
file into place.

A failure can therefore occur after the visible
configuration pathname has already been replaced.

For example:

```text
Temporary file written.

Rename succeeds.

Parent directory synchronization fails.

Save operation returns an error.
```

In that situation, the new file may already
be visible even though the operation reports
a save failure.

The retained expected-content state is only
updated after the complete editing operation
returns successfully.

### Recommended remaining work

Distinguish applicable configuration outcomes:

```text
Not replaced

Replaced but durability uncertain

Replaced and synchronized
```

This is particularly important when reporting
persistent-versus-runtime configuration state.

No actual filesystem synchronization failure
was reproduced during this review.

---

## 102. Concurrent Saved Worker Resize Consideration

Worker resizing does not acquire the ordinary
management mutation gate.

The configuration editor itself serializes
file modifications through its own mutex.

However, the complete operation consists of
both:

```text
Save configuration

Apply runtime worker resize
```

Two concurrently accepted resize operations
can therefore encounter different ordering
between configuration persistence and runtime
pool revision checks.

For example:

```text
Operation A saves target 8.

Operation B saves target 4.

One runtime resize succeeds.

Another runtime resize is rejected by its
expected pool revision.
```

The existing operation representation can
report saved runtime failure.

Nevertheless, file persistence and live
target ownership require targeted concurrent
verification.

Do not assume that the file mutex alone
serializes the complete save-and-apply
administrative transaction.

---

## 103. Management Notifications

The management service maintains a bounded
administrative notification history.

Relevant notification families include:

```text
operation_accepted

operation_progress

operation_completed

operation_failed

definition_changed

demand_acquired

demand_released

demand_force_released

lifecycle_changed

integrity_changed

observation
```

The notifications describe administrative or
operational changes.

They do not contain the continuous financial
market publication population.

A financial integrity change notification
indicates that the applicable observed
integrity revision changed.

Consumers can query the detailed integrity
view separately.

---

## 104. Notification Representation

The principal management notification is:

```rust
pub struct ManagementEvent {
    pub cursor: String,
    pub daemon_instance: String,
    pub kind: String,
    pub operation_id: Option<String>,
    pub detail: String,
}
```

Each retained notification receives an applicable
cursor.

The notification history is process-local.

The default retained history capacity is:

```text
256 events
```

Older notifications are removed as the
bounded history advances.

This is an administrative observation feed.

It is not a durable audit journal.

---

## 105. Server-Sent Events

The HTTP interface exposes notifications through:

```text
GET /api/v1/events
```

using Server-Sent Events.

The server supports applicable:

```text
snapshot

notification

resync_required
```

SSE messages can retain identifiers containing:

```text
Daemon instance

Notification cursor
```

Conceptually:

```text
event: notification

id: <daemon-instance>:<cursor>

data: <management-event-json>
```

The notification payload remains independent
of the CBOR financial streaming protocol.

---

## 106. Initial Observation Cut

An SSE consumer can connect without a previous
cursor.

The server constructs an initial overview.

It uses the overview's captured notification
cursor as the subsequent observation boundary.

Conceptually:

```text
Capture notification cursor
          ↓
Sample current overview
          ↓
Deliver snapshot
          ↓
Deliver subsequent notifications
```

The overview itself remains an independently
sampled collection of service observations.

The cursor establishes the notification feed
boundary.

It does not transform the overview into a
globally atomic runtime snapshot.

---

## 107. Notification Resumption

The server can accept applicable notification
positions through:

```text
instance

after
```

query parameters.

It also supports parsing:

```text
Last-Event-ID
```

The service determines whether the requested
cursor remains inside its retained notification
history.

Resynchronization can be required when:

- The daemon instance changed.
- The cursor exceeds current history.
- The cursor predates retained history.

The server communicates:

```text
resync_required
```

rather than pretending that the missing
notification population remains available.

The consumer must obtain a new overview.

---

## 108. SSE Resource Management

The default SSE observer limit is:

```text
16
```

Each server observer uses a bounded local
notification queue.

The inspected channel capacity is:

```text
9 messages
```

The delivery path preserves one available
slot for resynchronization signaling when
ordinary notifications would exhaust the
observer queue.

A slow observer can receive:

```text
resync_required
```

and have its notification stream terminated.

The observer must then obtain a new
administrative observation boundary.

This prevents unbounded notification retention
for a consumer that cannot keep up.

---

## 109. SSE Is Not Durable Administration History

Consider:

```text
Operator disconnects.

Multiple administrative changes occur.

Notification history advances.

Operator reconnects.
```

The service can provide a new current
overview.

It cannot independently guarantee delivery
of every administrative notification that
occurred during the disconnection.

The retained notification history is bounded.

The current architecture does not provide:

- Persistent administrative audit logs.
- Durable notification cursors.
- Historical operation reconstruction.
- Complete administrator activity history.
- Financial incident archival.

These are separate future capabilities.

Do not represent the current SSE feed as
an enterprise audit-log system.

---

## 110. Standalone Rust Management Client

The principal client is:

```rust
MarketForgeManagementClient
```

Relevant implementation:

```text
management/client/mod.rs
```

The client provides access to:

```rust
overview()

capabilities()

streams(...)

stream(...)

integrity(...)

runtime()

clients()

config()

source_templates(...)

preview(...)

plan(...)

apply(...)

operation(...)

wait_operation(...)

acquire_lease(...)

renew_lease(...)

release_lease(...)

notifications()

close()
```

The client is cloneable and retains shared
HTTP connection infrastructure.

It does not independently implement
administrative execution.

---

## 111. Management Client Configuration

The client options contain:

```rust
pub struct ClientOptions {
    pub max_concurrent_requests: usize,
    pub max_response_bytes: usize,
    pub request_timeout: Duration,
}
```

Current defaults:

| Resource | Default |
|---|---:|
| Concurrent ordinary requests | 32 |
| Maximum response bytes | 4 MiB |
| Request timeout | 10 seconds |

The client maintains its own resource
admission and response limits.

These are independent of the server's
configured limits.

The client and server do not dynamically
negotiate their complete resource settings.

---

## 112. Management Client Endpoint Restrictions

The standalone Rust client accepts:

```text
http://localhost

http://127.0.0.1

Applicable loopback IPv6 addresses
```

It rejects incompatible:

- Schemes.
- Remote host addresses.
- Embedded credentials.
- URL query parameters.
- URL fragments.
- Invalid token representation.
- Unsupported resource limits.

The HTTP client disables proxy use.

Automatic redirects are also disabled.

These restrictions are consistent with
the current local administrative deployment
model.

The client does not intentionally forward
management credentials to redirected
remote endpoints.

---

## 113. Client Credential Loading

The Rust client can obtain its token through:

```rust
from_token_file(...)

from_environment(...)

new(...)
```

The token file contains the individual
principal's token.

It does not contain the complete server
credential JSON array.

On Unix, the client checks the token file
for applicable private regular-file
requirements.

The client redacts credentials from its
Debug representation.

Ordinary connection errors do not expose
the complete credential or endpoint URL.

---

## 114. Unknown Mutation Outcomes

The client explicitly represents uncertain
mutation outcomes through:

```rust
ClientError::UnknownMutation {
    key,
}
```

This is particularly important when the
server has accepted an operation but the
client loses the corresponding response.

For example:

```text
Apply operation transmitted.

Server accepts operation.

Network connection fails.

Client cannot establish whether the
operation was accepted.
```

The client should not automatically repeat
the mutation using a new identity.

It exposes the applicable idempotency key
so the consumer can resolve the earlier
request.

The current client does not silently
retry administrative mutations.

---

## 115. Confirmed Gap: Structured Timeout Outcomes

The HTTP server can return a structured:

```text
request_timeout
```

error with a diagnostic explicitly acknowledging
that accepted mutations may still be executing.

The Rust client converts non-success HTTP
responses into:

```rust
ClientError::Api(...)
```

Its unknown-mutation mapping applies to
applicable local:

```text
Connection

Timeout

Protocol

Capacity
```

errors.

It does not inspect every structured API
error for a potentially unknown mutation
outcome.

Consequently, an HTTP timeout returned by
the server may be represented as an API
error rather than `UnknownMutation`.

A similar ambiguity can arise if an operation
has been accepted but constructing its
response subsequently fails.

### Recommended remaining work

Define mutation uncertainty using the actual
server acceptance boundary.

Distinguish:

```text
Definitely not accepted

Definitely accepted

Acceptance outcome unknown
```

A structured HTTP error is not automatically
proof that no administrative mutation occurred.

Preserve the applicable idempotency key for
uncertain outcomes.

---

## 116. Idempotency Resolution During Shutdown

The service's apply method checks whether
mutations remain allowed before looking up
a retained idempotency key.

Once administrative mutation admission has
closed, reapplying the same key can return:

```text
shutting_down
```

rather than returning the previously accepted
operation.

The corresponding operation may still be
available through the observation endpoints.

However, a caller that lost the original
operation identity cannot necessarily use
the same apply request to resolve it during
shutdown.

### Recommended remaining work

Consider separating:

```text
Read-only resolution of previously accepted
idempotency records

Admission of new administrative mutations
```

This would preserve closed mutation admission
while allowing applicable accepted outcomes
to remain discoverable.

---

## 117. Operation Waiting

The client exposes:

```rust
wait_operation(
    operation_id,
    deadline,
)
```

It repeatedly queries the operation until:

```text
cleanup_complete = true
```

or the applicable waiting deadline is reached.

The polling interval is 50 milliseconds.

The method returns the operation representation.

A returned operation can still represent:

```text
failed

saved_runtime_failed

incomplete_cleanup
```

The consumer must inspect the actual operation
state.

The method does not automatically convert
every completed cleanup outcome into a
successful requested mutation.

### Deadline qualification

The outer wait deadline is checked between
individual operation requests.

A single request has its own applicable
request timeout.

The supplied wait deadline is therefore not
a strict independent timeout around the
complete polling future.

---

## 118. Management Notification Client

The client exposes a background notification
reader through:

```rust
notifications()
```

The associated notification representation
contains:

```rust
Notification::Snapshot(...)

Notification::Event(...)

Notification::Disconnected
```

The client initially fetches an overview.

It then opens the notification stream from
the overview's applicable daemon instance
and event cursor.

The background task owns SSE framing.

The application receives decoded notifications
through a bounded channel.

Cancelling an individual notification receive
does not interrupt the underlying SSE parser.

---

## 119. Notification Reconnection

The management notification client supports
automatic observation reconnection.

The reconnect delay begins at:

```text
100 milliseconds
```

and grows to a maximum of:

```text
2 seconds
```

On a subsequent connection attempt, the client
fetches a new overview.

It establishes a new observation boundary
rather than claiming complete delivery of
every missed notification.

This is appropriate for an administrative
state observation interface.

It is different from the financial streaming
client, which does not automatically reconnect
and restore financial continuity.

---

## 120. Client Notification Resource Limitation

The notification client uses a bounded
per-notification-reader channel.

However, the current `notifications()` method
can construct a new background reader task
for each invocation.

The long-running SSE HTTP request does not
participate in the same ordinary request
semaphore used by the client's normal
request method.

Consequently:

```text
max_concurrent_requests
```

does not independently bound the complete
number of notification tasks a consumer
can create.

The server still enforces its SSE observer
capacity.

However, the client does not establish an
aggregate local observer-task reservation.

### Recommended remaining work

Define explicit management notification
ownership limits if multiple notification
readers become an intended workload.

Do not confuse a bounded individual channel
with a bounded aggregate client task
population.

---

## 121. Client SSE Progress Deadline

The ordinary HTTP request method applies
the configured client request timeout.

The long-running SSE notification path
uses a separate direct HTTP response stream.

It does not independently establish the
same request timeout or an explicit
post-connect notification progress deadline.

This allows legitimately long-lived
notification subscriptions.

However, a connection that remains established
while ceasing to deliver usable notification
traffic may not automatically trigger
reconnection through an explicit client
progress timer.

The server provides applicable SSE keepalive
behavior.

A future client supervision mechanism should
distinguish:

```text
Legitimately idle administrative feed

Transport failure

Peer no longer making communication progress
```

No actual production notification hang was
demonstrated during this review.

---

## 122. Confirmed Issue: Client Close State

The management client creates its shared
close-state watch channel through:

```rust
let (closed, _) = watch::channel(false);
```

Its close method performs:

```rust
let _ = self.inner.closed.send(true);
```

Ordinary requests subsequently inspect the
current stored watch value.

Tokio watch `send` can fail when no receivers
remain, without retaining the supplied value.

The initial receiver is discarded.

A notification reader creates another
receiver only when it subscribes to the
close-state channel.

Consequently, calling `close()` when no
notification receiver exists can fail to
retain the intended closed state.

The method discards that result.

### Conditional consequence

A subsequent ordinary management request
through the same client can observe the
previous open state.

### Recommended correction

Use a close-state transition that remains
effective independently of active notification
receivers.

For example, use the appropriate watch
replacement operation or a dedicated shared
closed-state flag.

Add verification for:

- Closing a client with no notifications.
- Closing a client with active notifications.
- Closing through a cloned handle.
- Rejecting subsequent requests.
- Repeated close.

The existing close implementation should not
be interpreted as a complete verified
connection lifecycle boundary.

---

## 123. Management Shutdown Operation

Shutdown is an Administrator-only reviewed
action.

The management service:

```text
Validates reviewed shutdown action
          ↓
Closes administrative mutation admission
          ↓
Requests LiveApplication shutdown
          ↓
Observes application shutdown progress
          ↓
Retains applicable operation result
```

The operation can expose:

```text
incomplete_cleanup
```

when the applicable application cleanup
deadline is exceeded.

The underlying application continues
owning unfinished financial cleanup.

The management service does not independently
forcibly terminate executing financial CPU
work.

---

## 124. Potential Issue: Shutdown Admission Across Services

The management service reserves command
capacity for administrative shutdown.

However, the accepted shutdown operation
subsequently invokes:

```rust
LiveApplicationHandle::request_shutdown()
```

That interface uses the application's
separate bounded command channel.

The management shutdown execution sets its
own closed flag before requesting application
shutdown.

If the underlying application command cannot
be admitted, the management shutdown operation
can fail after administrative mutation
admission has already closed.

The inspected execution path does not restore
the prior management mutation availability
state in that case.

### Consequence

The management service's reserved shutdown
slot does not independently guarantee
end-to-end shutdown admission.

### Recommended remaining work

Verify shutdown admission under saturated
application command capacity.

Establish an authoritative shutdown-request
handoff that cannot leave management
permanently closed while the runtime
continues serving unintentionally.

No actual saturated production shutdown
failure was demonstrated.

---

## 125. Management Service Shutdown

The management service has explicit asynchronous
shutdown ownership.

It closes ordinary mutation admission.

It stops its primary command-receiving loop.

Accepted queued jobs are subsequently dispatched
into the retained operation task population.

The service waits for its owned administrative
tasks.

It then attempts to release remaining
temporary demand leases.

The shutdown caller waits within the applicable
management request timeout.

If that wait expires, the service retains
its task for a subsequent shutdown attempt.

This preserves the existing principle:

```text
A timeout does not automatically abandon
accepted administrative work.
```

---

## 126. Management Panic Handling

The administrative operation executor uses
an unwind-catching boundary.

If an operation task panics, the service
attempts to retain an explicit failed
operation result.

The diagnostic directs consumers to inspect
the authoritative runtime for applicable
accepted lifecycle progress.

However, the panic handler also marks:

```text
cleanup_complete = true
```

for the operation record.

This establishes that the management operation
wrapper has terminated.

It does not independently prove that every
previously accepted underlying application
operation has completed cleanup.

### Recommended remaining work

Distinguish termination of an administrative
wrapper from settlement of underlying
runtime ownership.

A panic after accepting a lifecycle command
must not falsely establish verified
financial cleanup.

---

## 127. Shutdown Lease Cleanup Reporting

During final management service cleanup,
remaining leases are released through the
existing release path.

The inspected shutdown loop discards the
individual lease release results.

The management shutdown method principally
observes completion of its owned service
task.

It does not retain a complete structured
population of failed lease cleanup outcomes.

In normal managed shutdown, the underlying
application also clears remaining demand
ownership.

Nevertheless, independent management service
shutdown and exceptional cleanup paths require
verification.

A completed management task should not be
interpreted as independent proof that every
lease release succeeded.

---

## 128. Management Configuration Defaults

The principal management settings are:

```toml
[control]
listen_address = "127.0.0.1:8080"

[control.management]
command_capacity = 32
active_operations = 16
operation_history = 256
plans = 128
leases = 128
event_history = 256

max_clients = 128
max_requests = 64
sse_clients = 16

max_body_bytes = 65536
max_response_bytes = 4194304

max_workers = 64

plan_seconds = 60
lease_max_seconds = 300

request_timeout_ms = 10000
overview_interval_ms = 1000

credentials_env = "MARKETFORGE_MANAGEMENT_CREDENTIALS"
```

These values describe the inspected Rust
defaults.

They are not a verified copy of the user's
actual local general configuration file.

The optional credential-file path can
override the environment-based credential
source.

---

## 129. Management Resource Boundaries

The existing management subsystem contains
substantial local resource controls.

These include:

| Resource | Default |
|---|---:|
| Administrative commands | 32 |
| Active operations | 16 |
| Operation history | 256 |
| Reviewed plans | 128 |
| Temporary leases | 128 |
| Notification history | 256 |
| HTTP connections | 128 |
| Concurrent request handlers | 64 |
| SSE observers | 16 |
| Request body | 64 KiB |
| Encoded response | 4 MiB |
| Per-lease renewal history | 32 |
| Configuration file | 1 MiB |
| Credential document | 64 KiB |

Additional bounds exist throughout the
underlying application and processing runtime.

These management limits do not independently
establish a complete server-wide CPU and
memory allocation.

---

## 130. Large Overview Limitations

The management overview contains the complete
current stream-view population.

Although the final response is bounded,
a sufficiently large financial graph can
produce an overview exceeding the configured
response capacity.

The corresponding paginated stream endpoint
can still provide smaller observations.

The current notification client begins its
observation cycle by requesting a complete
overview.

Consequently, oversized overview responses
can also interfere with notification
initialization.

This is particularly relevant to the
management TUI, which relies on management
observations for rendering its state.

### Recommended remaining work

Verify large graph observation behavior.

Consider separating:

```text
Compact runtime overview

Paginated stream details

Detailed integrity inspection

Detailed operation history
```

where actual workload sizes require it.

Do not introduce unbounded overview responses
merely to accommodate larger catalogues.

---

## 131. Relationship With Financial Recording

The management subsystem currently reports
automatic financial recording as unsupported.

The configuration view explicitly communicates
that the faithful Router recording adapter
does not exist.

The service does not expose completed
administrative operations for:

```text
Enable recording

Disable recording

Select recorded streams

Inspect durable recording coverage

Configure recording retention

Export recorded history
```

These capabilities must be developed against
the completed recording architecture
described in document 13.

Adding administrative action names alone
would not establish recording functionality.

---

## 132. Relationship With Global Resource Management

The current management API already provides
dedicated processing worker resizing and
resource observations.

However, it does not provide a complete
global Resource Manager interface.

Future supported administrative capabilities
may need to expose:

- Granted CPU budgets.
- Granted memory budgets.
- Recording resource requirements.
- Historical workload reservations.
- Bootstrap workload admission.
- Current resource contention.
- Resource allocation priorities.
- Resource pressure diagnostics.

These should reflect the actual future Live
resource authority.

The management service must not independently
invent resource allocations that are not
enforced by the runtime.

---

## 133. Relationship With Future Bootstrap

Bootstrap is not a currently supported
management action.

The existing API does not provide:

- Bootstrap creation.
- Historical initialization requests.
- Bootstrap manifest inspection.
- Catch-up progress.
- Continuous handoff confirmation.
- Bootstrap cancellation.
- Resource grants for Bootstrap workloads.

The existing management architecture provides
useful foundations for these capabilities.

In particular:

```text
Reviewed administrative plans

Owned asynchronous operations

Progress observations

Explicit cancellation boundaries

Persistent-versus-runtime outcome reporting

Resource-aware admission
```

Future Bootstrap administration should reuse
these principles.

However, the actual Bootstrap execution owner
must remain inside the applicable Live
runtime architecture.

The management API is an administrative
interface.

It should not become the independent
Bootstrap scheduler.

---

## 134. Relationship With Forge

The management API provides an existing
foundation for future Forge Live commands.

For example:

```text
mf live status

mf live start

mf live stop

mf live workers

mf live streams

mf live operations
```

These are possible future integration
surfaces.

They are not established as implemented
by the current review.

Forge should reuse the authoritative
management interface for supported
administrative operations.

It should not independently modify the
same runtime graph behind the management
service's ownership boundaries.

---

## 135. Existing Verification Infrastructure

Relevant Cargo test targets include:

```text
management

management_client

management_tui
```

The principal management integration target
requires:

```text
management-api

management-client

stream-client
```

The standalone management client target
requires:

```text
management-client
```

The TUI target will be examined separately
in document 17.

The existing management tests exercise
actual service and HTTP components.

However, their presence does not establish
fresh successful execution.

---

## 136. Complete Administrative Integration Verification

One of the principal existing integration
tests is:

```text
api_creates_actual_source_merge_convert_resizes_and_restarts_with_unix_boundary
```

The scenario exercises applicable:

```text
Actual management client
          ↓
Actual HTTP server
          ↓
ManagementService
          ↓
Existing LiveApplication
          ↓
Source creation
          ↓
Merge creation
          ↓
Convert creation
          ↓
Financial Unix streaming
```

It additionally exercises processing worker
resize and restart behavior.

This is substantial existing verification
infrastructure.

The test does not merely validate serialized
administrative request structures.

The applicable persistence backend is an
explicit test store rather than proof of
production PostgreSQL execution.

---

## 137. Authorization And Persistence Verification

Representative tests include:

```text
authorization_idempotency_persistence_failure_and_dynamic_demand_are_authoritative

concurrent_conflicting_edits_and_graph_validation_do_not_replace_runtime

unavailable_definition_persistence_is_not_replaced_by_an_empty_catalogue
```

These exercise applicable:

- Viewer mutation rejection.
- Administrator-only operation restrictions.
- Idempotency reuse.
- Idempotency conflicts.
- Stale demand revisions.
- Persistent save failure.
- Invalid graph rejection.
- Missing production database configuration.

These tests provide useful foundations for
maintaining administrative correctness.

They should be reused when extending the
management operation model.

---

## 138. Demand Lease Verification

Representative tests include:

```text
viewing_does_not_acquire_demand_and_leases_are_owned_renewable_and_expiring

releasing_one_hold_preserves_another_owners_actual_running_generation
```

The current scenarios establish intended
behavior for:

- Observation without activation.
- Temporary Manual demand.
- Lease ownership.
- Duplicate acquisition.
- Renewal idempotency.
- Expiration.
- Releasing one independent owner.

The existing tests should be extended with
the cancellation and asynchronous ownership
scenarios identified earlier in this
document.

---

## 139. Accepted Operation Ownership Verification

Important tests include:

```text
lost_apply_response_resolves_same_owned_operation_without_duplicate_storage

accepted_storage_commit_after_shutdown_remains_saved_and_restores_without_old_leases
```

These exercise particularly important
administrative boundaries.

For example:

```text
Administrative operation accepted.

Storage execution blocked.

HTTP response lost.

Same idempotency key submitted.

Existing operation returned.

Storage execution completes.
```

The operation remains owned independently
of the requesting HTTP connection.

Another scenario verifies that persistence
can complete after application shutdown
has already begun.

The resulting persistent change remains
distinguishable from runtime installation
failure.

These are strong existing architectural
test scenarios.

---

## 140. Configuration Verification

The current integration suite includes:

```text
atomic_configuration_save_preserves_other_settings_and_detects_external_edits
```

The existing verification exercises:

- Supported field modifications.
- Preservation of unrelated configuration.
- Configuration persistence.
- External edit detection.
- Configuration conflict reporting.

Future verification should additionally
exercise:

- Concurrent save-and-apply operations.
- Failed file replacement.
- Failure after replacement.
- External edits during the final save boundary.
- Persisted worker target versus actual
  runtime worker count.

---

## 141. Notification Verification

Representative tests include:

```text
sse_initial_cut_cursor_expiry_and_malformed_requests_are_explicit

nonreading_sse_observer_is_bounded_and_an_independent_client_progresses
```

The standalone client also includes:

```text
fragmented_crlf_sse_and_cancelled_application_receive_keep_the_event
```

These exercise applicable:

- Initial overview delivery.
- Notification cursor boundaries.
- Daemon-instance mismatch.
- Resynchronization.
- Slow observer isolation.
- SSE framing.
- Cancelled application receive.

The existing notification architecture should
be preserved when extending management
observability.

---

## 142. Standalone Client Verification

Existing standalone client tests include:

```text
lost_mutation_response_is_unknown_and_never_retried_automatically

response_capacity_and_concurrent_request_capacity_are_enforced

fragmented_crlf_sse_and_cancelled_application_receive_keep_the_event
```

These verify important intended communication
contracts.

Additional targeted tests should cover:

- Server-returned request timeout after
  possible mutation acceptance.
- Client close without notification receivers.
- Aggregate notification ownership.
- Stalled SSE communication.
- Resolving idempotency after mutation
  admission has closed.

The identified source-level gaps do not
require replacing the existing HTTP client
architecture.

---

## 143. Headless Daemon Verification

The management integration suite contains:

```text
actual_headless_binary_authenticates_resizes_saves_and_shuts_down_without_tui
```

This exercises the actual executable with
its management interface.

It establishes the intended architectural
separation:

```text
Headless daemon
    Financial and administrative execution.

TUI
    Optional external operator application.
```

The daemon does not need a running
management TUI to execute administrative
operations.

This is an important foundation for future
Forge integration and external operational
automation.

---

## 144. Current Implementation Status

The following classifications describe the
inspected source implementation.

| Capability | Current status |
|---|---|
| Management protocol | Implemented |
| Authenticated HTTP server | Implemented |
| Loopback listener restriction | Implemented |
| Bearer authentication | Implemented |
| Startup credential loading | Implemented |
| Viewer/Operator/Administrator roles | Implemented |
| Fine-grained permissions | Not implemented |
| Runtime credential rotation | Not implemented |
| Connection admission limits | Implemented |
| Request admission limits | Implemented |
| Request and response size limits | Implemented |
| Runtime observation | Implemented |
| Stream inspection | Implemented |
| Financial integrity inspection | Implemented |
| Consumer inspection | Implemented |
| Instrument template lookup | Implemented with search limitations |
| Reviewed change plans | Implemented |
| Plan ownership and expiry | Implemented |
| Revision-based concurrency control | Implemented |
| Demand revision validation | Implemented |
| Bounded operation idempotency | Implemented |
| Durable operation idempotency | Not implemented |
| Accepted operation ownership | Implemented |
| Create Source | Implemented |
| Create Merge | Implemented |
| Create Convert | Implemented |
| Edit Derived | Implemented |
| Edit Source identity | Intentionally unsupported |
| Persistent desired-state changes | Implemented |
| Definition deletion | Implemented with restrictions |
| PostgreSQL definition integration | Implemented; requires execution verification |
| Dynamic runtime graph installation | Implemented |
| Persistent/runtime failure distinction | Implemented |
| Automatic persistent/runtime reconciliation | Not implemented |
| Stream restart | Implemented |
| Complete cascade restart readiness reporting | Incomplete |
| Temporary demand leases | Implemented |
| Lease acquisition idempotency | Implemented |
| Lease renewal idempotency | Implemented |
| Lease expiration | Implemented |
| Lease cancellation reconciliation | Requires correction or verification |
| Dedicated worker resizing | Implemented |
| Save-and-apply worker configuration | Implemented |
| Management observation interval changes | Implemented |
| Targeted TOML editing | Implemented |
| General configuration hot reload | Not implemented |
| Server-Sent Events | Implemented |
| Notification cursor resynchronization | Implemented |
| Durable notification archive | Not implemented |
| Standalone Rust management client | Implemented |
| Automatic administrative observation reconnect | Implemented |
| Unknown mutation reporting | Partial; structured error gap |
| Client close-state enforcement | Requires correction |
| Aggregate client SSE ownership limits | Not established |
| Administrative shutdown | Implemented |
| End-to-end reserved shutdown admission | Requires verification |
| Recording administration | Not implemented |
| Global resource management administration | Not implemented |
| Bootstrap administration | Not implemented |

---

## 145. Principal Findings

The principal remaining findings fall into
three categories.

### Confirmed implementation inconsistencies

- Cascading restart completion observes the
  requested root rather than the complete
  required affected graph.
- Structured HTTP timeout responses do not
  consistently become unknown-mutation outcomes.
- Client close-state changes can be lost when
  no watch receiver exists.
- Last-data age is always unavailable through
  the inspected stream view.
- The capability action list is not individually
  filtered according to the principal's role.
- Instrument lookup does not provide full
  cursor-based pagination.
- Retrieved plan expiration does not represent
  actual remaining lifetime.

### Source-derived failure scenarios requiring testing

- Lease acquisition racing with expiry.
- Cancelled lease release retaining unresolved
  ownership.
- Concurrent configuration persistence and
  runtime worker resizing.
- Configuration save failure after file
  replacement.
- Management shutdown failing at the separate
  application command boundary.
- Administrative panic after underlying runtime
  command acceptance.
- Large overview responses interfering with
  administrative observation initialization.

### Missing architectural capabilities

- Durable administrative operation history.
- Persistent runtime-divergence reconciliation.
- Financial recording administration.
- Global resource management administration.
- Bootstrap administration.

These categories must remain distinct.

Not every missing administrative capability
is an accidental defect.

---

## 146. Recommended Remaining Work

The existing management architecture should
be preserved.

The following development sequence is proposed.

### Priority 1 — Administrative ownership correctness

Complete lease acquisition and release
ownership reconciliation.

Establish explicit outcomes under cancellation,
expiry and application command failure.

### Priority 2 — Operation outcome correctness

Correct cascading restart completion semantics.

Preserve meaningful operation uncertainty
when HTTP responses cannot establish the
actual mutation outcome.

Distinguish administrative wrapper termination
from underlying runtime cleanup.

### Priority 3 — Client lifecycle correctness

Correct the shared client close-state transition.

Verify notification task limits and
communication-progress supervision.

Preserve existing bounded observation
reconnection.

### Priority 4 — Shutdown admission

Verify the complete management-to-application
shutdown handoff under saturated workloads.

Preserve administrative observation availability
during applicable unfinished cleanup.

### Priority 5 — Persistence reconciliation

Establish explicit handling of:

```text
Persistent definition saved.

Runtime installation failed.
```

and corresponding configuration-file versus
runtime divergence.

Do not silently discard successful durable
changes.

### Priority 6 — Operational observation improvements

Complete authoritative last-data-age
observations where required.

Verify large overview behavior and catalogue
search compatibility.

Improve principal-specific capability reporting.

### Priority 7 — Recording and Resource Manager integration

Extend management only after the corresponding
runtime capabilities exist.

Expose actual supported operations and
authoritative resource observations.

### Priority 8 — Bootstrap administration

Reuse the existing reviewed-operation and
owned-execution architecture for future
managed Bootstrap workloads.

Do not implement speculative Bootstrap
administrative actions before the underlying
financial preparation and handoff contracts
are established.

---

## 147. Architectural Decisions To Preserve

The current management implementation already
establishes several valuable decisions.

### One authoritative administrative service

HTTP, TUI and trusted embedders reuse the
same management authority.

### Separate financial and administrative interfaces

Management notifications do not replace
financial streaming.

### Reviewed mutation intent

Disruptive administrative changes are
previewed before execution.

### Revision-based validation

A reviewed plan cannot blindly ignore
subsequent graph, demand or configuration
changes.

### Explicit operation ownership

Accepted administrative work does not
depend on the continued existence of the
requesting HTTP connection.

### Separate persistence and activation outcomes

Saving a definition is not equivalent to
establishing financial readiness.

### Temporary owned activation

Demand leases establish explicit temporary
runtime ownership.

### Reuse of existing financial definitions

Management does not create a second Source,
Merge or Convert configuration architecture.

### Bounded observation

Operation history, notification history,
response sizes and consumer observations
remain bounded.

### Independent operator applications

The daemon does not require the management
TUI to remain connected.

These existing architectural properties
should be retained.

---

## 148. Inspection Limitations

This review was conducted against the specified
GitHub repository revision.

The following were not performed:

- Fresh Rust compilation.
- Management integration test execution.
- Standalone management client test execution.
- PostgreSQL definition mutation execution.
- Real daemon management execution.
- Concurrent lease cancellation reproduction.
- Filesystem failure injection.
- Administrative shutdown saturation testing.
- Large graph observation benchmarking.
- Authentication security penetration testing.
- Production resource measurements.

The identified source-level inconsistencies
are grounded in the inspected implementation.

The described race scenarios require targeted
executable verification before their complete
operational consequences can be established.

The proposed development priorities are
recommendations rather than an approved
implementation plan.

---

## 149. Architectural Conclusion

MarketForge already contains a substantial
administrative control plane.

Its current implementation establishes:

```text
Authenticated administrative request
                  ↓
Typed management action
                  ↓
Reviewed change plan
                  ↓
Revision and ownership validation
                  ↓
Accepted operation
                  ↓
Persistent and runtime execution
                  ↓
Explicit operation outcome
                  ↓
Administrative observation
```

The management subsystem already supports
important operational capabilities:

- Source creation.
- Derived creation and modification.
- Persistent desired-state changes.
- Dependency-aware restart.
- Temporary demand ownership.
- Dynamic worker resizing.
- Supported configuration persistence.
- Financial integrity inspection.
- Runtime status inspection.
- Administrative notifications.
- Coordinated shutdown.

The principal remaining work is not to
recreate the management API.

It is to correct specific administrative
ownership and completion inconsistencies,
strengthen failure reporting, verify
production persistence behavior and extend
administration alongside genuinely new
runtime capabilities.

The intended architectural relationship
should remain:

```text
Management API
    Administrative interface

ManagementService
    Administrative operation ownership

LiveApplication
    Runtime coordination authority

Financial subsystems
    Financial execution authority

PostgreSQL
    Durable persistence authority

Future Resource Manager
    Global workload allocation authority

Future Bootstrap
    Historical preparation and reconciliation
```

Preserve the existing management architecture.

Correct demonstrated inconsistencies.

Verify asynchronous ownership boundaries.

Keep administrative acceptance, persistence,
runtime readiness and financial continuity
explicitly distinguishable.

Do not introduce a second independent
administrative control plane.
