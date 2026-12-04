# 01 — Live Configuration Infrastructure

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
60bf66016b6c05c2bff8e699354d1ab724a69708
```

This document describes the existing Live configuration architecture,
including its models, loaders, validation, runtime integration,
configuration defaults and current limitations.

The inspected repository revision differs from the revision used
for the preceding architectural overview.

No compilation or test execution was performed during this review.

---

## 2. Architectural Overview

MarketForge Live separates configuration into four principal
responsibilities.

```text
Live configuration
│
├── General configuration
│   └── Application and runtime behavior
│
├── Exchange configuration
│   └── Native exchange connectivity
│
├── Financial format configuration
│   └── Native financial message interpretation
│
└── Persistent stream definitions
    └── Actual financial streams and dependencies
```

These responsibilities are intentionally separated.

For example:

```text
General configuration:
    How many processing workers are available?

Exchange configuration:
    How does Binance accept a trade subscription?

Financial format configuration:
    How is Binance's native trade message interpreted?

Persistent stream definition:
    Which Binance instrument should MarketForge acquire?
```

The configuration architecture therefore separates operational
settings from exchange protocol behavior and financial semantics.

---

## 3. Source Organization

The main configuration implementation resides within:

```text
engine/src/live/config/
├── mod.rs
├── error.rs
├── loader.rs
├── store.rs
│
├── general/
│   ├── mod.rs
│   ├── model.rs
│   ├── loading.rs
│   ├── validation.rs
│   └── management.rs
│
├── exchange/
│   ├── mod.rs
│   ├── identity.rs
│   ├── model.rs
│   ├── market.rs
│   ├── channel.rs
│   ├── websocket.rs
│   ├── rest.rs
│   └── validation.rs
│
└── format/
    ├── mod.rs
    ├── identity.rs
    ├── common.rs
    ├── trade.rs
    ├── depth.rs
    ├── store.rs
    └── validation.rs
```

Configuration consumption occurs throughout:

```text
engine/src/live/application/
engine/src/live/infrastructure/
engine/src/live/integrity/
engine/src/live/stream/
engine/src/live/management/
engine/src/live/streaming/
engine/src/live/recording/
```

The daemon entrypoint connects configuration loading with
application construction:

```text
engine/src/bin/marketforge-live.rs
```

---

## 4. Configuration Storage

The expected Live configuration directory is:

```text
data/.config/live/
├── general.toml
│
├── exchanges/
│   ├── binance_spot.toml
│   ├── binance_linear.toml
│   ├── binance_inverse.toml
│   ├── bybit_spot.toml
│   ├── bybit_linear.toml
│   ├── bybit_inverse.toml
│   ├── bitget_spot.toml
│   ├── bitget_linear.toml
│   ├── bitget_inverse.toml
│   ├── okx_spot.toml
│   ├── okx_linear.toml
│   ├── okx_inverse.toml
│   ├── gateio_spot.toml
│   ├── gateio_linear.toml
│   └── gateio_inverse.toml
│
└── formats/
    ├── trades/
    │   └── 15 exchange-market profiles
    │
    └── depth/
        └── 15 exchange-market profiles
```

The inspected repository contains:

```text
15 exchange configuration files
15 trade format files
15 depth format files
```

The local `general.toml` is not tracked in the inspected revision.

The repository also does not contain a tracked general configuration
example at the previously documented example location.

This matters for fresh installations and reproducible verification.

The actual local general configuration cannot be determined from
the inspected GitHub repository alone.

---

## 5. Configuration Loading

### 5.1 Generic TOML Loader

Implemented within:

```text
config/loader.rs
```

The generic loader exposes:

```rust
load_toml<T>(path)
parse_toml<T>(content)
```

The loader performs:

```text
Read file
    ↓
Deserialize TOML
    ↓
Return typed Rust configuration
```

The generic loader does not independently perform:

- Semantic validation.
- Runtime configuration compilation.
- Configuration caching.
- Filesystem monitoring.
- Hot reloading.

The corresponding configuration type remains responsible
for its own semantic validation.

### 5.2 Typed Configuration Loading

The configuration types expose their own loading interfaces.

Examples include:

```rust
GeneralConfig::load(...)
ExchangeConfig::load(...)
TradeFormatConfig::load(...)
DepthFormatConfig::load(...)
```

These interfaces combine deserialization with their applicable
validation requirements.

The general execution pattern is:

```text
TOML document
      ↓
Serde deserialization
      ↓
Typed configuration
      ↓
Semantic validation
      ↓
Validated configuration
```

### 5.3 Configuration Errors

Configuration errors are represented through the existing
`ConfigError` model.

The implementation distinguishes errors associated with
filesystem reading, parsing, directory discovery, invalid
configuration and duplicate profiles.

Configuration loading failures retain the relevant file
context where applicable.

---

## 6. Configuration Validation Layers

One of the most important characteristics of the existing
architecture is that configuration validity has multiple levels.

```text
TOML syntax
     ↓
Typed configuration validation
     ↓
Cross-field semantic validation
     ↓
Runtime policy compilation
     ↓
Source-specific compatibility
     ↓
Application preflight
     ↓
Actual execution
```

Passing an earlier validation layer does not prove that every
subsequent layer will succeed.

For example:

```text
A recording configuration can be syntactically valid.

The running application still rejects automatic recording
because the required runtime integration does not exist.
```

Similarly, declaring a recovery strategy in an exchange
configuration does not independently establish that the Source
runtime implements that strategy.

This distinction must remain explicit throughout the
implementation review.

---

## 7. General Configuration

The general application configuration is represented by:

```rust
pub struct GeneralConfig {
    pub schema_version: u32,

    pub runtime: RuntimeConfig,
    pub publication: PublicationConfig,
    pub control: ControlConfig,
    pub recording: RecordingConfig,
    pub metrics: MetricsConfig,
    pub logging: LoggingConfig,
    pub defaults: DefaultsConfig,
}
```

Relevant implementation:

```text
config/general/model.rs
config/general/loading.rs
config/general/validation.rs
```

The current general configuration schema version is:

```text
1
```

Unsupported schema versions are rejected.

The general configuration uses strict deserialization with
unknown fields rejected.

Its required root sections are:

```toml
schema_version = 1

[runtime]

[publication]

[control]

[recording]

[metrics]

[metrics.prometheus]

[logging]

[defaults.recovery]
```

Additional nested sections provide optional runtime and
resource settings.

---

## 8. General Configuration Example

The following example reconstructs the principal configuration
values asserted by the existing general configuration integration
tests.

It is not a copy of the user's current local configuration.

```toml
schema_version = 1

[runtime]
shutdown_timeout_seconds = 15

[runtime.processing]
workers = 4
ready_queue_capacity = 1024
max_events_per_turn = 512

[publication]
socket_path = "data/.live/marketforge-data.sock"
max_connections = 64
subscriber_queue_bytes = 16777216

[control]
listen_address = "127.0.0.1:8080"

[recording]
enabled = false
batch_max_records = 10000
batch_max_delay_ms = 100

[metrics]
enabled = true
snapshot_interval_ms = 1000

