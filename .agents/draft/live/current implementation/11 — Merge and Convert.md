# 11 — Merge and Convert

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
c5c37813986d71bfac1a5f8bec62c63e12617d49
```

This document describes the currently implemented Live
Merge and Convert financial operations.

It examines:

- Derived financial operation definitions.
- Financial input membership.
- Arrival-order Merge.
- Event-time Merge.
- Watermarks and bounded lateness.
- Deterministic ordering.
- Financial causality.
- Depth operation preservation.
- Conversion planning.
- Currency conversion paths.
- Reference-price state.
- Reference freshness.
- Financial arithmetic.
- Historical and Live compatibility.
- Failure and recovery behavior.
- Existing verification.
- Remaining implementation work.

This is the final document of Part II — Stream Execution.

The findings are based on source inspection.

No fresh compilation, financial test execution or
performance measurement was performed.

---

## 2. Purpose

Merge and Convert are the first production financial
processing operations implemented within MarketForge Live.

They provide reusable financial transformations between
native Sources and downstream consumers.

```text
Financial Sources
        │
        ▼
      Merge
        │
        ▼
      Convert
        │
        ▼
Downstream financial consumers
```

Merge combines financial observations into an ordered
output population.

Convert evaluates financial observations in a common
target quote currency.

Neither operation is responsible for native exchange
acquisition or Source-level financial integrity.

Both operate against the existing Router, processing
runtime and dependency graph.

---

## 3. Source Organization

The principal Live implementation resides within:

```text
engine/src/live/stream/processing/
├── operations.rs
├── conversion.rs
├── pipeline.rs
├── service.rs
└── mod.rs
```

Shared Merge primitives reside within:

```text
engine/src/shared/merge/
├── ordering.rs
├── kway.rs
└── mod.rs
```

Shared conversion primitives reside within:

```text
engine/src/shared/conversion/
├── decimal.rs
├── depth.rs
├── evaluation.rs
├── graph.rs
├── planner.rs
├── reference.rs
├── trades.rs
└── mod.rs
```

Historical implementations reside within:

```text
engine/src/historical/merge/
engine/src/historical/convert/
```

Derived financial definitions reside within:

```text
engine/src/live/management/protocol/definitions/
├── derived.rs
└── validation.rs
```

The current architecture already shares important
financial primitives between Historical and Live.

However, their complete execution contracts are not
identical.

---

## 4. Architectural Separation

The current implementation separates:

```text
Generic processing runtime
    How financial processors execute.

Merge
    How financial observations are combined.

Convert
    How financial observations are valued.

StreamRouter
    How accepted financial output is distributed.

Source integrity
    Whether original financial observations are valid.
```

This separation should be preserved.

Merge and Convert must not independently:

- Create physical WebSocket connections.
- Resolve exchange REST recovery.
- Replace native Source identities.
- Bypass financial publication authority.
- Construct independent computation worker pools.

---

## 5. Derived Operation Model

The current typed operation model supports:

```rust
pub enum DerivedOperation {
    Merge,
    Convert,
}
```

Both operations use the existing:

```rust
CreateDerivedStreamRequest
```

The request defines applicable:

```text
Operation identity

Principal financial inputs

Reference inputs

Ordering policy

Maximum lateness

Target quote currency

Conversion settings
```

The actual supported financial operation families
remain explicitly typed.

There is not yet a general arbitrary analytical
processor definition.

Future Spectra and feature engineering operations
may reuse the execution architecture while requiring
additional operation-specific definitions.

---

## 6. Merge Definition

Merge requires:

- At least two principal data inputs.
- An explicit ordering policy.
- Distinct declared input identities.
- No reference-only inputs.
- No conversion target.
- No conversion-specific settings.

For example:

```text
Stream:
    btc-merged-trades

Operation:
    Merge

Inputs:
    binance-btc-trades
    bybit-btc-trades

Ordering:
    EventTime

Maximum lateness:
    1000000000 ns
```

The identifiers above are illustrative.

The complete request must participate in the existing
persistent definition and graph validation contracts.

---

## 7. Convert Definition

Convert requires:

- Exactly one principal data input.
- An explicit target quote asset.
- Optional declared reference inputs.
- Compatible conversion settings.

For example:

```text
Stream:
    eth-usdt-converted

Operation:
    Convert

Data input:
    ethbtc-trades

Reference input:
    btcusdt-trades

Target quote:
    USDT
```

The single principal data input can itself be a
Merge output.

This allows conversion of a combined financial
population without independently converting each
Source before Merge.

---

## 8. Merge And Convert Composition

The existing graph supports operation composition.

For example:

```text
Binance ETHBTC trades ────┐
                          ├── Merge
Bybit ETHBTC trades ──────┘
                               │
                               ▼
                            Convert
                               ▲
                               │
                       BTCUSDT reference
```

The converted output retains the original native
financial observation and adds its applicable
target-currency valuation.

The graph separately tracks principal data and
reference dependencies.

Conversion references are required for execution
but are not automatically included as ordinary
output financial observations.

---

## 9. Production DerivedProcessor

The actual financial computation owner is:

```rust
DerivedProcessor
```

Relevant implementation:

```text
engine/src/live/stream/processing/operations.rs
```

It implements the existing generic:

```rust
Processor
```

interface.

The processor retains applicable:

```text
ProcessorContext

Derived processing limits

Ordering mode

Maximum lateness

Per-input observed timestamps

Per-origin ordering state

Depth sequence state

Last emitted ordering key

Optional LiveConversion

Finite input completion state
```

Merge and Convert share this computational
execution owner.

Convert installs the additional valuation
implementation.

---

## 10. Execution Resolution

The principal production planning entrypoint is:

```rust
resolve_start(...)
```

The resolver:

```text
Resolve Derived definition
          ↓
Validate input population
          ↓
Validate operation-specific compatibility
          ↓
Resolve conversion plan when required
          ↓
Resolve ordering mode
          ↓
Validate timestamp representation
          ↓
Construct processor startup request
```

The resulting processor participates in the existing
ProcessingService, dedicated CPU pool and managed
mailbox contracts.

The resolver does not establish actual runtime
financial readiness.

That occurs after processor construction and
dependency initialization.

---

## 11. Native Financial Representation

Merge and Convert operate against:

```rust
DerivedEvent
```

The event retains:

```text
Original Source identity

Immediate upstream identity

Input position

Admission ordinal

Original native financial observation

Optional valuation

Financial custody evidence
```

The underlying native event is represented through:

```rust
pub enum NativeMarketEvent {
    Trade(Trade),
    Depth(RouterDepthEvent),
}
```

The existing implementation does not flatten all
financial inputs into an interchangeable generic
numeric observation.

Trade and depth semantics remain distinct.

---

## 12. Merge Is Not Financial Aggregation

The current Merge operation combines financial
observations into one output population.

It does not independently aggregate:

- Trade quantities.
- Order-book liquidity.
- Financial instruments.
- Native price levels.
- Trade aggressor sides.

For example:

```text
Binance trade:
    Price 60000
    Quantity 1 BTC

Bybit trade:
    Price 60001
    Quantity 2 BTC
```

The Merge output contains both original
financial observations.

It does not create:

```text
Combined trade:
    Quantity 3 BTC
```

Likewise, merging depth Sources does not independently
create a consolidated cross-exchange order book.

Such financial aggregation would require a separate
operation and explicit economic semantics.

---

## 13. Supported Merge Ordering Policies

The current Merge definition supports:

```rust
pub enum MergeOrdering {
    ArrivalOrder,
    EventTime,
}
```

These establish different financial delivery contracts.

### ArrivalOrder

Emits observations according to their accepted
processor input admission order.

### EventTime

Orders eligible financial observations using
exchange timestamps and a deterministic ordering key.

EventTime additionally requires:

- Bounded lateness.
- Per-input progress observations.
- Watermarks.
- A global eligible emission frontier.

The ordering policy affects the actual financial
output representation.

It is not merely a performance option.

---

## 14. Arrival-Order Merge

Arrival-order Merge uses the processor-local
input admission order.

For example:

```text
Admission 1:
    Source B trade

Admission 2:
    Source A trade

Admission 3:
    Source B trade
```

The output preserves:

```text
Source B trade

Source A trade

Source B trade
```

The processor does not wait for every input to
provide a newer exchange timestamp.

This allows an active input to continue providing
financial observations when another input is idle.

---

## 15. Arrival Order Is Not Exchange Event Time

Consider:

```text
Source A trade:
    Exchange timestamp 100

Source B trade:
    Exchange timestamp 90
```

If Source A reaches the processor first, an
arrival-order Merge can publish timestamp 100
before timestamp 90.

This is valid under the arrival-order contract.

The processor-local admission order includes
applicable effects of:

- Native network delay.
- Router admission.
- Router dispatch.
- Subscription queue scheduling.
- Processing input admission.

It is not a verified universal physical socket
arrival order across independent exchanges.

Nor is it a globally chronological financial
timeline.

---

## 16. Event-Time Merge

Event-time Merge attempts to produce a
deterministically ordered financial population
from continuous asynchronous inputs.

For example:

```text
Source A:
    100
    120
    140

Source B:
    110
    130
    150
