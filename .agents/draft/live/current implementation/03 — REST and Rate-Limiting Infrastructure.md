# 03 — REST and Rate-Limiting Infrastructure

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
e9821a46a1373bde2c499d0bcd5c71ed02f06764
```

This document describes the currently implemented REST and
rate-limiting infrastructure of MarketForge Live.

It examines:

- REST endpoint resolution.
- Instrument-specific requests.
- HTTP execution.
- Response validation.
- Historical trade pagination.
- Exchange quota ownership.
- Weighted request accounting.
- Shared rate-limit scheduling.
- Exchange feedback.
- Retry behavior.
- Financial recovery integration.
- Current limitations.

The findings are based on source inspection.

No fresh tests or public exchange requests were executed.

---

## 2. Architectural Purpose

MarketForge Live uses two principal exchange communication
mechanisms.

```text
WebSocket
    Continuous native financial acquisition

REST
    Discrete exchange requests
```

REST is particularly important for:

- Initial order-book snapshots.
- Order-book resynchronization.
- Recent trade acquisition.
- Historical trade recovery.
- Obtaining additional financial initialization context.

The REST infrastructure is not responsible for determining
whether the returned financial observations establish
complete financial continuity.

That responsibility belongs to the corresponding Source
integrity and recovery implementation.

---

## 3. Source Organization

The REST implementation resides within:

```text
engine/src/live/infrastructure/rest/
├── application.rs
├── bootstrap.rs
├── client.rs
├── factory.rs
├── feedback.rs
├── mod.rs
├── request.rs
├── resolver.rs
├── response.rs
├── retry.rs
├── service.rs
└── facade/
    ├── capabilities.rs
    ├── factory.rs
    ├── handle.rs
    ├── history.rs
    ├── operations.rs
    └── mod.rs
```

The rate-limiting infrastructure resides within:

```text
engine/src/live/infrastructure/limiter/
├── budget.rs
├── connection.rs
├── feedback.rs
├── manager.rs
├── policy.rs
├── snapshot.rs
├── mod.rs
└── factory/
    ├── build.rs
    ├── rest.rs
    ├── validation.rs
    ├── websocket.rs
    ├── weight.rs
    └── mod.rs
```

Shared backoff infrastructure resides within:

```text
engine/src/live/infrastructure/backoff.rs
```

Financial recovery integration resides within:

```text
engine/src/live/recovery/
```

The existing implementation separates request construction,
transport execution, quota admission, exchange feedback and
financial recovery.

---

## 4. Complete REST Execution Flow

The principal production execution path is:

```text
Financial Source
        │
        ▼
Recovery request
        │
        ▼
RecoveryCoordinator
        │
        ▼
RecoveryRestExecutor
        │
        ▼
StreamRestHandle
        │
        ▼
RestRequest
        │
        ▼
RestRequestResolver
        │
        ▼
ResolvedRestRequest
        │
        ▼
ExchangeRestClient
        │
        ├── Rate-limit admission
        ├── Concurrency admission
        ├── HTTP execution
        ├── Response-size enforcement
        ├── Exchange feedback
        └── Application-response validation
        │
        ▼
ExchangeRestResponse
        │
        ▼
Financial normalization
        │
        ▼
Financial integrity and reconciliation
```

The REST infrastructure returns native exchange responses.

It does not independently authorize canonical financial
publication.

The caller remains responsible for financial interpretation
and acceptance.

---

## 5. Architectural Ownership

| Component | Responsibility |
|---|---|
| RestRequest | Declarative endpoint request |
| RestRequestResolver | Native URL and parameter resolution |
| ResolvedRestRequest | Validated HTTP request representation |
| ExchangeRestClient | HTTP execution and transport limits |
| ExchangeRestService | Request resolution and execution coordination |
| StreamRestHandle | Instrument-bound financial REST operations |
| RateLimitManager | Shared quota admission |
| RecoveryCoordinator | Financial recovery job coordination |
| RecoveryRestExecutor | REST execution of recovery operations |
| Source integrity | Financial reconciliation and acceptance |

These components are not separate standalone processes.

They are cooperating Rust infrastructure components within
the existing Live application.

---

## 6. REST Runtime Construction

The application builds the REST infrastructure using:

```rust
ExchangeRestBootstrap::build(...)
```

Relevant implementation:

```text
rest/bootstrap.rs
rest/factory.rs
engine/src/live/application/runtime.rs
```

The construction process receives:

- Validated exchange configuration.
- Existing compiled exchange limiters.
- Exchange feedback policies.
- REST client resource limits.

It produces an existing REST client associated with the
shared rate-limit manager.

The client is reused by the application recovery
infrastructure.

Conceptually:

```text
Exchange configuration
          │
          ├── REST endpoint declarations
          ├── Quota declarations
          ├── Weight declarations
          └── Response-validation declarations
          │
          ▼
Compiled REST runtime
          │
          ▼
Shared ExchangeRestClient
```

Individual financial Sources do not need to construct
their own independent HTTP clients or exchange quota managers.

---

## 7. Declarative REST Requests

The principal request model is:

```rust
RestRequest
```

Relevant implementation:

```text
rest/request.rs
```

A request identifies:

- Exchange profile.
- Configured endpoint.
- Request parameters.
- Request priority.

For example:

```rust
let request = RestRequest::new(
    "binance_spot",
    "depth_snapshot",
)
.with_parameter("symbol", "BTCUSDT")
.with_parameter("limit", "100");
```

The caller does not independently construct a complete
exchange URL.

The request refers to an endpoint already declared in
the exchange configuration.

This preserves centralized endpoint ownership.

The request may also specify:

```rust
RequestPriority::High
RequestPriority::Normal
RequestPriority::Low
```

Priority influences limiter scheduling.

It does not bypass exchange rate limits.

---

## 8. REST Request Resolution

REST request resolution is implemented through:

```rust
RestRequestResolver
```

Relevant implementation:

```text
rest/resolver.rs
```

The resolver converts a declarative request into:

```rust
ResolvedRestRequest
```

The resulting representation contains applicable:

- Exchange profile.
- Endpoint identity.
- HTTP method.
- Resolved URL.
- Query parameters.
- Request timeout.
- Request priority.

### Resolution flow

```text
Resolve exchange profile
          ↓
Resolve configured endpoint
          ↓
Validate HTTP method
          ↓
Validate authentication requirements
          ↓
Resolve effective parameters
          ↓
Resolve endpoint path
          ↓
Validate request limits
          ↓
Construct resolved request
```

No HTTP request is performed during resolution.

An invalid request is rejected before consuming
network execution resources.

---

## 9. HTTP Method and Authentication Restrictions

The current production REST resolver supports:

```text
GET
```

Although the request model contains a POST representation,
the resolver and HTTP execution path explicitly reject
unsupported POST operations.

The existing REST subsystem is designed for public,
read-only market-data acquisition.

### Authentication

The current resolver accepts endpoint authentication
declarations corresponding to:

```text
none
public
```

It also accepts the absence of an authentication
requirement.

Endpoints requiring API credentials or another
authentication strategy are rejected.

An endpoint-specific authentication declaration takes
precedence over the exchange-wide authentication setting.

### Current limitation

The REST subsystem does not currently provide a complete
authenticated exchange API client.

It is not an order execution or private account
management infrastructure.

This also limits historical trade recovery when an
exchange requires API credentials to retrieve the
necessary native history.

---

## 10. Endpoint Parameter Resolution

The REST resolver distinguishes several parameter sources.

```text
Caller-provided parameters