[metrics.prometheus]
enabled = false
listen_address = "127.0.0.1:9091"
path = "/metrics"
max_concurrent_requests = 8
max_response_bytes = 4194304
cache_interval_ms = 1000

[logging]
level = "info"

[defaults.recovery]
initial_backoff_ms = 500
max_backoff_seconds = 60
jitter = true
```

The processing section uses values from existing processing
configuration fixtures.

This example illustrates the current schema.

Normal daemon startup additionally requires the applicable
database, exchange quota and management credential configuration.

---

## 9. Runtime Configuration

The runtime configuration contains three principal areas.

```text
[runtime]
[runtime.application]
[runtime.processing]
```

The main runtime configuration includes:

```rust
pub struct RuntimeConfig {
    pub application: ApplicationRuntimeConfig,
    pub shutdown_timeout_seconds: u64,
    pub processing: Option<ProcessingConfig>,
}
```

### 9.1 Shutdown Timeout

```toml
[runtime]
shutdown_timeout_seconds = 15
```

This establishes an applicable application shutdown budget.

The daemon also uses this setting to bound database connection
and persistent definition restoration operations.

A shutdown timeout does not guarantee that every executing
computation can be forcibly interrupted.

Incomplete cleanup must remain observable.

### 9.2 Application Configuration

The optional application subsection establishes runtime
coordination limits.

Actual Rust defaults:

| Field | Default |
|---|---:|
| command_capacity | 64 |
| max_definitions | 256 |
| max_lifecycle_operations | 260 |
| source_start_concurrency | 4 |
| reconcile_interval_ms | 25 |
| source_readiness_timeout_ms | 30000 |

Equivalent explicit configuration:

```toml
[runtime.application]
command_capacity = 64
max_definitions = 256
max_lifecycle_operations = 260
source_start_concurrency = 4
reconcile_interval_ms = 25
source_readiness_timeout_ms = 30000
```

These settings control application coordination rather
than exchange-specific financial interpretation.

### 9.3 Application Capacity

The application validates the configured definition capacity
and lifecycle operation limits.

Current accepted ranges include:

| Field | Validation |
|---|---|
| command_capacity | 1–1024 |
| max_definitions | 1–1024 |
| max_lifecycle_operations | At least max_definitions + source_start_concurrency; at most 2048 |
| source_start_concurrency | 1–64 |
| reconcile_interval_ms | 1–60000 |
| source_readiness_timeout_ms | 1–3600000 |

The relationship between definition capacity and lifecycle
operation capacity is intentional.

The application must be able to prepare cold dependency
chains without exhausting lifecycle operation ownership.

---

## 10. Processing Configuration

The processing configuration controls the existing dedicated
CPU processing infrastructure.

```toml
[runtime.processing]
workers = 4
ready_queue_capacity = 1024
max_events_per_turn = 512
buffered_events = 65536
buffered_bytes = 67108864
```

The actual Rust `ProcessingConfig::default()` contains:

| Field | Default |
|---|---:|
| workers | 1 |
| ready_queue_capacity | 1024 |
| max_events_per_turn | 512 |
| buffered_events | 65536 |
| buffered_bytes | 64 MiB |

The default Rust constructor and the required fields of an
explicit TOML processing section are not identical concepts.

The principal worker, ready-queue and scheduling-turn fields
must be supplied when explicitly declaring the processing
section.

The aggregate buffer limits and Derived processing subsection
can inherit their implemented defaults.

### 10.1 Workers

`workers` controls the number of dedicated CPU-processing
threads.

It does not directly control:

- The total number of operating-system threads.
- The Tokio worker count.
- PostgreSQL execution resources.
- Historical processing resources.
- Total process CPU consumption.

Dynamic changes to the dedicated worker count are supported
through the existing management infrastructure.

### 10.2 Ready Queue Capacity

`ready_queue_capacity` constrains processor registration and
activation ownership.

It is not merely the number of pending messages.

Existing registrations reserve capacity even when idle.

Retained failed-processing ownership can also keep its
reservation until the applicable cleanup contract releases it.

### 10.3 Scheduling Turn

`max_events_per_turn` controls the maximum applicable event
work performed during a processor scheduling turn.

This provides a foundation for cooperative sharing of the
dedicated CPU workers.

It does not guarantee that every financial computation has
an identical execution duration.

### 10.4 Aggregate Buffer Limits

The processing subsystem maintains aggregate limits covering
applicable queued, in-flight and pending output work.

These limits are distinct from individual Router subscription
queues and transport connection budgets.

The configured byte limit is an accounted work budget.

It must not be interpreted as an absolute operating-system
memory limit for the complete process.

### 10.5 Optional Processing Section

The processing configuration is optional at the general
configuration level.

However, application preflight requires the processing section
when the restored graph contains Derived definitions.

For a Source-only application, the runtime can internally
construct a default processing owner to preserve a uniform
application lifecycle.

An absent processing section therefore does not necessarily
mean that no processing infrastructure is constructed.

---

## 11. Derived Processing Configuration

Derived operations have additional resource and execution
constraints.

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

Actual Rust defaults:

| Field | Default |
|---|---:|
| max_inputs | 128 |
| state_events | 4096 |
| state_bytes | 16 MiB |
| startup_timeout_ms | 5000 |
| stall_timeout_ms | 5000 |
| retry_delay_ms | 1 |
| planning_steps | 100000 |

These settings are used by the existing Derived processing
implementation and its preflight mechanisms.

### 11.1 Input Fan-In

`max_inputs` constrains applicable processing dependencies.

The current model permits values from 1 through 4096.

The runtime also checks the applicable original Source fan-in.

This setting helps prevent a single Derived operation from
introducing an excessively large dependency population.

### 11.2 Retained Processing State

`state_events` and `state_bytes` constrain retained processing
work.

These limits are particularly important for:

- Event-time Merge.
- Pending financial observations.
- Conversion reference processing.
- Delayed required input progress.

### 11.3 Startup Deadline

`startup_timeout_ms` constrains processing initialization.

This is distinct from a financial computation stall.

A processor that is still undergoing valid startup must not
be classified as stalled solely because the shorter computation
deadline has expired.

### 11.4 Stall Deadline

`stall_timeout_ms` constrains applicable retained work that
cannot progress.

For example, an event-time Merge may retain observations while
waiting for another required input frontier.

### 11.5 Planning Steps

`planning_steps` constrains applicable conversion-path
planning work.

This is a computation budget for the existing planning
implementation.

It is not a general-purpose server resource allocation.

---

## 12. Publication Configuration

The publication section configures external financial streaming.

```toml
[publication]
socket_path = "data/.live/marketforge-data.sock"
max_connections = 64
subscriber_queue_bytes = 16777216
```

The primary transport is a Unix domain socket.

### 12.1 Socket Path

The socket path must:

- Be nonempty.
- Identify a socket filename.
- End in `.sock`.
- Contain no NUL bytes.
- Contain no leading or trailing whitespace.

Additional runtime binding requirements are enforced by
the Unix transport implementation.

A syntactically valid socket path does not independently
establish that its parent directory is suitable for binding.

The daemon resolves managed paths beginning with `data`
relative to the resolved workspace root.

### 12.2 Connection Capacity

`max_connections` limits simultaneous publication
connections.

Multiple connections created by the same downstream
application count separately.

The supported configuration range is currently:

```text
1–4096
```

### 12.3 Subscriber Queue Budget

`subscriber_queue_bytes` establishes a connection-wide
encoded financial publication budget.

It is not an independently allocated full budget for every
subscription.

The implemented range begins at 4096 bytes and is bounded
by the applicable unsigned 32-bit representation.

A consumer that cannot keep up encounters the existing
bounded failure and retirement behavior.

The budget does not represent the complete memory
consumption of every associated transport task.

---

## 13. Streaming Limits

The optional streaming subsection configures the existing
portable streaming protocol and session behavior.

```toml
[publication.streaming]
max_subscriptions = 64
max_frame_bytes = 1048576
pending_commands = 32
handshake_timeout_ms = 5000
read_timeout_ms = 300000
write_timeout_ms = 5000
shutdown_timeout_ms = 3000
```

Actual defaults:

| Field | Default |
|---|---:|
| max_subscriptions | 64 |
| max_frame_bytes | 1 MiB |
| pending_commands | 32 |
| handshake_timeout_ms | 5000 |
| read_timeout_ms | 300000 |
| write_timeout_ms | 5000 |
| shutdown_timeout_ms | 3000 |

The current absolute frame ceiling is:

```text
16 MiB
```

The frame size must not exceed the configured connection
queue budget.

Other validation requirements include:

- Positive subscription capacity.
- At most 1024 subscriptions per connection.
- Positive pending command capacity.
- At most 1024 pending commands.
- Positive bounded communication deadlines.

The transport distinguishes an idle connection from a
partially received frame that fails to complete within
its applicable deadline.

These settings control delivery and transport behavior.

They do not establish financial Source recovery or
exchange completeness.

---

## 14. Management Configuration

The management interface is configured separately from
financial streaming.

```toml
[control]
listen_address = "127.0.0.1:8080"
```

The current management interface accepts loopback IP
socket addresses.

Examples:

```text
127.0.0.1:8080
[::1]:8080
```

Non-loopback management addresses are rejected by the
general configuration validator.

Port zero is supported by the standalone control-address
validator for an ephemeral listener.

A cross-section validation inconsistency affecting this
behavior is described later in this document.

### 14.1 Management Limits

Actual defaults from `ManagementConfig`:

| Field | Default |
|---|---:|
| command_capacity | 32 |
| active_operations | 16 |
| operation_history | 256 |
| plans | 128 |
| leases | 128 |
| event_history | 256 |
| max_clients | 128 |
| max_requests | 64 |
| sse_clients | 16 |
| max_body_bytes | 64 KiB |
| max_response_bytes | 4 MiB |
| max_workers | 64 |
| plan_seconds | 60 |
| lease_max_seconds | 300 |
| request_timeout_ms | 10000 |
| overview_interval_ms | 1000 |

These configure the existing administrative control
infrastructure.

They limit applicable:

- Pending administrative commands.
- Simultaneous operations.
- Reviewed plans.
- Temporary demand leases.
- Retained operation history.
- Management HTTP clients.
- Concurrent requests.
- SSE notification consumers.
- Request and response sizes.

### 14.2 Management Worker Limit

`control.management.max_workers` limits the applicable
administrative worker resize requests.

It should not be interpreted as a server-wide CPU quota
or an operating-system thread limit.

### 14.3 Management Credentials

Credential configuration supports:

```toml
[control.management]
credentials_env = "MARKETFORGE_MANAGEMENT_CREDENTIALS"
```

An optional `credentials_file` can instead identify the
credential source.

The actual credential values must be supplied through
the supported credential mechanism.

The configuration does not establish a separate public
unauthenticated management interface.

---

## 15. Recording Configuration

The existing recording configuration contains:

```toml
[recording]
enabled = false
batch_max_records = 10000
batch_max_delay_ms = 100
```

Its Rust representation is:

```rust
pub struct RecordingConfig {
    pub enabled: bool,
    pub batch_max_records: usize,
    pub batch_max_delay_ms: u64,
}
```

The current recording worker uses batch accumulation and
time-based flushing concepts.

The configuration validates positive record-count and
delay limits.

### 15.1 Current Runtime Limitation

Although the configuration model accepts recording settings,
the Live application does not currently support automatic
financial recording.

Both the daemon entrypoint and application preflight reject:

```toml
[recording]
enabled = true
```

The implementation explicitly identifies the missing
Router-to-recorder adapter and durable identity allocation.

Therefore:

```text
Recording configuration exists.
Recording worker exists.
Automatic Live recording is not integrated.
```

This is a genuine unfinished capability.

### 15.2 Missing Recording Configuration

The current recording configuration does not establish
the complete future recording policy.

It does not yet expose a complete operational contract for:

- Per-stream recording selection.
- Rolling history retention.
- Recording coverage management.
- Durable position allocation.
- Recording-to-Router correspondence.
- Retention protection for Bootstrap.
- Recorded depth reconstruction.

These requirements belong to the financial recording
development milestone.

Do not assume that adding TOML fields alone completes
recording support.

---

## 16. Metrics Configuration

The metrics section controls the existing application metrics
collection infrastructure.

```toml
[metrics]
enabled = true
snapshot_interval_ms = 1000
```

The snapshot interval controls periodic metrics observation.

Metrics are distinct from financial publication.

The engine does not need to reconstruct financial observations
independently for every metrics request.

When metrics collection is disabled, the application does
not expose a normal collected metrics snapshot.

Some lightweight runtime counters may still exist within
their respective owners.

---

## 17. Prometheus Configuration

The existing Prometheus exporter is configured through:

```toml
[metrics.prometheus]
enabled = false
listen_address = "127.0.0.1:9091"
path = "/metrics"
max_concurrent_requests = 8
max_response_bytes = 4194304
cache_interval_ms = 1000
```

These values correspond to the existing configuration
test expectations.

The configuration controls:

- Exporter availability.
- Listener address.
- Metrics endpoint path.
- Concurrent request limits.
- Maximum response size.
- Cache configuration.

### 17.1 Validation

The Prometheus configuration is validated even when
the exporter is disabled.

The endpoint path must:

- Be nonempty.
- Begin with `/`.
- Contain no query string.
- Contain no fragment.
- Contain no whitespace.

The listener must provide a valid IP socket address
with a nonzero port.

Applicable resource limits must remain positive and
within supported bounds.

### 17.2 Cross-Section Constraints

The general configuration rejects equal control and
Prometheus listener addresses when Prometheus is enabled.

Application preflight also rejects:

```toml
[metrics]
enabled = false