```

The intended eligible output order is:

```text
100 — Source A
110 — Source B
120 — Source A
130 — Source B
140 — Source A
150 — Source B
```

However, Live does not know future financial
observations.

It must determine when an observation is safe
to emit using the configured progress and
lateness contract.

This is the responsibility of the watermark
mechanism.

---

## 17. Shared MergeKey

The existing shared ordering representation is:

```rust
pub struct MergeKey {
    pub timestamp_ns: i64,
    pub stream_rank: u32,
    pub task_rank: u64,
    pub event_ordinal: u64,
}
```

Relevant implementation:

```text
engine/src/shared/merge/ordering.rs
```

The ordering key compares:

```text
Timestamp

Stream rank

Task rank

Event ordinal
```

The Live processor constructs the key using:

```text
timestamp_ns:
    Native financial event timestamp.

stream_rank:
    Declared processing input position.

task_rank:
    Processor-local admission ordinal.

event_ordinal:
    Record position inside the publication.
```

This provides deterministic ordering relative to
the admitted Live input population.

---

## 18. Equal-Timestamp Ordering

Multiple financial observations may share the
same exchange timestamp.

For example:

```text
Source A:
    Timestamp 100

Source B:
    Timestamp 100
```

The declared input positions provide the first
applicable deterministic tie-breaker.

If:

```text
Source A rank:
    0

Source B rank:
    1
```

the equal-timestamp event from Source A sorts
before the event from Source B.

Within one input position, the corresponding
admission ordinal and record ordinal provide
additional ordering evidence.

### Important qualification

Deterministic ordering relative to one Live
admission history does not independently mean
identical ordering across separate executions.

The actual admission order can vary between
independent runs.

Historical equivalence therefore requires a
compatible shared tie-breaking contract.

---

## 19. Per-Input Observed Timestamp

The ordered processor maintains:

```rust
observed: Vec<Option<i64>>
```

Each entry represents the highest observed timestamp
for an applicable declared input position.

For example:

```text
Input A:
    Highest observed timestamp 1500

Input B:
    Highest observed timestamp 1400
```

The processor uses these observations to calculate
the corresponding input watermarks.

The highest observed timestamp is not necessarily
the latest emitted timestamp.

A publication can be admitted and retained before
its financial records become eligible for output.

---

## 20. Maximum Lateness

Event-time Merge requires a configured positive
lateness value.

For example:

```text
Maximum lateness:
    100 milliseconds
```

The current watermark calculation is:

```text
Input watermark =
    Highest observed timestamp
    -
    Configured maximum lateness
```

This establishes the conservative event-time
progress assumed by the processor.

A sufficiently old financial observation can
violate the configured lateness contract.

The current implementation fails rather than
silently accepting arbitrary late data into an
already advanced financial timeline.

---

## 21. Watermarks

Consider:

```text
Maximum lateness:
    100

Input A highest observed:
    1500

Input B highest observed:
    1400
```

The corresponding watermarks are:

```text
Input A:
    1400

Input B:
    1300
```

The minimum applicable watermark is 1300.

The existing processor requires every unfinished
input watermark to be strictly greater than the
candidate event timestamp.

Therefore:

```text
Event timestamp 1299:
    Can be eligible.

Event timestamp 1300:
    Not yet eligible.
```

This strict inequality is important for handling
equal-timestamp financial populations consistently.

---

## 22. Global Emission Frontier

The ordered processor determines eligibility using:

```text
Every unfinished input must have a watermark
strictly greater than the candidate timestamp.
```

For example:

```text
Input A watermark:
    1500

Input B watermark:
    1200

Input C watermark:
    1800
```

The slowest required input constrains the
eligible output frontier.

An event at timestamp 1100 may become eligible.

An event at timestamp 1300 remains retained.

The processor does not independently emit that
event merely because its own originating Source
has advanced significantly.

---

## 23. Missing Initial Watermarks

An input may not yet have supplied a timed
financial observation.

Its watermark remains unavailable.

For example:

```text
Input A:
    Watermark 1500

Input B:
    No observed financial timestamp

Input C:
    Watermark 1600
```

The ordered processor cannot establish ordinary
timed emission against every required unfinished
input.

Input B can therefore prevent the global
financial frontier from progressing.

This is conservative.

However, it creates important operational
consequences for quiet instruments.

---

## 24. Idle Input Limitation

Consider an event-time Merge combining:

```text
Highly active BTCUSDT stream

Very quiet financial instrument
```

The quiet instrument may produce no new financial
observations for an extended period.

The current implementation does not advance its
event-time watermark based solely on:

- Local wall-clock time.
- WebSocket heartbeat activity.
- Connection health.
- Absence of recently received trades.

Consequently, active financial input can remain
retained while waiting for the quiet input's
progress.

### Current behavior

If pending work cannot progress within the
applicable stall deadline, the processor fails.

This is not an implementation of idle-partition
watermark advancement.

### Recommended investigation

Determine whether future production workloads
require an explicit idle-input or native
progress-evidence contract.

Do not invent exchange event-time progress
merely because a socket remains connected.

Any relaxed ordering policy must be explicit.

---

## 25. Ordered Head Selection

The existing Live processor retains a heap of
eligible publication heads.

The corresponding structure is:

```rust
BinaryHeap<Reverse<(Option<MergeKey>, u64)>>
```

Each retained publication has:

```text
Original WorkBatch

Current record cursor

Admission timestamp
```

Conceptually:

```text
Publication A:
    [100, 110, 120]

Publication B:
    [105, 115, 125]
```

The initial heads are:

```text
100

105
```

After consuming the first head of Publication A,
its next head becomes 110.

The processor can continue selecting the minimum
eligible head without repeatedly sorting its
entire retained financial population.

---

## 26. Retained Publication Ownership

The processor does not release the complete
original input reservation after consuming only
one record.

For example:

```text
One publication contains 100 trades.

Processor emits trade 0.

Trades 1–99 remain pending.
```

The original WorkBatch remains retained.

The consumption cursor advances.

The corresponding accounted memory remains owned
until the publication has been completely consumed
or otherwise settled through its terminal
ownership contract.

This protects the actual retained financial
memory population.

---

## 27. Emission Granularity

The current Derived processor emits a separate
Derived publication containing one DerivedEvent
for each applicable financial output event.

Conceptually:

```rust
RouterPublication::Derived(vec![event].into())
```

For a trade publication containing 100 trades,
the Derived output can therefore contain 100
separate Router publications.

For a depth observation, the complete logical
depth operation remains one financial event.

The processor does not independently split
its price-level population into separate ordinary
depth events.

### Performance consideration

Single-event Derived publication simplifies
individual event ordering.

However, it can increase:

- Router admission operations.
- Queue entries.
- Custody evidence construction.
- Output forwarding overhead.
- Synchronization contention.

No actual performance bottleneck was measured.

Future batching optimization must preserve the
existing ordering and atomic depth contracts.

---

## 28. Source-Local Ordering Validation

The ordered processor retains:

```rust
last_local: BTreeMap<(usize, String), MergeKey>
```

The key associates ordering evidence with:

```text
Declared input position

Original Source identity
```

The processor rejects a new event whose ordering
key regresses relative to the previously observed
key for the corresponding input and origin.

For example:

```text
Source A accepted observation:
    Timestamp 100

Later Source A observation:
    Timestamp 95
```

This produces an applicable source-local
timestamp/sequence conflict.

The current implementation does not arbitrarily
reorder regressions within one original Source.

---

## 29. Important Lateness Contract Limitation

The ordered processor supports bounded lateness
across the admitted input population.

However, it also enforces source-local ordering
progression.

These two mechanisms must be distinguished.

Consider:

```text
Configured lateness:
    100

Source A observation:
    Timestamp 1000

Later Source A observation:
    Timestamp 950
```

Timestamp 950 is numerically within the
configured lateness window.

Nevertheless, the source-local ordering check
can reject it because the original Source's
ordering key regressed.

### Consequence

The existing lateness setting is not a generic
permission to reorder every timestamp regression
within the same financial Source.

It primarily establishes the permitted global
event-time buffering and frontier contract.

### Recommended remaining work

Document this distinction explicitly.

Establish whether legitimate Source-local timestamp
regressions must be preserved causally or rejected.

Do not weaken native depth operation ordering
merely to produce a globally chronological output.

---

## 30. Emitted Frontier Protection

The ordered processor retains:

```rust
last_emitted: Option<MergeKey>
```

A newly admitted timed event is rejected if its
key violates the previously emitted frontier.

The processor also validates the actual selected
head before emission.

This matters because a retained publication may
reveal another head after its earlier records
have been consumed.

The implementation does not rely solely on
publication admission checks.

It also validates the actual emission progression.

---

## 31. Late Financial Events

The current processor rejects an event when
applicable:

- Its timestamp falls outside the input's
  configured lateness contract.
- Its ordering key violates source-local
  progression.
- Its ordering key falls at or behind the
  already emitted frontier.

The runtime does not currently implement:

- A separate late-event output stream.
- Automatic correction of previously emitted
  financial results.
- Retraction of previous financial output.
- Silent late-event dropping with continued
  complete-coverage claims.

Instead, the affected operation fails
conservatively.

This is an important financial policy.

Future research and analytical requirements may
justify explicitly supported alternative late-data
behavior.

Such behavior must not be introduced implicitly.

---

## 32. Retained-Work Stall

An ordered processor can have retained financial
work without an eligible output head.

The current implementation establishes a progress
deadline based on the retained publication's
admission time.

The default configured stall timeout is:

```text
5000 milliseconds
```

For example:

```text
Input A has pending trades.

