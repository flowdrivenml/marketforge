# 12 — PostgreSQL and Stream Definitions

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the existing PostgreSQL persistence
architecture supporting MarketForge Live.

It examines:

- PostgreSQL connection management.
- Database environment selection.
- Schema ownership.
- Database migrations.
- Instrument catalogue integration.
- Financial stream registration.
- Persistent Source definitions.
- Persistent Derived definitions.
- Dependency storage.
- Transactional mutations.
- Revision management.
- Definition restoration.
- Management integration.
- Persistence failure handling.
- Existing verification.
- Remaining implementation limitations.

The actual recording of financial observations will be
examined separately in Document 13.

No database was contacted or modified during this inspection.

No fresh compilation or test execution was performed.

---

## 2. Architectural Purpose

PostgreSQL provides the durable registry required by
MarketForge Live.

It establishes which financial streams are defined and
which persistent execution policies apply to them.

Conceptually:

```text
Instrument catalogue
          │
          ▼
Persistent financial stream definitions
          │
          ▼
Persistent dependency graph
          │
          ▼
Live application restoration
          │
          ▼
Runtime registry
          │
          ▼
Financial execution
```

The database does not independently own running Source
tasks, physical WebSocket connections or active processor
instances.

Those responsibilities remain within the Live runtime.

---

## 3. Source Organization

The shared Rust PostgreSQL infrastructure resides within:

```text
engine/src/shared/persistence/postgres/
├── config.rs
├── pool.rs
├── schema.rs
├── streams.rs
├── mod.rs
└── migrations/
    ├── 0001_create_live_tables.sql
    └── 0002_create_stream_definitions.sql
```

The Live definition repository resides within:

```text
engine/src/live/stream/persistence/
├── discovery.rs
├── model.rs
├── repository.rs
└── mod.rs
```

The management persistence integration resides within:

```text
engine/src/live/management/service/
├── storage.rs
└── planning.rs
```

Shared persistent definition models reside within:

```text
engine/src/live/management/protocol/definitions/
├── persisted.rs
├── model.rs
├── derived.rs
└── validation.rs
```

Forge database infrastructure resides within:

```text
forge/shared/database/
├── connection.py
├── credentials.py
├── migrations.py
├── status.py
├── testing.py
└── sql/
    ├── bootstrap.sql
    └── core/
```

This architecture establishes separate Rust and Python
database responsibilities against the same underlying
MarketForge registry.

---

## 4. Database Ownership

The existing database architecture distinguishes two
principal schema ownership domains.

### Forge-owned schemas

Forge owns the core database migrations.

These include the applicable:

```text
catalog

historical

ranking

forge_meta
```

and additional infrastructure introduced through later
core migrations.

Forge manages instrument discovery, catalogue registration,
historical dataset metadata, rankings and execution
registries.

### Rust-owned Live schema

Rust owns:

```text
live
```

The Forge core baseline explicitly states that the Live
schema and its SQLx migration history are owned by Rust
and are not modified by the Forge baseline.

This is an established architectural boundary.

The remaining work is to coordinate provisioning of
both migration populations.

Do not introduce two independent migration systems
that both modify the same tables.

---

## 5. Persistent Versus Transient State

The existing architecture preserves an important
distinction.

| Persistent PostgreSQL state | Transient Live runtime state |
|---|---|
| Instrument identity | Physical WebSocket connection |
| Instrument specifications | Subscription acknowledgment |
| Source definition | Source acquisition generation |
| Derived definition | Processor instance |
| Dependency edges | Processor execution lease |
| Enabled state | Financial readiness |
| Activation policy | Current consumer demand |
| Definition revision | Runtime generation |
| Registered recording identity | Router producer binding |

A daemon restart restores the persistent definitions.

It does not restore a previous physical connection or
pretend that a previous processor remains authoritative.

---

## 6. Database Relationship Overview

The current principal database relationships are:

```mermaid
erDiagram
    CATALOG_EXCHANGES ||--o{ CATALOG_INSTRUMENTS : identifies
    CATALOG_INSTRUMENTS ||--o| CATALOG_INSTRUMENT_SPECS : describes
    CATALOG_INSTRUMENTS ||--o{ LIVE_STREAMS : registers

    LIVE_STREAMS o|--o| LIVE_STREAM_DEFINITIONS : binds_source
    LIVE_STREAM_DEFINITIONS ||--o{ LIVE_STREAM_DEPENDENCIES : owns
    LIVE_STREAM_DEFINITIONS ||--o{ LIVE_STREAM_DEPENDENCIES : supplies_input

    LIVE_STREAMS ||--o{ LIVE_TRADES : records
    LIVE_STREAMS ||--o{ LIVE_L2_UPDATES : records
    LIVE_STREAMS ||--o{ LIVE_RECORDING_COVERAGE : describes
```

Source definitions are associated with instrument-backed
recording registrations.

Derived definitions do not currently require their own
instrument-backed recording registration.

Both Source and Derived definitions participate in the
same persistent dependency graph.

---

## 7. PostgreSQL Configuration

The shared Rust PostgreSQL configuration is:

```rust
PostgresConfig
```

Relevant implementation:

```text
engine/src/shared/persistence/postgres/config.rs
```

Its current configuration includes:

```text
Database connection URL

Maximum pool connections

Connection acquisition timeout
```

The Rust defaults are:

| Setting | Default |
|---|---:|
| Maximum pool connections | 5 |
| Connection acquisition timeout | 10 seconds |

The configuration exposes programmatic overrides.

The current Live daemon uses the ordinary defaults.

The inspected general Live TOML configuration does not
provide a complete PostgreSQL pool configuration section.

---

## 8. PostgreSQL Connection Pool

The shared connection implementation resides within:

```text
engine/src/shared/persistence/postgres/pool.rs
```

It uses:

```rust
sqlx::PgPool
```

The principal functions include:

```rust
connect(config)

health_check(pool)

shutdown(pool)
```

The health check executes:

```sql
SELECT 1;
```

The application can share the resulting pool through
cloned repository handles.

Cloning a PgPool handle does not independently create
another unrelated PostgreSQL connection pool.

The pool constrains database connection ownership within
the applicable Rust application.

It does not establish a global database connection budget
across Forge, Live and other applications.

---

## 9. Current Rust Credential Resolution

The current Rust PostgreSQL infrastructure reads:

```text
MARKETFORGE_DATABASE_URL
```

The configuration constructor uses:

```rust
PostgresConfig::from_env()
```

It obtains the database URL directly from the process
environment.

The inspected Rust implementation does not independently
resolve credentials through Forge's managed PostgreSQL
credential file.

Database credentials are deliberately not included in
the ordinary general Live TOML configuration.

This separation should be preserved.

---

## 10. Forge Credential Resolution

Forge currently distinguishes two credential keys.

```text
PRODUCTION_DATABASE_KEY

TEST_DATABASE_KEY
```

Its credential resolver uses the following precedence:

```text
Selected nonempty environment variable
                  ↓
Corresponding key in:

<project-root>/.secrets/postgres.env
                  ↓
Explicit missing-credentials error
```

Forge does not substitute production credentials when
testing credentials are unavailable.

It also does not substitute testing credentials for
ordinary production execution.

The credential file is parsed as literal assignment
data rather than executed as a shell script.

---

## 11. Confirmed Credential Integration Difference

The current Forge and Rust Live infrastructure use
different credential-resolution contracts.

```text
Forge
├── PRODUCTION_DATABASE_KEY
├── TEST_DATABASE_KEY
└── .secrets/postgres.env fallback

Rust Live
└── MARKETFORGE_DATABASE_URL
```