[metrics.prometheus]
enabled = true
```

The exporter requires the underlying metrics collection
capability.

### 17.3 Administrative Separation

Prometheus is an observation interface.

It is not the administrative control API.

It does not own stream lifecycle, financial state or
management operations.

---

## 18. Logging Configuration

The existing logging configuration is simple.

```toml
[logging]
level = "info"
```

Supported levels:

```text
trace
debug
info
warn
error
```

The values are represented through a typed `LogLevel`
enumeration.

Unsupported values fail deserialization.

The standalone daemon initializes structured diagnostic
logging using the configured level.

The library application does not independently establish
global logging ownership.

A complete persistent logging and log-rotation policy is
not represented by this configuration section.

---

## 19. Recovery Defaults

The current general recovery defaults are:

```toml
[defaults.recovery]
initial_backoff_ms = 500
max_backoff_seconds = 60
jitter = true
```

The corresponding model contains:

```rust
pub struct RecoveryDefaultsConfig {
    pub initial_backoff_ms: u64,
    pub max_backoff_seconds: u64,
    pub jitter: bool,
}
```

The validation establishes:

- Positive initial backoff.
- Positive maximum backoff.
- Representable duration conversion.
- Initial backoff not exceeding maximum backoff.

These settings express general retry behavior.

They do not establish exchange-specific trade recovery
strategies or financial synchronization rules.

Those responsibilities belong to the relevant financial
format and Source recovery implementation.

### 19.1 Actual WebSocket Integration

The production `compile_websocket` helper uses:

```text
initial_backoff_ms
max_backoff_seconds
```

when constructing the WebSocket reconnect policy.

The existing reconnect policy implements exponential delay
growth bounded by the configured maximum.

It additionally uses fixed application construction values
for connection timeout and stable-connection duration.

### 19.2 Jitter Wiring Gap

The `jitter` setting exists in the general model.

The separate shared `BackoffConfig` implementation supports
equal-jitter backoff and can consume this setting.

However, the inspected production WebSocket reconnect
construction does not pass the configured jitter value
into `ReconnectPolicy`.

The production reconnect policy itself does not contain
a jitter field.

Its delay calculation is deterministic exponential backoff.

Consequently, changing:

```toml
jitter = true
```

to:

```toml
jitter = false
```

does not change the inspected production WebSocket
reconnect delay calculation.

This is a confirmed configuration-to-runtime wiring gap.

The broader use of the shared jitter-enabled backoff
utility should be examined separately.

---

## 20. Exchange Configuration

Exchange configuration describes native exchange connectivity.

Its principal representation is:

```rust
pub struct ExchangeConfig {
    pub schema_version: u32,
    pub exchange: ExchangeIdentity,
    pub websocket: WebSocketConfig,
    pub channels: BTreeMap<String, ChannelConfig>,
    pub rest: RestConfig,
    pub market_mapping: Option<MarketMapping>,
}
```

The configuration schema version is currently:

```text
1
```

Each profile represents one exchange and one canonical
MarketForge market category.

Examples:

```text
binance_spot
binance_linear
binance_inverse
bybit_spot
okx_linear
gateio_inverse
```

These configuration files are not individual instrument
definitions.

For example, `binance_spot.toml` describes the connectivity
contract applicable to Binance spot instruments.

It does not independently create a BTCUSDT stream.

---

## 21. Exchange Identity

Exchange identity uses shared typed definitions from:

```text
engine/src/live/management/protocol/definitions/identity.rs
```

The configuration module reuses those definitions.

Supported exchange identifiers:

```text
binance
bybit
okx
bitget
gateio
```

Supported canonical market categories:

```text
spot
linear
inverse
```

An illustrative identity section:

```toml
[exchange]
id = "binance"
market = "spot"
profile = "binance_spot"
```

The declared profile must agree with its exchange and
market identity.

The expected naming convention is:

```text
<exchange>_<market>
```

Unknown exchange identifiers and invalid canonical
market categories are rejected.

Adding another exchange is therefore not necessarily
limited to creating new TOML files.

A new exchange may also require Rust identity,
transport, normalization and integrity integration.

---

## 22. Canonical and Native Market Mapping

Canonical MarketForge market categories do not necessarily
correspond directly to exchange-native subscription parameters.

For example:

```text
MarketForge:
    linear