Input B has not advanced its watermark.

The next eligible head cannot progress.
```

The processor retains the pending work until:

- The required frontier progresses.
- The operation is retired.
- Its retained-state limit is exceeded.
- Its applicable stall deadline expires.

The current timeout is not a native exchange
gap detector.

It represents computational inability to
progress under the selected processing contract.

---

## 33. Healthy Idle Processing

The existing implementation distinguishes idle
execution from stalled retained work.

An ordered processor with:

```text
No pending financial observations
```

does not automatically fail merely because
no new trade arrived during the configured
stall interval.

The stall deadline applies when retained work
exists but the ordering conditions do not
permit progress.

This is explicitly supported by existing
Derived hardening tests.

---

## 34. Finite Replay Completion

The processing runtime supports an explicit:

```rust
RouterPublication::ReplayComplete
```

control.

The processor tracks completion independently
for its declared inputs.

A completed finite input no longer needs to
advance its watermark.

For example:

```text
Input A:
    Complete

Input B:
    Still active
```

Input A's completion removes its ordinary
future-progress requirement.

After every input has explicitly completed
and the retained financial population has
been consumed, the processor can emit its
own completion control.

### Important distinction

Ordinary Live disconnection is not finite
replay completion.

A failed input must not be treated as an
ordinary successful end of financial history.

The finite completion mechanism is useful
for controlled verification and future
replay integration.

It does not independently establish complete
Historical Pipeline replay or Bootstrap.

---

## 35. Mixed Trade And Depth Merge

The existing Merge supports financial inputs
containing both:

```text
Trades

Depth operations
```

For example:

```text
Binance BTCUSDT trades ────┐
                          ├── Merge
Binance BTCUSDT depth ─────┘
```

The output retains the corresponding native
financial event kind.

A logical depth operation remains associated
with its complete snapshot or delta population.

The operation does not manufacture trade
records from depth observations.

Nor does it reinterpret executions as absolute
order-book updates.

This mixed financial representation is important
for future Spectra and microstructure analysis.

---

## 36. Depth Baseline Requirements

The existing processor tracks per-input and
per-origin depth sequence state.

For each applicable original depth Source,
the retained identity includes:

```text
Source acquisition generation

Book generation

Last accepted native sequence
```

A depth snapshot establishes the applicable
processor-local baseline.

A subsequent delta must correspond to the
same initialized book authority.

An invalidation causes financial processing
failure under the current operation contract.

The processor must not silently continue
applying deltas to an invalidated retained
book representation.

---

## 37. Confirmed Native Sequence Compatibility Issue

The existing Derived processor applies a
strict numerical depth sequence progression
check.

For a delta, the implementation rejects
a baseline satisfying:

```text
current sequence <= previous sequence
```

The Router also contains corresponding
strict Derived depth progression checks.

However, the Source depth integrity layer
supports applicable exchange-specific linked
sequence decreases.

Examples include configured native
maintenance transitions for certain
OKX and Bitget continuity policies.

### Potential execution sequence

```text
Source accepts a valid linked native
sequence decrease.

Source remains synchronized.

Derived processor receives the update.

Derived processor rejects numerical
sequence regression.
```

The Source and Derived financial contracts
are therefore not fully aligned.

### Required correction

Downstream financial processing must preserve
the authoritative Source continuity semantics.

Possible solutions include retaining an
independent monotonic accepted-operation
position while preserving the original
native sequence evidence.

Do not require every exchange-native
sequence identifier to be globally
monotonic when the verified native
contract permits valid resets.

The source-level mismatch is confirmed.

Its complete runtime consequences require
targeted executable verification.

---

## 38. Untimed Depth Baselines

The existing processor supports untimed
depth snapshots.

For example:

```text
Internal current-book handoff.

No original exchange timestamp exists
for the complete reconstructed book.
```

The ordering-key constructor returns:

```text
None
```

for an applicable untimed snapshot.

The processor treats this as a baseline
barrier rather than an ordinary timed
financial observation.

The heap orders this baseline barrier before
ordinary timed heads.

This allows financial initialization without
fabricating a new exchange timestamp.

---

## 39. Untimed Incremental Depth

An ordinary ordered depth delta requires
an applicable exchange event timestamp.

If that timestamp is unavailable, the
existing ordered processing path fails.

For example:

```text
Depth delta:
    Native sequence available.

Exchange event timestamp:
    Unavailable.
```

The processor cannot independently
establish where the observation belongs
in a globally event-time-ordered
financial output.

It does not substitute local processing
time and claim equivalent exchange
event-time ordering.

This conservative behavior should be
preserved unless another explicit
ordering policy is introduced.

---

## 40. Auxiliary Baseline Fan-Out Issue

As established in Document 09, the
internal current-book handoff uses the
ordinary Source publication mechanism.

The existing ordered processor rejects:

```text
Untimed baseline after ordered data
```

for an input and original Source that
already established timed ordering state.

Consequently:

```text
Existing ordered Merge is healthy.

Another internal consumer subscribes.

Source emits untimed CurrentBookHandoff.

Existing Merge receives auxiliary snapshot.

Existing Merge may reject the baseline.
```

The corresponding source-level conditions
exist in the inspected implementation.

### Required remaining work

Establish a compatible consumer-specific
initialization contract.

Do not allow initializing one new consumer
to invalidate unrelated existing ordered
financial processors.

This issue should be corrected across
Source, Router and processing integration,
rather than independently weakening each
component's local validation.

---

## 41. Overlapping Original Source Membership

The existing graph allows valid sharing
of upstream financial dependencies.

However, the current Merge preflight
does not independently reject every
overlapping original data population.

For example:

```text
Source A ────────────┐
                     ├── Merge B
Source A ── Merge C ─┘
```

The same original financial execution may
reach Merge B through distinct declared
input positions.

The original Source inventory is represented
as a set.

That set does not independently establish
unique event membership.

### Financial significance

An overlapping trade population could
inflate downstream:

- Trade counts.
- Traded volume.
- Turnover.
- Order-flow statistics.
- Financial analytical features.

Overlapping depth operations could also
produce incompatible repeated state
transitions.

### Recommended initial policy

Reject unintended overlapping original
data Source membership between one Merge's
immediate input branches.

Preserve valid shared Sources across
independent consumers.

The proposed policy remains an outstanding
architectural decision.

---

## 42. Convert Purpose

Convert evaluates financial observations
in a common target quote currency.

For example:

```text
ETHBTC trade:
    Price expressed in BTC.

Target quote:
    USDT.
```

Given an applicable BTCUSDT reference
price, the Convert operation can evaluate
the ETHBTC price in USDT.

The native financial observation remains
available.

The converted representation is added
as valuation metadata and corresponding
converted financial values.

---

## 43. Convert Is Valuation, Not Native Mutation

Consider:

```text
Native execution price:
    0.035 BTC

Converted valuation:
    2100 USDT
```

The implementation preserves the original
native execution price.

It does not replace the original trade's
financial identity with an invented
ETHUSDT execution.

For depth, preserving native identity
is particularly important.

```text
Native bid price:
    0.035 BTC

Converted value at time T1:
    2100 USDT

Converted value at time T2:
    2205 USDT
```

The native bid price remains the same
financial price-level identity.

A change in the currency reference must
not independently create a new native
order-book price key.

---

## 44. LiveConversion

The Live conversion implementation is:

```rust
LiveConversion
```

Relevant implementation:

```text
engine/src/live/stream/processing/conversion.rs
```

It retains applicable:

```text
Frozen ConversionPlan

Resolved reference instruments

ReferenceState

Reference runtime generations

Conversion settings

Reference integrity evidence
```

The implementation uses shared
financial conversion primitives.

The Live-specific layer adapts financial
Source definitions, Router events and
runtime generations to those primitives.

---

## 45. ConversionSettings

The existing request representation contains:

```rust
pub struct ConversionSettings {
    pub max_staleness_ns: u64,
    pub max_lateness_ns: u64,
    pub max_hops: usize,
}
```

The default values are:

```text
Maximum reference staleness:
    60 seconds

Maximum lateness:
    1 second

Maximum conversion hops:
    3
```

The current structural validator permits
a positive maximum hop count of at most
eight.

These settings describe financial
valuation and ordering policy.

They do not independently establish
available reference data.

---

## 46. Conversion Instrument Resolution

The Live conversion implementation resolves
its original financial instruments from
the validated StreamGraph.

For each applicable instrument, it
constructs:

```rust
ResolvedConversionInstrument
```

This contains applicable:

```text
Source identity

Registered Source key

Stream rank

Native instrument identity

Base currency

Quote currency
```

Contract classification is resolved
from the Source's native financial
instrument definition.

The conversion planner therefore uses
financial catalogue context rather than
parsing currency relationships solely
from arbitrary symbol names.

---

## 47. Principal Data Population

The Convert definition has exactly one
principal data input.

However, that input can represent a
Merge containing multiple original
financial Sources.

For example:

```text
Merge
├── BTCUSDT
├── ETHBTC
├── BTCUSDC
└── ETHUSDT
```

The Convert planner resolves the
original principal financial Sources
from that graph.

It can then determine a compatible
valuation path for each original
instrument.

One Convert operation can therefore
value a combined heterogeneous
financial population in one target
quote currency.

---

## 48. Conversion Reference Population

The current Live conversion planner
resolves its reference population from
explicitly declared reference inputs.

For example:

```text
Principal data:
    ETHBTC

