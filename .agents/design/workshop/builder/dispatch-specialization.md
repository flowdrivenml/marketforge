# Connection-Specific Dispatch Specialization

## Objective

Generate minimal message classification, decoding and consumer invocation logic for each resolved connection.

Avoid universal runtime routers and unnecessary dispatch overhead.

## Specialization

Builder knows the selected subscriptions, feed variants, decoders and consumers before compilation.

### Dedicated Connection

Generate direct invocation when only one financial feed requires processing.

```rust
fn process(payload: &[u8]) -> Result<(), Error> {
    trades.process(payload)
}
```

Eliminate unnecessary feed-selection branches while preserving required message identity and control-message validation.

### Multiplexed Connection

Generate dispatch containing only the selected subscriptions.

```rust
fn process(payload: &[u8]) -> Result<(), Error> {
    match classify(payload)? {
        Trade => trades.process(payload),
        Depth => depth.process(payload),
        _ => Err(Error::UnexpectedMessage),
    }
}
```

Classification and decoding should share parsing state wherever possible.

## Dispatch Mechanisms

| Configuration | Candidate mechanism |
|---|---|
| Single subscription | Direct invocation. |
| Few subscriptions | Specialized conditional dispatch. |
| Binary message templates | Integer-based dispatch. |
| Multiple instruments | Specialized symbol or subscription-ID dispatch. |
| Large subscription sets | Generated lookup structures. |

Select mechanisms according to actual subscription composition, protocol requirements and measured performance.

Do not assume dispatch cost increases linearly with branch count.

## Constraints

- Generate only required dispatch branches.
- Avoid repeated payload parsing.
- Avoid mandatory standalone routing components, tasks and queues.
- Exclude runtime component registry lookups.
- Preserve subscription identity and protocol validation.
- Preserve ordering and financial semantics.
- Support dedicated, multiplexed and hybrid connection allocation.

## 1. Trade diagnostics

**Default allocation.** The [trade planner](../../../../workshop/builder/plan.py)
selects one or two subscriptions for a single connection. The [generator](../../../../workshop/builder/generate.py)
emits one call to [C04](../../../../engine/src/live/live_trades.rs).
After both subscriptions confirm, either can consume the entire connection's
frame allowance. If the limit arrives with a reply still pending, C04
reports an incomplete session.