Consequently, successfully configuring the existing Forge
database infrastructure does not automatically establish
that the Live daemon has received its required
connection URL.

### Recommended remaining work

Establish one consistent operator-facing database
environment selection workflow.

For example, the future Forge Live startup command
could:

```text
Resolve selected MarketForge database environment
                        ↓
Verify selected database identity
                        ↓
Provide corresponding connection URL to Live
                        ↓
Start Rust daemon
```

The Rust runtime should remain responsible for its own
database connection pool.

Do not move Live runtime database operations into Python.

The exact credential handoff mechanism remains an
integration decision.

---

## 12. Database Environment Identity

Forge already maintains explicit database identity
metadata.

Relevant implementation:

```text
forge/shared/database/sql/bootstrap.sql
forge/shared/database/connection.py
```

The identity table is:

```text
forge_meta.database_identity
```

It establishes applicable:

```text
Database UUID

Database purpose
```

The supported purposes include:

```text
production

testing
```

Forge verifies the selected database name and purpose
against its intended execution environment.

This protects against accidentally executing a testing
workflow against the production registry.

---

## 13. Confirmed Live Database Identity Gap

The inspected Live daemon connects directly using the
supplied `MARKETFORGE_DATABASE_URL`.

It does not independently verify the Forge database
identity and purpose before restoring definitions.

Conceptually:

```text
Supplied database URL
          ↓
Connect
          ↓
Read Live definitions
```

The inspected path does not establish an equivalent
explicit check of:

```text
Expected database identity

Expected production/testing purpose
```

### Consequence

An incorrectly configured but otherwise reachable
MarketForge database could supply a valid persistent
definition population from the wrong environment.

### Recommended correction

Reuse the existing database identity contract.

The Live startup path should establish the intended
database environment before activating its financial
definitions.

Testing and production environments must remain
explicitly distinguishable.

Do not rely exclusively on the hostname or database
name contained in a connection URL.

---

## 14. Forge Core Migrations

Forge maintains numbered core migration files.

Relevant implementation:

```text
forge/shared/database/sql/core/
```

The inspected migration population extends through:

```text
0024_ranking_publication_time.sql
```

The migration runner validates applicable:

- Migration ordering.
- Migration history.
- Applied migration checksums.
- Selected database identity.
- Selected database purpose.
- Concurrent migration ownership.

The runner uses PostgreSQL transactional migration
execution and an advisory transaction lock.

It refuses to blindly adopt an existing Forge schema
without its expected migration metadata.

This is substantial existing database lifecycle
infrastructure.

---

## 15. Rust Live Migrations

The current Rust migration implementation is:

```rust
ensure_live_schema(pool)
```

Relevant implementation:

```text
engine/src/shared/persistence/postgres/schema.rs
```

It embeds the existing SQL migrations through SQLx.

The migration history is configured within:

```text
live._sqlx_migrations
```

The current embedded migration population contains:

```text
0001_create_live_tables.sql

0002_create_stream_definitions.sql
```

The first migration establishes the recording-oriented
Live tables.

The second establishes persistent financial definitions
and dependency storage.

---

## 16. Migration Dependency Order

The Live schema depends on existing catalogue
infrastructure.

For example:

```sql
instrument_id BIGINT NOT NULL
    REFERENCES catalog.instruments(id)
```

Therefore, the appropriate provisioning order is:

```text
PostgreSQL database provisioned
              ↓
Forge core migrations
              ↓
Instrument catalogue schema available
              ↓
Rust Live migrations
              ↓
Complete Live persistence schema
```

The Live migration cannot independently create the
complete catalogue infrastructure.

Forge and Rust migration ownership must remain
coordinated.

---

## 17. Confirmed Installation Integration Gap

The inspected installation workflow uses:

```text
scripts/install/database.sh

scripts/install/provision.py
```

The provisioner invokes:

```text
mf database migrate
```

for the selected database environment.

That command invokes the Forge core migration runner.

The Forge baseline explicitly excludes the Rust-owned
Live schema.

The Rust function:

```rust
ensure_live_schema(...)
```

exists.

However, the inspected normal daemon startup does not
invoke that function before loading persistent
definitions.

### Current result

```text
Forge installation succeeds.
              ↓
Forge core schemas are available.
              ↓
Live daemon attempts definition restoration.
              ↓
Live schema may not exist.
```

This is a confirmed provisioning gap in the inspected
installation and daemon paths.

It does not establish that the user's existing local
database lacks the Live schema.

The local database was not inspected.

### Recommended correction

Expose an explicit supported Live migration operation
and connect it to the existing installation and
database-maintenance workflow.

Preserve separate migration ownership.

Avoid silently executing schema modifications during
ordinary Live startup unless such behavior is
explicitly selected and documented.

---

## 18. Instrument Catalogue

The Live persistence infrastructure reuses the existing
MarketForge instrument catalogue.

The principal tables are:

```text
catalog.exchanges

catalog.instruments

catalog.instrument_specs
```

The Live subsystem does not maintain a second independent
instrument catalogue.

This is particularly important for consistency across:

- Historical acquisition.
- Historical normalization.
- Historical Merge and Convert.
- Live Sources.
- Live financial normalization.
- Future Bootstrap.
- Financial research.

An instrument's economic interpretation should remain
consistent across these execution environments.

---

## 19. Exchange Identity

The catalogue exchange table contains applicable:

```text
id

code

name

created_at
```

The unique exchange code identifies the authoritative
exchange registration.

For example:

```text
binance

bybit

okx

bitget

gateio
```

Live Source validation compares the Source's exchange
identity with the actual catalogue exchange code.

The Live runtime does not infer exchange identity from
an arbitrary instrument symbol.

---

## 20. Instrument Identity

The catalogue instrument representation includes
applicable:

```text
id

exchange_id

symbol

instrument_type

market_category

base_asset

quote_asset

settlement_asset

launch_time_ns

expiry_ns

strike

option_type

status
```

The inspected catalogue identity constraint includes:

```text
exchange_id

instrument_type

market_category

symbol
```

Consequently, symbol identity alone is insufficient.

For example, two instruments can have related symbols
while representing financially different:

```text
Spot markets

Linear perpetual contracts

Inverse perpetual contracts

Dated futures
```

The existing catalogue preserves these identity
distinctions.

---

## 21. Instrument Specifications

The corresponding instrument specification table
contains applicable:

```text
instrument_id

quantity_type

contract_value

contract_value_asset

tick_size

qty_step

min_qty

max_qty

min_notional

fetched_at
```

These properties are essential for interpreting native
financial observations.

For example:

```text
Quantity:
    100 contracts

Contract value:
    0.01 BTC

Resulting base exposure:
    1 BTC
```

The same native contract count may represent a
different economic exposure for another instrument.

The catalogue therefore provides important financial
normalization context.

---

## 22. Registered Financial Streams

The first Live migration creates:

```text
live.streams
```

This table establishes persistent instrument-backed
financial stream registrations.

Its principal fields are:

| Column | PostgreSQL type | Purpose |
|---|---|---|
| id | BIGINT identity | Persistent registration key |
| stream_id | TEXT | Unique logical stream identity |
| instrument_id | BIGINT | Catalogue instrument |
| stream_kind | SMALLINT | Financial recording kind |
| created_at | TIMESTAMPTZ | Registration creation time |

The instrument reference uses:

```sql
ON DELETE RESTRICT
```

An instrument referenced by a Live stream registration
cannot ordinarily be deleted without addressing the
dependent registration.

---

## 23. StreamKind

The corresponding Rust representation is:

```rust
pub enum StreamKind {
    Trade = 1,
    L2 = 2,
}
```

Relevant implementation:

```text
engine/src/shared/persistence/postgres/streams.rs
```

The database constrains stream kinds to the supported
values.

The Rust repository explicitly decodes those values.

An unknown database stream kind produces an error.

It does not silently become another financial
recording representation.

---

## 24. RegisteredStream

The existing registered stream representation is:

```rust
pub struct RegisteredStream {
    pub id: i64,
    pub stream_id: String,
    pub instrument_id: i64,
    pub kind: StreamKind,
}
```

This identifies the persistent recording-oriented
financial registration.

It is not the complete executable Source definition.

For example, the registration does not independently
contain:

- Native quantity denomination.
- Contract value.
- Market category.
- Source activation policy.
- Runtime revision.
- Financial recovery policy.

Those properties originate from the applicable
catalogue, definition and configuration authorities.

---

## 25. StreamRepository

The existing low-level registration repository is:

```rust
StreamRepository
```

Its principal operations include:

```rust
register(request)

find_by_stream_id(stream_id)

find_by_id(id)
```

Registration checks whether the existing logical
stream identity is associated with compatible
instrument and channel metadata.

The insertion uses conflict handling against:

```text
stream_id
```

If an existing registration has the same instrument
and stream kind, the compatible registration can
be returned.

If the existing registration has different metadata,
the repository returns a conflicting-registration
error.

This establishes identity-compatible registration
reuse.

---

## 26. Duplicate Instrument-Channel Registrations

The database uniquely constrains:

```text
stream_id
```

It does not independently uniquely constrain:

```text
instrument_id + stream_kind
```

Consequently, different logical stream identities
can refer to the same instrument and financial
channel.

For example:

```text
btc-trades-primary

btc-trades-secondary
```

could both reference the same catalogue instrument
and trade recording kind.

### Architectural significance

A logical stream identity is not necessarily a
globally unique economic financial feed identity.

This matters for:

- Duplicate native acquisition.
- Merge input membership.
- Recording duplication.
- Resource admission.
- Future Bootstrap reconciliation.

The current schema does not establish a policy
requiring exactly one Source definition per
instrument and channel.

Whether duplicate registrations should be permitted
is an outstanding architectural decision.

Do not add a uniqueness constraint without first
considering legitimately distinct feed configurations.

---

## 27. Persistent Stream Definitions

The second Live migration creates:

```text
live.stream_definitions
```

Its principal fields are:

| Column | PostgreSQL type | Purpose |
|---|---|---|
| stream_id | TEXT | Persistent definition identity |
| origin_kind | SMALLINT | Source or Derived |
| recording_stream_key | BIGINT, nullable | Instrument-backed registration |
| definition | JSONB | Typed financial request |
| enabled | BOOLEAN | Persistent permission to execute |
| activation_policy | SMALLINT | OnDemand or AlwaysOn |
| revision | BIGINT | Optimistic definition version |
| created_at | TIMESTAMPTZ | Definition creation time |
| updated_at | TIMESTAMPTZ | Definition modification time |

The default desired state is enabled and OnDemand.

The initial revision is:

```text
1
```

The schema does not persist ordinary transient runtime
readiness.

---

## 28. Source And Derived Origin Kinds

The current persistent origin representation distinguishes:

```text
1 = Source

2 = Derived
```

For Sources:

```text
recording_stream_key IS NOT NULL
```

For Derived definitions:

```text
recording_stream_key IS NULL
```

The corresponding database check constraint enforces
this distinction.

The recording key is also unique within the
definition table.

Consequently, two persistent Source definitions
cannot independently bind the same recording key.

This differs from creating two separate recording
registrations for the same instrument and channel.

---

## 29. JSONB Definition Representation

The current persistence model stores the typed Rust
creation request as a JSONB object.

The origin kind determines which Rust request model
must be decoded.

Conceptually:

```text
origin_kind = Source

definition =
    CreateSourceStreamRequest JSON
```

or:

```text
origin_kind = Derived

definition =
    CreateDerivedStreamRequest JSON
```

The repository does not store a complete running
processor object.

It stores the financial configuration required to
construct that processor again.

### Advantages

The current representation allows typed operation
definitions to evolve without requiring a separate
relational column for every operation-specific
configuration field.

### Limitation

Persisted JSON compatibility remains important.

Adding required fields or changing request semantics
can make previously persisted definitions invalid.

A future schema evolution policy must consider both
SQL migrations and persisted typed JSON compatibility.

---

## 30. Source Definition Payload

A Source definition contains applicable:

```text
instrument_id

exchange

symbol

market_category

instrument_type

base_asset

quote_asset

settlement_asset

quantity_type

contract_value

contract_value_asset

channel
```

For example, a conceptual persisted Source payload is:

```json
{
  "instrument_id": 1,
  "exchange": "binance",
  "symbol": "BTCUSDT",
  "market_category": "spot",
  "instrument_type": "spot",
  "base_asset": "BTC",
  "quote_asset": "USDT",
  "settlement_asset": null,
  "quantity_type": "base",
  "contract_value": null,
  "contract_value_asset": null,
  "channel": "trades"
}
```

The instrument ID and values above are illustrative,
not an assertion about the current database contents.

The authoritative stream ID is stored separately in
the definition row.

---

## 31. Derived Definition Payload

A Derived definition stores its operation-specific
financial request.

For example:

```json
{
  "name": "btc-merged-trades",
  "operation": "merge",
  "inputs": [
    "binance-btc-trades",
    "bybit-btc-trades"
  ],
  "reference_inputs": [],
  "ordering": "event_time",
  "max_lateness_ns": 1000000000
}
```

The payload establishes the applicable operation
configuration.

The corresponding dependency rows independently retain
the declared ordered relationships.

The graph restoration operation verifies that those
representations agree.

---

## 32. Persisted Definition Model

The Rust model is:

```rust
pub struct PersistedStreamDefinition {
    pub stream_id: String,
    pub recording_stream_key: Option<i64>,
    pub definition: StreamDefinition,
    pub desired: DesiredStreamState,
    pub revision: i64,
}
```

The Live persistence model reexports the existing
management protocol definition types.

This provides one shared typed representation for:

- Database decoding.
- Management requests.
- Graph restoration.
- Source preparation.
- Derived preparation.

The persistence layer does not independently create a
second incompatible stream-definition model.

---

## 33. Source Registration Transaction

The primary Source creation operation is:

```rust
StreamDefinitionRepository::register_source(...)
```

It performs the complete registration and persistent
definition creation within one PostgreSQL transaction.

```text
Validate Source request
          ↓
Begin transaction
          ↓
Validate catalogue identity and economics
          ↓
Insert or locate compatible live.streams registration
          ↓
Validate registration metadata
          ↓
Insert live.stream_definitions row
          ↓
Commit transaction
```

This is an important transactional correctness
mechanism.

If the definition cannot be created, the newly inserted
registration is not independently committed.

The normal registration operation avoids leaving a new
orphan registration merely because the subsequent
definition insertion failed.

---

## 34. Catalogue Validation During Source Creation

The existing function is:

```rust
validate_catalog_source(...)
```

Relevant implementation:

```text
engine/src/live/stream/persistence/repository.rs
```

It joins:

```text
catalog.instruments

catalog.exchanges

catalog.instrument_specs
```

The validation compares the Source request against the
actual stored catalogue identity and economics.

The inspected comparison includes:

- Symbol.
- Exchange code.
- Market category.
- Instrument type.
- Base asset.
- Quote asset.
- Settlement asset.
- Quantity type.
- Contract value.
- Contract value denomination asset.

The contract value is parsed into a decimal
representation before comparison.

The function rejects a Source whose requested financial
identity or economics differ from the catalogue.