Fixed endpoint configuration

Native template inputs

Configured defaults

Required outgoing parameters
```

For example, a configured endpoint may require:

```text
symbol
limit
category
```

Some parameters may be fixed by the exchange profile.

Other parameters are resolved using the actual
financial instrument.

### Fixed configuration

A configured fixed parameter cannot be silently replaced
by a caller.

An attempt to override a fixed endpoint parameter
produces an explicit error.

### Unknown parameters

Caller-provided parameters must correspond to:

- Declared outgoing endpoint parameters.
- Applicable configured template inputs.

Unknown parameters are rejected.

### Default limits

When an endpoint defines a default record or depth
limit, the resolver applies it when the caller does not
supply an explicit value.

The effective limit must be:

- A positive integer.
- Within the configured maximum.

The resolved effective parameters are subsequently
available to the weighted rate-limit accounting
implementation.

This is important because the request cost may depend
on the resolved depth or record limit.

---

## 11. URL Resolution

The REST resolver constructs the actual URL from:

```text
Configured base URL

Configured endpoint path

Validated path-template inputs
```

For example:

```text
Base:
    https://api.gateio.ws/api/v4

Endpoint:
    /futures/{settlement}/order_book

Resolved settlement:
    usdt
```

The resulting URL preserves the configured base path.

The implementation validates path segments and rejects
unsafe path representations.

The URL library performs applicable path encoding.

### Endpoint security

The current resolver permits HTTPS endpoints.

Plain HTTP is permitted only for explicitly recognized
local test hosts.

The resolver rejects inappropriate endpoint identities,
including embedded credentials and unexpected query or
fragment components.

The HTTP client also disables automatic redirects.

A configured REST endpoint therefore cannot silently
redirect the client into an unrelated execution path.

---

## 12. ExchangeRestService

The principal execution-facing service is:

```rust
ExchangeRestService
```

Relevant implementation:

```text
rest/service.rs
```

The service combines:

```text
Immutable exchange configuration store

Existing ExchangeRestClient
```

It exposes two principal execution paths.

### Single execution

```rust
execute(request)
```

This resolves the request and performs one HTTP attempt.

### Retried execution

```rust
execute_with_retry(request, policy)
```

This resolves the request once and invokes the existing
retry infrastructure.

Each subsequent HTTP attempt still passes through
the same rate-limit admission and feedback handling.

The service does not rebuild exchange configuration
or limiter infrastructure for each request.

---

## 13. Instrument-Bound REST Facade

The existing REST facade provides operations associated
with a particular financial Source.

Relevant implementation:

```text
rest/facade/
```

Its principal types include:

```rust
RestFacadeFactory
StreamRestHandle
StreamRestCapabilities
```

The factory creates a REST handle from the applicable
Source definition.

The handle retains:

- Exchange profile.
- Native instrument symbol.
- Instrument identity.
- Source definition.
- Available REST capabilities.
- Shared REST service reference.

Conceptually:

```text
Source definition
        │
        ▼
Instrument-bound REST handle
        │
        ├── Order-book snapshot
        ├── Recent trades
        └── Historical trade page
```

The caller does not need to reconstruct the instrument's
REST request parameters independently for each operation.

---

## 14. REST Capability Discovery

The existing capability compiler derives supported
operations from immutable exchange configuration.

It considers:

- Configured endpoint presence.
- Applicable authentication requirements.
- Supported pagination strategy.
- Configured endpoint limits.

The principal capability representation includes:

```rust
pub struct StreamRestCapabilities {
    pub depth_snapshot: Option<RestEndpointCapability>,
    pub recent_trades: Option<RestEndpointCapability>,
    pub historical_trades: Option<HistoricalTradesCapability>,
}
```

Capability discovery performs no network requests.

### Important distinction

```text
REST capability declared
          ≠
Endpoint currently reachable
          ≠
Required financial history available
          ≠
Automatic financial recovery implemented
```

A configured capability establishes that the current
infrastructure knows how to request the applicable
operation.

It does not prove financial history completeness.

---

## 15. Current Exchange REST Coverage

The existing capability integration tests establish
the following expected coverage for the maintained
exchange profiles.

| Exchange profile | Depth snapshot | Recent trades | Public historical trades |
|---|---|---|---|
| Binance Spot | Yes | Yes | Yes |
| Binance Linear | Yes | Yes | No |
| Binance Inverse | Yes | Yes | No |
| Bybit Spot | Yes | Yes | No |
| Bybit Linear | Yes | Yes | No |
| Bybit Inverse | Yes | Yes | No |
| Bitget Spot | Yes | Yes | No |
| Bitget Linear | Yes | Yes | No |
| Bitget Inverse | Yes | Yes | No |
| OKX Spot | Yes | Yes | Yes |
| OKX Linear | Yes | Yes | Yes |
| OKX Inverse | Yes | Yes | Yes |
| Gate.io Spot | Yes | Yes | Yes |
| Gate.io Linear | Yes | Yes | Yes |
| Gate.io Inverse | Yes | Yes | Yes |

These are configuration and capability-test expectations.

They are not newly observed public exchange results.

The absence of public historical capability does not
establish that the exchange offers no historical endpoint.

It means that the current public REST facade does not
expose a supported historical operation for that profile.

### Gate.io endpoint reuse

Gate.io may use the same native endpoint for recent
and historical trades.

The capability compiler explicitly supports this
fallback for its recognized Gate.io pagination strategies.

---

## 16. Native Instrument Binding

The REST facade resolves native financial identity
using the existing Source definition and exchange
configuration.

Relevant implementation:

```text
rest/facade/operations.rs
```

The main binding helpers are:

```text
bind_symbol

bind_native_category

bind_native_settlement
```

### Native symbol

Different exchanges require different instrument
parameter names.

For example:

```text
Binance:
    symbol

OKX:
    instId

Gate.io:
    contract
    currency_pair
```

The facade binds the applicable native instrument
identity using the endpoint configuration.

### Native category

An endpoint may require an exchange-specific
market classification.

The current implementation resolves the configured
native REST category from the Source instrument-type
information and the applicable market mapping.

Missing or unsupported mappings produce an error.

### Native settlement

An endpoint may require settlement-specific URL
resolution.

The current facade can obtain the Source settlement
asset and verify that it is supported by the exchange
profile.

For example:

```text
Settlement asset:
    USDT

Native settlement:
    usdt
