# 05 — Trade Integrity and Recovery

## 1. Inspection Baseline

Repository:

```text
flowdrivenml/marketforge
```

Inspected revision:

```text
48017aa16e498f83dcd49047a84e4e5865a8d208
```

This document describes the existing Live trade integrity
and financial recovery implementation.

It examines:

- Native trade identity.
- Duplicate detection.
- Numerical trade ordering.
- Cross-sequence observations.
- Financial coverage.
- Source generation authority.
- Coverage holds.
- REST recovery.
- Historical pagination.
- Live trade buffering.
- Financial reconciliation.
- Publication authorization.
- Current implementation limitations.

The findings are based on source inspection.

No fresh compilation, test execution or public exchange
verification was performed.

---

## 2. Purpose

Trade integrity establishes whether normalized financial
executions can be accepted into the Live publication path.

Normalization establishes what a financial observation means.

Trade integrity determines whether that observation is
acceptable in the context of previously accepted observations.

```text
Native exchange trades
         ↓
Normalization
         ↓
Canonical trades
         ↓
Trade integrity
         ↓
Accepted financial publication
```

The trade integrity subsystem is responsible for applicable:

- Native trade identity validation.
- Duplicate recognition.
- Numerical identity observations.
- Cross-sequence observations.
- Financial coverage classification.
- Admission suspension.
- Recovery authorization.
- Generation-specific financial authority.

It does not independently acquire historical data or
manage exchange connectivity.

Those responsibilities belong to the corresponding
REST, WebSocket and recovery infrastructure.

---

## 3. Source Organization

The principal trade integrity implementation resides within:

```text
engine/src/live/integrity/trades/
├── binding.rs
├── compiler.rs
├── controller.rs
├── evaluator.rs
├── identity.rs
├── ingress.rs
└── mod.rs
```

The corresponding Source recovery implementation resides within:

```text
engine/src/live/stream/source/
├── trade_attempt.rs
├── trade_buffer.rs
├── trade_completion.rs
├── trade_pages.rs
├── trade_policy.rs
├── trade_publication.rs
├── trade_reconcile.rs
├── trade_recovery.rs
├── executor.rs
├── processor.rs
└── runner.rs
```

Shared integrity infrastructure resides within:

```text
engine/src/live/integrity/
├── facade/
├── incidents/
├── model.rs
├── tracker.rs
├── validation.rs
└── source_plan_compatibility.rs
```

Shared financial recovery execution resides within:

```text
engine/src/live/recovery/
```

Publication integration resides within:

```text
engine/src/live/stream/router/source.rs
engine/src/live/stream/router/integrity.rs
```

The architecture separates financial integrity decisions,
recovery execution, Source lifecycle and downstream
publication.

---

## 4. Architectural Overview

The ordinary trade execution path is:

```text
WebSocketManager
        │
        ▼
SourceStreamExecutor
        │
        ▼
SourceStreamRunner
        │
        ▼
Normalizer
        │
        ▼
StreamIntegrityHandle
        │
        ▼
BoundTradeIngress
        │
        ▼
LiveTradeController
        │
        ├── TradeIdentityTracker
        ├── TradeIntegrityEvaluator
        └── Coverage policy
        │
        ▼
Publication authorization
        │
        ▼
StreamRouter
```

When applicable financial discontinuities are detected,
the Source may enter a separate recovery workflow.

```text
Coverage discontinuity
          │
          ▼
Coverage hold
          │
          ├── Retain triggering trades
          ├── Buffer subsequent WebSocket trades
          └── Schedule REST recovery
                       │
                       ▼
                Historical pages
                       │
                       ▼
                  Reconciliation
                       │
                       ▼
               Integrity preflight
                       │
                       ▼
                Router publication
                       │
                       ▼
                Commit integrity state
                       │
                       ▼
                Resume trade admission
```

This recovery workflow already exists for the supported
Binance Spot policy.

---

## 5. Architectural Ownership

| Component | Responsibility |
|---|---|
| TradeIntegrityCompiler | Compile profile-specific integrity rules |
| TradeSourceBinding | Establish authoritative financial identity |
| TradeIdentityTracker | Bounded native identity history |
| TradeIntegrityEvaluator | Evaluate ordering and sequence observations |
| LiveTradeController | Authoritative trade admission decisions |
| BoundTradeIngress | Validate Source identity and acquisition epoch |
| SourceTradeRecoveryPolicy | Select supported recovery operations |
| SourceTradeLiveBuffer | Retain subsequent unaccepted trades |
| SourceTradePageCollector | Collect bounded REST history |
| SourceTradeNumericCandidate | Reconcile REST and WebSocket observations |
| RecoveryCoordinator | Schedule recovery jobs |
| SourceStreamRunner | Coordinate integrity and publication |
| StreamRouter | Accept and distribute financial publications |

The controller remains authoritative for accepted trade
identity and ordering state.

The recovery subsystem must not independently modify
that state.

---

## 6. Source Binding

Trade integrity is associated with a specific authoritative
financial Source.

The binding model is:

```rust
TradeSourceBinding
```

Relevant implementation:

```text
integrity/trades/binding.rs
```

The binding retains applicable:

- Stream identity.
- Exchange identity.
- Market category.
- Instrument identity.
- Native symbol.
- Acquisition epoch.

This establishes the financial context against which
normalized trade observations are validated.

For example:

```text
Source:
    Binance BTCUSDT spot trades

Incoming observation:
    Binance ETHUSDT spot trade
```

The incoming observation must not be accepted into the
BTCUSDT Source merely because both observations have
compatible canonical schemas.

Financial identity remains authoritative.

---

## 7. Trade Acquisition Epoch

The existing epoch representation is:

```rust
pub struct TradeSourceEpoch {
    pub stream_generation: u64,
    pub connection_generation: u64,
    pub subscription_generation: u64,
}
```

These generations identify different aspects of the
current financial acquisition authority.

Conceptually:

```text
Logical Source execution
          +
Physical connection generation
          +
Confirmed subscription generation
          =
Authorized trade acquisition epoch
```

The complete epoch participates in applicable trade
admission and recovery validation.

A recovery result associated with an obsolete connection
or subscription must not modify current financial state.

These generation values are not durable recording
identifiers.

Future PostgreSQL recording must establish its own
durable financial position contract.

---

## 8. Trade Integrity Policy Compilation

The integrity compiler is:

```rust
TradeIntegrityCompiler
```

Relevant implementation:

```text
integrity/trades/compiler.rs
```

It converts the applicable trade format configuration
into:

```rust
CompiledTradeIntegrityPlan
```

The plan contains:

```text
Native identity kind

Native sequence kind

Duplicate detection requirement

Numerical identity regression checks

Numerical identity discontinuity checks

Cross-sequence regression checks

Equal cross-sequence policy

Coverage action

Individual-trade compatibility
```

The compiler validates applicable combinations.

For example, opaque native string identities cannot
legitimately use numerical adjacency checks.

The integrity compiler rejects such incompatible
policy declarations.

---

## 9. Native Trade Identity Types

The current identity model contains:

```rust
pub enum TradeIdentityKind {
    Numeric,
    Opaque,
    MarketScoped,
    Aggregate,
}
```