Bitget:
    USDT-FUTURES
    USDC-FUTURES
```

The existing `MarketMapping` model can describe:

- Native market categories.
- WebSocket instrument types.
- REST categories.
- Settlement markets.
- Supported native market variants.
- Native route selection.
- Required instrument classification.

### 22.1 Bitget Example

The existing Bitget linear profile declares:

```toml
[market_mapping]
resolver = "marketforge_instrument_catalog"
supported_native_categories = [
    "USDT-FUTURES",
    "USDC-FUTURES",
]
```

Additional native-type sections describe the applicable
native request parameters.

### 22.2 Gate.io Example

The existing Gate.io linear profile declares settlement
variants including:

```text
usdt
usd1
```

It also declares settlement-specific WebSocket routes.

The correct route depends on the actual financial instrument
and applicable native market classification.

### 22.3 Architectural Importance

A canonical market category alone may be insufficient
to resolve a native exchange request.

The runtime must resolve the applicable instrument
classification and settlement parameters.

Ambiguous or unavailable native classification must not
silently be replaced with an arbitrary default.

The existence of native mapping declarations does not
independently establish complete runtime support for every
declared variant.

This requires Source and exchange-specific verification.

---

## 23. WebSocket Configuration

The exchange WebSocket model describes applicable:

- Native WebSocket URLs.
- Base URLs.
- Named routes.
- Symbol formatting.
- Connection attempt limits.
- Connection lifetime.
- Subscription capacity.
- Client message limits.
- Required headers.
- Heartbeat behavior.
- Subscription request format.
- Native message routing.
- Connection lifecycle behavior.

Conceptually:

```text
WebSocket configuration
├── Endpoint selection
├── Connection constraints
├── Heartbeat contract
├── Subscription contract
├── Message routing
└── Lifecycle behavior
```

This model supports different exchange protocol families.

However, some values are represented as declarative strings
and optional fields.

A runtime compiler must interpret the supported strategy
rather than accepting every possible arbitrary declaration.

### 23.1 Heartbeat Configuration

The typed heartbeat strategy includes:

```text
websocket_control_frames
text_ping_pong
json_ping_pong
json_channel_ping
```

These represent different native heartbeat mechanisms.

The existing exchange profiles use their respective
supported heartbeat contracts.

Gate.io also has optional application-heartbeat
configuration, which is disabled in the inspected
linear profile.

### 23.2 Subscription Configuration

The subscription model describes native:

- Subscription operation.
- Unsubscription operation.
- Request identifiers.
- Arguments.
- Acknowledgment fields.
- Success values.
- Error fields.
- Native instrument parameters.

The WebSocket infrastructure compiles these definitions
into its supported execution plans.

### 23.3 Route Configuration

Named routes allow a profile to describe multiple
native WebSocket destinations.

Route selection must remain compatible with the actual
instrument and subscription request.

---

## 24. Channel Configuration

Exchange profiles declare native market-data channels.

For example:

```toml
[channels.trades]
enabled = true