```

The resolved value participates in the configured
endpoint template.

### Remaining limitation

The native category resolver requires the Source's
instrument-type value to correspond to a configured
native market type or WebSocket instrument type.

This can be insufficient when the stored instrument
type describes a canonical financial classification
such as a perpetual instrument, while the exchange
requires a native category such as:

```text
USDT-FUTURES
```

The current implementation must be verified against
actual persisted instrument definitions.

Do not assume that the existing facade can automatically
resolve every canonical-to-native market mapping.

---

## 17. Depth Snapshot Requests

The instrument-bound REST handle exposes:

```rust
snapshot()
snapshot_with_depth(depth)
```

The operation:

1. Verifies that the profile exposes a depth snapshot.
2. Resolves the actual configured endpoint.
3. Binds native instrument parameters.
4. Applies the requested depth when supplied.
5. Validates the endpoint limit.
6. Executes the request through the shared service.

A successful REST snapshot response is not yet an
authoritative synchronized order book.

The corresponding Source must still establish:

- Snapshot identity.
- Snapshot sequence evidence.
- Applicable synchronization strategy.
- Buffered incremental update compatibility.
- Current Source and acquisition generation.
- Financial quantity interpretation.

For example:

```text
REST snapshot received
          ↓
Normalize snapshot
          ↓
Validate financial sequence evidence
          ↓
Bridge buffered WebSocket updates
          ↓
Establish authoritative book state
```

The depth integrity review will examine these
financial synchronization responsibilities separately.

---

## 18. Recent Trade Requests

The instrument-bound handle exposes:

```rust
recent_trades()
recent_trades_with_limit(limit)
```

These operations fetch the applicable recent native
trade population.

A recent trade request can be useful for recovering
a relatively short financial discontinuity.

However, recent trade availability does not independently
establish that the returned observations cover the
entire required recovery interval.

For example:

```text
Last accepted trade:
    Native identity 1000

Current observation:
    Native identity 2000

Recent REST response:
    Native identities 1500–2000
```

The REST request may have succeeded.

The complete missing trade interval has not necessarily
been recovered.

The Source integrity and recovery implementation must
establish actual correspondence.

---

## 19. Historical Trade Pagination

The existing historical REST facade supports several
native pagination strategies.

Relevant implementation:

```text
rest/facade/history.rs
```

The cursor representation is:

```rust
pub enum HistoricalTradeCursor {
    Latest,

    TradeId {
        from_id: u64,
    },

    Okx {
        before: Option<u64>,
        after: Option<u64>,
    },

    GateTimeRange {
        from: u64,
        to: u64,
    },
}
```

### Binance trade-ID pagination

Supports requests beginning from an explicitly supplied
native numerical trade ID.

### OKX pagination

Preserves the native meaning of:

```text
before
after
```

The facade does not independently reinterpret these
parameters into a universal pagination direction.

Providing both cursor directions simultaneously is
rejected.

### Gate.io time-range pagination

Supports an explicitly supplied Unix-seconds time range.

The start must precede the end.

### Historical page representation

A page request combines:

```rust
pub struct HistoricalTradePage {
    pub cursor: HistoricalTradeCursor,
    pub limit: Option<u64>,
}
```

The facade validates that the cursor corresponds to
the applicable exchange pagination capability.

---

## 20. Pagination Is Not Historical Recovery

The historical facade fetches one exchange-native page.

It does not automatically:

- Fetch every required subsequent page.
- Reconcile overlapping pages.
- Establish the correct final cursor.
- Normalize native trades.
- Deduplicate financial executions.
- Detect conflicting observations.
- Establish complete financial history.

Conceptually:

```text
REST facade
    Fetch requested native page

Financial recovery policy
    Determine which page is required next

Financial integrity
    Determine whether the observations close the gap
```

This separation is particularly important when extending
automatic trade recovery to additional exchanges.

The existing historical REST interface should be reused.

The missing work primarily concerns financial recovery
policy and reconciliation.

---

## 21. HTTP Client

The central HTTP implementation is:

```rust
ExchangeRestClient
```

Relevant implementation:

```text
rest/client.rs
```

It uses the existing `reqwest` HTTP client.

Its shared resources include:

- HTTP client.
- Compiled REST limiter profiles.
- Exchange feedback configuration.
- Shared RateLimitManager.
- Concurrency semaphore.
- Maximum response-body size.

Cloning the existing client retains shared underlying
resources.

It does not allocate an independent exchange quota
for every caller.

### Single request execution

```text
Resolved request
      ↓
Compile applicable request cost
      ↓
Acquire rate-limit permission
      ↓
Acquire HTTP concurrency permit
      ↓
Execute request
      ↓
Inspect status and headers
      ↓
Read bounded response body
      ↓
Interpret exchange feedback
      ↓
Validate application response
      ↓
Return structured response
```

---

## 22. REST Resource Limits

The production application currently constructs:

```rust
RestClientConfig {
    max_concurrent_requests: 8,
    max_response_bytes: 4 << 20,
}
```

This means:

| Resource | Current production value |
|---|---:|
| Concurrent HTTP requests | 8 |
| Maximum response body | 4 MiB |

These values are currently established in application
construction rather than the general TOML model.

### Concurrency limit

The client uses a shared semaphore.

The concurrency permit constrains simultaneous HTTP
execution and the associated response processing.

It is distinct from exchange request quota admission.

### Response size

The client validates the advertised response length
when available.

It also enforces the body limit incrementally while
reading response chunks.

This prevents a server from bypassing the configured
body limit merely by omitting Content-Length.

### Memory qualification

The response-body limit does not represent the complete
memory required to process a response.

Additional allocations may include:

- HTTP transport buffers.
- Response chunks.
- Parsed JSON objects.
- Financial normalization results.
- Recovery queues.
- Retained financial observations.

The current REST limits are important local resource
controls, not a complete global memory reservation.

---

## 23. REST Request Deadlines

The current request resolver uses the configured
REST timeout.

If no timeout is configured, the resolver uses a
ten-second default.

The production `execute_once` interface applies one
end-to-end attempt timeout.

That timeout includes:

```text
Waiting for exchange quota
        +
Waiting for concurrency admission
        +
HTTP connection
        +
Response reading
        +
Applicable response processing
```

A request cannot remain indefinitely queued merely
because no network request has started.

The client also applies the resolved timeout to the
HTTP request itself.

### Cancellation

Dropping an attempt while it is waiting for rate-limit
admission releases its pending limiter registration.

The limiter uses a cancellation guard for this purpose.

An already consumed rate-limit charge is not automatically
returned merely because a later execution stage is
cancelled.

This is conservative local accounting.

---

## 24. Response Validation

The REST client distinguishes three validation areas.

```text
HTTP transport result

HTTP status

Exchange application response
```

These are not interchangeable.

### Example

An exchange may return:

```json
{
  "code": "some_error",
  "data": null
}
```

with an HTTP success status.

The HTTP operation may have completed successfully,
while the exchange application rejected the request.

### Application-response rules

Relevant implementation:

```text
rest/application.rs
rest/factory.rs
```

The existing compiler supports configured response
representations including:

```text
Raw JSON responses