Reference inputs:
    BTCUSDT
    BTCUSDC
```

The references must currently be
declared Source streams.

The inspected implementation requires
the reference channel to be:

```text
Trades
```

The reference price basis is the
applicable last trade.

A Derived stream is not currently
accepted as an ordinary reference-price
Source.

A depth Source cannot independently
be used as the conversion reference
basis through this implementation.

---

## 49. Current Reference Basis

The existing conversion reference
methodology is:

```text
Last trade
```

The implementation does not currently
support independently selectable Live
reference bases such as:

- Best bid.
- Best ask.
- Midprice.
- Microprice.
- Volume-weighted average price.
- Composite index.
- Mark price.
- External analytical valuation.

These are possible future valuation
contracts.

They are not part of the current
production Live Convert implementation.

The chosen reference basis should
remain explicit in future financial
provenance.

---

## 50. Shared ConversionGraph

The existing shared conversion graph
is implemented within:

```text
engine/src/shared/conversion/graph.rs
```

A reference instrument can establish
currency conversion relationships.

For example:

```text
BTCUSDT

Base:
    BTC

Quote:
    USDT
```

The corresponding graph can provide:

```text
BTC → USDT

USDT → BTC
```

The direction determines whether the
reference price is multiplied or
inverted during valuation.

The graph supports multi-hop currency
paths through the declared reference
population.

---

## 51. Identity Conversion

If an original data instrument already
uses the requested target quote asset,
the planner can establish identity
conversion.

For example:

```text
Native instrument:
    BTCUSDT

Target quote:
    USDT
```

The conversion rate is one.

No external reference edge is required
for that particular original instrument.

The implementation still constructs
the applicable converted valuation
representation.

The original native financial
quantities remain unchanged.

---

## 52. Direct Conversion

Consider:

```text
Native instrument:
    ETHBTC

Target quote:
    USDT

Reference:
    BTCUSDT
```

Assume:

```text
ETHBTC price:
    0.035 BTC

BTCUSDT reference:
    60000 USDT per BTC
```

The converted price is:

```text
0.035 × 60000 = 2100 USDT
```

The reference edge directly connects
the original quote currency BTC to
the requested target currency USDT.

The reference price must satisfy the
applicable financial causality and
freshness requirements.

---

## 53. Inverse Conversion

Consider a required currency conversion
from USDC to BTC using:

```text
BTCUSDC
```

The reference price describes USDC per BTC.

To convert USDC into BTC, the valuation
uses the inverse reference relationship.

Conceptually:

```text
USDC quantity
        ÷
BTCUSDC reference price
        =
BTC quantity
```

The shared conversion implementation
represents forward and inverse path
directions explicitly.

It does not need to create a fabricated
inverse market-data Source.

---

## 54. Multi-Hop Conversion

A conversion may require multiple
currency relationships.

For example:

```text
Original quote:
    USDC

Target:
    USDT
```

Declared references:

```text
BTCUSDC

BTCUSDT
```

A possible path is:

```text
USDC
  ↓ inverse BTCUSDC
BTC
  ↓ forward BTCUSDT
USDT
```

Conceptually:

```text
Conversion rate =
    BTCUSDT price
    /
    BTCUSDC price
```

The shared planner establishes the
possible currency relationship.

The runtime evaluator determines whether
the actual required reference observations
are currently available and eligible.

Every edge must satisfy the applicable
financial requirements.

---

## 55. Conversion Planning Bounds

The current Live planner uses:

```text
Maximum configured conversion hops

Maximum candidate paths

Maximum planning steps
```

The shared default path population
limit is:

```text
32 paths
```

The default Derived planning step
budget is:

```text
100000
```

The Live planner passes the configured
planning-step limit to the shared
bounded path-search implementation.

This protects conversion planning from
unbounded graph exploration.

A large available currency graph does
not automatically authorize an
unlimited path-search workload.

---

## 56. Frozen Conversion Plan

The existing LiveConversion resolves
its ConversionPlan during processor
construction.

The plan retains the applicable
original financial instruments and
candidate reference paths.

The runtime does not independently
replan its entire financial currency
graph for every incoming trade.

Conceptually:

```text
Processor startup:
    Resolve possible financial paths.

Runtime:
    Evaluate those paths using current
    eligible reference prices.
```

This is a useful separation between
financial planning and ongoing
valuation.

A changed declared reference population
requires the applicable runtime
definition and lifecycle transition.

---

## 57. Unresolved Conversion Paths

During planning, the implementation
rejects a plan containing unresolved
required original data streams.

For example:

```text
Data quote:
    EUR

Target quote:
    USDT

Declared references:
    BTCUSDT only
```

The declared reference population
does not establish a path from EUR
to USDT.

The Live conversion planner returns
an applicable missing-reference
error.

The processor does not automatically
search arbitrary available exchange
markets or invent a currency
relationship.

---

## 58. Reference Selection And Market Rankings

The current Live Convert path accepts
explicitly declared reference input
streams.

It does not independently invoke
the Historical market ranking and
automatic reference selection workflow.

The current production planner uses
the references supplied by its
Derived definition.

### Future architectural opportunity

MarketForge's reference-selection
policy could eventually establish:

```text
Default reference candidates based on
authoritative market rankings.

Explicit operator overrides.

Deterministic resolved reference population.
```

The selected reference population must
still become an explicit validated
runtime dependency.

Do not perform uncontrolled reference
selection inside the processor's
financial execution loop.

Automatic reference selection is not
established by the inspected Live
implementation.

---

## 59. Candidate Path Evaluation

For each applicable native observation,
the existing LiveConversion evaluates
its planned candidate paths.

Conceptually:

```text
Try candidate path 1.

If unavailable, try candidate path 2.

If unavailable, try candidate path 3.
```

A candidate can fail because of:

- Missing reference.
- Future reference.
- Stale reference.
- Reference identity mismatch.
- Arithmetic failure.

The implementation returns the first
applicable path whose evaluation and
financial conversion succeed.

If no path succeeds, the conversion
operation returns an error.

The current Live interface does not
expose all Historical path-selection
configuration alternatives.

---

## 60. Path Choice Is Not Best Market Execution

The conversion graph evaluates
financial reference-price relationships.

It does not independently calculate:

- Actual executable order size.
- Spread-adjusted transaction prices.
- Exchange fees.
- Slippage.
- Market impact.
- Available account balances.
- Cross-exchange transfer restrictions.

A successful reference conversion is
a financial valuation.

It is not proof that an actual
trading transaction can be executed
at that converted price.

This distinction is important for
subsequent algorithmic trading and
execution modeling.

---

## 61. ReferenceState

The shared reference implementation is:

```rust
ReferenceState
```

Relevant implementation:

```text
engine/src/shared/conversion/reference.rs
```

An applicable reference observation
contains:

```rust
ReferenceObservation {
    dataset_id,
    stream_id,
    key,
    price,
}
```

The observation associates the reference
price with its authoritative financial
stream and ordering key.

The Live conversion implementation
constructs ordinary ReferenceState
through:

```rust
ReferenceState::new()
```

The Historical implementation also
contains specialized regression-aware
reference state behavior.

The execution environments therefore
do not independently use identical
reference-history contracts in every
processing mode.

---

## 62. Reference Price Admission

When a reference input observation
becomes eligible for processing,
LiveConversion validates applicable:

- Declared reference Source.
- Original financial provenance.
- Trade event kind.
- Positive reference price.
- Compatible reference ordering.

It then updates the applicable
ReferenceState.

It also retains:

```text
Reference runtime generation

Applicable reference integrity evidence
```

The reference observation does not
become an ordinary principal data
output event.

Its purpose is to support valuation
of subsequent eligible financial
observations.

---

## 63. Convert Ordering Mode

The production Derived resolver
establishes ordered processing when
applicable:

```text
Merge requests EventTime ordering.

Or:

Reference inputs are present.
```

For Convert with declared reference
inputs, the implementation therefore
uses event-time processing.

This allows reference and data
observations to participate in a
common applicable ordering frontier.

For a Convert without references,
identity-only conversion can operate
without the same multi-input
watermark requirements.

### Qualification

A declared reference input becomes
part of the ordered processing
population even when a particular
data observation requires only
identity conversion.

This can introduce unnecessary
waiting if unused references are
included in the definition.

---

## 64. All Declared Inputs Affect Progress

The existing ordered processor checks
the watermarks of all declared
unfinished input positions.

This includes reference inputs.

Consider:

```text
Required valuation:

ETHBTC → USDT
using BTCUSDT.

Additional declared reference:
    BTCUSDC.
```

Even if the current successful
conversion path uses only BTCUSDT,
the BTCUSDC input can still constrain
the processor's global ordering
frontier.

### Potential consequence

A quiet or unused declared reference
can delay or stall valuation of
otherwise convertible observations.

This is an implementation characteristic
of the current shared ordering contract.

### Recommended investigation

Determine whether the desired financial
policy requires:

```text
All declared references to establish
ordering progress.

Or:

Only the references required for an
eligible valuation path.
```

Changing this behavior affects
causality, path selection and
deterministic reproducibility.

It should not be modified merely
as a performance optimization.

---

## 65. Reference Causality

The shared reference evaluator
receives:

```text
Reference stream identity

Target financial ordering key