---

## 35. Catalogue Row Locking

The Source creation validation uses:

```sql
FOR SHARE OF i, s, e
```

This retains applicable catalogue row locks within the
creation transaction.

The existing registration lookup uses:

```sql
FOR KEY SHARE
```

These locks establish transaction-local protection of
the relevant database relationships.

The Source definition is not constructed from a
completely unrelated unlocked catalogue lookup followed
by independent registration transactions.

However, these locks do not permanently prevent future
catalogue changes after the transaction commits.

---

## 36. Source Creation From Existing Registration

The repository also exposes:

```rust
create_source(...)
```

This operation accepts an existing recording-stream key.

It validates applicable:

```text
Recording key is positive.

Catalogue metadata agrees.

Registered stream exists.

Registered stream ID agrees.

Registered instrument agrees.

Registered financial channel agrees.
```

The persistent Source definition is then inserted.

This supports creating an executable definition from
an already established compatible financial
registration.

### Post-commit read consideration

The inspected `create_source` method commits its
transaction and subsequently retrieves the definition
through `find`.

The same pattern exists in Derived creation.

Consequently, the returned representation is obtained
from a subsequent database read rather than directly
from an immutable transaction result.

Concurrent administrative modifications or a connection
failure after commitment could affect this final read.

The definition may already have been saved even if the
subsequent retrieval fails.

This deserves targeted transactional API verification.

---

## 37. Concurrent Source Registration

The Source registration operation uses database
uniqueness and conflict handling.

Consider:

```text
Operation A creates Source X.

Operation B concurrently creates Source X.
```

The implementation must not independently create
two conflicting definitions.

The existing definition insertion uses:

```sql
ON CONFLICT (stream_id) DO NOTHING
```

It then validates that exactly one definition row
was inserted.

An unsuccessful duplicate insertion returns an
AlreadyExists error.

The repository contains an existing PostgreSQL
integration scenario for concurrent registration.

No concurrent registration test was executed during
this inspection.

---

## 38. Derived Definition Creation

The primary Derived creation operation is:

```rust
create_derived(...)
```

The operation:

```text
Validate typed Derived request
              ↓
Resolve ordered input specifications
              ↓
Begin transaction
              ↓
Lock existing input definitions
              ↓
Validate input existence
              ↓
Insert Derived definition
              ↓
Insert ordered dependency rows
              ↓
Commit transaction
```

The definition and dependency population are created
atomically.

The implementation does not intentionally commit a
Derived definition while leaving its required dependency
rows for a separate later transaction.

---

## 39. Persistent Dependencies

The corresponding table is:

```text
live.stream_dependencies
```

Its fields are:

```rust
derived_stream_id

input_stream_id

input_position
```

The table establishes:

- Foreign keys to persistent definitions.
- Unique Derived/input membership.
- Unique input positions per Derived definition.
- Nonnegative positions.
- Rejection of direct self-dependencies.

An index exists on:

```text
input_stream_id
```

This supports identifying definitions that depend on
a particular input stream.

Both foreign keys use:

```sql
ON DELETE RESTRICT
```

This is important for explicit dependency-aware
definition deletion.

---

## 40. Data And Reference Dependency Storage

The persistent dependency table stores ordered edges.

It does not independently store a Data or Reference
role column.

The role originates from the typed Derived definition.

The existing input specification construction orders:

```text
Principal data inputs first.

Reference inputs second.
```

For example:

```text
Position 0:
    Principal data input

Position 1:
    Conversion reference input

Position 2:
    Conversion reference input
```

The graph reconstructs the actual roles from the
typed request and verifies the corresponding ordered
dependency rows.

This avoids maintaining independent competing role
definitions.

---

## 41. SQL Constraints Versus Graph Validation

The PostgreSQL schema provides important relational
constraints.

However, the database does not independently implement
the complete financial dependency validator.

For example, the SQL constraints do not establish:

- Complete graph acyclicity.
- Merge financial membership compatibility.
- Conversion reference compatibility.
- Supported transitive operation composition.
- Required dependency activation compatibility.
- All runtime resource limits.

The repository explicitly distinguishes input existence
from financial input compatibility.

The existing StreamGraph and processing preflight
remain responsible for these higher-level conditions.

### Architectural requirement

Definition mutation must preserve both:

```text
Database structural integrity

Financial graph validity
```

A successful SQL transaction alone is not proof of an
executable financial definition.

---

## 42. StreamDefinitionRepository

The principal definition persistence authority is:

```rust
StreamDefinitionRepository
```

Relevant implementation:

```text
engine/src/live/stream/persistence/repository.rs
```

Its interfaces include:

```rust
register_source(...)

create_source(...)

create_derived(...)

find(...)

list(...)

dependencies(...)

snapshot(...)

snapshot_bounded(...)

update_desired_state(...)

delete(...)
```

Management also uses specialized repository methods
for the corresponding reviewed persistent mutations
and catalogue template discovery.

The repository provides database operations.

It does not independently start or stop runtime
financial execution.

---

## 43. Coherent Definition Restoration

The normal Live daemon restores definitions and
dependencies through:

```rust
snapshot_bounded(limit)
```

The implementation begins one PostgreSQL transaction
and establishes:

```sql
SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY;
```

It reads:

```text
Complete bounded definition population

Complete bounded dependency population
```

within the same consistent database snapshot.

This is an important existing correctness property.

Without this mechanism, definitions could originate
from one database state while dependency edges
originated from another.

---

## 44. Restoration Bounds

The snapshot repository accepts definition limits
between:

```text
1 and 1024
```

It requests one additional definition beyond the
configured limit.

Conceptually:

```text
SQL LIMIT configured_limit + 1
```

If that additional row exists, restoration fails
rather than silently truncating the definition
population.

Dependency restoration similarly uses a bound based
on:

```text
definition_limit × definition_limit + 1
```

The normal application supplies its configured
maximum definition count.

### Important qualification

These are row-population bounds.

The inspected snapshot query does not independently
establish a complete serialized byte limit for all
persisted JSONB definition payloads.

Future resource verification should distinguish:

```text
Definition row count

Dependency row count

Definition payload bytes

Decoded graph allocation
```

---

## 45. Persisted Definition Decoding

The repository reconstructs each definition through:

```rust
decode_definition(...)
```

The decoder:

- Reads the stored identity.
- Decodes the origin kind.
- Decodes the activation policy.
- Deserializes the typed JSON payload.
- Validates the typed definition.
- Validates applicable Source/Derived recording binding
  requirements.
- Returns the persistent definition representation.

Invalid or unsupported persisted definitions cause
explicit restoration errors.

The application does not silently substitute a different
financial definition merely because an existing database
payload cannot be decoded.

---

## 46. Confirmed Restoration Catalogue Validation Gap

This is an important financial correctness issue.

Source registration validates the actual catalogue
identity and economics before committing the definition.

However, the ordinary snapshot restoration queries read:

```text
live.stream_definitions

live.stream_dependencies
```

They do not join the current catalogue instrument and
specification rows.

The persisted definition decoder validates the stored
typed request.

The inspected application preflight subsequently uses
that stored request to construct the Source.

### Potential scenario

```text
Source registered with contract value 0.01 BTC.

Catalogue specifications later change.

Current catalogue contract value becomes 0.001 BTC.

Live daemon restarts.

Stored Source definition still contains 0.01 BTC.
```

The existing restoration path does not independently
reconcile those values against the current catalogue.

### Consequence

The persisted economic definition can diverge from the
current catalogue representation.

Whether this divergence is acceptable depends on the
intended specification-versioning contract.

The existing implementation does not establish an
explicit authoritative version relationship between
the persisted definition and current specifications.