Application-response envelopes
```

For envelope-based responses, applicable validation
may examine:

- Native status or code field.
- Recognized success codes.
- Native diagnostic message.
- Applicable data field.

The client rejects unsuccessful or invalid application
responses instead of treating every HTTP 200 response
as successful financial acquisition.

---

## 25. Structured REST Responses

Successful requests return:

```rust
ExchangeRestResponse
```

The response retains applicable:

- Exchange profile.
- Endpoint identity.
- HTTP status.
- Parsed native JSON body.
- Selected response headers.
- Elapsed execution time.
- Body size.
- Attempt count.

The response does not automatically contain canonical
financial events.

The applicable financial normalization subsystem
interprets its native body.

### Error representation

Failures use:

```rust
RestError
RestErrorKind
```

The error representation can retain applicable:

- Error classification.
- Exchange profile.
- Endpoint identity.
- Diagnostic message.
- HTTP status.
- Exchange error code.
- Retry-after information.
- Attempt count.

This allows the caller to distinguish transport,
configuration and exchange rejection failures.

---

## 26. Rate-Limiting Architecture

The rate-limiting infrastructure provides a general
quota admission system.

It is shared by the relevant REST and WebSocket
infrastructure.

```text
REST snapshot
REST recent trades
REST historical trades
WebSocket connection attempt
             │
             ▼
      Compiled operation
             │
             ▼
      RateLimitManager
             │
             ▼
       Applicable budgets
```

Physical WebSocket connections additionally maintain
their own applicable connection-local outbound
rate-limit state.

The architecture distinguishes:

```text
Exchange-enforced request limits

MarketForge operational concurrency limits

Global server resource management
```

The first two already have substantial implementation.

The third is a separate future Live capability.

---

## 27. Rate-Limit Budget Identity

A quota must be associated with its actual exchange
enforcement scope.

The existing identity model is:

```rust
pub struct BudgetId {
    pub exchange: ExchangeId,
    pub service: String,
    pub rule: String,
    pub scope: BudgetScope,
}
```

This is a significant architectural decision.

An exchange identifier alone is insufficient to
identify a particular quota.

For example, one exchange may maintain independent
limits for:

```text
Spot REST API

Linear futures REST API

Inverse futures REST API

Public WebSocket API
```

Other exchanges may share request limits across several
market categories.

The budget identity allows those differences to be
represented explicitly.

### Budget scopes

The existing scope representation includes:

```rust
pub enum BudgetScope {
    Egress(String),
    Connection(u64),
    Credential(String),
    Process,
}
```

These represent different quota ownership domains.

| Scope | Purpose |
|---|---|
| Egress | Shared external network quota |
| Connection | Physical connection-local quota |
| Credential | Account or credential-associated quota identity |
| Process | Explicit local process-wide quota |

The credential scope exists as a general representation.

It does not independently establish authenticated REST
support.

---

## 28. Time-Window Quotas

The existing quota representation is:

```rust
pub struct WindowQuota {
    pub capacity: u64,
    pub window: Duration,
}
```

A quota defines the maximum accumulated cost during
its applicable time window.

For example:

```text
Capacity:
    100

Window:
    10 seconds
```

The quota may represent either:

```text
100 requests per 10 seconds

100 units of weighted request cost per 10 seconds
```

The budget does not assume that every operation costs
exactly one unit.

Actual costs are supplied by the compiled operation.

---

## 29. Sliding-Window Accounting

The underlying budget implementation is:

```rust
RateLimitBudget
```

Relevant implementation:

```text
limiter/budget.rs
```

It retains:

```text
Configured quota

Ordered usage records

Accumulated used capacity
```

Each usage record contains the applicable admission
timestamp and operation cost.

The implementation uses monotonic time.

### Admission

Conceptually:

```text
Expire old usage records
          ↓
Calculate currently available capacity
          ↓
Validate requested cost
          ↓
Accept or delay operation
```

When a request is accepted, its cost is retained
until the applicable sliding-window lifetime expires.

### Example

Assume an illustrative quota:

```text
Capacity: 10
Window:   60 seconds
```

Current retained usage:

```text
Request A: cost 3

Request B: cost 5

Used capacity: 8

Available capacity: 2
```

A new operation costing 3 cannot be immediately
admitted.

It must wait until sufficient earlier usage expires.

The accounting model is not based on a single periodic
reset of the complete budget.

---

## 30. Request Weights

Different REST operations may consume different
amounts of exchange quota.

The existing weight compiler supports:

```rust
CompiledWeightPolicy
```

Relevant implementation:

```text
limiter/factory/weight.rs
```

The supported weight families are:

| Strategy | Meaning |
|---|---|
| Fixed | Constant weighted cost |
| RequestCount | Configured request-count cost |
| Discrete | Exact parameter-value cost lookup |
| Tiered | Upper-bound parameter cost lookup |

### Fixed policy

Every applicable request consumes the same weighted
cost.

### Discrete policy

The effective request parameter must match an
explicit configured value.

### Tiered policy

The compiler selects the smallest applicable upper
bound that includes the requested parameter value.

Conceptually:

```text
Depth <= 100:
    Cost 5

Depth <= 500:
    Cost 10

Depth <= 1000:
    Cost 20
```

These values are illustrative.

Actual exchange costs must come from the maintained
configuration and verified quota contract.

### Effective request parameters

The client calculates request weights from the
resolved numeric query parameters.

This includes applicable endpoint defaults.

Consequently, an implicit default depth and an
explicit request for the same effective depth should
produce equivalent request cost.

---

## 31. Atomic Multi-Budget Admission

One REST request may consume several applicable
exchange quotas simultaneously.

The operation representation is:

```rust
pub struct RateLimitedOperation {
    pub charges: Vec<BudgetCharge>,
    pub priority: RequestPriority,
}
```

For example:

```text
One depth snapshot request:

Global IP quota:
    Cost 1

Native endpoint quota:
    Cost 1

Weighted request quota:
    Cost 5
```

The existing RateLimitManager checks the complete
applicable charge population before admitting
the operation.

The charges are committed under one synchronization
boundary.

The operation must not consume one budget and then
remain indefinitely waiting for another required
budget.

Conceptually:

```text
Budget A available?
Budget B available?
Budget C available?

All available:
    Admit and charge all.

Any unavailable:
    Wait without partial quota admission.
```

The implementation rejects invalid and duplicate
budget charges.

An operation with no required charges is rejected
by the general operation model.

The REST policy compiler also rejects unprotected
configured REST endpoints.

---

## 32. Shared RateLimitManager

The central quota scheduler is:

```rust
RateLimitManager
```

Relevant implementation:

```text
limiter/manager.rs
```

Its shared state includes:

- Registered budgets.
- Current usage accounting.
- Pending requests.
- Exchange-directed cooldowns.
- External usage observations.
- Request identity allocation.
- Pending request capacity.

Cloning the manager shares this underlying state.

This is important because REST and WebSocket components
must participate in the applicable common quota
ownership.

The manager is not rebuilt for each REST request.

### Production pending capacity

The application currently constructs the shared
manager with:

```text
Maximum pending requests: 1024
```

This limits the number of waiting quota-admission
requests.

It is not a limit on the total number of financial
Sources.

---

## 33. Request Priority and Scheduling

The existing priority model contains:

```rust
pub enum RequestPriority {
    High,
    Normal,
    Low,
}
```

The rate-limit manager schedules eligible requests
using effective priority.

Its selection considers:

- Base request priority.
- Time spent waiting.
- Request identity.
- Availability of all required budgets.

### Priority aging

The current implementation increases effective priority
for every five seconds a request remains waiting.

Conceptually:

```text
Effective priority =
    Base priority
    +
    Waiting-time contribution
