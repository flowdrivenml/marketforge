# HTTP Transport

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Connectivity |
| Family | HTTP transport |
| Implementations | Independently selectable HTTP client implementations. |
| Responsibility | Financial-purpose-independent HTTP request-response communication. |

Support public market-data acquisition initially. Preserve extensibility for future authenticated requests and trading operations.

## 2. Responsibilities

- TCP, TLS and HTTP communication.
- Persistent connection reuse and optional connection pooling.
- Request transmission and response reception.
- HTTP status, headers and body access.
- Connection and operation deadlines.
- Cancellation, failure reporting and resource cleanup.
- Bounded response sizes and buffering.

Exchange-specific request construction, response interpretation, rate limiting, pagination and recovery remain external.

## 3. Configuration

| Parameter | Responsibility |
|---|---|
| TCP/TLS configuration | Reuse compatible transport configuration definitions. |
| HTTP version | Supported protocol selection. |
| Connection reuse | Persistent connection policy. |
| Pool capacity | Maximum retained connections, where applicable. |
| Idle timeout | Idle connection retention. |
| Connect timeout | Connection establishment deadline. |
| Request timeout | Request-response deadline. |
| Response size limit | Maximum accepted response size. |

Backend-specific parameters remain implementation-owned.

## 4. SDK Contract and Restrictions

All implementations must satisfy common SDK contracts.

Use associated types and static specialization. Preserve implementation-specific request and response representations.

Avoid mandatory allocation, synchronization, dynamic dispatch, connection pooling and task spawning.

Do not impose automatic retries or financial operation semantics.

HTTP execution must not inadvertently block latency-sensitive WebSocket processing.

Develop independently of legacy Live.

Select implementation libraries according to compatibility and empirical performance.