No actual specification drift was demonstrated.

---

## 47. Required Instrument Specification Policy

MarketForge must distinguish two possible meanings of a
persisted Source definition.

### Frozen economic specification

The Source deliberately retains the instrument economics
accepted when the definition was created.

Future catalogue changes do not silently modify that
definition.

### Current catalogue-bound specification

The Source must use the currently authoritative
instrument economics.

A conflicting stored definition must be rejected or
explicitly updated before activation.

The current Source payload retains copied financial
metadata, which can support frozen interpretation.

However, the complete versioning and drift-handling
contract is not explicitly established.

### Recommended direction

Preserve the economics of previously recorded financial
observations.

Detect incompatible catalogue changes before starting
new acquisition.

Require an explicit reviewed definition or specification
transition where necessary.

Do not silently reinterpret previously recorded
contract quantities using newly fetched specifications.

---

## 48. Definition Restoration And Registration Binding

The SQL foreign key establishes that a Source's
recording-stream key refers to an existing `live.streams`
row.

The creation operation additionally validates that the
registration agrees with:

```text
Logical stream ID

Instrument ID

Financial channel
```

The ordinary restoration query does not independently
join and revalidate those registration fields.

The database foreign key alone guarantees existence of
the referenced row, not complete agreement between
every economic field inside the Source JSON payload
and that registration.

### Recommended remaining work

Establish a coherent restored Source binding validation
covering:

```text
Persistent definition
          +
Registered financial stream
          +
Applicable catalogue specification
```

Perform this validation before activating an enabled
Source.

Preserve explicit failure diagnostics when the three
representations disagree.

---

## 49. Runtime Restoration

After the persistent snapshot is loaded, the application
constructs the existing:

```rust
StreamGraph
```

The runtime registry is then initialized from the
validated graph.

Every restored definition begins:

```text
Lifecycle:
    Stopped

Runtime generation:
    0
```

The application's reconciliation loop resolves:

```text
AlwaysOn activation

Current ephemeral demand

Required transitive dependencies
```

and starts the corresponding financial execution.

A persisted enabled definition is not automatically a
successfully running financial Source.

---

## 50. Persistent Activation State

The existing desired-state representation is:

```rust
pub struct DesiredStreamState {
    pub enabled: bool,
    pub activation_policy: ActivationPolicy,
}
```

The supported activation values are:

```text
1 = OnDemand

2 = AlwaysOn
```

This is durable desired state.

For example, an AlwaysOn Source remains configured to
be required after daemon restart.

Temporary Unix subscriptions and internal processor
ownership are not restored from ordinary persistent
definition rows.

They must establish new runtime ownership.

---

## 51. Definition Revision

The persistent revision provides optimistic concurrency
control.

For example:

```text
Current definition revision:
    3
```

An administrative mutation must specify the applicable
expected revision.

A successful compatible update establishes:

```text
New definition revision:
    4
```

An operation based on an older revision can be rejected.

The persistent definition revision is distinct from:

- Graph revision.
- Demand revision.
- Runtime generation.
- Source acquisition generation.
- Durable recording position.

These identities must remain independent.

---

## 52. Desired-State Update

The low-level repository exposes:

```rust
update_desired_state(
    stream_id,
    expected_revision,
    desired,
)
```

The SQL update requires the current revision to match
the expected revision.

It updates applicable:

```text
enabled

activation_policy

revision

updated_at
```

The implementation prevents incrementing beyond the
maximum signed BIGINT revision value.

If the update affects no matching row, the repository
distinguishes an absent definition from an applicable
revision conflict.

This provides an existing optimistic update contract.

The operation itself does not independently perform
runtime retirement or activation.

---

## 53. Management Persistent Store

The management service uses:

```rust
DefinitionStore
```

Relevant implementation:

```text
engine/src/live/management/service/storage.rs
```

The existing implementations include:

```text
PostgresDefinitionStore

MemoryDefinitionStore

UnavailableDefinitionStore
```

### PostgresDefinitionStore

The production persistence adapter.

### MemoryDefinitionStore

An explicit non-durable embedding and testing adapter.

### UnavailableDefinitionStore

Used when the application intentionally operates
without definition persistence.

The production daemon does not automatically substitute
the memory store when PostgreSQL becomes unavailable.

This is an important existing architectural safeguard.

---

## 54. Management Definition Mutation

The management persistence adapter invokes:

```rust
management_save(previous, next)
```

This represents applicable:

```text
Create:
    previous = None
    next = Some(definition)

Update:
    previous = Some(old)
    next = Some(new)

Delete:
    previous = Some(old)
    next = None
```

For updates and deletion, the repository locks the
current definition through:

```sql
FOR UPDATE
```

It compares the complete decoded database definition
against the expected previous representation.

This is stronger than comparing only an unrelated
client-supplied revision string.

An incompatible current database definition produces
a revision-conflict error.

---

## 55. Source Definition Editing Restrictions

The inspected management persistence implementation
permits changes to a Source definition only when
its underlying Source request remains unchanged.

For example, it supports applicable changes to:

```text
Enabled state

Activation policy
```

It does not independently support changing the
existing Source's:

```text
Instrument

Native symbol

Exchange

Financial quantity interpretation

Channel
```

The current management service explicitly rejects
Source identity edits.

This is appropriate because changing financial
identity can invalidate:

- Recording provenance.
- Native subscription identity.
- Financial integrity state.
- Existing dependent processing.
- Previously accepted financial observations.

A new financial identity should not silently overwrite
an existing registered recording identity.

---

## 56. Derived Definition Editing

The management persistence implementation supports
updating Derived operation definitions.

The transaction:

```text
Validate expected previous definition
                  ↓
Validate new revision
                  ↓
Update definition payload
                  ↓
Delete previous outgoing dependency rows
                  ↓
Insert replacement ordered dependency rows
                  ↓
Commit transaction
```

The definition and its dependency population change
within the same database transaction.

The management planning layer establishes the
corresponding proposed graph and validates its
financial compatibility.

Dependent runtime retirement is coordinated separately
through the application lifecycle.

---

## 57. Definition Deletion Versus Financial Data Deletion

The existing low-level deletion operation explicitly
preserves:

```text
live.streams registrations

Historical recorded trades

Historical recorded L2 updates
```

Deleting the desired executable definition does not
mean deleting its financial data.

For example:

```text
Source BTC trades no longer required.

Delete its persistent execution definition.

Keep its historical recording registration.
```

This distinction is essential.

An administrative stream configuration change must not
implicitly destroy accumulated financial observations.

Financial data deletion requires a separate explicit
retention or maintenance policy.

---

## 58. Low-Level Definition Deletion

The existing repository method:

```rust
delete(stream_id)
```

performs:

```text
Begin transaction
        ↓
Lock existing definition
        ↓
Delete its outgoing dependency rows
        ↓
Delete definition
        ↓
Commit
```

If another definition still depends on the deleted
stream, the database's foreign-key restriction
prevents deletion.

The repository recognizes the corresponding
foreign-key failure as:

```text
HasDependents
```

The transaction does not intentionally leave the
definition partially deleted.

The caller remains responsible for the appropriate
runtime retirement and demand handling.

---

## 59. Confirmed Management Derived Deletion Defect

This is a concrete implementation inconsistency.

The management persistence method:

```rust
management_save(Some(previous), None)
```

contains a separate deletion implementation.

The inspected deletion branch:

1. Locks the expected definition.
2. Checks whether incoming dependency rows exist.
3. Attempts to delete the definition directly.

However, it does not delete the definition's own
outgoing dependency rows before the final deletion.

The schema defines:

```sql
derived_stream_id TEXT NOT NULL
    REFERENCES live.stream_definitions(stream_id)
    ON DELETE RESTRICT
```

### Example

```text
Merge A
├── Source X
└── Source Y
```

No other stream depends on Merge A.

Management correctly determines that Merge A has no
downstream dependents.

However, Merge A still owns:

```text
Merge A → Source X

Merge A → Source Y
```

The foreign keys restrict deletion of Merge A while
those outgoing dependency rows remain.

### Expected current consequence

The ordinary PostgreSQL management transaction can
reject deletion of an otherwise deletable Derived
definition.

The memory-backed management test implementation does
not enforce the same relational foreign keys.

### Required correction

Reuse the existing correct outgoing-edge deletion
contract inside the reviewed management transaction.

Preserve:

- Expected previous-definition validation.
- Downstream-dependent protection.
- Transactional rollback.
- Preservation of instrument registrations.
- Preservation of recorded financial observations.

Do not change the foreign keys to unrestricted cascade
deletion merely to bypass this inconsistency.

The defect is established through source and schema
inspection.

A real PostgreSQL management deletion regression test
remains required.

---

## 60. Recreating A Deleted Source

Because ordinary definition deletion preserves the
recording registration, a compatible Source can
potentially be recreated using the same logical stream
identity.

The registration path can reuse the corresponding
existing `live.streams` identity when its instrument
and channel agree.

This is useful for preserving historical continuity
of the persistent recording identity.

### Outstanding consideration

The persistent registration currently identifies an
instrument and financial channel.

It does not independently version the complete
instrument economics.

If a Source is recreated after the instrument's
specifications change, the resulting financial
recording semantics require careful treatment.

A reused recording key must not imply that all
previous and future financial observations have
identical economic specifications.

This is another reason to establish explicit
specification provenance before enabling durable
market recording.

---

## 61. Catalogue Template Discovery

The management repository exposes:

```rust
management_templates(...)
```

It queries the existing catalogue using a symbol
filter.

Applicable rows are joined from:

```text
catalog.instruments

catalog.exchanges

catalog.instrument_specs
```

The results are ordered by:

```text
symbol

instrument ID
```

The result population is capped at:

```text
128 templates
```

Each row is converted into a typed Source creation
request.

The initial template channel is:

```text
trades
```

This provides the management interface with actual
catalogue-backed Source creation metadata.

The operator does not need to manually reconstruct
every instrument's contract specifications.

---

## 62. Catalogue Template Compatibility Limitation

The inspected template query does not independently
restrict every selected row to the native exchange
and instrument families currently supported by Live.

The selected rows are subsequently decoded and validated
as typed Source creation requests.

The results are collected through an all-or-error
conversion.

Consequently, one unsupported or incompatible
catalogue row can cause the requested template
population to fail.

For example, a broader Historical catalogue may contain
instrument families that the existing Live definition
model cannot represent.

### Recommended remaining work

Establish explicit template eligibility.

Distinguish:

```text
Supported Live Source template

Catalogue instrument exists but Live support is
unavailable

Catalogue metadata is incomplete or incompatible
```

Do not silently misrepresent an unsupported instrument
as a supported Live acquisition.

No actual catalogue search failure was reproduced
during this inspection.

---

## 63. Persistent Stream Discovery

The existing read-only discovery layer is:

```rust
LiveStreamDiscovery
```

Relevant implementation:

```text
engine/src/live/stream/persistence/discovery.rs
```

It exposes applicable:

```rust
get(...)

list(...)
```

The discovery representation contains:

```text
Stream ID

Source or Derived origin

Optional instrument ID

Optional financial channel

Enabled state

Activation policy

Persistent revision
```

This provides a simpler persistent stream descriptor.

The descriptor does not independently establish
actual runtime state or financial readiness.

Those observations originate from the current
application runtime.

---

## 64. Persistent Save And Runtime Replacement

The management service performs a reviewed definition
mutation through several distinct stages.

```text
Validate proposed financial definition
                   ↓
Validate proposed dependency graph
                   ↓
Reserve graph transition
                   ↓
Revalidate current demand
                   ↓
Commit persistent definition change
                   ↓
Construct replacement runtime graph
                   ↓
Retire affected runtime generations
                   ↓
Install replacement graph
                   ↓
Reconcile required financial execution
```

The PostgreSQL transaction is not held open throughout
the complete asynchronous runtime retirement process.

This is appropriate.

A database transaction should not remain indefinitely
open while waiting for a WebSocket acquisition or
processor execution turn to terminate.

---

## 65. Persistent Success Versus Runtime Success

The existing management path distinguishes:

```text
Definition saved

Runtime activation requested

Runtime graph replaced

Financial runtime ready
```

These are separate execution boundaries.

The management implementation can report:

```text
saved_runtime_failed
```

when persistence succeeded but the corresponding runtime
graph replacement failed.

This distinction is important.

Rolling back an in-memory operation does not
automatically reverse a previously committed
PostgreSQL transaction.

---

## 66. Persistent And Runtime Divergence

Consider:

```text
Old definition:
    Merge A consumes Sources X and Y.

New definition:
    Merge A consumes Sources X and Z.
```

The database transaction succeeds.

However, runtime graph replacement fails during
retirement or installation.

The durable database can now contain the new
definition while the current application retains
an earlier installed graph.

The existing management error classification
recognizes this possible boundary.

### Remaining operational requirement

Establish explicit reconciliation of:

```text
Durable definition revision

Installed runtime definition revision

Current graph revision

Actual financial execution state
```

The current implementation should not be assumed to
automatically reread and reconcile every durable
definition following a failed runtime installation.

A subsequent daemon restart restores the durable
definition population.

An explicit in-process reconciliation mechanism may
also be appropriate.

The precise recovery policy remains outstanding.

---

## 67. Definition Mutation Ownership

The existing management layer coordinates reviewed
graph changes through process-local graph and demand
revisions.

The database transaction additionally validates the
expected previous definition.

These mechanisms provide useful protection within the
intended managed application ownership model.

However, they do not independently establish a
distributed global graph mutation authority across
multiple daemon processes.

For example:

```text
Daemon A validates graph version A.

Daemon B validates a different graph snapshot.

Both attempt different definition edits.
```

Independent row-level changes may not conflict on the
same persistent definition revision.

Yet their combined changes can affect graph-wide
financial compatibility.

### Recommended remaining work

Establish and document the intended single-writer
ownership model for Live definitions.

If multiple concurrent administrative writers are
eventually supported, introduce the appropriate
database-level graph consistency and ownership
mechanism.

Do not assume process-local graph reservations provide
cross-process coordination.

No multi-daemon mutation race was executed during this
inspection.

---

## 68. Normal Daemon Startup

The normal executable is:

```text
marketforge-live
```

Relevant implementation:

```text
engine/src/bin/marketforge-live.rs
```

The inspected startup sequence includes:

```text
Resolve project configuration
              ↓
Load general configuration
              ↓
Load exchange and format profiles
              ↓
Resolve PostgreSQL connection URL
              ↓
Connect to PostgreSQL
              ↓
Restore bounded definition snapshot
              ↓
Compile applicable acquisition infrastructure
              ↓
Validate and start Live application
              ↓
Begin lifecycle reconciliation
```

The database connection and definition restoration
operations are bounded by application startup
deadlines using the configured shutdown-timeout
duration.

The corresponding SQLx pool also has its own
connection-acquisition timeout.

The application does not proceed with ordinary
financial definition restoration when the database
connection or snapshot operation fails.

---

## 69. Static Configuration Validation

The executable exposes:

```text
--validate-only
```

This performs applicable static configuration and
infrastructure compilation.