```

This reduces the risk of indefinitely postponing
older lower-priority requests.

It does not establish a universal mathematical guarantee
against starvation under every possible workload.

### Blocked requests

A high-priority request waiting for an exhausted
budget does not necessarily block unrelated eligible
operations.

The scheduler searches for the highest-priority
request whose complete budget population is available.

For example:

```text
Request A:
    Waiting for exhausted Binance quota.

Request B:
    Uses available OKX quota.

Request B may proceed.
```

### Re-evaluation

The manager combines notification-based wake-ups with
a bounded periodic recheck.

The current maximum recheck interval is:

```text
250 milliseconds
```

This is a scheduling fallback, not an exchange quota
window.

---

## 34. Cancellation and Limiter Ownership

The limiter tracks waiting requests through explicit
registration identities.

A pending acquisition owns a cancellation guard.

If its future is cancelled before admission, the
guard removes the pending request.

This prevents abandoned work from permanently
occupying the quota scheduler.

For example:

```text
Source requests recovery
        ↓
Request waits for exchange quota
        ↓
Source generation is retired
        ↓
Recovery future is cancelled
        ↓
Pending limiter registration is removed
```

Already admitted charges remain part of local
sliding-window usage.

Cancellation cannot generally prove that an external
exchange did not receive the associated request.

The current accounting model therefore avoids
blindly refunding consumed quota.

---

## 35. REST Quota Compilation

The REST limiter compiler is:

```rust
RestLimiterCompiler
```

Relevant implementation:

```text
limiter/factory/rest.rs
```

It compiles applicable:

- IP request-count quotas.
- Global request-count quotas.
- Named endpoint policies.
- Weighted shared quotas.
- Request weight policies.

The compiler constructs the complete charge population
for each supported endpoint.

### Shared versus endpoint-specific quotas

The existing grouping model supports:

```rust
pub enum RestQuotaGrouping {
    SharedPolicy,
    PerEndpoint,
}
```

#### SharedPolicy

All applicable endpoints referencing the same named
policy can consume one shared budget.

#### PerEndpoint

Individual native HTTP endpoints receive separate
budget identities.

Equivalent native endpoints may share a budget across
market profiles when their service and scope identities
match.

This distinction must reflect actual exchange quota
semantics.

It must not be selected arbitrarily.

---

## 36. Binance Weighted REST Quotas

The Binance profiles use applicable weighted request
pools.

The existing application requires explicit operator
input for weighted capacity and window values.

The daemon accepts:

```text
--rest-weight PROFILE=CAPACITY/WINDOW_SECONDS
```

For example:

```text
--rest-weight binance_spot=<verified-capacity>/<window>
```

The application does not automatically discover or
invent the applicable numeric quota.

If the required weighted capacity is missing,
limiter compilation fails explicitly.

### API family separation

The application constructs separate weighted
budget identities for the applicable Binance
market profiles.

Conceptually:

```text
Binance Spot REST weighted pool

Binance Linear REST weighted pool

Binance Inverse REST weighted pool
```

This is important where the respective native API
families maintain separate quota accounting.

### Current limitation

The production daemon relies on supplied quota values.

It does not currently provide a complete automated
quota-discovery and dynamic quota-adjustment system.

---

## 37. WebSocket Rate Limits

WebSocket rate-limit compilation is implemented through:

```rust
WebSocketLimiterCompiler
```

Relevant implementation:

```text
limiter/factory/websocket.rs
```

The compiler distinguishes:

```text
Shared connection-attempt limits

Connection-local outbound limits

Connection-local subscription limits

Connection capacity constraints
```

### Shared connection-attempt budgets

Applicable quotas can constrain:

- Connection attempts during a configured window.
- Connection attempts per second.

These are associated with the applicable exchange
service and egress identity.

### Connection-local budgets

A physical connection can maintain applicable:

- Outbound messages per second.
- Subscription operations per hour.
- Subscription requests per hour.

These quotas are instantiated separately for the
physical connection.

The connection-local limiter is:

```rust
ConnectionRateLimiter
```

Its local pending request capacity is currently:

```text
64
```

### Subscription charge composition

A subscription message may need to consume both:

```text
Outbound message quota

Subscription operation quota
```

The connection limiter combines the applicable
charges in one operation.

Calling ordinary outbound admission again for the
same subscription message would incorrectly charge
the outbound quota twice.

The existing architecture explicitly distinguishes
these operations.

---

## 38. WebSocket Capacity Constraints

The WebSocket limiter compiler also produces:

```rust
WebSocketCapacityConstraints
```

This representation includes applicable:

- Maximum connections per IP.
- Maximum market-data connections per IP.
- Maximum subscriptions per connection.
- Recommended subscriptions per connection.
- Maximum arguments per subscription request.
- Maximum subscription payload size.
- Maximum argument characters.

These are not all time-window quotas.

For example:

```text
300 connection attempts per time window
```

is different from:

```text
Maximum 100 simultaneously open connections
```

The first constrains activity over time.

The second constrains retained active connection
ownership.

The existing connection-slot allocator consumes
the applicable subscription capacity.

The inspected architecture does not establish that
every compiled connection and subscription capacity
constraint is enforced along every production path.

A targeted enforcement audit is required.

Do not count a compiled constraint as enforced
merely because it appears in a Rust structure.

---

## 39. Exchange Feedback

The REST client can interpret exchange throttling
and usage feedback.

Relevant implementation:

```text
rest/feedback.rs
limiter/feedback.rs
limiter/manager.rs
```

The principal feedback pipeline is:

```text
Native HTTP response
        ↓
Status and headers
        ↓
RestFeedbackInterpreter
        ↓
RestFeedbackAdapter
        ↓
Normalized RateLimitFeedback
        ↓
Shared RateLimitManager
```

Feedback may represent:

- Exchange throttling.
- Temporary exchange restriction.
- Retry-after duration.
- Configured exchange error code.
- Exchange-reported usage.

The rate-limit manager remains the central authority
for applying normalized quota feedback.

---

## 40. Early HTTP Feedback

The REST client inspects HTTP status and relevant
response headers before reading the complete body.

This is an important correctness property.

For example:

```text
HTTP 429 received
        ↓
Apply exchange cooldown
        ↓
Attempt response-body reading
```

Even if subsequent body reading fails, the applicable
HTTP-level throttling information has already been
processed.

A malformed or oversized error body must not erase
known exchange throttling information.

After reading the body, the client can perform
additional application-level feedback interpretation.

---

## 41. Throttling and Temporary Restrictions

The existing feedback interpreter recognizes:

```text
HTTP 429
```

as standard throttling.

Exchange configuration can also declare additional
throttling statuses, temporary restriction statuses
and native application error codes.

The implementation does not assume that every arbitrary
exchange application error indicates rate limiting.

### HTTP 418

The feedback interpreter treats HTTP 418 as a temporary
exchange restriction only when the corresponding
exchange configuration declares that meaning.

It does not assign Binance-specific semantics
universally to every exchange.

### Application-level throttling

An exchange may communicate throttling through
a native JSON error code even when the HTTP status
does not directly identify throttling.

The interpreter can recognize a configured native
rate-limit error code.

This feedback can establish the applicable shared
limiter cooldown.

---

## 42. Retry-After and Cooldowns

The current feedback interpreter supports numeric
Retry-After values expressed in seconds.

For example:

```text
Retry-After: 5
```

can produce a five-second cooldown.

The current implementation does not support the
HTTP-date representation of Retry-After.

Missing, invalid or zero cooldown durations are
handled by the applicable fallback policy.

### Cooldown application

When the exchange does not identify precisely which
charged quota caused throttling, the feedback adapter
conservatively applies the cooldown to every budget
charged by the operation.

Conceptually:

```text
Request consumes budgets A and B.