### Numeric

A native trade identifier can be interpreted as an
unsigned numerical identity.

Applicable profile rules determine whether numerical
ordering or adjacency is meaningful.

### Opaque

A native trade identifier is treated as an opaque
string.

It can support duplicate detection.

It must not automatically support arithmetic gap
detection.

### MarketScoped

The native identity belongs to a particular market
identity domain.

Its actual numerical semantics remain dependent on
the configured exchange contract.

### Aggregate

The identity describes an exchange-aggregated trade
record rather than an individual execution.

The current individual-trade controller rejects
aggregate-trade execution plans.

---

## 10. Numerical Identity Versus Consecutive Identity

A numerical trade identifier is not necessarily a
consecutive identifier.

Consider:

```text
Trade ID 100
Trade ID 105
Trade ID 120
```

Several interpretations are possible:

- Some executions were omitted.
- Identifiers are allocated across other instruments.
- The exchange uses a nonconsecutive identity model.
- The selected feed exposes only part of a broader
  identity domain.

Numerical representation alone is insufficient to
establish missing executions.

MarketForge's configuration explicitly distinguishes
numerical regression detection from numerical
discontinuity detection.

This distinction must remain exchange-specific.

Do not enable consecutive-ID recovery simply because
an exchange represents its native trade IDs as
integers.

---

## 11. Cross-Sequence Metadata

The current trade sequence representation is:

```rust
pub enum TradeSequenceKind {
    None,
    CrossSequence,
}
```

Cross-sequence metadata can provide additional ordering
evidence.

For example, a sequence may associate multiple trades
with a broader exchange-native event population.

Consider:

```text
Trade A: cross-sequence 100
Trade B: cross-sequence 100
Trade C: cross-sequence 105
```

Equal values may be valid.

Numerical jumps may also be valid.

The integrity compiler explicitly rejects a requirement
that cross-sequence values must always be consecutive.

The applicable policy can detect:

- Cross-sequence regression.
- Unexpected equal sequence values.

It does not automatically interpret every cross-sequence
jump as an exact number of missing trades.

---

## 12. Coverage Actions

The existing coverage policy is:

```rust
pub enum TradeCoverageAction {
    RequestRecovery,
    ReportUnverifiedCoverage,
}
```

These represent two distinct admission policies.

### RequestRecovery

An applicable ordering observation suspends ordinary
trade admission.

The controller establishes a persistent coverage hold.

The surrounding Source runtime must coordinate the
necessary recovery operation.

### ReportUnverifiedCoverage

The controller may accept otherwise valid trades while
reporting applicable uncertainty about financial
coverage.

The observation does not automatically create a
recovery hold.

### Architectural significance

The selected policy depends on the actual evidence
available from the exchange.

A conservative integrity implementation must not
claim that every detected numerical discontinuity
represents an independently verified missing trade
population.

---

## 13. Current Exchange Integrity Policies

The following table describes the inspected trade
format configurations.

| Profile | Native identity | ID regression | ID gaps | Cross-sequence regression | Coverage action |
|---|---|---|---|---|---|
| Binance Spot | Numeric | Yes | Yes | No | Recovery |
| Binance Linear | Numeric | Yes | Yes | No | Recovery |
| Binance Inverse | Numeric | Yes | Yes | No | Recovery |
| Bybit Spot | Opaque | No | No | Yes | Report |
| Bybit Linear | Opaque | No | No | Yes | Report |
| Bybit Inverse | Opaque | No | No | Yes | Report |
| OKX Spot | Numeric | Yes | Yes | No | Recovery |
| OKX Linear | Numeric | Yes | No | No | Report |
| OKX Inverse | Numeric | Yes | No | No | Report |
| Bitget Spot | Opaque | No | No | No | Report |
| Bitget Linear | Opaque | No | No | No | Report |
| Bitget Inverse | Opaque | No | No | No | Report |
| Gate.io Spot | MarketScoped | Yes | No | No | Report |
| Gate.io Linear | Numeric | Yes | No | No | Report |
| Gate.io Inverse | Numeric | Yes | No | No | Report |

All fifteen inspected profiles enable native trade
duplicate detection.

The Bybit profiles permit equal cross-sequence values.

These are the configured integrity contracts.

They are not independently verified exchange guarantees.

---

## 14. Trade Identity Tracker

The bounded identity history is implemented through:

```rust
TradeIdentityTracker
```

Relevant implementation:

```text
integrity/trades/identity.rs
```

The tracker maintains:

```text
HashSet<String>
    Retained native trade identities

VecDeque<String>
    Identity admission order
```

The hash set supports identity membership checks.

The queue supports bounded eviction of older identities.

The tracker also maintains applicable counters for:

- Observed identities.
- Duplicate identities.
- Evicted identities.

The tracker belongs to one Source and one integrity
generation.

It is not a global trade registry.

---

## 15. Identity Resource Limits

The production Source initialization currently supplies:

```rust
TradeIdentityLimits {
    max_ids: 16384,
    max_id_bytes: 128,
    max_batch_records: 3000,
}
```

These values establish distinct limits.

| Resource | Current default |
|---|---:|
| Retained native trade IDs | 16384 |
| Maximum native ID length | 128 bytes |
| Maximum integrity batch population | 3000 records |

The normalizer has its own separate default maximum
trade-record count.

The integrity batch capacity also accommodates
reconciled recovery candidates.

These limits are not a complete Source memory budget.

---

## 16. Duplicate Detection

The existing identity tracker recognizes two outcomes.

```rust
pub enum TradeIdentityDecision {
    NewWithinWindow,
    DuplicateWithinWindow,
}
```

Consider:

```text
Previously accepted:
    100
    101
    102

New batch:
    102
    103
    104
```

The duplicate-filtered candidate contains:

```text
103
104
```

The repeated identity 102 is excluded.

The implementation also checks repeated identities
within the same incoming batch.

For example:

```text
Incoming batch:
    105
    105
    106

Candidate:
    105
    106
```

Duplicate classification occurs against the retained
identity history and identities already observed in
the current batch.

---

## 17. Duplicate Detection Window

The duplicate guarantee is intentionally limited.

```text
NewWithinWindow
```

does not mean that the trade has never appeared before.

Consider:

```text
Trade 100 is accepted.

Many subsequent trades arrive.

Trade 100 is evicted from retained identity history.

Trade 100 appears again.
```

The tracker may no longer recognize that identity.

Numerical ordering policies may still identify its
regression when applicable.

Opaque identity policies cannot necessarily establish
that earlier membership after eviction.

The implementation therefore distinguishes:

```text
Duplicate-free within retained identity history

Globally duplicate-free financial history
```

Only the former is established by the bounded tracker.

---

## 18. Identity History Truncation

When older identities are evicted, the tracker reports
that retained identity history has been truncated.

This evidence participates in the accepted trade
batch representation.

The controller can mark:

```text
identity_history_truncated = true

coverage_history_unverified = true
```

This is conservative.

A bounded tracker cannot independently prove global
historical uniqueness after earlier identities have
been removed.

However, identity-window truncation is not necessarily
a newly detected exchange data gap.

The future integrity reporting contract should preserve
the distinction between:

- Retained deduplication horizon.
- Observed ordering discontinuity.
- Confirmed missing financial observations.
- Unverified historical coverage.

These are different financial conditions.

---

## 19. Confirmed Limitation: Conflicting Ordinary Duplicates

The ordinary WebSocket duplicate detection path compares
native trade identities.

The retained tracker stores identity strings.

It does not retain the corresponding complete canonical
trade contents.

Consider:

```text
Previously accepted trade:

ID:    100
Price: 60000
Size:  1 BTC
```

A subsequent observation contains:

```text
ID:    100
Price: 61000
Size:  2 BTC
```

The current ordinary duplicate preview identifies the
repeated ID.

It does not independently compare its financial
contents with the previously accepted trade.

A conflicting observation can therefore be classified
as an ordinary duplicate.

The same issue applies to repeated identities inside
one incoming batch.

### Important distinction

The REST recovery reconciliation implementation already
compares relevant canonical contents for overlapping
identities.

The ordinary identity tracker does not provide that
same conflict-validation contract.

### Recommended remaining work

Retain a bounded financial identity fingerprint or
equivalent comparison evidence where required.

Distinguish:

```text
Identical duplicate

Conflicting observation with the same identity
```

Do not introduce an unbounded cache containing every
previous financial execution.

Preserve the existing bounded identity ownership model.

No actual exchange-side conflicting duplicate was
observed during this source inspection.

---

## 20. Trade Integrity Baseline

The existing ordering baseline is:

```rust
pub struct TradeIntegrityBaseline {
    pub numeric_trade_id: Option<u64>,
    pub cross_sequence: Option<u64>,
}
```

The baseline records applicable accepted ordering
high-water marks.

It does not necessarily contain a complete description
of the last accepted canonical trade.

It is also not a persistent historical checkpoint.

For example:

```text
Accepted numeric trade ID:
    1000

Accepted cross-sequence:
    50000
```

The evaluator uses the applicable previous baseline
when inspecting new candidate observations.

---

## 21. Trade Integrity Evaluator

The existing evaluator is:

```rust
TradeIntegrityEvaluator
```

Relevant implementation:

```text
integrity/trades/evaluator.rs
```

The evaluator receives:

```text
Compiled integrity policy

Accepted baseline

Duplicate-filtered candidate trades
```

It produces:

```rust
TradeIntegrityEvaluation
```

containing:

- Proposed next baseline.
- Detected integrity observations.
- Number of inspected records.

The evaluator does not independently mutate the
authoritative controller state.

This permits the controller to inspect a proposed
financial transition before committing it.

---

## 22. Numerical Trade-ID Regression

Assume the accepted baseline is:

```text
1000
```

A new nonduplicate trade has identity:

```text
995
```

If numerical regression detection is enabled, the
evaluator produces a regression observation.

The implementation does not lower its numerical
high-water mark to the regressing identity.

For example:

```text
Previous high-water mark:
    1000

Regressing observation:
    995

Retained proposed high-water mark:
    1000
```

This prevents subsequent comparisons from silently
using an older ordering baseline.

The configured coverage action determines whether
ordinary admission continues or recovery is required.

---

## 23. Numerical Trade-ID Discontinuity

Assume:

```text
Accepted trade ID:
    1000

Next candidate trade ID:
    1005
```

When numerical discontinuity detection is enabled,
the evaluator reports the corresponding observation.

The numerical interval contains:

```text
1001
1002
1003
1004
```

However, those identities can only be interpreted as
missing individual executions when the native exchange
contract establishes consecutive identity semantics.

The generic evaluator preserves the detected numerical
evidence.

The exchange-specific recovery policy remains responsible
for interpreting that evidence correctly.

---

## 24. Integrity Observations

The evaluator can produce observations including:

```text
NumericIdRegression

NumericIdDiscontinuity

CrossSequenceRegression

UnexpectedEqualCrossSequence
```

An observation retains applicable:

- Candidate record index.
- Previous numerical value.
- Current numerical value.
- Observation classification.

This is more useful than a generic Boolean indicating
that a trade stream experienced an error.

The actual observation can participate in diagnostics,
financial recovery decisions and downstream integrity
reporting.

---

## 25. LiveTradeController

The central trade admission authority is:

```rust
LiveTradeController
```

Relevant implementation:

```text
integrity/trades/controller.rs
```

The controller owns:

- Applicable compiled integrity plan.
- Source generation.
- Bounded identity tracker.
- Accepted ordering baseline.
- Optional coverage hold.
- Retained triggering trades.
- Historical generation continuity evidence.

The controller requires individual-trade semantics.

It also requires native identity duplicate detection.

Although the compiled configuration contains a
duplicate-detection flag, the current controller does
not support constructing an ordinary individual-trade
integrity owner with duplicate detection disabled.

---

## 26. Ordinary Trade Admission

The current ordinary admission sequence is:

```text
Validate current generation
             ↓
Check existing coverage hold
             ↓
Validate stream and source representation
             ↓
Validate complete trade identity population
             ↓
Preview duplicate classification
             ↓
Evaluate candidate ordering
             ↓
Apply configured coverage policy
             ↓
Attempt downstream publication
             ↓
Commit accepted identities
             ↓
Commit accepted baseline
```

The complete identity population is validated before
changing retained identity state.

An invalid identity rejects the corresponding batch.

The duplicate preview and subsequent identity commit
use the same authoritative identity owner.

This avoids partially advancing financial identity
state before a complete applicable admission decision
has been made.

---

## 27. Accepted Trade Batch

The accepted trade representation includes:

```rust
AcceptedTradeBatch
```

Its applicable fields include:

```text
source_generation

trades

received_records

duplicate_records

identity_history_truncated

coverage_history_unverified

observations

baseline
```

This allows the downstream publication path to
distinguish the accepted financial population from
the native received population.

For example:

```text
Received records:
    10

Duplicates:
    3

Accepted records:
    7
```

The controller does not independently claim that the
accepted records have been durably persisted.

---

## 28. Publication-Safe State Commit

The ordinary controller accepts a publication callback
through:

```rust
process_with(...)
```

The publication callback is invoked before authoritative
identity and baseline commitment.

Conceptually:

```text
Candidate financially validated
          ↓
Attempt publication
          ↓
Publication succeeds
          ↓
Commit identity and baseline
```

If the callback fails, the controller does not
intentionally advance its accepted baseline or
identity history.

### Why this matters

Consider:

```text
Trade 100 accepted by integrity.

Router publication fails.

Identity 100 is nevertheless committed.
```

A subsequent retry might then incorrectly discard
trade 100 as already accepted.

The existing callback-before-commit design addresses
this boundary.

### Qualification

Successful Router ingress is not equivalent to:

- Successful delivery to every consumer.
- Successful financial computation by every dependent.
- Durable PostgreSQL persistence.

The current state commit is associated with the
applicable internal publication acknowledgment.

---

## 29. Bound Trade Ingress

The Source-bound admission wrapper is:

```rust
BoundTradeIngress
```

Relevant implementation:

```text
integrity/trades/ingress.rs
```

It validates the current full acquisition epoch before
passing observations into the trade controller.

It also validates the normalized financial message
against the authoritative Source binding.

Its responsibilities include:

- Obsolete epoch rejection.
- Current Source identity validation.
- Persistent quarantine.
- Controller admission.
- Authorized generation transition.

The ingress layer does not independently create another
trade identity history.

It delegates accepted trade state to the existing
controller.

---

## 30. Quarantine

A current-generation message that violates authoritative
Source identity can cause quarantine.

For example:

```text
Expected instrument:
    BTCUSDT

Received canonical instrument:
    ETHUSDT
```

This is not merely an ordinary trade coverage gap.

It indicates a financial identity or routing problem.

The ingress can establish persistent quarantine.

Subsequent trade admission remains suspended until an
authorized lifecycle transition establishes the
replacement acquisition.

### Obsolete messages

An obsolete acquisition message is treated differently
from an invalid current-generation message.

An old connection must not be able to quarantine a valid
replacement Source merely by delivering a delayed event.

The full acquisition epoch is checked before the
current-generation identity validation path.

---

## 31. Coverage Hold

For profiles configured with:

```toml
gap_action = "request_recovery"
```

an applicable ordering observation can establish:

```rust
TradeCoverageHold
```

The hold retains applicable:

- Current integrity generation.
- Accepted baseline.
- Triggering received-record count.
- Detected ordering observations.

The controller separately retains the complete triggering
canonical trade batch.

### Example

```text
Accepted:

100
101
102

Incoming:

105
106
```

The controller detects a numerical discontinuity.

The incoming batch is not committed.

Instead:

```text
Accepted baseline:
    102

Retained triggering batch:
    105
    106

Ordinary trade admission:
    Suspended
```

The Source runtime must coordinate the corresponding
recovery workflow.

---

## 32. Entire Triggering Batch Retention

The current controller retains the entire triggering
batch when recovery is required.

Consider:

```text
Accepted baseline:
    100

Incoming batch:
    101
    102
    105
    106
```

Although the first two incoming trades appear locally
continuous, the complete batch has encountered a
coverage problem.

The controller does not independently commit the
initial valid prefix.

It retains the complete triggering batch.

This simplifies the recovery boundary:

```text
Last accepted baseline:
    100

Uncommitted triggering population:
    101, 102, 105, 106
```

The recovery implementation must reconcile the
uncommitted population against the accepted baseline.

---

## 33. Admission During Coverage Review

Once a coverage hold exists, subsequent ordinary
controller admission returns:

```text
CoverageReviewPending
```

The controller does not advance its accepted baseline.

It does not commit additional ordinary trade identities.

The surrounding Source runner recognizes this state
and uses a separate bounded buffer for subsequent
normalized WebSocket observations.

This prevents later observations from being discarded
merely because ordinary controller admission is
temporarily suspended.

---

## 34. Live Trade Recovery Buffer

The existing buffer is:

```rust
SourceTradeLiveBuffer
```

Relevant implementation:

```text
stream/source/trade_buffer.rs
```

The buffer retains normalized WebSocket trade batches
received while ordinary admission is held.

It belongs to the applicable Source acquisition epoch.

Production defaults include:

```rust
SourceTradeBufferLimits {
    max_batches: 1024,
    max_records: 8192,
    max_bytes: 16 * 1024 * 1024,
}
```

These are independent limits.

| Resource | Current default |
|---|---:|
| Buffered batches | 1024 |
| Buffered trade records | 8192 |
| Accounted buffered bytes | 16 MiB |

The buffer does not independently establish a second
accepted financial baseline.

Its contents remain unaccepted recovery inputs.

---

## 35. Recovery Buffer Exhaustion

Recovery can take longer than the available buffer
capacity permits.

For example:

```text
Trade gap detected
        ↓
REST recovery waits for exchange quota
        ↓
WebSocket observations continue arriving
        ↓
Recovery buffer fills
```

The current implementation enforces its configured
limits.

Buffer exhaustion is an explicit failure.

It must not silently discard required observations
while continuing to claim that the original gap can
still be reconciled completely.

### Financial significance

The current in-memory recovery approach is suitable
for bounded recovery workloads.

It is not a general-purpose mechanism for retaining
hours of continuous financial data.

Future Bootstrap segmentation and durable recording
will have separate responsibilities.

Do not merge those future mechanisms into this
short-duration recovery buffer unnecessarily.

---

## 36. Automatic Trade Recovery Policy

The current exchange-specific automatic recovery policy
is:

```rust
SourceTradeRecoveryPolicy
```

Relevant implementation:

```text
stream/source/trade_policy.rs
```

The policy constructor currently supports only:

```text
Exchange:
    Binance

Market:
    Spot

Channel:
    Trades
```

All other exchange-market combinations return an
unsupported-profile error.

The current policy performs historical numerical trade-ID
recovery.

It is not a universal trade recovery strategy.

---

## 37. Current Automatic Recovery Coverage

| Profile | Automatic trade recovery |
|---|---|
| Binance Spot | Implemented |
| Binance Linear | Not implemented |
| Binance Inverse | Not implemented |
| Bybit Spot | Not implemented |
| Bybit Linear | Not implemented |
| Bybit Inverse | Not implemented |
| OKX Spot | Not implemented |
| OKX Linear | Not implemented |
| OKX Inverse | Not implemented |
| Bitget Spot | Not implemented |
| Bitget Linear | Not implemented |
| Bitget Inverse | Not implemented |
| Gate.io Spot | Not implemented |
| Gate.io Linear | Not implemented |
| Gate.io Inverse | Not implemented |

This table describes automatic Source-level REST trade
recovery.

It does not describe the complete REST infrastructure.

As established in the preceding REST review, several
additional exchange profiles expose historical REST
page capabilities.

The current missing functionality concerns the
exchange-specific financial recovery integration.

---

## 38. Confirmed Issue: Unsupported Recovery Policies

The Source builder currently resolves its automatic
trade recovery policy using:

```rust
SourceTradeRecoveryPolicy::for_source(source).ok()
```

An unsupported policy therefore becomes:

```text
None
```

rather than necessarily producing a Source preparation
error.

The trade controller is still constructed from the
profile's integrity configuration.

Three important profiles contain:

```toml
gap_action = "request_recovery"
```

without an implemented automatic recovery policy:

```text
binance_linear

binance_inverse

okx_spot
```

The corresponding trade executor contains an early
return when no trade recovery policy exists.

Conceptually:

```text
Trade controller requests recovery
                 ↓
Coverage hold established
                 ↓
Executor has no recovery policy
                 ↓
No REST recovery scheduled
                 ↓
Ordinary admission remains suspended
```

Later WebSocket data can continue entering the
bounded recovery buffer.

### Consequence

These profiles can appear structurally valid during
normal Source preparation.

When an applicable discontinuity occurs, the
configured recovery behavior cannot actually be
completed by the installed automatic policy.

The resulting hold may persist until interruption,
buffer exhaustion or another lifecycle failure.

### Required correction

Every enabled Source must have a coherent combination
of:

```text
Integrity policy

Recovery policy

Available REST capability

Compatible REST normalization
```

If recovery is unsupported, the runtime must reject
the incompatible configuration or use an explicitly
authorized alternative coverage policy.

Do not silently convert unsupported recovery into
an indefinitely unresolved coverage hold.