[channels.depth]
enabled = true
```

The model supports additional declarations for:

- Aggregated trades.
- Alternative depth subscriptions.
- Different depth levels.
- Snapshot channels.
- Other native market-data channels.

However, the current production Source channel model
supports only:

```text
Trades
Depth
```

The existence of another channel in an exchange TOML
file does not make it an available Source operation.

### 24.1 Binance Spot Example

The inspected profile contains:

```toml
[channels.trades]
enabled = true
stream_template = "{symbol_lower}@trade"
event_type = "trade"
format = "trades/binance_spot"
native_trade_id_field = "t"
recovery_strategy = "trade_id_pagination"
recovery_endpoint = "historical_trades"
```

The channel configuration connects:

```text
Native subscription
      ↓
Native financial format
      ↓
Applicable recovery declaration
```

### 24.2 Depth Configuration

Depth channels may additionally describe:

- Supported depth values.
- Default depth.
- Push intervals.
- Supported interval combinations.
- Snapshot source.
- Synchronization strategy.
- Native sequence fields.
- Quantity update semantics.
- Zero-quantity behavior.

For example, the Bitget linear profile contains disabled
alternative depth channels.

These describe known exchange capabilities without
necessarily exposing them through the current Source
execution interface.

---

## 25. REST Configuration

The REST configuration describes:

- Native REST base URL.
- Authentication requirements.
- Request timeout.
- Named endpoints.
- Request parameters.
- Native response structures.
- Financial response normalization.
- Pagination.
- Rate-limit policies.
- Weighted request policies.

Conceptually:

```text
REST operation
      ↓
Named endpoint
      ↓
Native parameter resolution
      ↓
Applicable rate-limit budget
      ↓
Request execution
      ↓
Native response interpretation
```

### 25.1 Named Endpoints

The existing exchange profiles may define endpoints such as:

```text
depth_snapshot
recent_trades
historical_trades
```

Other endpoint names may also appear in configuration.

Runtime capabilities depend on the actual supported
REST request and recovery implementation.

### 25.2 Response Representation

The REST configuration distinguishes applicable:

```text
Raw response

Exchange application-response envelope
```

This is important because a successful HTTP status may
still contain an exchange application-level error.

The response configuration describes the fields and
success-code values required to interpret such responses.

### 25.3 Trade Response Normalization

REST endpoints may provide trade normalization mappings
independently of WebSocket trade formats.

These describe applicable:

- Native trade ID.
- Native price.
- Native quantity.
- Timestamp.
- Timestamp unit.
- Trade side.
- Native sequence.
- Symbol binding.

A REST trade observation must be interpreted according
to its actual endpoint representation.

It must not automatically inherit the native WebSocket
message structure.

---

## 26. Rate-Limit Configuration

The current exchange profiles support multiple rate-limit
policy representations.

Examples include:

```text
Weighted shared pools

Endpoint-specific request windows

IP-scoped request limits

Global request limits

WebSocket connection and subscription limits
```

Weighted request configuration may define the cost of
an endpoint based on its requested parameters.

### 26.1 Shared Limiter Compilation

The application helper:

```rust
compile_limiters(...)
```

constructs the applicable shared limiter infrastructure.

REST and WebSocket components must use the same
applicable limiter manager.

The configuration model does not independently allocate
an exchange-wide quota to every Source.

### 26.2 Explicit Operator Quotas

For applicable weighted profiles, the daemon requires
explicit operator-supplied quota information.

The existing command-line representation is:

```text
--rest-weight PROFILE=CAPACITY/WINDOW_SECONDS
```

For example:

```text
--rest-weight binance_spot=<capacity>/<window-seconds>
```

The values must correspond to the actual applicable
exchange and egress contract.

Do not invent a production quota.

Missing required weighted quota information causes
limiter compilation to fail explicitly.

### 26.3 Remaining Operational Consideration

The current quota interface is partly supplied through
daemon command-line arguments.

This should be reviewed when completing deployment,
general runtime configuration and resource management.

It is not necessary to replace the existing limiter
architecture merely to improve configuration ownership.

---

## 27. Exchange Configuration Store

Exchange configurations are loaded into:

```rust
ExchangeConfigStore
```

Relevant implementation:

```text
config/store.rs
```

The store maintains an immutable map of validated
exchange profiles.

Conceptually:

```text
Profile name
     ↓
Arc<ExchangeConfig>
```

### Loading behavior

The store:

- Discovers regular TOML files.
- Ignores unrelated files and subdirectories.
- Sorts discovered paths before loading.
- Validates each profile.
- Rejects duplicate profile identities.
- Rejects a directory containing no exchange profiles.

The deterministic loading order provides predictable
error reporting.

The store supports shared configuration access through
reference-counted ownership.

Cloning a configuration reference does not require
duplicating the complete configuration.

### Runtime behavior

The store performs no continuing filesystem operations
after loading.

It does not implement automatic profile reloading.

A selected store can be constructed from an explicitly
required set of profiles.

---

## 28. Financial Format Configuration

Financial format profiles describe the interpretation
of native market-data messages.

They are separate from exchange transport configuration.

```text
Exchange configuration
    How to obtain the message.

Financial format configuration
    How to interpret the message.
```

Two independent format namespaces exist:

```text
trades/
depth/
```

The same exchange-market identity may exist in both
namespaces.

For example:

```text
trades/binance_spot

depth/binance_spot
```

These describe different financial message contracts.

---

## 29. Common Financial Format Structure

Trade and depth formats share several conceptual
configuration sections.

```text
Format identity
Message structure
Record structure
Native field mappings
Native field types
Envelope mappings
Timestamp interpretation
Price normalization
Quantity normalization
Instrument binding
Financial output
```

These declarations provide the information required
to compile supported normalization and integrity behavior.

### 29.1 Format Identity

A trade format may declare:

```toml
schema_version = 1

[format]
id = "binance_spot"
exchange = "binance"
market = "spot"
channel = "trades"
encoding = "json"
target_schema = "canonical_trade"
```

The corresponding depth profile declares a depth
channel and canonical depth target representation.

### 29.2 Field Mappings

The format identifies how native financial fields
correspond to the expected canonical concepts.

For example:

```text
Native field for execution price
Native field for trade ID
Native field for event timestamp
Native field for quantity
Native field for aggressor-side interpretation
```

### 29.3 Native Types

Native field types describe the expected input
representation.

This is important because exchanges may represent
financial values using:

- Strings.
- Integers.
- Decimal strings.
- Boolean values.
- Arrays.
- Structured records.

Financial interpretation must not depend on loosely
guessing a value's meaning.

---

## 30. Trade Format Configuration

Trade formats are represented through:

```rust
TradeFormatConfig
```

Relevant implementation:

```text
config/format/trade.rs
```

The model contains applicable configuration for:

- Native message identity.
- Record population.
- Field mappings.
- Native field types.
- Timestamp interpretation.
- Price normalization.
- Quantity normalization.
- Trade side.
- Instrument binding.
- Trade identity.
- Financial integrity.
- Trade output.
- Optional sequence metadata.
- Optional exchange-native attributes.
- Stream initialization behavior.
- Aggregation semantics.
- Protocol requirements.

### 30.1 Binance Spot Example

The existing Binance spot trade format declares:

```toml
[timestamps]
source_unit = "milliseconds"
canonical_unit = "nanoseconds"

[normalization.price]
source = "price"
representation = "exact_decimal"