Exchange throttles request.

Cooldown applied to A and B.
```

The manager does not shorten an existing active
cooldown merely because another feedback event
suggests a shorter duration.

### Production fallback

The current Live application constructs its REST
feedback policies with:

```text
Fallback cooldown: 100 milliseconds
```

This is a fixed production construction value.

It is not independently verified as suitable for
every exchange or temporary restriction.

The fallback policy requires particular review for
exchange restrictions without a usable Retry-After
value.

---

## 43. Exchange-Reported Usage

Some exchanges return current quota usage in
response headers.

The existing feedback infrastructure can interpret
configured usage-header prefixes.

It supports explicit mappings through:

```rust
RestUsageBinding
```

Such a binding associates:

```text
Native usage header

Actual compiled budget identity

Applicable quota window
```

### Current accounting semantics

Exchange-reported usage is observational.

The manager retains the latest applicable usage
observation without automatically replacing or
incrementing its locally tracked sliding-window
usage.

This prevents blindly double-counting requests.

For example:

```text
MarketForge locally observes:
    100 quota units used

Exchange reports:
    150 quota units used
```

The implementation does not automatically assume
that total usage equals 250.

The reported 150 may already include MarketForge's
100 units.

### Architectural consequence

Local quota accounting and exchange-reported usage
remain distinct.

However, external usage does not currently reduce
local admission capacity merely because the exchange
reports higher consumption.

If other applications use the same public egress or
exchange quota, local accounting alone cannot
establish complete external quota availability.

---

## 44. Confirmed Feedback Integration Gap

The inspected production Live application constructs
its feedback policies using:

```rust
RestFactoryFeedbackPolicy::new(
    vec![],
    Duration::from_millis(100),
)
```

The empty vector means that normal application
construction supplies no explicit usage-header
bindings.

Consequently:

```text
Usage header interpretation infrastructure exists.

Usage-to-budget mapping infrastructure exists.

Production application supplies no usage bindings.
```

The client may retain applicable response headers.

However, the production feedback path does not
establish the corresponding budget-associated
usage observations through the empty mapping.

Cooldown feedback remains available.

### Recommended remaining work

Establish explicit verified usage-header mappings
for applicable exchange quotas.

Ensure that the mappings refer to:

- Correct exchange API family.
- Correct egress scope.
- Correct compiled budget.
- Correct quota window.

Do not infer a budget identity solely from a
header name.

Initially, usage observations can remain diagnostic.

Any future adaptive admission mechanism requires
a carefully established accounting contract.

---

## 45. Retry Infrastructure

The existing REST retry policy is:

```rust
pub struct RestRetryPolicy {
    pub max_attempts: u32,
    pub overall_timeout: Duration,
    pub backoff: BackoffConfig,
}
```

Relevant implementation:

```text
rest/retry.rs
infrastructure/backoff.rs
```

The retry executor distinguishes retryable and
non-retryable failures.

### Retry eligibility

Automatic retry is restricted to read-only GET
operations.

Applicable retry candidates include:

- Network failures.
- Request timeouts.
- Rate-limited responses.
- Selected transient HTTP server statuses.

The implementation explicitly stops automatic
retry for a rate-limited HTTP 418 response.

Other errors are treated according to their
existing classifications.

For example, an invalid configuration or unsupported
authentication requirement should not be retried
indefinitely.

### Bounded execution

The retry policy establishes:

```text
Maximum number of attempts

Overall retry operation timeout

Backoff policy
```

The overall timeout includes request attempts,
quota waiting and retry delays.

---

## 46. REST Retry and Shared Cooldowns

Each retry attempt returns through the normal
REST execution path.

```text
Attempt 1
    ↓
Acquire rate-limit quota
    ↓
Request fails
    ↓
Apply backoff
    ↓
Attempt 2
    ↓
Acquire rate-limit quota again
```

The retry infrastructure does not independently
bypass the rate-limit manager.

It also does not separately sleep for Retry-After
on top of an independently maintained limiter
cooldown.

Instead:

```text
Local retry backoff
        ↓
Re-enter shared limiter admission
        ↓
Respect any remaining exchange cooldown
```

This avoids duplicating independent cooldown
authorities.

### Jitter

The shared exponential backoff utility supports
configurable equal-jitter behavior.

This differs from the inspected production
WebSocket reconnect policy, which does not consume
the general jitter setting.

---

## 47. Current Production Retry Integration

The REST service provides both:

```rust
execute(...)
execute_with_retry(...)
```

However, the inspected instrument-bound facade
operations use:

```rust
self.service().execute(request).await
```

This applies to:

- Depth snapshots.
- Recent trades.
- Historical trade pages.

The production `RecoveryRestExecutor` invokes
these existing facade operations.

Consequently, the inspected recovery REST execution
path performs one HTTP attempt per facade request.

It does not automatically invoke the generic
REST retry executor.

The financial recovery subsystem may independently
schedule subsequent work according to its own
policy.

That is not equivalent to the generic HTTP retry
mechanism being integrated into every recovery request.

### Recommended investigation

Determine where retry authority should reside
for each recovery operation.

Preserve distinctions between:

```text
Retry the same HTTP request.

Request another historical page.

Start a new financial recovery attempt.

Invalidate the current Source generation.
```

These are different operations.

Do not add independent retries at multiple layers
without establishing a bounded combined policy.

---

## 48. Financial Recovery Integration

The broader recovery infrastructure resides within:

```text
engine/src/live/recovery/
```

The REST-facing recovery executor is:

```rust
RecoveryRestExecutor
```

The executor accepts scheduled financial recovery
jobs and dispatches the applicable operation through
the instrument-bound REST facade.

Supported operation families include:

```text
DepthSnapshot

RecentTrades