Maximum reference staleness
```

The reference must be eligible
relative to the target financial
observation's ordering key.

A future reference price cannot
legitimately value an earlier
financial event under the current
causal evaluation contract.

For example:

```text
Trade timestamp:
    100

Reference timestamp:
    110
```

The reference observation is in
the future relative to the trade.

Using it would introduce future
financial information.

The evaluator rejects the
incompatible reference.

---

## 66. Equal-Timestamp Reference Eligibility

The current Live processing ordering
key includes the declared input rank.

Data inputs are assigned positions
before reference inputs.

For example:

```text
Principal data rank:
    0

Reference rank:
    1
```

Consider:

```text
Data observation:
    Timestamp 100
    Rank 0

Reference observation:
    Timestamp 100
    Rank 1
```

The reference sorts after the data
observation.

The existing Live conversion test
explicitly verifies exclusion of an
equal-time later-ranked reference.

Consequently, the applicable earlier
reference observation must be used
instead.

### Financial significance

Equal timestamp does not independently
establish that the reference was
available before the principal
financial observation.

The ordering contract must define
that relationship explicitly.

---

## 67. Reference Staleness

The conversion configuration contains:

```text
max_staleness_ns
```

The evaluator checks the age of
each required reference relative to
the target financial observation.

For example:

```text
Data observation:
    12:00:30

Reference observation:
    12:00:00

Maximum staleness:
    60 seconds
```

The reference is 30 seconds old.

It can satisfy the configured
staleness requirement.

If the reference is older than the
permitted age, the applicable path
fails evaluation.

The shared evaluator applies this
requirement to every required
conversion edge.

---

## 68. Multi-Hop Reference Freshness

Consider:

```text
USDC → BTC → USDT
```

The two reference observations have:

```text
BTCUSDC age:
    5 seconds

BTCUSDT age:
    90 seconds
```

With a maximum staleness of
60 seconds, the complete path is
not eligible.

A fresh first edge does not make
the stale second edge acceptable.

The existing verification suite
explicitly contains a scenario
requiring freshness of every
multi-hop edge.

---

## 69. Reference Freshness Versus Integrity

Reference timestamp freshness and
financial coverage are different
conditions.

A recently observed reference trade
can originate from a Source reporting:

```text
Historical coverage unverified.
```

The inspected LiveConversion retains
available reference integrity evidence
and attaches it to the resulting
valuation.

However, its direct reference update
and evaluation paths do not
independently reject every reference
whose integrity evidence reports
unverified coverage.

### Current behavior

The shared evaluator primarily
establishes reference identity,
causality, freshness and arithmetic
compatibility.

Runtime dependency authority is
validated elsewhere.

### Outstanding financial decision

Determine whether particular
conversion workloads may use:

- Fresh but historically unverified
  reference observations.
- References recovering from known
  financial discontinuities.
- References with unresolved integrity
  evidence.

The current valuation metadata
provides useful evidence.

It is not a complete configurable
reference-quality admission policy.

---

## 70. Shared ConversionDecimal

The existing financial valuation
representation is:

```rust
ConversionDecimal
```

Relevant implementation:

```text
engine/src/shared/conversion/decimal.rs
```

The configured representation uses:

```text
Precision:
    76 decimal digits

Scale:
    28 decimal places
```

This corresponds to the shared
Decimal256-compatible valuation
representation.

It is distinct from the original
Live canonical native price and
quantity representation based on
rust_decimal.

The conversion arithmetic therefore
does not need to reduce every
valuation to the native financial
Decimal representation.

---

## 71. Native Decimal Conversion

The Live implementation converts
native Decimal values into
ConversionDecimal using their
actual mantissa and scale.

Conceptually:

```text
Native mantissa
       /
10 raised to native scale
       ↓
ConversionDecimal
```

The implementation uses integer
ratio construction.

It does not independently convert
the financial price through a
binary floating-point value.

This is an important established
financial precision decision.

---

## 72. Conversion Rounding

The shared ConversionDecimal
implementation uses explicit
half-even rounding.

The rounding strategy is applied
when producing values within the
supported fixed decimal scale.

The existing arithmetic supports:

- Multiplication.
- Division.
- Inversion.
- Ratio multiplication.
- Checked representational bounds.

### Important distinction

Preserving an exact native
financial value does not mean
that every derived currency
conversion can be represented
without rounding.

The valuation representation
establishes an explicit
finite-precision arithmetic
contract.

---

## 73. Rational Multi-Hop Evaluation

The existing shared path evaluator
retains:

```text
Evaluated rate

Exact integer numerator

Exact integer denominator

Evaluated reference population
```

This permits the implementation to
combine conversion relationships
through integer ratios.

For example:

```text
Reference edge A:
    Multiply by price A.

Reference edge B:
    Divide by price B.
```

The resulting conversion can be
represented through an applicable
combined ratio.

The final financial values can
then be evaluated using that
ratio.

This avoids unnecessarily rounding
each intermediate conversion rate
before performing the next
financial operation.

---

## 74. Trade Valuation

The shared trade conversion
implementation resides within:

```text
engine/src/shared/conversion/trades.rs
```

Its output representation is:

```rust
ConvertedTradeValues
```

with:

```rust
pub struct ConvertedTradeValues {
    pub price_target: ConversionDecimal,
    pub quantity_quote_target: Option<ConversionDecimal>,
}
```

The current valuation calculates
the applicable:

```text
Target quote price

Target quote quantity
```

The native financial observation
still retains its original:

```text
Price

Base quantity

Quote quantity

Contract quantity
```

The conversion does not independently
invent an unavailable original quote
quantity.

---

## 75. Trade Valuation Example

Assume:

```text
Instrument:
    ETHBTC

Native price:
    0.035 BTC per ETH

Native base quantity:
    2 ETH

Native quote quantity:
    0.07 BTC
```

Applicable reference:

```text
BTCUSDT:
    60000 USDT per BTC
```

The resulting valuation is:

```text
Target price:
    2100 USDT per ETH

Target quote quantity:
    4200 USDT
```

The native base quantity remains
2 ETH.

The native trade price remains
0.035 BTC per ETH.

The original financial event
identity remains unchanged.

---

## 76. Depth Valuation

The shared depth conversion
implementation resides within:

```text
engine/src/shared/conversion/depth.rs
```

Each applicable native depth
level receives its own converted
financial representation.

For example:

```text
Native bid price:
    0.035 BTC

Native quote quantity:
    0.07 BTC
```

The corresponding converted
values can be:

```text
Target price:
    2100 USDT

Target quote quantity:
    4200 USDT
```

The native level identity
remains associated with:

```text
Original Source

Book side

Native price

Book generation
```

The converted price is not
substituted for the native
order-book map key.

---

## 77. Depth Deletion Across Reference Changes

Consider a native bid:

```text
Native price:
    0.035 BTC
```

At its initial publication:

```text
BTCUSDT reference:
    60000

Converted price:
    2100 USDT
```

Later, the same native level
is deleted while:

```text
BTCUSDT reference:
    63000

Converted price:
    2205 USDT
```

A consumer that identifies the
native price level by the
converted price would fail to
associate the deletion with
the original retained level.

The current architecture
preserves the native key.

The deletion continues to refer
to:

```text
0.035 BTC
```

The target-currency valuation
remains an auxiliary financial
representation.

The existing verification includes
a Source → Merge → Convert
scenario covering this behavior.

---

## 78. Atomic Depth Valuation

A logical depth observation may
contain many native level operations.

The conversion implementation
calculates the complete applicable
valuation population before
attaching the resulting valuation
to the Derived event.

If one native level cannot be
converted successfully, the
candidate path fails.

The implementation does not
publish a partially valued
depth operation while claiming
that the complete snapshot or
delta was converted.

This is an important existing
financial atomicity property.

---

## 79. Untimed Snapshot Conversion

An untimed depth snapshot can
establish a native baseline
barrier.

The conversion processor
preserves that operation without
fabricating a target-time
financial valuation.

Conceptually:

```text
Untimed current-book handoff
              ↓
Native baseline barrier
              ↓
No ordinary conversion valuation
```

This is different from a timed
financial observation that fails
because required references are
unavailable.

The baseline exists for
initialization.

It does not independently
establish a new market-data
valuation at an invented event
timestamp.

---

## 80. Snapshot Valuation Is Not Per-Level Historical Time

A reconstructed snapshot may
contain price levels originally
observed at different times.

For example:

```text
Level A entered at 10:00.

Level B entered at 10:03.

Snapshot reconstructed at 10:05.
```

The existing Convert operation
evaluates a timed logical depth
snapshot using the applicable
operation timestamp and reference
context.

It does not independently retain
the original historical creation
time of every resting price level.

The converted snapshot should
therefore be interpreted as
the valuation of the retained
financial state at the applicable
snapshot boundary.

It is not a reconstruction of
every level's historical
individual valuation.

---

## 81. No Continuous Revaluation Of Unchanged Depth

This is an important financial
representation boundary.

The current Convert operation
processes principal data
observations.

When a reference trade changes,
the reference state is updated.

However, the reference update
does not independently trigger
a new valuation publication for
every unchanged native depth
level.

Consider:

```text
ETHBTC book remains unchanged.

BTCUSDT reference price increases.
```

The economic USDT valuation of
the existing ETHBTC book changes.

The inspected Convert implementation
does not automatically emit a
complete repriced book merely
because the reference changed.

### Financial consequence

A downstream consumer must
distinguish:

```text
Event-time valuation of each
accepted native financial operation.