**Implemented for loopback.** A caller who needs independent allowances can
select [`allocation="dedicated"`](../../../../workshop/builder/README.md#choose-the-trade-connections)
for two distinct Bitget spot `publicTrade` symbols (Builder feed
`bitget`). Both use the same encoding, either JSON or SBE schema 1
version 5. They share price and quantity decoder types. Each instrument
retains its own revision, field domains, scales and native base quantity.
Unsupported requests fail during [resolution](DESIGN.md#621-resolving-a-fixed-subscription-set).

### 1.1 Dispatch and identity

| Allocation for logical indices 0 and 1 | C04 sessions | Callback identity |
|---|---|---|
| One shared connection | One plan of size two | Local indices 0 and 1 identify logical subscriptions 0 and 1. |
| Two dedicated connections | Two plans of size one | Both emit local index 0. The first configured connection maps it to logical 0, the second to logical 1. |

Generate the mapping at construction. Preserve the acquisition generation,
which can be zero on both sockets. Neither acceptance order, connection
arrival order nor generation alone identifies a subscription. Attribute
indexed errors to their owning connection as well. Preserve frame and row
order per socket. Interleaving at the diagnostic writer carries no financial
ordering guarantee across sockets.

The SBE header retains the binding index within its own plan. The
[paired comparison](../../../../engine/src/live/tests/combined/dedicated.rs)
checks this index separately when comparing the second subscription
with its counterpart on a shared connection.

Each owner validates only its own traffic. A reply or payload for the
other symbol cannot confirm a binding or be forwarded to the other owner.
Keep the [subscription contract](../../live/networking/subscription-protocol.md#61-evidence-of-acceptance),
request boundaries, [heartbeat](../../live/networking/heartbeat.md#4-implementation-constraints)
and transport controls local. Use the existing [typed projection](../../../../workshop/components/parsing/trades/src/normalize.rs)
for JSON and the plan's binary selection for SBE. Keep borrowed frames
inside the synchronous callback. A malformed later row rejects the frame.

### 1.2 Lifetime of the diagnostic pair

Use the existing command arguments. The dedicated pair accepts one literal
loopback socket address with a nonzero port. Both connections use that
listener. Reject missing or invalid arguments, including `catalog`, before
connecting. Validate at the executable boundary even for direct invocation.
The original one-connection entry point also accepts `catalog`.
Every trade executable validates a supplied socket address as literal
loopback with a nonzero port and no IPv6 scope suffix before connecting.

The generator drives both C04 futures with `tokio::try_join!` on one
current-thread runtime and watches the writer in the outer select. Each
can deliver after its own confirmation. Apply the acknowledgment timeout
and optional positive frame limit independently. The limit counts complete
successful callbacks on that socket. Early data and controls consume no
allowance. A confirmed peer can close below the limit. The limit promises
neither a minimum sample nor an elapsed-time bound.

| Observation | Action for this diagnostic |
|---|---|
| One C04 session succeeds | Retain its report and continue polling the other. Only two successes permit a summary, with frames, rows, early rows and processing time attributable to each logical subscription. |
| A session fails | Report the failing logical subscription and C04 cause. Cancel unfinished sibling work promptly, including a stalled read or handshake. Release both sockets. Never claim pair success or retry on a shared connection. |
| Shared output fails or refuses a frame | Stop the pair. Preserve the existing writer error and backpressure rules. Already emitted frames remain observable. |

Both callbacks share the [existing diagnostic writer](../../../../workshop/builder/diagnostics.rs).
Use one four-frame queue for the pair. Watch writer exit during acquisition,
release callback sender copies before draining and retain the one-second
drain bound. A drain timeout must preserve an earlier consumer
refusal. A failed drain precludes successful exit. Diagnostics can lose
accepted output on failure. This failure policy belongs to one diagnostic
invocation and establishes no recovery or persistence contract for Live.

### 1.3 Hybrid trade diagnostics

**Implemented for experimental loopback diagnostics.** For the
[three-symbol selection](DESIGN.md#622-one-isolated-subscription-in-a-set-of-three),
the [generator](../../../../workshop/builder/generate.py) emits one
`run::<Bitget, _, _, 2>` and one `run::<Bitget, _, _, 1>` call to
[C04](../../../../engine/src/live/live_trades.rs). The two-connection peer,
runtime, cancellation and writer rules in §1.2 apply. Both calls take
the same positive acknowledgment timeout and optional frame limit.
Each connection owns its protocol state and
counts its own successful callbacks. Keep the two-binding request intact.
Use its existing JSON projection or SBE classifier and the matching
settings in local order.

For logical symbols A, B and C with B isolated, the shared request carries
A then C. C may confirm and deliver while A is pending. A frame for A
during that interval contributes only to the shared early-row count.
The [subscription plan](../../../../workshop/components/connectivity/subscription/src/control.rs)
applies a Bitget reply to the matching argument. A reply for B on the
shared socket fails correlation there and leaves B unconfirmed if still
pending. The failure cancels unfinished work. Activity on either socket cannot
extend a pending [acknowledgment deadline](../../../../engine/src/live/session.rs).

Translate indices at the diagnostic boundary using the generated mapping.
Keep generation and the native payload intact. In this example C's SBE
header carries local index 1 and its diagnostic carries logical index 2.
Preserve the entire callback sequence on each connection, including the
relative order of A and C. Comparing separate per-symbol lists would miss
a reversal on their shared socket. Interleaving with B remains unconstrained.

### 1.4 Hybrid completion and failures

The shared allowance covers the sum of A and C callbacks.
Once both have confirmed, A alone can exhaust it. B can still consume
its own allowance. If C is pending when A reaches the limit, C04 has
already delivered A's final complete frame before returning `Incomplete`.
Preserve that frame on a successful drain. Cancel outstanding work and
omit success summaries on any session failure.

Use the information each C04 result actually carries.

| Result | Diagnostic scope |
|---|---|
| Both sessions succeed | Print two summaries in owner order after the frames. Identify each owner and its ordered logical members. Keep frames, rows, early rows and processing time at connection scope, including a confirmed Close below the limit. |
| `Rejected(i)` or `Expired(i)` | Retain the C04 cause and local index. Report the owner and corresponding logical position. |
| `Incomplete`, correlation, decode, transport or consumer failure without an index | Report the cause, owner and membership. Avoid attributing a shared failure to a particular symbol without evidence. |
| Output failure | Apply §1.2 to both sessions. Keep a writer error distinct from a session refusal. |

The [hybrid peer](../../../../engine/src/live/tests/combined/hybrid.rs)
checks these outcomes against handwritten sessions. With B isolated,
the summaries start with `connection=0 subscriptions=[0, 2]` and
`connection=1 subscriptions=[1]`. A rejection of C reports
`connection 0 subscriptions [0, 2]: subscription 2: Rejected(1)`.
The [C04 report](../../../../engine/src/live/live_trades.rs) aggregates
across the connection. Its totals cannot establish per-symbol early rows,
processing times or coverage. Keep the established summary and error
formats of the single connection and dedicated pair unchanged.

## Verification

Compare generated dispatch against equivalent handwritten implementations.

Evaluate classification cost, branch behaviour, allocation, instruction count and latency using compiled-code inspection and representative benchmarks.

## Architectural Principle

Routing is generated execution wiring rather than a mandatory runtime subsystem.

Builder specializes message processing according to the resolved connection composition.

Concrete code-generation and dispatch-selection mechanisms remain TBD.


## 2. Hybrid verification scope

**Implemented H05.2.** Verify a concrete synthetic Bitget hybrid through the
[handwritten comparison](../../../../engine/src/live/tests/combined/hybrid.rs).
Keep the existing aggregate entry point for regression use. An individual
observation requires an explicitly selected scenario, evidence that the
intended test and case ran exactly once and a checked result. An unknown
selector, zero selected tests or ambient selector leakage cannot produce
a pass. Keep test controls outside the generated executable.

### 2.1 Binding the oracle

Identify sockets by native requests, independent of arrival order. For
isolated positions 0, 1 and 2, the shared logical indices are respectively
[1, 2], [0, 2] and [0, 1]. For rejection or expiry of the second shared
member the protocol error keeps local index 1. Its logical label comes
from the second element of the shared group. The existing constant 2
only covers the first two layouts. Preserve local SBE headers, exact
binding scales, ordered per-owner traces and the absence of a cross-owner
ordering promise.

Record effective settings separately from the assessed fixture defaults.
The current comparison uses two frames and 10000 ms except for PendingCap
(one frame) and ExpireShared (500 ms). Closed and stalled writer controls
use no frame limit and 10000 ms and apply only to JSON Decimal with
position 1 isolated. Never attribute a refusal under an override to the
default invocation. A correct expected refusal passes only its own case.

### 2.2 Reuse

Apply [paired evidence rules](depth-integrity-composition.md#7-reusing-paired-verification)
to the actual trade oracle. Revalidate the concrete selection, complete
assessment and exact binary. Bind ordered mapping, case, expected
observations, effective invocation, compiler profile, driver executable,
fixture and harness inputs and relevant execution conditions. Resolve
the independent Rust test binary through the locked build for the
intended target. A replaced driver invalidates its observations even
when generated bytes match. Recheck across execution and lookup.
Keep observations in Conformance within the process. Preserve the
existing coarse case files as historical reports. Incomplete runs and
contradictory failures must never establish reusable success. Report
the coverage of each requested scenario separately.

## 3. Three independent trade allowances

**Implemented H03.5.** With three subscriptions, isolating two positions
leaves the third alone. No hybrid satisfies that requirement. Where the
caller permits three sockets, add `dedicated_trio` as a distinct explicit
allocation for the same three Bitget spot base subscriptions as §1.3.
Keep `dedicated` restricted to two. Neither count nor available budget
implicitly authorizes the new option. Extend the [allocation decision](COMPATIBILITY.md#3-choosing-a-trade-allocation)
only for requests listing it.

Use `Trades.groups` equal to `((0,), (1,), (2,))` throughout export,
assessment and generation. Charge three physical sockets even when
bindings repeat. Each owner has one request and its own acknowledgment
clock, frame allowance, heartbeat and report. Local index zero maps to
the owner's logical position. Preserve native SBE indices and per-symbol
scales. Apply [the existing validation rules](DESIGN.md#622-one-isolated-subscription-in-a-set-of-three)
to the full ordered specification and export each singleton through C04.

Generate three static calls on the existing current-thread runtime.
Use one literal loopback listener and the existing shared diagnostics
writer. Apply §1.2 cancellation and drain rules to all three owners.
Preserve each stream's order independently. Identify peers by request
even when accepts, confirmations and completion occur in different orders.
Emit the dedicated per-subscription summaries in logical order after
all sessions succeed. A session failure cancels both unfinished siblings,
identifies the failing logical subscription and retains the native cause.
Writer failure precludes process success even if partial output escaped.
No venue capacity, throughput or cross-stream ordering follows.

### 3.1 Evidence for individual trio scenarios

**Implemented H05.3.** The [trio comparison](../../../../engine/src/live/tests/combined/trio.rs)
supports a complete matrix and [individual checks](../../../../workshop/builder/trio_verification.py).
A caller investigating expiry of one owner
needs evidence for that position and invocation. Keep the aggregate
control and expose individual cases through the same independent C04
comparisons. Apply §2 to the explicit trio with its own driver entry
and scenario set. Neither an aggregate success nor hybrid coverage
can populate those entries.

Keep the exact three symbols and order, JSON or SBE, Decimal or the
three distinct fixed scales and the singleton groups of §3. Bind each
case to the actual arguments. Expiry uses 500 ms, other cases 10000 ms.
Use two frames except for closed and stalled output, which run uncapped
only for JSON Decimal. Preserve rejection at positions 0 and 2 and
expiry at 1 and 2 as four distinct cases. Check logical attribution even
when the native index is zero. Retain burst, short completion, foreign
reply, foreign trade and malformed tail. A requested failure is covered
only when the expected cause, output and sibling termination agree.

Use the [session ledger](../../../../workshop/conformance/observations.py)
and current assessed subject. Bind the driver binary, scenario, expected
outcome, harness sources including shared Rust helpers, effective settings,
environment and portable profile. Require positive evidence that exactly
the intended ignored test ran for this invocation. Zero matches, an
unknown selector, a missing completion record or a stale binary cannot
supply a pass. Recheck before returning reused evidence. Lookup may
resolve and build but must never start a peer.

## 4. Explicit shared trio

**Implemented H03.6.** Extend [allocation choice](COMPATIBILITY.md#3-choosing-a-trade-allocation)
with `shared_trio` for exactly three distinct Bitget spot publicTrade
native-base symbols in one encoding with compatible decoder types.
Preserve `one_connection` for one or two. Require explicit permission
for this three-position failure domain. Any requested isolated position
rules it out. Never infer permission from a one-socket ceiling.

Bind one ordered group `((0, 1, 2),)` through discovery, generation,
receipt and inspection. Scope the [registry extension](../../../../workshop/components/declarations/examples/registry/trades.rs)
to this route. Reuse one typed [C04 owner](../../../../engine/src/live/live_trades.rs)
with three bindings. Local indices equal logical positions, including
SBE index two. Keep frame admission atomic. Confirmation can arrive in
any order. One busy symbol can consume the shared allowance before the
last confirmation, which must leave the session incomplete. Use one
deadline policy and report for the group.

Enforce loopback in both the launcher and generated executable even
though the socket count is one. Existing hybrid and dedicated evidence
cannot cover this allocation. No inference about venue limits, throughput
or production suitability follows from the diagnostic.

### 4.1 Individual shared scenarios

**Implemented H05.7.** The [aggregate comparison](../../../../engine/src/live/tests/combined/generated.rs)
already exercises a single group of three. Use those same six scenarios
for explicit case selection under §§2–2.2. Bind one owner, logical order
0, 1, 2 and a shared limit of three with 10,000 ms for acknowledgment.
The dedicated trio's limit of two and its writer cases do not apply.

In `Short` all three confirmations precede a trade on the third symbol
and a normal Close. In `Exhausted` only the third is confirmed and its
three delivered frames exhaust the allowance. Require `Incomplete` and
no success report in the latter case. Keep JSON cross-row and SBE
foreign-group refusals distinct in scope. Exact evidence requires the
selected comparison to finish. A successful aggregate invocation alone
cannot fill [session coverage](../conformance/DESIGN.md#92-completing-an-existing-local-suite).

## 5. Two OKX trade subscriptions

**Implemented H03.7.** Apply §§1–1.2 and [allocation choice](COMPATIBILITY.md#3-choosing-a-trade-allocation)
to exactly two distinct OKX spot JSON `trades` symbols with native base
quantities. Preserve the existing single connection. Allow two dedicated
loopback connections only by explicit selection. Keep the existing
per-field decoder type constraints and each symbol's own terms.

Use the [native requests](../../../../workshop/components/connectivity/subscription/src/lib.rs)
for each actual group. Both singleton owners can issue request ID
`"1"`. Correlate a successful [reply](../../../../workshop/components/connectivity/subscription/src/control.rs)
by that socket's string ID and matching argument. A valid reply for
the other socket supplies no acceptance. On a shared request, accepting
one argument leaves the other pending. Preserve native rejection scope,
including request-level errors. Never correlate by accept order or a
process-wide ID map. A dedicated error at local zero can still belong to
logical position one.

### 5.1 Distinct native channels

An explicit mixed spot pair keeps each instrument's requested channel
in the emitted settings. The public `trades` socket reports grouped trades
with their count and final trade ID. The business `trades-all` socket
reports individual trades and refuses a grouped count. The two owners
retain independent request IDs, deadlines and limits. Section 1.2 applies
to writer behavior and sibling cancellation.

The [loopback oracle](../../../../engine/src/live/tests/combined/okx_pair.rs)
matches each upgrade path to the native subscribe request. It exercises
both channel assignments to BTC-USDT and ETH-USDT with unequal fixed scales.
The case selector reports its effective acknowledgment deadline and cap
only after successful comparison. The mixed expiry case uses 500 ms,
the other cases 10,000 ms. Shared success uses a limit of two frames.
All other cases use one frame per socket.