HistoricalTrades
```

The executor validates that:

- The Source definition is structurally valid.
- The recovery operation matches the Source channel.
- The applicable REST capability exists.
- The native request can be constructed.

It returns the native REST response.

The executor does not independently decide that
financial recovery has succeeded.

### Production recovery resource limits

The application currently constructs:

| Resource | Current value |
|---|---:|
| Recovery command capacity | 128 |
| Maximum recovery requests | 128 |
| Maximum recovery jobs | 64 |
| Maximum concurrent recovery jobs | 8 |

These are distinct from the HTTP client's concurrent
request capacity.

The recovery scheduler controls recovery job ownership.

The REST client controls HTTP execution.

The limiter controls exchange quota admission.

---

## 49. Recovery Priority Integration

The general REST request representation supports
high, normal and low priority.

The instrument-bound facade constructs requests
using the default REST request priority.

The inspected production recovery executor does not
independently assign a recovery-specific REST
priority.

This means that the existing priority scheduler
should not be interpreted as a complete operational
policy for prioritizing financial recovery against
other REST workloads.

At present, ordinary Live REST activity is primarily
associated with the recovery infrastructure.

As additional REST consumers become available,
the applicable priority policy may become more
important.

### Future relationship with the Resource Manager

A central Live resource manager may establish
workload priorities and admission constraints.

The existing exchange limiter should still remain
responsible for enforcing the actual exchange quotas.

A global workload priority must never authorize
bypassing an exchange rate limit.

---

## 50. Rate-Limit Observability

The limiter exposes structured operational snapshots.

Relevant implementation:

```text
limiter/snapshot.rs
```

A budget snapshot contains applicable:

- Budget identity.
- Configured capacity.
- Configured window.
- Locally consumed capacity.
- Locally available capacity.
- Pending requests.
- Remaining cooldown.
- Latest exchange-reported usage.
- Age of the external usage observation.

The manager snapshot provides a consolidated view
of its registered budgets.

Conceptually:

```text
Exchange quota
├── Configured capacity
├── Local usage
├── Available local capacity
├── Pending requests
├── Active cooldown
└── External usage observation
```

These observations should remain available to the
appropriate metrics and administrative interfaces.

### Important distinction

A locally available quota does not necessarily
establish externally available exchange capacity.

External activity and incomplete quota observations
remain possible.

The snapshot must preserve this distinction.

---

## 51. Confirmed Issue: Production and Test Quota Grouping

This is one of the most important findings of this
implementation review.

The underlying limiter factory supports explicit
exchange-specific service identities and quota
grouping.

However, the production application constructs
its bindings differently from the existing exchange
contract tests.

### Production construction

Relevant implementation:

```text
engine/src/live/application/infrastructure.rs
```

The production helper uses general REST service
identities corresponding to:

```text
<exchange>_rest
```

It constructs endpoint policy bindings using the
default grouping:

```rust
RestQuotaGrouping::SharedPolicy
```

Weighted budgets receive separate profile-specific
identities.

The WebSocket shared connection-attempt bindings use
general exchange-level service identities.

### Exchange contract tests

Relevant implementation:

```text
engine/tests/live/exchanges/contracts/rate_limits.rs
```

The tests construct more specific service identities.

Examples include:

```text
binance_spot_rest

binance_linear_rest

bybit_v5_rest

okx_v5_rest

bitget_uta_v3_rest

gateio_spot_rest

gateio_futures_rest
```

The tests also explicitly select:

```rust
RestQuotaGrouping::PerEndpoint
```

for applicable endpoint policies.

### Consequence

The test infrastructure can verify one budget-sharing
contract while the actual daemon uses another.

For example, the tests may establish independent
native endpoint budgets while production binds the
endpoints according to a shared named policy.

The result may be:

- Unnecessarily shared quotas.
- Incorrectly separated quotas.
- Artificially reduced available throughput.
- Incorrect cross-profile quota ownership.
- Startup conflicts when incompatible quotas receive
  the same budget identity.

The exact consequence depends on the configured
exchange policy.

This inspection establishes the production/test
construction mismatch.

It does not establish that every production budget
is incorrect or that an actual exchange quota
violation has occurred.

### Recommended remaining work

Establish one authoritative production quota-binding
implementation.

Use the actual production construction in the
exchange contract tests.

Verify the intended sharing and separation rules
for each supported exchange API family.

Do not maintain a more accurate quota-binding
implementation exclusively inside test helpers.

---

## 52. Admission Timing and Actual HTTP Execution

The inspected REST client performs:

```text
Acquire rate-limit quota
          ↓
Acquire HTTP concurrency permit
          ↓
Send HTTP request
```

The local sliding-window charge is recorded when
rate-limit admission succeeds.

It is not recorded at independently confirmed
HTTP transmission time.

### Operational consideration

When HTTP concurrency is exhausted, an operation
may receive a quota charge and then wait before its
actual network request begins.

This introduces a difference between:

```text
Local admission timestamp

Actual HTTP transmission timestamp
```

The implementation does not refund the charge if
the request is subsequently cancelled.

That is conservative with respect to unused local
quota.

However, under significant concurrency delay,
admission-time accounting and actual exchange-side
request timing may diverge.

In particular, a local usage record could expire
before the delayed request is transmitted.

The complete effect on actual exchange window
enforcement requires targeted concurrency testing.

Do not assume that an atomic quota manager alone
proves exact quota enforcement at the network boundary.

### Recommended investigation

Verify that request admission and actual transmission
remain sufficiently coordinated under saturated
HTTP concurrency.

Preserve cancellation safety and avoid holding
unnecessary network resources during long quota waits.

Do not redesign admission ordering without evidence
of an actual problematic workload or correctness defect.

---

## 53. Process-Local Quota Ownership

The existing RateLimitManager is a shared in-process
Rust authority.

Its clones share one underlying state.

However, an egress identity is not independently
a distributed quota coordination service.

For example:

```text
Live process A
    Egress = primary

Live process B
    Egress = primary
```

Using the same textual egress identity does not
automatically make their independent in-memory
limiters share accounting.

The current architecture therefore does not
independently coordinate exchange quotas across:

- Multiple Live daemon processes.
- Other applications using the same public IP.
- Other servers behind the same network egress.
- Independent exchange API consumers.

This limitation becomes important when considering
future deployment architecture.

The current single-process shared limiter remains
appropriate for its established local responsibility.

Distributed quota coordination should not be
implemented without a demonstrated deployment
requirement.

---

## 54. Relationship With Global Resource Management

The existing limiter manages exchange-enforced quotas.

The application also establishes local operational
limits such as:

```text
HTTP concurrency

Response body size

Pending quota requests

Recovery job concurrency

WebSocket connection limits
```

These mechanisms do not establish a unified resource
allocation for the entire server.

For example:

```text
REST recovery
    Waiting for exchange quota

Live processing
    Executing financial computations

Historical Pipeline
    Consuming CPU, memory and disk bandwidth

PostgreSQL
    Executing financial storage operations
```

These workloads require different resource
considerations.

The future Live Resource Manager should coordinate
applicable workload budgets.

It should not replace the existing exchange limiter.

The intended separation is:

```text
Live Resource Manager
    May this workload consume local resources?

Exchange RateLimitManager
    May this native request consume exchange quota?
```

Both conditions may need to be satisfied.

---

## 55. Existing REST Verification Infrastructure

The deterministic REST integration tests reside within:

```text
engine/tests/live/integration/rest/
├── all_profiles.rs
├── capabilities.rs
├── factory.rs
├── main.rs
├── native_binding.rs
├── operations.rs
├── pagination.rs
├── service.rs
└── support.rs
```

Additional exchange contract tests reside within:

```text
engine/tests/live/exchanges/contracts/rest/
```

Rate-limit contract tests reside within:

```text
engine/tests/live/exchanges/contracts/rate_limits.rs
```

The existing tests cover applicable:

- Endpoint resolution.
- Native parameter binding.
- REST capabilities.
- Snapshot requests.
- Recent trade requests.
- Historical pagination.
- HTTP execution.
- Response validation.
- Shared budget ownership.
- Weighted request policies.
- Cross-profile quota sharing.
- Connection-local quota isolation.
- Limiter cancellation.

The source modules also contain substantial unit
verification.

---

## 56. Important Existing Rate-Limit Tests

The exchange contract test suite contains scenarios
including:

```text
bitget_markets_share_rest_budgets