It does not independently connect to PostgreSQL
and restore the persistent definition graph.

The existing log message explicitly indicates that
persistent definitions were not inspected.

Consequently:

```text
Static configuration valid
```

does not establish:

```text
Live database schema available

Persistent graph valid

Catalogue bindings current

Financial Sources executable
```

A complete deployment verification workflow must
check those additional boundaries.

---

## 70. Empty Definition Diagnostic Mode

The executable also exposes:

```text
--empty-definitions
```

This explicitly permits diagnostic execution
without ordinary PostgreSQL definition restoration.

In this mode, the management layer uses the
unavailable definition store.

Persistent definition mutations are unavailable.

The diagnostic mode does not silently become a
non-durable production catalogue.

This existing behavior should be preserved.

---

## 71. Recording Disabled Does Not Mean PostgreSQL Disabled

The normal Live application requires PostgreSQL for
persistent definitions even when:

```toml
[recording]
enabled = false
```

This is an important architectural distinction.

```text
Definition persistence
    Already integrated.

Automatic financial recording
    Not yet integrated.
```

The normal daemon explicitly rejects:

```toml
[recording]
enabled = true
```

because the faithful Router recording adapter and
durable recording identity allocator are not yet
available.

The presence of an operational definition database
does not establish operational market recording.

---

## 72. Existing Financial Recording Tables

The first Live migration already creates:

```text
live.trades

live.l2_updates

live.recording_coverage
```

These tables establish the initial recording-oriented
schema.

Their existence does not mean that ordinary Live
Source publications are being written to them.

The actual recording implementation, identity allocation,
coverage semantics and durable financial custody will
be examined in Document 13.

### Important boundary

```text
Schema exists
        ≠
Automatic recording implemented
        ≠
Financial recording verified
```

---

## 73. Database Error Handling

The repository defines structured error categories.

```text
Database

Serialization

Invalid

AlreadyExists

NotFound

RevisionConflict

RegistrationMismatch

HasDependents
```

The management adapter translates these into its
applicable external error representations.

For example:

```text
revision_conflict

already_exists

not_found

has_dependents

source_registration_mismatch

invalid_definition

persistence_failed
```

The daemon and management adapter redact applicable
raw database connection and execution details.

This prevents ordinary external diagnostic responses
from unnecessarily exposing credentials or database
internals.

---

## 74. Database Availability After Startup

The database is used for ordinary definition restoration
and management persistence.

The current Source executor does not independently query
PostgreSQL for every accepted trade or depth update.

Consequently, an already initialized financial Source
can execute using its existing in-memory definition and
financial context.

A subsequent database failure can block applicable
management persistence without necessarily immediately
terminating every already-running Source.

### Remaining consideration

The application should expose database availability
and durable operation readiness independently of
financial Source connectivity.

This will become more important once automatic
financial recording is integrated.

A healthy WebSocket acquisition does not establish
healthy durable database access.

---

## 75. Database Connection Resource Management

The Rust PostgreSQL pool currently defaults to five
connections.

Forge maintains its own database connection
infrastructure.

Future workloads may include simultaneous:

```text
Definition management

Instrument catalogue synchronization

Historical dataset registration

Financial recording

Recording export

Bootstrap preparation
```

These workloads may share the same PostgreSQL server.

The existing individual pool limits do not independently
establish a global database resource budget.

### Future Resource Manager integration

The Live Resource Manager should coordinate applicable:

- Live database connection requirements.
- Recording transaction concurrency.
- Export workloads.
- Database pressure.
- Bootstrap-related database usage.

It should not replace the existing PostgreSQL transaction
and connection pool infrastructure.

---

## 76. Existing Schema Verification

The Rust schema module contains tests checking:

```text
live_schema_contains_two_migrations

stream_definition_migration_creates_required_tables
```

These establish that the embedded migration population
and expected table declarations exist.

However, these are not complete PostgreSQL migration
execution tests.

The existence of SQL migration text does not independently
establish successful fresh installation or upgrade against
an actual PostgreSQL database.

---

## 77. Existing PostgreSQL Integration Verification

The Source database integration test resides within:

```text
engine/tests/live/integration/source/database.rs
```

The principal test is:

```text
authorized_persistence_restoration_and_cleanup
```

It is explicitly ignored by default.

The test requires:

```text
MARKETFORGE_DATABASE_URL

Explicit scoped PostgreSQL write authorization

Expected catalogue fixture population

Existing Live schema
```

Its fixture population contains fourteen representative
BTC instrument definitions.

This provides an existing foundation for actual database
persistence verification.

---

## 78. Existing Database Test Coverage

The inspected test exercises applicable:

- Catalogue identity.
- Instrument contract value.
- Contract value denomination.
- Native quantity type.
- Tick size.
- Quantity step.
- Source registration.
- Source retrieval.
- Duplicate definition rejection.
- Desired-state revision updates.
- Revision conflicts.
- Fresh Source preparation.
- Runtime restoration.
- Concurrent Source registration.
- Transaction rollback.
- Invalid catalogue identity rejection.
- Definition deletion preserving registration.
- Explicit database failure.
- Scoped test cleanup.

The test creates uniquely prefixed test-owned identities.

It attempts to clean up the corresponding definitions and
registrations even when an assertion fails.

It does not independently establish complete management
Derived mutation behavior against PostgreSQL.

No database test was executed during this review.

---

## 79. Management Test Persistence Qualification

The existing management integration suite uses an
explicit:

```rust
MemoryDefinitionStore
```

This is useful for verifying:

- Management authorization.
- Plan and apply semantics.
- Revision conflicts.
- Persistence failure injection.
- Runtime graph replacement.
- Demand ownership.
- Shutdown interactions.

However, the memory store does not independently
exercise actual PostgreSQL:

- Foreign keys.
- SQL transactions.
- Row locks.
- Database migration state.
- Concurrent database modifications.

The confirmed Derived deletion inconsistency illustrates
why memory-backed management verification is insufficient
as the sole persistence correctness gate.

---

## 80. Required PostgreSQL Verification Population

The remaining persistence verification should exercise
the production repository and management adapter against
an explicitly authorized testing database.

Recommended scenarios include:

### Provisioning

```text
Empty selected database.

Forge core migrations applied.

Rust Live migrations applied.

Live schema verified.

Daemon restoration succeeds.
```

### Source registration

```text
Valid catalogue-backed Source.

Incompatible instrument metadata.

Duplicate registration.

Concurrent registration.

Previously registered Source recreation.
```

### Derived mutation

```text
Create Derived definition.

Verify ordered dependency rows.

Edit dependency population.

Verify atomic replacement.

Delete leaf Derived definition.

Reject deletion with downstream dependents.
```

### Restoration

```text
Coherent definition and dependency snapshot.

Invalid persisted graph rejection.

Catalogue specification drift.

Registration metadata mismatch.

Definition population limit.
```

### Environment isolation

```text
Production database identity.

Testing database identity.

Incorrect selected purpose.

Unavailable database.
```

### Runtime integration

```text
Persistent save succeeds.

Runtime installation succeeds.

Runtime installation fails after commitment.

Explicit reconciliation.

Daemon restart restoration.
```

These tests should reuse the existing persistence and
management infrastructure.

Do not create a second unrelated database test framework.

---

## 81. Relationship With Historical Infrastructure

The existing catalogue provides a common financial
identity foundation across Historical and Live.

Conceptually:

```text
Catalogue instrument
       │
       ├── Historical acquisition
       ├── Historical normalization
       ├── Historical Merge
       ├── Historical Convert
       │
       └── Live Source
               ├── Live integrity
               ├── Live Merge
               └── Live Convert
```

