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
selects one or two subscriptions. By default the [generator](../../../../workshop/builder/generate.py)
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
The existing single-connection entry point retains its current peer contract.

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

## Verification

Compare generated dispatch against equivalent handwritten implementations.

Evaluate classification cost, branch behaviour, allocation, instruction count and latency using compiled-code inspection and representative benchmarks.

## Architectural Principle

Routing is generated execution wiring rather than a mandatory runtime subsystem.

Builder specializes message processing according to the resolved connection composition.

Concrete code-generation and dispatch-selection mechanisms remain TBD.