---

## 39. Binance Spot Historical Recovery

The current Binance Spot recovery policy uses the
accepted numerical baseline to construct its initial
historical request.

For example:

```text
Accepted baseline:
    1000
```

The first required native trade identity is:

```text
1001
```

The policy constructs an applicable historical trade
page beginning at:

```text
baseline + 1
```

The current maximum requested page population is:

```text
1000 records
```

The policy uses the existing REST facade and supported
historical trade cursor representation.

It does not create an independent HTTP client.

---

## 40. Recovery Review

The current pending coverage review is represented
through:

```rust
SourceTradeRecoveryReview
```

Relevant implementation:

```text
stream/source/trade_recovery.rs
```

The review captures applicable:

- Source identity.
- Integrity generation.
- Accepted baseline.
- Triggering-record population.
- Detected ordering observations.

The recovery review must continue to correspond to
the actual current coverage hold.

A later lifecycle transition or changed accepted
baseline can make the earlier review obsolete.

The recovery implementation does not independently
replace the authoritative hold with a different
historical target.

---

## 41. Recovery Attempt Identity

The existing recovery attempt owner is:

```rust
SourceTradeAttempt
```

Relevant implementation:

```text
stream/source/trade_attempt.rs
```

The corresponding attempt context retains:

```text
Acquisition epoch

Recovery attempt identity

Original coverage review

Recovery operation

Original REST request
```

This information associates the eventual REST response
with the authorized recovery operation.

The Source does not accept an arbitrary historical REST
response simply because the returned trades belong to
the same instrument.

It must establish the corresponding request,
generation and recovery-review authority.

---

## 42. Recovery Scheduling

The Source uses the existing broader financial
recovery subsystem.

```text
SourceTradeAttempt
        ↓
StreamRecoveryHandle
        ↓
RecoveryCoordinator
        ↓
RecoveryScheduler
        ↓
RecoveryRestExecutor
        ↓
Shared REST infrastructure
```

The recovery scheduler establishes bounded execution
ownership.

The REST client establishes HTTP resource limits.

The rate-limit manager establishes exchange quota
admission.

The Source remains responsible for financial
reconciliation.

These responsibilities must not be conflated.

---

## 43. Historical Pagination

The existing historical trade page collector is:

```rust
SourceTradePageCollector
```

Relevant implementation:

```text
stream/source/trade_pages.rs
```

The collector requires a continuous numerical REST
population beginning immediately after the accepted
baseline.

Its target originates from the original triggering
trade batch.

For example:

```text
Accepted baseline:
    1000

Highest triggering trade ID:
    2500
```

The required REST bridge begins at:

```text
1001
```

and must reach:

```text
2500
```

The collector advances its next requested cursor
only after the complete received page has passed
validation.

---

## 44. Pagination Example

Consider the following recovery:

```text
Accepted baseline:
    1000

Triggering WebSocket trade:
    2500
```

The Source requests the first historical page.

```text
Page 1:
    1001–2000
```

The collector establishes that more history is
required.

```text
Next cursor:
    2001
```

The Source requests the next page.

```text
Page 2:
    2001–3000
```

The required original target has now been reached.

The collector retains the validated page population,
including compatible observations beyond the original
triggering target.

The resulting REST history can participate in
financial reconciliation with buffered WebSocket
observations.

The numerical ranges above are illustrative.

---

## 45. Historical Page Validation

The collector validates applicable:

- Correct Source identity.
- REST normalization provenance.
- Individual trade semantics.
- Nonempty page.
- Page count limits.
- Record count limits.
- Valid numerical trade IDs.
- Exact expected starting identity.
- Consecutive ordering within the page.
- Cursor progression.
- Numerical overflow.

For example:

```text
Expected next ID:
    2001

Received page:
    2001, 2002, 2004
```

The page is rejected.

The collector does not silently accept the valid prefix
and advance past the missing identity.

The complete page is validated before authoritative
collector state is modified.

---

## 46. Recovery Resource Limits

The current Source executor contains fixed recovery
bounds.

```text
MAX_TRADE_ATTEMPTS_PER_ACQUISITION = 3

MAX_TRADE_RECONCILIATION_RECORDS = 3000

MAX_TRADE_RECOVERY_PAGES = 3
```

The Binance Spot policy requests at most:

```text
1000 records per historical page
```

The resulting current implementation targets relatively
small numerical recovery populations.

### Important distinction

The attempt counter is incremented when scheduling
historical recovery operations, including subsequent
pagination requests.

It should not be interpreted as three independent
complete financial recovery retries, each permitting
another three pages.

The attempt budget belongs to the current acquisition.

The candidate limit also applies when combining
the REST and buffered WebSocket populations.

Consequently, a sufficiently large combined recovery
candidate may exceed its limit even if the separate
WebSocket buffer remains within its own capacity.

### Recommended verification

Exercise:

- Large numerical gaps.
- High-rate incoming WebSocket data.
- Multiple recovery episodes in one acquisition.
- Slow REST responses.
- Shared quota exhaustion.
- Candidate-size exhaustion.

The current bounds should be assessed against actual
financial workloads before establishing production
suitability.

---

## 47. Recovery Completion Validation

Before a historical page can be incorporated, the
Source validates the applicable completion.

Relevant implementation:

```text
stream/source/trade_completion.rs
stream/source/executor.rs
```

The current validation checks applicable:

- Current acquisition epoch.
- Recovery attempt ownership.
- Original coverage review.
- Requested operation.
- Original request identity.
- Response endpoint.
- Response profile.
- Current expected historical cursor.

The current normalization path explicitly validates
against:

```text
binance_spot
```

This is another confirmed exchange-specific limitation.

Extending automatic recovery to other exchanges requires
more than enabling their policy constructors.

The corresponding completion, pagination and
normalization contracts must also be supported.

---

## 48. Numeric Trade Reconciliation

The existing reconciliation implementation is:

```rust
SourceTradeNumericCandidate
```

Relevant implementation:

```text
stream/source/trade_reconcile.rs
```

It combines three financial populations.

```text
Historical REST trades

Original triggering WebSocket trades

Subsequent buffered WebSocket trades
```

The objective is to establish one coherent candidate
population immediately following the accepted baseline.

For example:

```text
Accepted baseline:
    100

REST:
    101, 102, 103, 104, 105

Triggering WebSocket:
    104, 105

Buffered WebSocket:
    106, 107

Candidate:
    101, 102, 103, 104, 105, 106, 107
```

The implementation orders the reconciled candidate
by native numerical trade identity.

It does not establish a generic timestamp-based
deduplication contract.

---

## 49. REST Bridge Requirement

The reconciliation implementation establishes a strict
REST bridge requirement.

REST history must independently include:

1. The first required identity after the accepted
   baseline.

2. Applicable overlap with the triggering trade batch.

3. Every numerical identity through the highest
   required triggering identity.

Buffered WebSocket records cannot independently fill
holes inside this required REST bridge.

For example:

```text
Accepted baseline:
    100

Required triggering identity:
    105

REST:
    101, 102, 104, 105

Buffered WebSocket:
    103
```

The merged numerical population appears complete.

However, the existing reconciliation contract rejects
the incomplete REST bridge.