Continuously marked-to-market
valuation of the entire retained
financial state.
```

The current Convert primarily
provides the first.

A future consolidated book or
Spectra operation may require
the second.

That requirement must be designed
explicitly rather than assumed
to be part of current conversion.

---

## 82. Conversion Provenance

A successful valuation retains:

```text
Target quote currency

Selected currency path

Evaluated conversion rate

Reference observations

Reference prices

Reference ordering keys

Reference runtime generations

Available reference integrity evidence

Converted financial values
```

This provides meaningful
financial reproducibility
evidence.

A consumer can distinguish the
original native financial
observation from the reference
population used to value it.

### Remaining limitation

This provenance is currently
part of the volatile Live
publication representation.

It is not independently
persisted as a durable conversion
audit history.

The future recording architecture
must determine which valuation
evidence requires durable storage.

---

## 83. Conversion Reference Generations

The Live conversion implementation
retains the runtime generation
associated with each applicable
reference Source.

The valuation includes the
generations corresponding to
its evaluated references.

This complements the existing
Router dependency authority
contract.

A reference from an obsolete
runtime generation must not be
silently represented as current
valuation authority.

Runtime generations remain
process-local identities.

They are not durable Historical
dataset reference positions.

---

## 84. Conversion Failure Policy

The current Live conversion
implementation tries the
applicable planned candidate
paths.

If no candidate succeeds,
it returns an error.

Applicable reasons include:

```text
MissingReference

FutureReference

StaleReference

ReferenceIdentityMismatch

ArithmeticFailure
```

The Derived processor can then
terminate under its existing
financial processing failure
contract.

It does not independently
publish every failed valuation
as a successful converted
financial observation.

---

## 85. Unavailable Valuation Is Not Invalid Native Data

A native observation can be
financially valid while its
target-currency valuation is
unavailable.

For example:

```text
Valid ETHBTC trade received.

BTCUSDT reference is stale.
```

The original ETHBTC trade remains
a valid native financial
observation.

Its requested USDT valuation
cannot be established under
the configured freshness
contract.

The current Live processor can
treat this as a terminal
conversion failure.

### Outstanding policy

Determine whether future
financial workloads require
explicit alternatives such as:

```text
Fail closed.

Publish native observation with
unavailable valuation status.

Wait within a bounded reference
availability deadline.

Retire and reinitialize.
```

These behaviors have different
financial implications.

A missing valuation must not
become a fabricated zero
conversion price.

---

## 86. Reference Arrival And Waiting

The current Convert processor
uses the existing event-time
ordering frontier when references
are declared.

The frontier can delay a data
event until the required input
progress conditions are satisfied.

However, once the data event
becomes eligible and valuation
is attempted, a missing or
stale usable path can produce
a processing error.

The implementation does not
independently contain a complete
second per-event reference
recovery or historical reference
acquisition mechanism.

REST recovery belongs to the
appropriate Source layer.

Future longer historical reference
initialization belongs to the
appropriate Bootstrap contract.

---

## 87. Already Converted Inputs

The current LiveConversion
explicitly rejects an event
that already contains a
valuation.

The corresponding error is:

```text
already converted input is unsupported;
use native or Merge input
```

For example:

```text
Native ETHBTC

Convert to USDT

Convert again to EUR
```

The second Convert does not
automatically reinterpret the
previous converted value as
another native financial
observation.

This prevents ambiguous
double-conversion behavior.

However, the incompatibility
is currently detected in the
actual valuation path.

---

## 88. Confirmed Transitive Convert Preflight Gap

Consider:

```text
Source A
    ↓
Convert A
    ↓
Merge B
    ↓
Convert C
```

The graph can resolve the
original native Source population
through its `data_sources()`
interface.

The current conversion planning
path operates against that
original Source inventory.

Consequently, a graph containing
an already-valued upstream
operation may remain structurally
valid and pass original Source
planning.

When the actual valued event
reaches the second Convert,
the runtime rejects it.

### Required correction

Establish an operation-output
compatibility contract that
detects unsupported already-
converted input compositions
during preflight.

The validator must inspect
transitive operation semantics,
not only original Source
membership.

Do not silently accept a
definition that is known to
produce unsupported financial
representations during ordinary
execution.

---

## 89. Merge Of Valued Events

The existing DerivedEvent
construction preserves the
valuation of an upstream
Derived event.

Consequently, Merge can
combine financial events that
already contain valuation
metadata.

However, the current Merge
definition does not independently
require every input valuation
to use an identical target
quote currency.

For example:

```text
Input A:
    Valued in USDT.

Input B:
    Valued in EUR.
```

The Merge operation can
preserve those native
observations and their
respective valuations.

### Financial implication

Such an output must not be
automatically interpreted as
one uniform target-currency
financial dataset.

Downstream analytical operations
need explicit compatibility
requirements.

The intended Merge membership
and valuation contract should
be established before introducing
financial aggregations or
cross-market features.

---

## 90. Historical And Live Shared Infrastructure

The existing implementation
already shares important
financial primitives.

| Primitive | Historical | Live |
|---|---|---|
| MergeKey | Shared | Shared |
| ConversionGraph | Shared | Shared |
| Conversion path planner | Shared | Shared |
| ReferenceState | Shared with specialized modes | Shared ordinary mode |
| ConversionDecimal | Shared | Shared |
| Path evaluation | Shared | Shared |
| Trade valuation | Shared | Shared |
| Depth valuation | Shared | Shared |

This is a valuable architectural
foundation.

It reduces unnecessary
duplication of economic
arithmetic.

However, equivalent financial
primitives do not independently
establish equivalent financial
execution.

---

## 91. Historical Merge Execution

Historical Merge operates against
finite recorded financial
populations.

Relevant implementation includes:

```text
engine/src/historical/merge/core/kway_event.rs
engine/src/historical/merge/core/ordering.rs
```

It can use the existing shared
head-queue infrastructure.

The Historical engine additionally
supports applicable causal
execution over recorded source
populations.

It can inspect finite source
availability and explicit
completion.

Live Merge instead operates
against continuously arriving
asynchronous financial
observations.

It must establish eligible
progress using watermarks,
lateness and bounded retained
state.

---

## 92. Shared HeadQueue Is Not The Complete Live Merge

The existing shared HeadQueue
resides within:

```text
engine/src/shared/merge/kway.rs
```

It provides shared ordered
head-selection primitives.

Its source explicitly distinguishes
that responsibility from:

- Arrival-order policy.
- Watermark policy.
- Bounded lateness.
- Asynchronous source availability.

The Live processor uses its
own retained publication and
watermark machinery around
the shared ordering key.

Therefore, a shared MergeKey
does not mean that Historical
and Live run one identical
complete Merge algorithm.

This is an appropriate
execution distinction.

---

## 93. Historical Causal Ordering Versus Live Strict Ordering

Historical processing can retain
source-local causal ordering
even when some exchange
timestamps regress.

For example:

```text
Depth update sequence 100:
    Timestamp 1000

Depth update sequence 101:
    Timestamp 995
```

The native financial causal
relationship may require
sequence 100 to be applied
before sequence 101.

Sorting only by timestamp
would reverse the actual
financial operation order.

The Historical causal execution
machinery can preserve applicable
source-local relationships.

The inspected Live event-time
processor instead rejects
source-local ordering-key
regression.

### Consequence

Equivalent native financial
observations can be accepted
by Historical causal execution
while failing Live strict
event-time execution.

This is a significant
financial compatibility issue.

---

## 94. Required Causality Decision

MarketForge should explicitly
distinguish:

```text
Global event-time ordering

Source-local causal ordering

Native sequence continuity

Processor-local admission ordering
```

These properties do not always
agree.

A financially valid depth
transition may have an exchange
timestamp earlier than its
preceding native transition.

The desired architecture must
determine how such observations
participate in:

- Historical Merge.
- Live Merge.
- Convert.
- Recording.
- Bootstrap reconciliation.
- Future financial analytics.

### Recommended direction

Preserve authoritative native
financial causality.

Define how global event-time
ordering interacts with it.

Do not independently reorder
depth operations solely to
produce monotonically increasing
timestamps.

The exact shared financial
contract remains an architectural
decision.

---

## 95. Historical Reference Eligibility

The Historical conversion
implementation distinguishes
applicable internal and external
reference populations.

Relevant implementation includes:

```text
engine/src/historical/convert/reference/external.rs

engine/src/historical/convert/execution/combined/conversion.rs

engine/src/historical/convert/execution/combined/references.rs
```

The inspected external reference
cursor advances observations
strictly before the target
timestamp.

Internal causal reference state
can additionally use its
applicable complete ordering-key
relationship.

The Live conversion implementation
orders principal data and
reference inputs through the
existing processing input
positions.

These are related but not
identical reference eligibility
contracts.

---

## 96. Historical And Live Equal-Time Parity

Consider:

```text
Reference timestamp:
    100

Data timestamp:
    100
```

Whether the reference is
eligible depends on the actual
financial reference contract.

Possible rules include:

```text
Strictly earlier timestamp.

Strictly earlier full causal key.

Earlier native event sequence.

