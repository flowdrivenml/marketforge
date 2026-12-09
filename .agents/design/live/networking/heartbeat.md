# Heartbeat

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Connectivity |
| Family | Application heartbeat |
| Implementation | Statically selectable protocol policy. |
| State ownership | Physical connection. |
| Dependencies | Transport and endpoint protocol requirements. |

Heartbeat manages exchange-specific application-level liveness:

- Generate heartbeat requests and responses.
- Recognize and validate heartbeat messages.
- Detect inactivity and response timeouts.
- Report liveness failures.

WebSocket protocol-level Ping/Pong belongs to transport. Reconnection belongs to connection lifecycle.

## 2. Implementation Variants

| Policy | Behaviour |
|---|---|
| `NoApplicationHeartbeat` | No application-level heartbeat required. |
| `TextPingPong` | Text-based requests and responses. |
| `JsonPingPong` | Structured JSON requests and responses. |
| `JsonChannelHeartbeat` | Channel-specific heartbeat messages. |
| Binary heartbeat | Introduce where required by native protocols. |

Reuse equivalent policies across exchanges.

Heartbeat policy is independent of market-data encoding. Binary feeds may use text or JSON heartbeats and control messages.

Select policies according to endpoint protocol requirements.

## 3. Configuration

| Parameter | Responsibility |
|---|---|
| `interval` | Heartbeat transmission cadence. |
| `response_timeout` | Response deadline. |
| `inactivity_timeout` | Permitted inactivity. |
| `trigger` | Periodic, inactivity-driven or server-initiated. |
| `request` | Native request representation. |
| `response` | Native response identification. |

Exchange profiles establish authoritative requirements and admissible parameter values.

## 4. Implementation Constraints

- Resolve heartbeat policy statically.
- Eliminate application heartbeat machinery where unnecessary.
- Maintain heartbeat state per physical connection, not per subscription.
- Integrate message classification with connection-specific dispatch.
- Avoid repeated parsing, mandatory tasks, threads, channels and dynamic dispatch.
- Preserve heartbeat deadlines under representative processing loads.
- Develop independently of legacy Live.

Use official exchange protocol documentation and verify applicable heartbeat behaviour.

## 5. SDK Contract and Implementation Compatibility

All heartbeat policies must satisfy common SDK contracts.

Prefer direct contract implementation and introduce thin adapters only where necessary.

Preserve implementation-specific message representations through associated types and generic interfaces.

Resolve heartbeat policies statically. Eliminate unnecessary timers, message classification and heartbeat state when application-level heartbeats are not required.

Avoid mandatory serialization, allocation, dynamic dispatch and repeated payload parsing.

Concrete interfaces must emerge from representative endpoint protocol requirements.