bitget_snapshot_quota_is_shared_across_markets

bybit_markets_share_http_ip_budget

binance_market_families_have_separate_weights

okx_matching_endpoints_share_budgets

bitget_websocket_attempts_share_ip_budget

websocket_connections_have_independent_message_budgets
```

These tests establish important intended exchange
quota relationships.

For example, the Bitget shared snapshot test consumes
the configured order-book quota across different
market profiles.

It then verifies that another snapshot request
cannot immediately obtain quota.

The recent-trade endpoint retains its separate
applicable endpoint capacity.

This is a useful existing test foundation.

However, as established earlier, the production
binding construction must be aligned with these
tested contracts.

---

## 57. Existing HTTP Client Tests

The REST client contains tests for applicable:

- Invalid concurrency configuration.
- Invalid response-size configuration.
- Invalid fallback cooldown.
- Duplicate usage mappings.
- Shared cooldown updates.
- Passive usage observation behavior.
- Successful application responses.
- Missing application status.
- Raw JSON responses.
- Deadline coverage during limiter waiting.
- Pending-request cancellation.
- Malformed JSON responses.
- Oversized response bodies.
- Response timeout behavior.

Examples include:

```text
single_attempt_deadline_covers_limiter_wait

external_cancellation_removes_limiter_waiter

feedback_usage_does_not_modify_local_accounting

real_http_rejects_malformed_json

real_http_rejects_oversized_body

real_http_timeout_during_response
```

These tests should be reused when completing
production REST integration.

The existence of tests does not independently
establish their current execution results.

---

## 58. Public Exchange REST Verification

Public REST verification resides within:

```text
engine/tests/live/network/rest/
├── bulk.rs
├── service.rs
├── smoke.rs
└── mod.rs
```

The existing bulk verification can probe configured
public REST endpoints and retain native JSON
response fixtures.

It supports selection controls including:

```text
LIVE_REST_PROFILE

LIVE_REST_MAX
```

The bulk test uses MarketForge's request resolver
and application-response validation.

However, its inspected endpoint probe sends the
actual request directly through a reqwest client.

It does not exercise the complete production
ExchangeRestClient admission path.

### Verification distinction

The bulk public endpoint test can establish
applicable:

- Endpoint reachability.
- Native request compatibility.
- Successful HTTP response.
- Valid JSON response.
- Application-response success.

It does not independently establish:

- Production limiter admission.
- Production quota grouping.
- Production cooldown behavior.
- Production retry behavior.
- Complete Source recovery.

The existing service-level network tests should be
reviewed for complementary production-path coverage.

Do not count raw endpoint probing as complete
Live REST integration verification.

---

## 59. Current Implementation Status

These classifications describe source implementation
rather than newly executed verification results.

| Capability | Status |
|---|---|
| Declarative REST request model | Implemented |
| Native endpoint resolution | Implemented |
| Parameter validation | Implemented |
| Safe URL construction | Implemented |
| Public GET execution | Implemented |
| Authenticated REST operations | Not implemented |
| POST execution | Not implemented |
| Instrument-bound REST facade | Implemented |
| Native instrument symbol binding | Implemented |
| Native settlement binding | Implemented |
| Native market category resolution | Partial coverage |
| Depth snapshot requests | Implemented |
| Recent trade requests | Implemented |
| Historical trade page requests | Implemented with profile restrictions |
| Automatic historical pagination | Recovery-policy responsibility |
| HTTP concurrency control | Implemented |
| Bounded response reading | Implemented |
| End-to-end request deadlines | Implemented |
| HTTP status validation | Implemented |
| Application-response validation | Implemented |
| Structured REST errors | Implemented |
| Sliding-window quota accounting | Implemented |
| Weighted request accounting | Implemented |
| Atomic multi-budget admission | Implemented |
| Shared budget identity model | Implemented |
| Priority scheduling | Implemented |
| Priority aging | Implemented |
| Pending-request cancellation | Implemented |
| Shared exchange cooldowns | Implemented |
| Numeric Retry-After support | Implemented |
| HTTP-date Retry-After support | Missing |
| Exchange usage observation model | Implemented |
| Production usage-header bindings | Missing |
| Generic REST retry executor | Implemented |
| Production recovery use of generic retries | Not established |
| Production/test quota binding consistency | Requires correction |
| Complete capacity constraint enforcement | Requires verification |
| Cross-process quota coordination | Not implemented |
| Global resource management | Future Live capability |

---

## 60. Recommended Remaining Work

The existing REST and rate-limiting architecture
should be preserved.

The principal remaining work concerns integration
consistency and operational verification.

### 60.1 Production quota ownership

Unify production and test quota-binding construction.

Verify actual API-family, endpoint and egress
quota ownership.

### 60.2 Exchange feedback integration

Connect verified usage-header mappings to the
production application.

Preserve the distinction between external observations
and local quota consumption.

### 60.3 Cooldown policy

Review the fixed fallback cooldown.

Establish appropriate behavior for actual exchange
throttling and temporary restrictions without a
usable Retry-After value.

### 60.4 Financial recovery integration

Establish the appropriate retry and priority
contracts for actual recovery operations.

Avoid multiplying retry attempts across independent
execution layers.

### 60.5 Native instrument resolution

Verify REST native category and settlement resolution
using actual persistent financial instrument
definitions.

### 60.6 Resource enforcement

Verify the production consumption of compiled
WebSocket capacity constraints.

Test quota admission and actual HTTP transmission
under saturated concurrency.

### 60.7 Production-path verification

Exercise the actual daemon construction and
ExchangeRestClient execution path.

Reuse existing tests and public endpoint fixtures.

### 60.8 Future global resource management

Integrate applicable local workload constraints
with the future central Live Resource Manager.

Do not duplicate exchange quota accounting inside
the global resource-management subsystem.

---

## 61. Inspection Limitations

This review was performed against the specified
GitHub repository revision.

No fresh compilation was performed.

No deterministic REST or limiter tests were executed.

No public exchange endpoint was contacted.

No production HTTP request timing was measured.

No actual exchange quota violations were observed.

The production/test binding mismatch and missing
usage-header bindings are grounded in the inspected
implementation.

Their full operational consequences require targeted
execution and exchange-specific verification.

---

## 62. Architectural Conclusion

MarketForge already contains a substantial REST
execution and rate-limiting infrastructure.

The established architecture supports:

```text
Declarative native requests
          ↓
Validated endpoint resolution
          ↓
Compiled request costs
          ↓
Atomic shared quota admission
          ↓
Bounded HTTP execution
          ↓
Exchange feedback
          ↓
Financial recovery integration
```

It also provides reusable quota identities,
sliding-window accounting, weighted requests,
request priority, cooldowns and cancellation.

The principal remaining work is not to recreate
the limiter or REST client.

It is to ensure that the existing infrastructure
is wired into production according to its
intended exchange-specific contracts.

Preserve the separation between:

```text
Exchange rate limits

Local execution concurrency

Financial recovery policy

Global server resource management
```

Complete missing integration.

Correct demonstrated quota ownership inconsistencies.

Verify actual production behavior.

Do not confuse successful HTTP acquisition with
successful financial recovery.