Earlier verified availability position.
```

The current Historical external
reference cursor uses strictly
earlier timestamp eligibility.

The existing Live data/reference
input ordering excludes an
equal-time later-ranked
reference.

The resulting behavior can agree
for common configurations.

However, the execution contracts
must be compared across:

- Internal references.
- External references.
- Multiple original Sources.
- Equal timestamps.
- Nested Merge.
- Causal timestamp regression.

Do not assume parity merely
because a simple direct
conversion example matches.

---

## 97. Historical And Live Unavailable Valuation

The Historical conversion
pipeline supports recorded
unavailable valuation outcomes.

This allows a valid native
financial observation to remain
part of a finite historical
population while its requested
valuation is unavailable.

The inspected Live Convert
implementation returns a
processing error when no
candidate path produces a
successful valuation.

### Difference

```text
Historical:
    Can preserve unavailable
    conversion outcome.

Live:
    Can terminate the affected
    conversion processor.
```

This is a significant
execution-policy difference.

### Required decision

Determine whether the desired
financial contract should
preserve equivalent native
observations with equivalent
valuation availability status.

Alternatively, explicitly
document why Live requires a
stricter terminal policy.

The appropriate choice depends
on future consumers and their
financial correctness needs.

---

## 98. Historical And Live Arithmetic Parity

Both environments reuse the
shared:

```text
ConversionDecimal

Conversion path evaluation

Trade valuation

Depth valuation
```

This provides a useful basis
for equivalent arithmetic
results.

However, the original canonical
financial inputs must also be
equivalent.

As identified in Document 04,
Historical and Live quantity
normalization currently have
different precision and
contract-denomination
implementation details.

Therefore:

```text
Identical conversion arithmetic

+

Different normalized native quantities

=

Potentially different converted output
```

Financial parity must be
verified from native observation
interpretation through final
valuation.

---

## 99. Processing Failure And Financial Recovery

Merge and Convert use the
existing processing lifecycle
and publication authority.

When a required Source loses
its applicable authority,
the Derived processor can fail.

For example:

```text
Depth Source invalidated.

Merge depends on the old book.

Convert depends on Merge.
```

The Router and ProcessingService
can revoke the applicable
processing chain.

This is financially conservative.

However, a recovered Source does
not automatically reinitialize
every previously failed Derived
operation.

The desired automatic dependent
recovery policy remains
outstanding.

---

## 100. Recovery Requirements For Merge

Merge generally retains ordering
state and pending financial
observations.

A replacement initialization
may require:

```text
New applicable dependency authority

New original depth baselines

New per-input ordering state

New eligible event-time frontier
```

The previous retained ordering
population must not be blindly
combined with unrelated
replacement-generation inputs.

For certain workloads, the
processor may be restartable
from a new current financial
boundary.

That does not independently
recover every financial event
missing during the interruption.

---

## 101. Recovery Requirements For Convert

Convert additionally retains
reference-price state.

A replacement initialization
must establish applicable:

```text
Current original data authority

Current reference Source authority

Compatible reference observations

Valid reference freshness

Current financial ordering state
```

The processor must not
automatically reuse stale or
obsolete reference-generation
state merely because it
previously produced a valid
conversion rate.

Future Bootstrap may provide
historical reference initialization.

The present Live conversion
runtime does not independently
establish that historical
initialization contract.

---

## 102. Financial Resource Limits

The existing Derived processing
defaults include:

```text
Maximum input fan-in:
    128

Retained financial events:
    4096

Accounted retained bytes:
    16 MiB

Startup timeout:
    5 seconds

Retained-work stall timeout:
    5 seconds

Retry delay:
    1 millisecond

Planning steps:
    100000
```

These operation-specific limits
coexist with:

- Managed input and output
  mailbox limits.
- Aggregate processing budget.
- Router resource limits.
- Dedicated worker capacity.

The financial operation does
not independently receive
unlimited retained reference
history or ordering state.

---

## 103. Retained Financial State Accounting

The current implementation
retains pending publication
WorkBatches and applicable
reference-input WorkBatches.

The retained financial state
reports:

```text
Retained publications

Retained financial events

Accounted retained bytes
```

The accounting includes
the complete retained original
publication population.

For example, consuming a
prefix of a publication does
not independently release the
remaining original allocation.

However, the existing accounting
does not constitute a complete
measurement of all auxiliary
conversion and ordering
allocations.

---

## 104. Conversion State Resource Considerations

Additional financial state
can include:

```text
Planned conversion paths

Currency graph relationships

Reference instrument definitions

Reference observations

Reference integrity evidence

Reference generation inventory

Integer-ratio arithmetic temporaries

Per-event valuation vectors
```

The current architecture
bounds several of the
underlying populations.

However, the future Resource
Manager should not assume
that the input/output mailbox
budget alone represents
complete Convert memory
consumption.

Representative profiling is
required.

---

## 105. Derived Metrics

The current Derived status
representation includes:

```text
Ordering mode

Per-input watermarks

Retained publications

Retained financial events

Retained bytes

Last reference timestamps

Reference ages

Watermark lag

Worker thread identity
```

These observations are useful
for evaluating financial
progress and runtime behavior.

For example:

```text
Large retained population

Low reference age

One stalled input watermark
```

can indicate that financial
processing is blocked by
ordering rather than by
reference freshness.

---

## 106. Late-Event Metric Classification

The production processor records
a late-event metric for an
applicable error containing:

```text
event-time emission frontier regressed
```

However, other ordering-related
failure paths use different
diagnostic strings, including:

```text
source-local timestamp/sequence conflict

late event violates emitted frontier
or lateness contract
```

The existing metric increment
path does not visibly classify
all these failures through one
structured late-event category.

### Recommended remaining work

Establish typed financial
processing failure reasons
where useful.

Ensure that operational metrics
distinguish:

- Source-local regression.
- Input lateness violation.
- Emission frontier regression.
- Missing timestamp.
- Watermark stall.
- Reference unavailability.

Do not rely exclusively on
matching diagnostic text to
establish complete financial
incident statistics.

---

## 107. Existing Merge Verification

The main Merge integration
tests reside within:

```text
engine/tests/live/integration/derived/merge.rs
```

Representative tests include:

```text
arrival_merge_uses_admission_order_without_waiting_for_idle_input

event_time_waits_for_all_frontiers_and_orders_ties_by_declared_rank

sequence_timestamp_conflict_fails_and_retains_unresolved_publication

stalled_frontier_fails_on_monotonic_deadline_and_keeps_work

reorder_count_limit_retains_whole_partially_traversable_publication

mixed_merge_preserves_atomic_depth_and_requires_all_baselines

ordered_depth_delta_without_exchange_time_fails_after_native_baseline

nested_arrival_input_cannot_violate_outer_event_time_lateness_contract

depth_only_event_time_merge_keeps_book_boundaries_and_declared_ties

later_record_in_derived_publication_cannot_cross_emitted_frontier
```

These provide substantial
existing financial ordering
verification.

They were not freshly executed
during this review.

---

## 108. Existing Convert Verification

The principal conversion
integration tests reside within:

```text
engine/tests/live/integration/derived/conversion.rs
```

Representative tests include:

```text
identity_conversion_preserves_native_quantities_and_exact_values

delayed_direct_reference_uses_asof_history_and_excludes_equal_time_later_rank

inverse_and_multihop_match_shared_plan_and_evaluation

unavailable_stale_future_and_invalid_reference_fail_with_owned_work

source_merge_convert_chain_preserves_depth_deletion_key_across_rate_change

exact_arithmetic_failure_publishes_no_partial_valuation

every_multihop_edge_must_be_fresh

reference_traffic_cannot_extend_older_data_wait_deadline

depth_arithmetic_failure_after_first_level_cannot_publish_partial_update
```

These cover important existing
conversion correctness
boundaries.

The remaining work should
extend this verification
rather than recreate the
financial conversion framework.

---

## 109. Existing Historical/Live Parity Verification

The repository contains:

```text
engine/tests/live/integration/derived/parity.rs
```

An important existing test is:

```text
finite_router_event_time_merge_matches_shared_head_queue_and_flushes_only_explicit_eof
```

This establishes a useful
controlled comparison between
finite Live Router processing
and shared ordered head
selection.

The test is particularly
valuable because it preserves
explicit finite completion.

However, controlled finite
parity does not independently
establish complete production
Historical/Live parity for:

- Every exchange sequence
  contract.
- Actual timestamp regressions.
- Native quantity precision.
- Every conversion reference
  policy.
- Continuous recovery.
- Repeated reconnects.
- Complete recorded
  financial populations.

Additional actual-data
verification is required.

---

## 110. Required Actual-Data Parity Verification

MarketForge should compare
Historical and Live financial
operations using equivalent
canonical input populations.

The verification should include:

```text
Spot trades

Linear derivative trades

Inverse derivative trades

Mixed trade and depth data

Multiple original Sources

Native timestamp ties

Native timestamp regression

Direct conversion

Inverse conversion

Multi-hop conversion

Unavailable reference prices

Stale reference prices

Depth deletions

Book invalidations

Replacement snapshots
```

The expected equivalence
contract must be established
before comparing numerical
outputs.

Different explicitly chosen
execution policies should be
reported as such.

Do not treat every difference
as corruption without examining
its financial semantics.

---

## 111. Suggested Parity Verification Workflow

A future controlled verification
workflow could use:

```text
Existing Historical canonical dataset
                  ↓
Preserve original financial identities
                  ↓
Historical Merge and Convert
                  ↓
Expected financial output

Same canonical financial population
                  ↓
Controlled finite Router replay
                  ↓
Live Merge and Convert
                  ↓