[normalization.quantity]
source = "quantity_base"
source_unit = "base_asset"
representation = "exact_decimal"
```

Additional sections configure trade-side interpretation,
native identity and integrity behavior.

### 30.2 Native Trade Identity

The format may describe:

- Native trade identifier.
- Native market-trade identifier.
- Deduplication key.
- Applicable sequence.
- Identity strategy.
- Native identity preservation.

Trade identity remains exchange-specific.

Do not assume that all native identifiers are globally
unique or consecutive integers.

### 30.3 Aggregation

The trade model contains aggregation declarations.

The configuration validator explicitly rejects
expanding exchange-aggregated trades into fabricated
individual executions.

The current production normalization path also has
restrictions on aggregated trade support.

Declared aggregation capabilities must be distinguished
from actual supported production decoding.

---

## 31. Depth Format Configuration

Depth formats are represented through:

```rust
DepthFormatConfig
```

Relevant implementation:

```text
config/format/depth.rs
```

The model contains applicable configuration for:

- Native message classification.
- Bid and ask level representation.
- Price and quantity interpretation.
- Native sequence semantics.
- Snapshot initialization.
- Incremental synchronization.
- Sequence resets.
- Maintenance behavior.
- Keepalive observations.
- Native update semantics.
- Book coverage.
- Integrity policy.
- Recovery policy.
- Output boundaries.

### 31.1 Depth Level Representation

Depth levels may be represented natively using:

```text
Arrays

Structured objects
```

The configuration describes the applicable:

- Price index or field.
- Quantity index or field.
- Order-count index or field.
- Native value types.
- Financial side.

### 31.2 Snapshot Synchronization

The format describes whether initialization originates
from:

```text
REST
WebSocket
```

REST initialization requires an applicable snapshot
endpoint.

WebSocket initialization requires an applicable initial
snapshot contract.

### 31.3 Binance Spot Example

The inspected Binance spot depth format declares:

```toml
[sequence]
strategy = "binance_spot_update_range"

[synchronization]
strategy = "binance_spot_diff_depth"
snapshot_source = "rest"
snapshot_endpoint = "depth_snapshot"

[recovery]
strategy = "rest_snapshot_resynchronization"
require_generation_fencing = true
```

The financial format establishes how native depth
observations should be interpreted and synchronized.

Actual snapshot acquisition and reconciliation belong
to the existing REST and Source integrity infrastructure.

### 31.4 Atomic Updates

The depth format validator requires atomic updates.

A logical financial depth event must not be represented
as an independently applicable arbitrary collection of
partially accepted price-level changes.

### 31.5 Generation Fencing

Depth recovery configuration requires generation fencing.

This is a financial correctness requirement rather than
a cosmetic configuration option.

Obsolete recovery or book state must not establish
authority over a replacement execution generation.

---

## 32. Quantity Configuration

Quantity normalization is one of the most important
financial responsibilities of the format profiles.

Depending on the instrument and feed, native quantity
may represent:

```text
Base asset quantity

Quote asset quantity

Contract quantity
```

For derivative instruments, financial conversion may
depend on the applicable contract value and its
denomination.

The configuration supports declarations concerning:

- Native quantity unit.
- Quantity semantics.
- Exact decimal representation.
- Signed quantity.
- Absolute quantity.
- Derived base amount.
- Derived quote amount.
- Contract specification resolution.
- Zero-quantity handling.
- Precision-loss handling.

The actual normalization implementation remains
responsible for enforcing supported financial semantics.

A TOML declaration alone does not verify that the
exchange's native quantity really has the declared unit.

---

## 33. Financial Format Store

The financial format loader uses:

```rust
FormatConfigStore
```

Relevant implementation:

```text
config/format/store.rs
```

The store maintains independent maps for:

```text
Trade formats

Depth formats
```

Loading is atomic from the caller's perspective.

Either the complete applicable store is returned or
loading fails.

### Filename validation

The store checks that the declared format identity
matches the filename.

For example:

```text
binance_spot.toml
```

must declare:

```toml
[format]
id = "binance_spot"
```

Duplicate identities within the same format namespace
are rejected.

Trade and depth profiles may share the same unqualified
exchange-market identity because they occupy independent
namespaces.

The store supports both borrowed and shared
configuration references.

Like the exchange store, it does not implement continuing
filesystem monitoring or automatic profile reloading.

---

## 34. Financial Format Validation

The format validators perform several cross-field
consistency checks.

### Trade checks

Existing checks include:

- Required financial field mappings.
- Required field types.
- Valid timestamp source.
- Canonical nanosecond timestamps.
- Valid price and quantity field references.
- Native identity source.
- Nonempty deduplication key.
- Valid native side mappings.
- Valid optional attribute field references.
- Valid sequence references.
- Canonical trade output identity.
- Rejection of fabricated aggregate expansion.

### Depth checks

Existing checks include:

- Valid field/type correspondence.
- Valid timestamp source.
- Correct bid and ask identities.
- Valid sequence field references.
- Supported snapshot source.
- Required REST snapshot endpoint.
- Required WebSocket initialization snapshot.
- Required generation fencing.
- Required atomic depth updates.

These checks establish configuration consistency.

Runtime policy compilation and actual native message
verification remain separate.

---

## 35. Persistent Stream Definitions

Stream definitions are not the same thing as exchange
or financial format configuration.

The relevant definitions are represented in:

```text
engine/src/live/management/protocol/definitions/
engine/src/live/stream/request/
engine/src/live/stream/persistence/
```

A Source definition identifies the actual requested
financial stream.

Conceptually:

```text
Exchange profile:
    binance_spot

Financial format:
    trades/binance_spot

Persistent stream:
    A specific Binance spot instrument's trades
```

The persistent definition carries the applicable
instrument identity and specification information.

Derived stream definitions describe their operation
and dependencies.

These definitions are restored through the existing
PostgreSQL persistence infrastructure.

The exchange profile and format files are not intended
to contain a separately maintained list of every
running stream.

Persistent definitions will be examined in detail in:

```text
08-stream-registry-and-dependencies.md
12-postgresql-and-stream-definitions.md
```

---

## 36. Source Configuration Compilation

The Source runtime builder connects the configuration
stores with actual persistent Source definitions.

Relevant implementation:

```text
engine/src/live/stream/source/builder.rs
```

The principal preparation flow is:

```text
Persistent Source definition
             ↓
Resolve exchange + market profile
             ↓
Resolve configured channel
             ↓
Resolve financial format
             ↓
Compile financial integrity plan
             ↓
Resolve applicable recovery policy
             ↓
Prepare Source runtime
             ↓
Validate native subscription
```

For depth Sources, the builder uses applicable configured:

- Default depth.
- Default interval.
- Default interval in milliseconds.
- Snapshot source.
- Native synchronization strategy.

For trade Sources, it compiles the applicable trade
integrity plan and attempts to resolve an automatic
trade recovery policy.

The actual instrument identity participates in this
construction.

This is the point at which declared exchange and
financial configuration become specific executable
Source behavior.

---

## 37. Daemon Configuration Loading

The normal Live executable follows a multi-stage
configuration startup process.

```text
Resolve workspace
       ↓