This is a valuable existing architectural property.

However, sharing a catalogue instrument ID does not
independently establish identical specification
provenance across all financial publications.

The future recording and Bootstrap contracts must
preserve the applicable economic interpretation.

---

## 82. Relationship With Financial Recording

Persistent Source definitions already establish:

- Instrument identity.
- Native financial channel.
- Registered recording-stream key.
- Financial economic context.
- Persistent desired state.

These are necessary foundations for durable financial
recording.

However, they do not independently establish:

- Durable log epoch allocation.
- Durable event offsets.
- Recording transaction ownership.
- Recording completeness.
- Snapshot and delta boundaries.
- Commit acknowledgments.
- Recording recovery.
- Recording retention.

The financial recording implementation must reuse
the existing authoritative registered Source identity.

It must not invent an unrelated recording identity
for every ordinary runtime restart.

---

## 83. Relationship With Bootstrap

Future Bootstrap preparation will need to locate
compatible historical and recorded Live financial
populations.

The existing database infrastructure provides
important identity information:

```text
Catalogue instrument

Persistent Source definition

Registered recording key

Derived dependency graph

Applicable financial configuration
```

However, Bootstrap additionally requires:

```text
Durable recording coverage

Stable committed recording boundaries

Financial specification provenance

Compatible historical dataset identity

Recording export

Retention ownership
```

The current persistent definition registry does not
independently establish those capabilities.

Bootstrap should reuse the existing identity
infrastructure rather than introducing another
independent financial catalogue.

---

## 84. Current Implementation Status

These classifications describe inspected source
implementation rather than newly executed verification.

| Capability | Current status |
|---|---|
| Rust PostgreSQL configuration | Implemented |
| SQLx PostgreSQL connection pool | Implemented |
| PostgreSQL health check | Implemented |
| Explicit database pool shutdown | Implemented |
| Forge environment credential resolution | Implemented |
| Rust Live environment credential resolution | Implemented separately |
| Unified Forge/Live credential handoff | Incomplete |
| Forge database identity validation | Implemented |
| Live database identity validation | Not established |
| Forge core migration runner | Implemented |
| Rust Live migration function | Implemented |
| Coordinated Live schema provisioning | Missing in inspected installation path |
| Shared instrument catalogue | Implemented |
| Instrument-backed financial registration | Implemented |
| Compatible registration reuse | Implemented |
| Persistent Source definitions | Implemented |
| Persistent Derived definitions | Implemented |
| JSONB typed definition storage | Implemented |
| Persistent activation policy | Implemented |
| Ordered dependency storage | Implemented |
| Atomic Source registration and definition creation | Implemented |
| Atomic Derived definition and dependency creation | Implemented |
| Catalogue validation during Source creation | Implemented |
| Catalogue validation during ordinary restoration | Missing in inspected path |
| Complete registration binding revalidation during restoration | Incomplete |
| Coherent repeatable-read snapshot | Implemented |
| Bounded definition restoration | Implemented |
| Persistent optimistic revision control | Implemented |
| Source identity editing restrictions | Implemented |
| Transactional Derived editing | Implemented |
| Low-level definition deletion | Implemented |
| Management Derived deletion | Contains foreign-key integration defect |
| Catalogue template discovery | Implemented with compatibility limitations |
| PostgreSQL-backed management persistence | Implemented |
| Explicit non-durable testing store | Implemented |
| Persistent/runtime success distinction | Implemented |
| Automatic persistent/runtime divergence reconciliation | Not established |
| Distributed graph mutation authority | Not established |
| Automatic financial recording | Missing |
| Durable financial recording identity allocation | Missing |
| General Bootstrap persistence integration | Deferred |

---

## 85. Principal Remaining Persistence Issues

### 85.1 Live migration provisioning

The Rust migration implementation exists, but the
inspected installation and normal daemon startup
paths do not establish complete Live schema
provisioning.

### 85.2 Database environment consistency

Forge and Live use different credential-resolution
contracts.

Live does not independently verify the existing
Forge database identity and purpose.

### 85.3 Derived definition deletion

The management deletion path does not remove outgoing
dependency rows before deleting the Derived definition.

### 85.4 Restored Source financial compatibility

Ordinary restoration does not independently revalidate
stored Source economics against current catalogue and
registration metadata.

### 85.5 Instrument specification provenance

The complete specification-versioning and drift
contract remains outstanding.

### 85.6 Persistent/runtime divergence

Database commitment and runtime installation are
separate.

An explicit operational reconciliation policy is
required after applicable saved-runtime-failed outcomes.

### 85.7 Actual database verification

The existing memory-backed management tests cannot
independently establish actual PostgreSQL transaction
and constraint behavior.

---

## 86. Recommended Remaining Work

The existing persistence architecture should be
preserved.

### Priority 1 — Live Schema Provisioning

Connect the existing Rust Live migrations to the
supported MarketForge database initialization and
maintenance workflow.

Preserve clear migration ownership.

Verify fresh installation.

### Priority 2 — Database Environment Selection

Establish a consistent Forge-to-Live database
environment handoff.

Verify the intended database identity and purpose
before restoring or modifying definitions.

### Priority 3 — Management Derived Deletion

Correct the outgoing dependency cleanup inside the
reviewed PostgreSQL management deletion transaction.

Add an actual database regression test.

### Priority 4 — Source Restoration Validation

Establish complete compatibility validation across:

```text
Persistent Source definition

Registered financial stream

Catalogue instrument and specifications
```

Do not silently reinterpret economic metadata.

### Priority 5 — Specification Versioning

Establish appropriate financial specification
provenance before durable market recording is
enabled.

Preserve previously recorded financial meanings.

### Priority 6 — Persistent/Runtime Reconciliation

Complete the operational contract for persistent
changes whose runtime application fails.

Expose the relevant saved and installed revision
information.

### Priority 7 — Actual PostgreSQL Verification

Extend the existing database integration tests to
cover the production management adapter.

Verify real transactions, locks, constraints,
definition mutations and restoration.

### Priority 8 — Recording Preparation

Preserve the existing instrument-backed registration
authority while completing the future recording schema
and durable position contracts.

Do not introduce another independent registry.

---

## 87. Inspection Limitations

This document is based on source inspection of the
specified GitHub repository revision.

No PostgreSQL database was contacted.

No actual schema migration was executed.

No local MarketForge database credentials were accessed.

No database definitions were modified.

No real management deletion transaction was executed.

No catalogue specification drift scenario was
reproduced.

No database concurrency benchmark was performed.

The identified provisioning gap, Derived deletion
inconsistency and restoration validation limitations
are grounded in the inspected implementation.

Their operational consequences require targeted
execution against an authorized testing database.

Recommendations concerning specification versioning,
database identity integration and graph mutation
ownership remain architectural decisions.

---

## 88. Architectural Conclusion

MarketForge already contains a substantial durable
financial definition infrastructure.

Its established architecture is:

```text
Authoritative instrument catalogue
                 ↓
Instrument-backed financial registration
                 ↓
Typed persistent stream definition
                 ↓
Transactional dependency storage
                 ↓
Coherent database restoration
                 ↓
Validated runtime dependency graph
                 ↓
Generation-specific financial execution
```

The principal remaining work is not to recreate
PostgreSQL persistence.

It is to complete schema provisioning, ensure consistent
database environment selection, correct demonstrated
mutation defects and establish financially coherent
restoration.

Preserve the existing shared catalogue.

Preserve transactional definition and dependency
ownership.

Preserve persistent revision control.

Preserve the distinction between desired and actual
runtime state.

Preserve previously recorded financial identity.

Complete durable recording against this established
persistence foundation.
