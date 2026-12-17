# Subscription Protocol

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Connectivity |
| Family | Subscription protocol |
| Implementation | Statically selectable protocol policy. |
| State ownership | Physical connection and associated subscriptions. |
| Dependencies | Transport and endpoint protocol requirements. |

Responsibilities:

- Construct native subscription requests.
- Interpret acknowledgments and rejections.
- Correlate responses with requests.
- Establish subscription readiness.
- Restore configured subscriptions following reconnection.
- Identify native message types, subscriptions and instruments.

Connection allocation and dispatch generation belong to Builder. Transport performs transmission. Financial payload decoding belongs to parsing components.

## 2. Implementation Variants

| Policy | Mechanism |
|---|---|
| `JsonRpcSubscription` | Method, parameters and request identifiers. |
| `JsonOperationSubscription` | Operation and argument-based requests. |
| `ChannelEventSubscription` | Channel and event-based requests. |
| `UrlSubscription` | Connection URL parameters. |
| Binary subscription | Introduce where required by native protocols. |

Reuse equivalent policies across exchanges.

Subscription encoding is independent of market-data encoding.

## 3. Native Message Classification

Native message classification identifies protocol messages, financial feed types, subscription identities and instruments.

| Mechanism | Identification source |
|---|---|
| Raw | Native event type and instrument fields. |
| Topic | Topic identifier. |
| Argument | Channel, instrument and argument fields. |
| Channel | Channel and event identifiers. |
| Binary | Message template and instrument identifiers. |

Classification is an exchange protocol capability, not a standalone routing component.

Distinguish classification, financial decoding and downstream dispatch.

Builder generates connection-specific dispatch according to the resolved subscription set.

For dedicated connections, eliminate unnecessary subscription selection while preserving required identity and protocol validation.

For multiplexed connections, identify only the necessary feed and instrument distinctions.

Classification and decoding must share parsing work wherever possible. Avoid repeated payload parsing and intermediate representations introduced solely for routing.

See [Connection-Specific Dispatch Specialization](../../workshop/builder/dispatch-specialization.md).

## 4. Configuration

| Parameter | Responsibility |
|---|---|
| Request representation | Native subscription structure. |
| Request identity | Response correlation mechanism. |
| Acknowledgment policy | Success and rejection identification. |
| Classification policy | Native message and subscription identification. |
| `ack_timeout` | Subscription confirmation deadline. |
| Batch limits | Maximum subscriptions and payload size per request. |
| Subscription limits | Maximum subscriptions per connection. |

Endpoint profiles establish authoritative protocol requirements and admissible values.

## 5. Static Specialization

Builder resolves the subscription set before compilation.

Prepare native subscription requests during initialization wherever possible. Resolve connection-dependent values, request identifiers and timestamps at runtime where required.

Support individual and batched subscription requests, dedicated and multiplexed connections.

Dynamic subscription modification remains deferred.

Generate only the classification and dispatch logic required by the resolved subscriptions.

Do not introduce a universal runtime subscription registry or standalone router.

## 6. Lifecycle Semantics

Distinguish transport connectivity, subscription establishment and financial readiness.

Successful transmission does not establish subscription acceptance.

Implicit acknowledgment is permitted only where defined by the native protocol.

Following reconnection, invalidate obsolete acknowledgment state and restore the configured subscriptions.

Subscription restoration does not independently establish financial state validity.

### 6.1 Evidence of acceptance

The [subscription plan](../../../../workshop/components/connectivity/subscription/src/control.rs)
owns the decision for each binding. A successful `ack_if` call means the
reply changed pending state. It can record a rejection or confirm only
part of a request. The [typed trade loop](../../../../engine/src/live/live_trades.rs)
checks the active acquisition generation and the input boundary of the
matched request. The plan checks its own generation and expiry. These
generations need not have the same value.

**Implemented in C04.** `run_observed` calls the observer synchronously
with each newly accepted binding index after applying a correlated reply.
The callback policy checks `State::Accepted` and remembers which indices
it has reported on this connection. The owner can retain this evidence
through cancellation of a pending read, a quiet stream or a later error.
A missing callback leaves acceptance unconfirmed. Distinguish an explicit
rejection from a stop while waiting for a reply. Start each connection
unconfirmed, including a replacement with the same generation.

The ordinary `run` and `run_with` paths statically select an empty observer.
Both policies use the existing protocol decision without reparsing messages
or changing the dispatch, heartbeat or expiry rules. See [collector §2.1](../infrastructure/collector-implementation.md#21-evidence-from-one-capture).

## 7. SDK Contract and Implementation Compatibility

All subscription protocol implementations must satisfy common SDK contracts.

Separate capabilities for:

- Native subscription request preparation.
- Acknowledgment interpretation and request correlation.
- Subscription acceptance, rejection and partial batch acceptance.
- Native message classification and subscription identification.

Keep acknowledgment handling and steady-state market-data classification independently consumable.

Support explicit and protocol-defined implicit acknowledgment.

Prefer direct contract implementation. Introduce thin adapters only where necessary.

Use associated types and generic interfaces to preserve implementation-specific request, response and classification representations.

Support borrowed message representations and reusable parsing state where applicable.

Do not impose universal wire representations, unnecessary conversions, allocations or dynamic dispatch.

Resolve concrete implementations statically. Keep subscription preparation and acknowledgment machinery outside steady-state financial processing wherever protocol semantics permit.

Concrete SDK signatures must emerge from representative exchange protocol implementations rather than speculative abstraction.

## 8. Implementation Constraints

- Resolve subscription and classification policies statically.
- Avoid mandatory tasks, channels and dynamic dispatch.
- Avoid repeated configuration resolution and payload parsing.
- Avoid standalone runtime routers and intermediate routing queues.
- Exclude unnecessary subscription machinery from steady-state market-data execution.
- Preserve request correlation, rejection and timeout semantics.
- Preserve message identity, ordering and financial semantics.
- Develop independently of legacy Live.

Use official exchange documentation and verify applicable subscription and classification behaviour.