Resolve configuration directory
       ↓
Load general configuration
       ↓
Load exchange configurations
       ↓
Load financial formats
       ↓
Validate initial runtime requirements
       ↓
Restore PostgreSQL stream definitions
       ↓
Select applicable profiles
       ↓
Compile limiters
       ↓
Compile WebSocket runtime
       ↓
Application preflight
       ↓
Start services
```

The default configuration directory is:

```text
data/.config/live/
```

The default general configuration file is:

```text
data/.config/live/general.toml
```

Existing daemon arguments allow explicit configuration
directory and general configuration paths.

The general configuration argument has the `--config`
alias.

### 37.1 Profile Selection

Normal operation determines the applicable exchange
profiles from restored enabled Source definitions.

Static validation and empty-definition diagnostics
support explicit profile selection.

The `--profiles` argument must not be interpreted as
a general replacement for the persisted financial graph.

### 37.2 Static Validation

The daemon provides:

```text
--validate-only
```

This mode checks applicable:

- General configuration.
- Exchange and format loading.
- Limiter compilation.
- WebSocket runtime compilation.

It does not establish:

- PostgreSQL connectivity.
- Actual restored graph compatibility.
- Public exchange connectivity.
- Financial Source readiness.
- Financial correctness under production execution.

The executable explicitly reports that persisted
definitions have not been inspected in static mode.

### 37.3 Empty-Definition Diagnostics

The daemon also provides:

```text
--empty-definitions
```

This supports controlled application and service
diagnostics without restoring the normal persistent
financial graph.

It is not an alternate production persistence backend.

---

## 38. Application Preflight

Application validation performs additional checks
beyond the individual TOML loaders.

Relevant implementation:

```text
engine/src/live/application/runtime.rs
```

The application checks applicable:

- Valid general configuration.
- Shared REST/WebSocket limiter ownership.
- Stream identity limits.
- Recording availability.
- Metrics compatibility.
- Definition capacity.
- Dependency graph validity.
- Required processing configuration.
- Processing association capacity.
- Derived operation compatibility.
- Source preparation.
- Native subscription resolution.

The production application requires these checks
before establishing normal market acquisition.

This confirms that configuration loading and
application executability are distinct stages.

---

## 39. Hardcoded Runtime Construction Limits

Not every existing runtime resource limit is currently
exposed through general TOML configuration.

The inspected application construction contains fixed
values for several runtime infrastructure limits.

### WebSocket construction

Examples include:

| Runtime limit | Current construction value |
|---|---:|
| Maximum pending connection bootstrap work | 128 |
| Subscription acknowledgment timeout | 10 seconds |
| Inbound queue capacity | 256 |
| Outbound queue capacity | 128 |
| Command queue capacity | 128 |
| Event queue capacity | 128 |
| Dispatch timeout | 5 seconds |
| Session shutdown timeout | 5 seconds |
| Maximum early frames | 256 |
| Reconnect connection timeout | 10 seconds |
| Stable-connection duration | 60 seconds |

The reconnect policy is constructed without a maximum
consecutive-failure count.

It may continue retrying according to its applicable
runtime lifecycle and cancellation contract.

### Architectural significance

These are implemented resource limits.

However, they are currently established by application
construction rather than independently configurable
general TOML fields.

This does not necessarily represent an implementation
defect.

Some limits may intentionally remain internal.

Their suitability should be assessed during the
individual infrastructure reviews.

Do not expose every internal implementation constant
as a user-facing configuration option without a
demonstrated operational requirement.

---

## 40. Runtime Configuration Changes

The existing management infrastructure supports selected
live configuration changes.

The currently supported live-editable fields include:

```text
runtime.processing.workers

control.management.overview_interval_ms
```

These can participate in the existing management
reviewed-plan workflow.

The implementation supports applying changes at runtime
and optionally saving the corresponding configuration
change.

### 40.1 Configuration Persistence

Relevant implementation:

```text
engine/src/live/management/service/config_file.rs
```

The existing configuration editor:

- Opens the owned general configuration file.
- Retains the expected file contents.
- Detects external configuration changes.
- Uses `toml_edit` for targeted modifications.
- Validates the complete modified configuration.
- Writes a temporary file.
- Synchronizes the temporary file.
- Renames the temporary file into place.
- Synchronizes the parent directory.
- Updates its expected configuration contents.

The editor is designed to preserve unrelated TOML
configuration and comments.

It rejects unsupported editable fields.

The owned configuration file must be a bounded
regular file.

The current editor imposes a 1 MiB configuration
file limit.

### 40.2 Save Versus Apply

Persistent configuration and actual runtime state
remain separate concepts.

A saved worker target does not independently prove
that the runtime has successfully achieved that target.

Administrative operation results and runtime status
must establish the actual execution outcome.

### 40.3 Current Limitations

The existing management infrastructure does not
provide general automatic configuration hot reloading.

Editing an exchange or format profile on disk does
not independently update its already loaded runtime
configuration.

Unrelated general settings should not be assumed
live-editable merely because they appear in TOML.

The management API review will establish the exact
supported runtime and restart-only settings.

---

## 41. Relationship With Future Resource Management

The existing configuration architecture provides
substantial subsystem-level resource controls.

These include:

```text
Application capacities
Source startup concurrency
Processing workers
Processing buffers
Derived state
Streaming queues
Frame limits
REST and WebSocket budgets
Management capacities
Recording batch limits
```

However, these do not currently establish global
resource allocation across competing workloads.

For example:

```text
Processing pool:
    8 workers

Historical preparation:
    8 workers

PostgreSQL:
    Independent CPU and memory consumption