This is an intentional conservative restriction of the
current recovery strategy.

It requires the REST population itself to establish
the applicable historical bridge.

The restriction should be evaluated when developing
additional recovery strategies.

It must not automatically be generalized to exchanges
with different historical evidence contracts.

---

## 50. Recovery Duplicate Reconciliation

Unlike ordinary duplicate detection, the recovery
candidate compares relevant canonical contents when
multiple observations share the same numerical
identity.

It compares applicable:

- Exchange.
- Instrument ID.
- Native symbol.
- Exchange event timestamp.
- Aggressor side.
- Price.
- Base quantity.
- Quote quantity.
- Contract quantity.
- Native sequence.

Identical compatible observations can be retained
as one logical execution.

Conflicting observations produce an explicit
reconciliation error.

### Example

```text
REST trade:

ID:
    105

Price:
    60000

Quantity:
    1 BTC
```

```text
WebSocket trade:

ID:
    105

Price:
    60000

Quantity:
    1 BTC
```

These can correspond to one compatible financial
execution.

If the relevant price or quantity differs, recovery
does not silently prefer one representation.

---

## 51. Reconciliation Identity Boundaries

The current reconciler treats observations at or below
the accepted numerical baseline as overlap rather than
new candidate trades.

Those observations are skipped when constructing the
new accepted candidate.

The implementation does not independently compare
every historical overlap against already published
canonical financial contents.

This is related to the fact that the ordinary retained
identity tracker stores IDs rather than complete
canonical observations.

Future recording and reconciliation requirements may
need stronger bounded comparison evidence at the
accepted-history boundary.

Do not assume that numeric baseline overlap alone
establishes historical economic equivalence.

---

## 52. Recovery Integrity Preflight

After numerical reconciliation, the candidate must
pass the authoritative integrity preflight.

The existing controller exposes:

```rust
preflight_numeric_recovery(...)
```

The Source runner exposes:

```rust
preflight_numeric_trade_recovery(...)
```

The preflight validates applicable:

- Current full acquisition epoch.
- Active coverage hold.
- Original accepted baseline.
- Supported numerical identity policy.
- Candidate identity validity.
- Candidate capacity.
- Consecutive ordering.
- Triggering trade correspondence.
- Existing retained identity conflicts.

The preflight produces:

```rust
TradeRecoveryPreflight
```

It does not independently:

- Commit new trade identities.
- Clear the coverage hold.
- Advance the accepted baseline.
- Publish recovered trades.

Preflight establishes that the candidate is eligible
for the subsequent authoritative completion path.

---

## 53. Recovery Publication

The Source publication interface includes:

```rust
SourceTradePublication
```

Its relevant variants include:

```text
Integrity

Recovery

RecoveryObserved
```

The current production recovery publication carries
the applicable Source integrity generation.

Recovered records are marked as recovered in the
Router publication contract.

The downstream interface can therefore distinguish
applicable recovery publications from ordinary
WebSocket admission.

However, this does not independently establish
complete per-record REST-versus-WebSocket origin
provenance after reconciliation.

The future durable recording contract should determine
which origin evidence must survive.

---

## 54. Recovery Completion and Commit

The controller's recovery completion follows:

```text
Validate current recovery preflight
                  ↓
Re-evaluate candidate ordering
                  ↓
Validate complete candidate identity population
                  ↓
Attempt downstream publication
                  ↓
Commit accepted identities
                  ↓
Commit accepted ordering baseline
                  ↓
Clear coverage hold
                  ↓
Release triggering and buffered recovery inputs
```

The publication callback occurs before authoritative
identity commitment.

If publication fails, the controller preserves the
coverage hold and accepted baseline.

Successful publication does not immediately imply
complete global financial history.

The controller explicitly retains unverified
historical coverage after numerical recovery.

---

## 55. Recovery Does Not Establish Global Completeness

The existing successful numeric recovery path sets
the resulting coverage history as unverified.

Conceptually:

```text
Numeric bridge:
    Successfully reconciled

Publication:
    Accepted

Ordinary admission:
    Resumed

Global financial coverage:
    Still unverified
```

This is a conservative and important distinction.

Numerical adjacency establishes an applicable
identity relationship.

It does not independently prove:

- The exchange exposed every execution.
- Earlier acquisition generations were complete.
- Every native financial representation was equivalent.
- Historical coverage outside the recovered interval
  is complete.

Future coverage reporting should distinguish
successfully reconciled intervals from unrelated
unverified history.

Do not remove this uncertainty merely to display
a globally successful recovery status.

---

## 56. Trade Readiness

The Source runtime evaluates readiness separately from
historical financial coverage.

The existing readiness representation includes:

```text
AwaitingData

Recovering

Degraded

Ready
```

For trade Sources, readiness requires applicable:

- Connected Source execution.
- No active quarantine.
- Admissible trade integrity state.
- At least one successfully published accepted
  trade batch.

An active coverage hold prevents ordinary admissible
trade readiness.

A quarantined Source is degraded.

### Important distinction

A Source can become:

```text
Ready
```

while still reporting:

```text
Historical coverage unverified
```

Readiness means that the required current execution
conditions have been established.

It does not mean that all preceding financial history
has been reconstructed.

---

## 57. Source Interruption

A WebSocket connection failure interrupts the current
financial acquisition.

The Source runner revokes its active acquisition epoch.

The runner enters its interrupted state.

The integrity facade reports:

```text
TradeCoverageInterrupted
```

The current retained live recovery buffer is discarded
when that acquisition is interrupted.

Outstanding recovery completions are fenced and must
not be accepted under a subsequent acquisition.

This preserves generation authority.

However, discarding obsolete recovery state does not
prove that the corresponding financial history has
been recovered.

---

## 58. Confirmed Limitation: Recovery Across Reconnects

This is one of the most important remaining financial
integrity gaps.

The existing trade controller resets the following
when establishing a newer generation:

```text
Retained trade identity history

Accepted numerical baseline

Accepted cross-sequence baseline

Existing coverage hold

Retained triggering trades
```

It marks continuity with the preceding generation as
unverified.

### Example

Before disconnection:

```text
Last accepted trade ID:
    1000
```

During the interruption, the exchange produces:

```text
1001–1050
```

After reconnection:

```text
First received trade ID:
    1051
```

The current replacement generation begins with a
fresh local numerical baseline.

It can therefore establish trade 1051 as its new
local starting point.

The previous accepted baseline is not automatically
used to initiate a numerical REST bridge.

### Consequence

The current automatic Binance Spot recovery workflow
can reconcile supported discontinuities observed
within an active acquisition.

It does not independently establish recovery across
a physical reconnect boundary.

This is particularly important because the current
WebSocket manager can recycle healthy physical
connections when subscription demand changes.

Those interruptions can introduce additional
unverified financial history.

---

## 59. Future Reconnect Recovery Requirement

The appropriate future design should distinguish:

```text
Revoked runtime authority

Last accepted financial position
```

Revoking an old connection generation is necessary.

Forgetting its last accepted financial baseline is
not necessarily required.

Conceptually:

```text
Old acquisition interrupted
            ↓
Revoke old generation authority
            ↓
Preserve eligible accepted financial baseline
            ↓
Establish replacement acquisition
            ↓
Buffer replacement WebSocket trades
            ↓
Recover missing history
            ↓
Reconcile against preserved financial position
            ↓
Establish replacement financial readiness
```

This is recommended future work.

It is not the current implementation.

The appropriate mechanism must depend on the actual
exchange-native identity and recovery contract.

Do not attempt numerical recovery across reconnects
for an exchange whose identifiers do not establish
meaningful numerical continuity.

---

## 60. Report-Only Coverage Behavior

Profiles configured with:

```toml
gap_action = "report_unverified_coverage"
```

can accept otherwise valid observations despite
applicable detected ordering uncertainty.

For example:

```text
Previous cross-sequence:
    500

Current cross-sequence:
    490
```

A profile may report the regression while allowing
ordinary trade admission.

This is different from a successful recovery.

### Current evidence consideration

The controller's accepted batch marks historical
coverage unverified when the current evaluation
contains observations.

Generation transitions and retained identity-history
truncation also contribute to that classification.

However, the ordinary report-only admission path
does not visibly update its persistent generation
discontinuity flag solely because a new report-only
ordering observation occurred.

A subsequent clean batch may therefore calculate a
different current coverage classification.

The Router also retains applicable integrity history.

The complete end-to-end behavior requires verification
to determine whether previously unresolved coverage
uncertainty remains visible in every relevant status
and consumer interface.

Do not equate the absence of a new observation with
resolution of an earlier observation.

---

## 61. Router Integrity Integration

The existing Source adapter is implemented within:

```text
stream/router/source.rs
```

Ordinary accepted trade batches pass their applicable
integrity metadata to the Router.

This includes:

- Source generation.
- Received-record count.
- Duplicate count.
- Identity-history truncation.
- Coverage-history uncertainty.
- Ordering observations.
- Accepted baseline.

The initial coverage-review notification can use the
integrity-only publication path.

It does not need to fabricate an accepted financial
trade merely to communicate a coverage problem.

The Router also retains bounded applicable integrity
evidence history.

### Recovery metadata limitation

The inspected `RecoveryObserved` adapter constructs
recovery integrity metadata using a default baseline
and conservative unverified coverage.

It does not pass through the complete post-recovery
accepted baseline produced by the controller.

This is understandable because publication precedes
the authoritative commit.

Nevertheless, the exact recovered interval and final
accepted baseline should be examined when completing
the downstream integrity evidence and recording
contracts.

---

## 62. Integrity Incident Infrastructure

The broader Live integrity subsystem also contains:

```text
integrity/incidents/lifecycle.rs

integrity/incidents/reporting.rs

integrity/tracker.rs
```

This infrastructure supports concepts including:

- Integrity episode identity.
- Confirmed financial incidents.
- Recovery failure observations.
- Episode opening and closure.
- Generation ownership.
- Unknown missing-event counts.
- Retained incident history.

The implementation distinguishes unverified coverage
from confirmed acquisition discontinuities.

For example:

```text
Connection interrupted

Number of missed trades:
    Unknown
```

must not become:

```text
Missing trades:
    0
```

The existence of the incident infrastructure does not
independently prove that every production trade failure
is integrated into every incident lifecycle mechanism.

The actual trade Source, Router and metrics integration
should be verified separately.

---

## 63. Relationship With Depth Integrity

Trade and depth integrity have different financial
requirements.

### Trades

The principal concerns are:

- Native execution identity.
- Duplicate observations.
- Missing executions.
- Ordering evidence.
- Reconciliation.
- Historical coverage.

### Depth

The principal concerns are:

- Authoritative book initialization.
- Snapshot and delta boundaries.
- Native sequence continuity.
- Atomic price-level updates.
- Book invalidation.
- Reconstruction.

A new valid depth snapshot can restore the current book
without reconstructing all missed intermediate changes.

A new valid trade observation does not replace all
previous missing executions.

The two financial recovery strategies must therefore
remain separate.

The next implementation review will examine the
depth-specific mechanisms.

---

## 64. Relationship With PostgreSQL Recording

The current accepted trade state exists primarily within
the Live runtime.

The bounded identity tracker is not durable financial
history.

The accepted numerical baseline is not a durable
recording position.

The future recording infrastructure must preserve
appropriate:

- Canonical accepted trade observations.
- Native trade identity.
- Original Source identity.
- Durable recording positions.
- Recovered-publication classification.
- Applicable coverage evidence.
- Acquisition transitions.
- Recording discontinuities.

For example:

```text
Exchange trade ID:
    1000

Source acquisition generation:
    3

Router publication position:
    900

Durable recording position:
    Separate recording identity
```

These identities must not be conflated.

Durable recording may later provide additional
reconciliation history.

It must not silently become a replacement for current
runtime financial integrity.

---

## 65. Relationship With Bootstrap

Future Bootstrap preparation will combine compatible
historical and recent recorded trade populations.

The existing trade integrity implementation provides
several reusable concepts:

- Native execution identity.
- Exchange-specific identity semantics.
- Duplicate recognition.
- Conflicting identity detection during recovery.
- Explicit coverage evidence.
- Generation-specific authority.

However, the existing bounded numerical recovery
implementation is designed for short-duration
Source recovery.

Bootstrap may need to reconcile much larger financial
history populations across different acquisition
representations.

Do not directly generalize:

```text
Binance Spot consecutive-ID recovery
```

into a universal Historical/Live trade reconciliation
algorithm.

The financial identity and coverage contracts must
remain specific to their actual source semantics.

---

## 66. Existing Trade Integrity Verification

The existing trade integrity integration tests include:

```text
engine/tests/live/integration/integrity/trade_lifecycle.rs

engine/tests/live/integration/integrity/facade/trades.rs
```

These tests cover applicable:

- Duplicate identities across batches.
- Mixed instrument rejection.
- Persistent quarantine.
- Obsolete acquisition rejection.
- Generation transitions.
- Unverified historical continuity.
- Source interruption.
- Admission suspension.
- Publication callback failure.
- Accepted baseline preservation.

Representative tests include:

```text
trade_ingress_deduplicates_across_batches

mixed_instrument_batch_quarantines_without_partial_commit

obsolete_trade_epoch_cannot_quarantine_current_stream

generation_change_clears_quarantine_but_marks_history_unverified

interruption_does_not_claim_trade_recovery

publication_failure_does_not_commit_trade_identity

publication_failure_does_not_advance_numeric_baseline
```

These provide substantial existing correctness coverage
at the integrity boundaries.

No fresh execution results were obtained during this
inspection.

---

## 67. Existing Trade Recovery Verification

The Source-level recovery tests reside within:

```text
engine/tests/live/integration/source/recovery.rs
```

Representative scenarios include:

```text
single_page_trade_recovery

multi_page_trade_recovery_with_live_overlap

incomplete_trade_page_is_rejected

empty_trade_response_is_rejected

malformed_trade_response_is_rejected

duplicate_trade_page_is_rejected

pagination_limit_rejects_incomplete_recovery

recovery_publication_failure_is_terminal

shutdown_cancels_pending_trade_recovery

reconnect_fences_pending_trade_recovery

bounded_live_trade_buffer_exhaustion_fails_closed

trade_http_timeout_releases_recovery_resources
```

