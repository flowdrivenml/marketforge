# REST Endpoints and Acquisition

## 1. Component Model

| Property | Definition |
|---|---|
| Category | Connectivity |
| Family | REST acquisition |
| Implementations | Exchange-specific request-response policies. |
| Dependencies | HTTP transport, endpoint definitions and applicable rate limiters. |

REST acquisition constructs native requests and interprets protocol-level responses independently of HTTP transport.

## 2. Initial Scope

| Operation | Purpose |
|---|---|
| Order book snapshot | Initialization and resynchronization where required. |
| Historical trades | Gap recovery and reconciliation where supported. |
| Instrument metadata | Tick sizes, lot sizes and contract specifications. |
| Exchange status | Operational availability where required. |

Continuous polling, authenticated endpoints, account management and order execution remain deferred.

## 3. Endpoint Definitions

Extend existing exchange profiles with REST endpoint declarations.

Declare applicable:

- Base URL, HTTP method and endpoint path.
- Required and optional request parameters.
- Authentication requirements.
- Response encoding and decoder reference.
- Application-level success and error semantics.
- Pagination mechanism.
- Request weight and rate-limit requirements.

Keep endpoint definitions declarative. Do not embed acquisition or recovery algorithms in configuration.

## 4. Acquisition Policies

Support statically selectable policies for:

- Native request construction.
- Application-level response interpretation.
- Pagination and cursor progression.
- Request completion and failure reporting.

Reuse equivalent policies across exchanges.

Successful HTTP responses do not independently establish successful exchange operations or complete financial data.

Financial reconciliation, snapshot synchronization and recovery belong to their respective components.

## 5. SDK Contract and Extensibility

All acquisition implementations must satisfy common SDK contracts.

Prefer direct contract implementation. Use thin adapters only where necessary.

Preserve concrete request and response types through associated types and generic interfaces.

Keep transport independent of acquisition purpose.

Future authenticated operations and order execution must be supportable without redesigning HTTP transport.

Do not introduce trading-specific abstractions prematurely.

## 6. Implementation Constraints

- Use current official exchange documentation.
- Implement public unauthenticated endpoints initially.
- Mark authentication-dependent operations as TODO.
- Avoid redundant request construction, serialization and response parsing.
- Preserve explicit shared rate-limit ownership.
- Develop independently of legacy Live.