```

Each subsystem may obey its own local configuration
while the complete machine becomes overloaded.

The future Resource Manager must belong to Live.

It should coordinate resource admission and granted
budgets across existing runtime components and
supervised workloads.

Bootstrap should receive an authorized resource budget.

Forge should resolve its operation-specific execution
settings within that budget.

Do not move global resource allocation into the
Bootstrap executable.

The future Resource Manager should reuse the existing
configuration limits rather than replacing functioning
component-specific controls.

---

## 42. Existing Configuration Verification

The repository contains substantial configuration
verification infrastructure.

### Integration tests

```text
engine/tests/live/integration/config/
├── main.rs
├── general.rs
└── processing.rs
```

These tests cover applicable:

- General configuration loading.
- Required configuration sections.
- Invalid TOML syntax.
- Unsupported schema versions.
- Unknown fields.
- Invalid listener addresses.
- Invalid resource capacities.
- Serialization round trips.
- Configuration cloning.
- Independence from subsequent file edits.
- Processing defaults.
- Derived processing limits.

### Exchange configuration contracts

```text
engine/tests/live/exchanges/contracts/configuration/
├── channel.rs
├── exchanges.rs
├── format_depth.rs
├── format_store.rs
├── format_trade.rs
├── formats.rs
├── market.rs
├── rest.rs
├── store.rs
├── validation.rs
└── websocket.rs
```

These tests establish applicable exchange profile,
format profile and configuration-store contracts.

Additional exchange contract tests exercise heartbeat,
subscription, REST, normalization and integrity
compilation.

Relevant Cargo test targets include:

```text
live_config
live_exchange_contracts
```

The presence of these tests does not establish that
they currently pass.

---

## 43. Identified Current Issues

The following findings are based on the inspected
implementation.

### 43.1 Missing Tracked General Configuration Fixture

Status: Confirmed repository and test dependency issue.

The general configuration integration tests directly load:

```text
data/.config/live/general.toml
```

They also assert specific values in that file.

However, the file is not tracked in the inspected
repository revision.

The previously documented tracked example is also absent.

A fresh checkout therefore does not independently
contain every input required by these tests.

A developer's local general configuration may also
differ legitimately from the hardcoded test expectations.

Recommended remaining work:

Establish a tracked, sanitized and deterministic
configuration fixture for tests and installations.

Do not make general configuration tests depend on
the operator's mutable deployment settings.

### 43.2 Recovery Jitter Not Wired Into Production Reconnect

Status: Confirmed configuration wiring gap.

The general configuration exposes:

```toml
jitter = true
```

The shared backoff implementation supports jitter.

The production WebSocket reconnect policy does not
consume this setting.

Recommended remaining work:

Establish the intended reconnect jitter contract and
connect it to the actual production reconnect policy.

Verify enabled and disabled behavior.

### 43.3 Management Port-Zero Validation Inconsistency

Status: Confirmed configuration validation inconsistency.

The general control-address validator permits port zero.

However, when Prometheus is enabled, cross-section
validation parses the control address using a helper
that rejects port zero.

Consequently, a loopback control address such as:

```text
127.0.0.1:0
```

can satisfy standalone control-address validation but
fail general cross-section validation when Prometheus
is enabled.

Recommended remaining work:

Align cross-section validation with the supported
ephemeral management listener contract.

Retain the existing listener isolation requirements.

### 43.4 Recording Settings Without Runtime Integration

Status: Confirmed missing runtime capability.

The recording configuration exists.

The running application explicitly rejects automatic
recording.

Recommended remaining work:

Complete recording architecture and runtime integration.

Do not merely remove the existing configuration rejection.

### 43.5 Recovery Declarations Versus Executable Policies

Status: Confirmed architectural mismatch requiring
profile-specific investigation.

The inspected configuration supports trade recovery
declarations.

The Source builder resolves the automatic trade recovery
policy through:

```rust
SourceTradeRecoveryPolicy::for_source(source).ok()
```

The existing automatic REST trade recovery strategy is
restricted to Binance spot.

An unsupported policy may therefore become an absent
optional recovery policy during Source preparation.

The complete financial consequence must be examined
against each profile's integrity gap action.

Recommended remaining work:

Complete trade recovery compatibility validation and
supported recovery strategies.

This belongs primarily to the trade integrity and
recovery milestone.

### 43.6 Bitget Inverse Financial Format Uncertainty

Status: Confirmed unresolved format semantics.

The inspected Bitget inverse depth format declares:

```toml
raw_unit = "requires_verification"
```

The trade format also contains explicit comments
describing provisional native WebSocket mappings.

These declarations do not establish verified inverse
financial quantity interpretation.

Recommended remaining work:

Verify actual native market messages and instrument
specifications.

Correct the format mappings using real evidence.

Do not guess the quantity denomination.

### 43.7 Incomplete Runtime Configurability

Status: Existing architectural characteristic.

Several runtime infrastructure limits are currently
established through fixed application construction
values.

This limits operator configuration of some behaviors.

However, not every fixed internal limit requires
a user-facing setting.

Recommended remaining work:

Identify which limits are operationally important
using actual workloads and verification results.

Expose only the settings that require supported
operator control.

---

## 44. Current Configuration Readiness

The following assessments describe the inspected
implementation.

| Capability | Status |
|---|---|
| Generic TOML loading | Implemented |
| Strict typed general configuration | Implemented |
| General semantic validation | Implemented |
| Exchange configuration models | Implemented |
| Exchange configuration store | Implemented |
| Financial format models | Implemented |
| Financial format store | Implemented |
| Native market mapping | Implemented, profile coverage requires verification |
| WebSocket policy configuration | Substantial |
| REST endpoint configuration | Substantial |
| Shared limiter configuration | Implemented |
| Trade format validation | Implemented |
| Depth format validation | Implemented |
| Source configuration compilation | Implemented |
| Application preflight | Implemented |
| Static daemon validation | Implemented |
| Processing capacity configuration | Implemented |
| Streaming capacity configuration | Implemented |
| Management configuration | Implemented |
| Selected runtime configuration edits | Implemented |
| Automatic configuration reload | Not implemented |
| Production WebSocket jitter wiring | Incomplete |
| Automatic recording configuration integration | Missing |
| Global resource allocation configuration | Missing |
| Reproducible general configuration fixture | Requires correction |

These classifications do not represent newly executed
verification results.

---

## 45. Recommended Remaining Work

The existing configuration architecture does not require
a broad redesign.

The principal configuration-related work should be:

1. Restore a tracked, sanitized general configuration
   example and deterministic test fixture.

2. Correct the confirmed recovery jitter wiring gap.

3. Correct the management port-zero cross-section
   validation inconsistency.

4. Complete exchange-specific trade recovery
   compatibility validation.

5. Resolve provisional financial quantity and native
   format declarations.

6. Extend recording configuration when the actual
   recording architecture is implemented.

7. Integrate global resource-management configuration
   when the Live Resource Manager is developed.

8. Expose additional internal resource limits only
   where operational requirements justify them.

9. Verify the actual effect of supported runtime
   configuration changes.

10. Update configuration documentation to reflect
    the verified current implementation.

Preserve the existing configuration models, validation
layers and immutable configuration stores wherever
they satisfy their intended responsibilities.

---

## 46. Inspection Limitations

This review was conducted against the specified
GitHub repository revision.

The following were not performed:

- Fresh Rust compilation.
- Configuration test execution.
- Actual daemon startup.
- PostgreSQL connection verification.
- Public exchange requests.
- Local general configuration inspection.
- Production resource measurements.

Some exchange-format declarations require further
verification against actual market observations.

This document does not claim that every declared
configuration option is fully implemented or
financially verified.

---

## 47. Architectural Conclusion

The current Live configuration infrastructure is
substantially implemented.

It already provides:

- Typed and validated general configuration.
- Exchange-specific connectivity configuration.
- Financial message format configuration.
- Immutable configuration stores.
- Native market mapping.
- Runtime policy compilation.
- Application preflight.
- Selected live configuration changes.
- Persistent configuration editing.

The main outstanding work concerns integration
consistency, reproducible configuration fixtures,
remaining exchange-specific financial semantics,
recording and future resource allocation.

Preserve the established separation:

```text
General configuration
    Application behavior

Exchange configuration
    Exchange connectivity

Financial format configuration
    Financial interpretation

Persistent stream definitions
    Actual financial workload

Live application
    Runtime authority
```

Do not recreate the configuration subsystem.

Correct demonstrated inconsistencies and extend
configuration only when corresponding runtime
capabilities actually require it.