These tests demonstrate that the repository already
contains substantial recovery integration machinery.

The remaining work should extend these existing
scenarios to additional supported financial recovery
contracts.

Do not create an unrelated recovery test framework.

---

## 68. Existing Shared Recovery Verification

The shared recovery infrastructure is tested within:

```text
engine/tests/live/integration/recovery/
├── completion.rs
├── coordinator.rs
├── coordinator_http.rs
├── executor.rs
├── executor_http.rs
├── facade.rs
├── model.rs
├── ownership.rs
├── registry.rs
├── scheduler.rs
└── shutdown.rs
```

These tests cover applicable:

- Recovery job registration.
- Recovery scheduling.
- Recovery request ownership.
- Completion validation.
- Actual HTTP execution.
- Cancellation.
- Generation retirement.
- Shutdown.
- Shared recovery resource limits.

The financial correctness of an exchange-specific
recovery policy remains a separate concern.

A successful recovery coordinator test does not
independently prove that the returned financial
history closes the actual Source coverage gap.

---

## 69. Confirmed Issues

### 69.1 Missing exchange recovery integration

Automatic REST trade recovery is implemented only
for Binance Spot.

The other configured profiles do not have complete
automatic Source recovery policies.

### 69.2 Incompatible recovery declarations

Binance Linear, Binance Inverse and OKX Spot
request automatic recovery through their integrity
configuration.

The inspected runtime does not install corresponding
automatic recovery policies.

### 69.3 Recovery across acquisition generations

The current generation transition resets retained
trade identities and accepted ordering baselines.

Previous acquisition gaps are not automatically
bridged after reconnection.

### 69.4 Ordinary duplicate conflicts

The normal duplicate tracker recognizes repeated
identities without independently comparing their
canonical financial contents.

### 69.5 Hardcoded exchange-specific completion path

The current trade recovery completion normalization
explicitly validates against Binance Spot.

### 69.6 Fixed recovery workload limits

The current recovery attempt, page and candidate
limits are fixed implementation values.

Their operational suitability has not been established
through this source inspection.

### 69.7 Recovery provenance

The reconciliation and publication contracts do not
independently preserve complete per-record origin
and recovered-interval evidence.

### 69.8 Coverage reporting consistency

The complete persistence of unresolved report-only
coverage observations through subsequent accepted
batches requires targeted verification.

---

## 70. Current Implementation Status

These classifications describe inspected source
implementation rather than newly executed
verification results.

| Capability | Status |
|---|---|
| Source-bound trade integrity | Implemented |
| Acquisition epoch fencing | Implemented |
| Trade integrity policy compiler | Implemented |
| Numerical native identity | Implemented |
| Opaque native identity | Implemented |
| Market-scoped identity representation | Implemented |
| Cross-sequence observations | Implemented |
| Bounded duplicate detection | Implemented |
| Within-batch duplicate detection | Implemented |
| Ordinary duplicate-content conflict detection | Missing |
| Numerical ordering evaluation | Implemented |
| Numerical discontinuity detection | Implemented |
| Configurable coverage action | Implemented |
| Persistent coverage hold | Implemented |
| Triggering-batch retention | Implemented |
| Bounded subsequent trade buffering | Implemented |
| Recovery request ownership | Implemented |
| Recovery cancellation | Implemented |
| Historical trade pagination | Implemented for current numeric strategy |
| Historical page continuity checks | Implemented |
| REST/WebSocket reconciliation | Implemented for current numeric strategy |
| Recovery overlap conflict detection | Implemented |
| Authoritative integrity preflight | Implemented |
| Publication-before-commit recovery | Implemented |
| Binance Spot automatic trade recovery | Implemented with restrictions |
| Other exchange automatic trade recovery | Missing |
| Cross-reconnect financial recovery | Missing |
| Aggregate trade integrity execution | Unsupported |
| Durable accepted trade identity history | Missing |
| Complete recording integration | Missing |
| End-to-end coverage reporting | Requires further verification |

---

## 71. Recommended Remaining Work

The existing trade integrity and recovery architecture
should be preserved.

The principal remaining work is targeted completion.

### Priority 1 — Recovery policy compatibility

Ensure that no enabled Source can request automatic
recovery without an executable compatible policy.

Establish explicit validation during Source preparation.

### Priority 2 — Cross-reconnect recovery

Preserve the appropriate accepted financial baseline
across acquisition interruptions.

Keep obsolete runtime authority fenced.

Develop exchange-specific recovery across eligible
acquisition boundaries.

### Priority 3 — Additional exchange recovery

Investigate actual supported REST and WebSocket
identity semantics for each remaining profile.

Extend the existing recovery infrastructure where
the applicable evidence contract permits it.

For exchanges without provable complete history,
provide explicit best-effort or unverified coverage
behavior rather than invented completeness guarantees.

### Priority 4 — Conflicting duplicate identities

Extend bounded identity tracking with appropriate
financial-content comparison evidence.

Reuse the existing reconciliation comparison rules
where economically compatible.

### Priority 5 — Coverage evidence

Establish consistent reporting for:

```text
Observed discontinuity

Confirmed missing history

Successfully reconciled interval

Unverified interval

Identity-history truncation
```

Preserve earlier unresolved financial limitations.

### Priority 6 — Recovery resources

Measure realistic gap recovery sizes and incoming
trade rates.

Review fixed page, attempt, buffer and candidate
limits.

Introduce additional operator configuration only
where operational requirements justify it.

### Priority 7 — Recording preparation

Establish sufficient recovery and coverage provenance
for future durable recording.

Do not implement a competing recording identity
authority within trade integrity.

### Priority 8 — Production verification

Reuse existing deterministic recovery tests.

Extend verification through actual production Source
construction and supported public exchange workloads.

---

## 72. Inspection Limitations

This document is based on the specified GitHub
repository revision.

No fresh Rust compilation was performed.

No deterministic trade integrity tests were executed.

No public exchange recovery requests were executed.

No actual exchange-native numbering contract was
independently verified during this inspection.

No production trade loss or conflict rate was measured.

No production recovery performance measurements were
performed.

The identified unsupported recovery-policy wiring,
generation baseline reset and ordinary duplicate
comparison limitations are grounded in inspected
implementation paths.

Their operational consequences require targeted
executable verification.

---

## 73. Architectural Conclusion

MarketForge already contains a substantial trade
integrity and recovery subsystem.

The current architecture supports:

```text
Source-bound financial identity
             ↓
Bounded duplicate detection
             ↓
Ordering evidence evaluation
             ↓
Coverage policy
             ↓
Ordinary admission or recovery hold
             ↓
Bounded historical acquisition
             ↓
Financial reconciliation
             ↓
Publication-safe integrity commitment
```

The principal missing functionality is not a new
trade recovery architecture.

It is completion of the existing architecture across
the supported financial sources and acquisition
boundaries.

Preserve the established financial authorities.

Complete exchange-specific recovery policies.

Preserve accepted financial positions across eligible
connection interruptions.

Distinguish conflicting identities from ordinary
duplicates.

Report financial coverage limitations truthfully.

Do not confuse local trade readiness with complete
historical financial continuity.