Observed financial output
```

The comparison should evaluate:

- Original Source membership.
- Trade identity.
- Native financial quantities.
- Logical depth event boundaries.
- Source-local causal order.
- Global ordering policy.
- Reference selection.
- Reference ordering evidence.
- Converted financial values.
- Unavailable valuation outcomes.

This is a proposed verification
workflow.

It has not been executed as
part of this inspection.

The existing finite Router replay
and Historical verification
infrastructure should be reused.

---

## 112. Relationship With Recording

Merge and Convert currently
publish volatile Derived
financial observations.

The recording design must
decide whether to persist:

```text
Original Source observations only.

Accepted Derived publications.

Both, with explicit provenance.
```

Recording original Sources can
allow later deterministic
recomputation of compatible
Derived operations.

However, exact reproduction
requires compatible:

- Financial ordering policies.
- Reference selection.
- Original native quantities.
- Recovery evidence.
- Precision configuration.
- Conversion settings.
- Operation versions.

If actual live valuations
must be preserved exactly,
their reference and execution
provenance may also require
durable storage.

This remains an outstanding
recording architecture decision.

---

## 113. Relationship With Bootstrap

Future Bootstrap initialization
will need to establish compatible
Historical and Live financial
input state.

For Merge, applicable concerns
include:

```text
Original Source membership

Causal ordering

Logical depth boundaries

Historical-to-live frontier
```

For Convert, applicable concerns
additionally include:

```text
Reference instruments

Historical reference prices

Reference freshness

Conversion path compatibility

Initial reference state
```

The existing Live algorithms
provide useful financial
primitives.

However, they do not currently
implement a general historical
state initialization or
catch-up contract.

Bootstrap must preserve the
same financial semantics
across its Historical and
Live preparation boundaries.

---

## 114. Relationship With Spectra

Spectra will depend on
financially meaningful and
consistent input observations.

For example:

```text
Native trade Sources ────┐
                         ├── Merge
Native depth Sources ────┘
                              │
                              ▼
                           Convert
                              │
                              ▼
                            Spectra
```

Incorrect upstream financial
semantics can propagate into
subsequent analytical features.

Examples include:

```text
Duplicate trade membership
    Artificial traded volume.

Incompatible depth ordering
    Incorrect liquidity state.

Future conversion reference
    Lookahead bias.

Stale conversion reference
    Incorrect cross-market valuation.

Missing depth baseline
    Invalid absorption statistics.
```

Completing the relevant Merge
and Convert financial contracts
is therefore important before
developing advanced analytical
operations.

---

## 115. Current Implementation Status

These classifications describe
inspected source implementation
rather than newly executed
verification.

| Capability | Current status |
|---|---|
| Typed Merge operation | Implemented |
| Typed Convert operation | Implemented |
| Source and Derived input composition | Implemented |
| Data/reference input roles | Implemented |
| Arrival-order Merge | Implemented |
| Event-time Merge | Implemented |
| Shared MergeKey | Implemented |
| Per-input watermarks | Implemented |
| Deterministic equal-time rank ordering | Implemented |
| Bounded lateness | Implemented with source-local restrictions |
| Global eligible emission frontier | Implemented |
| Ordered head-selection heap | Implemented |
| Retained publication cursors | Implemented |
| Retained-work stall timeout | Implemented |
| Idle-input watermark advancement | Missing |
| Finite input completion | Implemented |
| Mixed trade/depth Merge | Implemented |
| Native depth operation preservation | Implemented |
| Generic downstream native sequence compatibility | Incomplete |
| Consumer-specific baseline initialization compatibility | Requires correction |
| Overlapping original data-path rejection | Missing |
| Identity conversion | Implemented |
| Direct conversion | Implemented |
| Inverse conversion | Implemented |
| Multi-hop conversion | Implemented |
| Shared conversion graph | Implemented |
| Shared bounded path planning | Implemented |
| Frozen conversion plans | Implemented |
| Explicit reference Source dependencies | Implemented |
| Last-trade reference basis | Implemented |
| Alternative reference bases | Missing |
| Automatic Live reference selection | Not established |
| Reference causality | Implemented |
| Per-edge reference freshness | Implemented |
| Configurable reference-quality admission | Not established |
| Shared Decimal256 valuation arithmetic | Implemented |
| Rational multi-hop evaluation | Implemented |
| Canonical trade valuation | Implemented |
| Atomic depth valuation | Implemented |
| Native depth deletion identity preservation | Implemented |
| Continuous revaluation of unchanged book state | Not provided |
| Already-converted input rejection | Implemented at execution boundary |
| Complete transitive valuation preflight | Incomplete |
| Complete Historical/Live financial parity | Not established |
| Automatic Derived reinitialization | Incomplete |
| Durable Derived recording | Missing |
| General Bootstrap initialization | Deferred |

---

## 116. Principal Remaining Financial Issues

### 116.1 Overlapping financial membership

Different input branches can contain the
same original Source population.

Merge must not accidentally duplicate
financial observations.

### 116.2 Native depth sequence semantics

Strict downstream numerical sequence
progression is incompatible with some
Source-authorized maintenance transitions.

### 116.3 Untimed baseline fan-out

Auxiliary initialization snapshots can
conflict with already initialized
ordered processors.

### 116.4 Source-local timestamp regression

Historical causal execution and Live
strict event-time execution do not
establish identical acceptance behavior.

### 116.5 Idle input progress

Quiet data or reference inputs can
prevent the complete ordered financial
frontier from advancing.

### 116.6 Reference dependency scope

Unused reference inputs can constrain
the complete Convert watermark frontier.

### 116.7 Unsupported operation composition

Transitive already-converted inputs are
not fully rejected during preflight.

### 116.8 Unavailable valuation

Historical and Live currently use
different unavailable-valuation
execution policies.

### 116.9 Reference quality

Reference freshness and reference
financial integrity require explicitly
defined compatibility policies.

### 116.10 Continuous depth valuation

Event-time conversion of native depth
operations does not establish continuous
mark-to-market valuation of the complete
retained book.

---

## 117. Recommended Remaining Work

The existing Merge and Convert
architecture should be preserved.

### Priority 1 — Financial Membership

Establish operation-specific validation
of original Source overlap.

Protect downstream trade volume and
depth continuity.

### Priority 2 — Native Depth Compatibility

Preserve the authoritative Source's
native sequence semantics through
Derived processing and publication.

### Priority 3 — Initialization Delivery

Correct the auxiliary current-book
handoff incompatibility across Source,
Router and ordered processing.

### Priority 4 — Shared Causal Contract

Establish explicit Historical and Live
financial ordering semantics.

Preserve source-local financial
causality when required.

### Priority 5 — Conversion Compatibility

Reject unsupported transitive valued
input compositions before execution.

Establish compatible valuation
representation requirements for
downstream financial operations.

### Priority 6 — Reference Policy

Review applicable:

```text
Reference selection

Reference ordering

Equal-time eligibility

Reference freshness

Reference integrity

Unused reference dependencies
```

Do not silently introduce future
financial information.

### Priority 7 — Unavailable Valuation

Establish whether Live should retain
native observations with unavailable
valuations or fail under the existing
strict policy.

Align with Historical where financially
appropriate.

### Priority 8 — Idle Input Behavior

Determine whether production
event-time workloads require
additional verified progress or
explicit idle-input policies.

### Priority 9 — Actual-Data Parity

Execute representative Historical and
Live comparisons using equivalent
financial populations.

### Priority 10 — Operational Performance

Measure financial throughput and
resource usage before optimizing:

```text
Single-event Derived publication

Retained head selection

Reference path evaluation

Financial decimal arithmetic

Router admission overhead

Worker utilization
```

Preserve financial correctness before
introducing batching or other
throughput optimizations.

---

## 118. Inspection Limitations

This document is based on source
inspection of the specified
GitHub repository revision.

No fresh Rust compilation was
performed.

No Merge tests were executed.

No Convert tests were executed.

No actual Historical dataset was
replayed through Live processing.

No production financial throughput
measurements were obtained.

No overlapping Source scenario was
executed.

No complete sequence-maintenance
compatibility failure was reproduced.

The identified implementation
differences are grounded in the
inspected source paths.

Their actual operational consequences
require targeted executable
verification.

Recommendations concerning ordering,
reference quality, unavailable
valuation and continuous depth
revaluation remain architectural
decisions.

---

## 119. Architectural Conclusion

MarketForge already contains
substantial Merge and Convert
implementations.

The existing architecture provides:

```text
Native financial Sources
            ↓
Authoritative financial observations
            ↓
Generation-fenced Router custody
            ↓
Arrival-order or event-time Merge
            ↓
Shared currency path planning
            ↓
Causal reference-price evaluation
            ↓
Shared decimal financial arithmetic
            ↓
Native-preserving converted output
```

The principal remaining work is not
to recreate the financial algorithms.

It is to establish consistent
financial semantics across:

- Original Source membership.
- Native sequence continuity.
- Financial ordering.
- Reference eligibility.
- Valuation availability.
- Historical and Live execution.
- Recovery.
- Future durable recording.

Preserve the existing shared
conversion arithmetic.

Preserve original native financial
identity.

Preserve logical depth operation
boundaries.

Prevent accidental duplicate
financial membership.

Do not fabricate financial time
or reference availability.

Establish Historical/Live parity
against actual financial data.

Complete these foundations before
building dependent financial
analytics.
