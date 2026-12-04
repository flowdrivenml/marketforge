# Network & External-Service Testing

## 1. Purpose

Verify network communication, protocol compatibility, exchange
connectivity, and external-service interactions.

Distinguish local implementation correctness from compatibility
with an actual external service.

Keep network verification controlled, reproducible where practical,
resource-bounded, and independent of production infrastructure.

## 2. Testing Categories

| Category | Responsibility |
|---|---|
| Offline protocol | Message construction and interpretation |
| Controlled transport | Communication with test-owned local services |
| Captured protocol | Compatibility with recorded native messages |
| Real network | Connectivity and actual external-service behavior |
| Operational | Sustained connections, recovery, and resource behavior |
| Network performance | Communication latency and throughput |

Prefer offline and controlled transport testing during ordinary
development.

Real network testing establishes guarantees that controlled
services cannot independently establish.

## 3. Authorization

Real external-network testing requires explicit authorization
or an assignment clearly requesting it.

Limit external interactions to the authorized:

- Services and endpoints.
- Exchanges and market categories.
- Instruments.
- Feed types.
- Connection counts.
- Request rates.
- Execution duration.

Public market-data verification does not authorize:

- Placing, modifying, or cancelling orders.
- Accessing private account information.
- Transferring funds.
- Changing exchange account settings.
- Using production trading credentials.

Authenticated and trading-related verification requires a
separately established scope and appropriate test environment.

## 4. Offline Protocol Testing

Verify protocol interpretation without establishing
external connections.

Applicable behavior includes:

- Subscription request construction.
- Unsubscription request construction.
- Message decoding.
- Acknowledgment interpretation.
- Heartbeat message handling.
- Error classification.
- Instrument and market identification.
- Sequence metadata.
- Exchange-specific timestamp semantics.

Use small synthetic messages and representative captured messages.

Derive expected behavior from authoritative protocol requirements.

Do not infer protocol correctness solely from existing
implementation behavior.

## 5. Controlled Transport Testing

Use test-owned local services to exercise actual transport
and protocol behavior.

Potential services include:

- Local HTTP servers.
- Local WebSocket servers.
- Controlled TCP endpoints.
- Explicit failure-producing transports.

Illustrative topology:

~~~text
Client under test
        |
        v
Local WebSocket server
        |
        v
Controlled protocol responses
~~~

Verify applicable:

- Connection establishment.
- Request transmission.
- Response interpretation.
- Message framing.
- Subscription lifecycle.
- Heartbeat behavior.
- Connection termination.
- Failure propagation.
- Reconnection.

Use actual production transport mechanisms where they are
the behavior under verification.

Do not mock the network boundary when actual transport
behavior is the intended guarantee.

## 6. Protocol Compatibility

Verify protocol requirements at their authoritative boundaries.

| Dimension | Example |
|---|---|
| Transport | TCP, TLS, HTTP, WebSocket |
| Endpoint | Correct market-specific service |
| Encoding | JSON, binary, compression |
| Subscription | Native topic and instrument identifiers |
| Acknowledgment | Accepted or rejected subscription |
| Message | Native data representation |
| Heartbeat | Application or transport-level liveness |
| Sequence | Update continuity and ordering |
| Error | Native rejection and failure semantics |

Inspect current authoritative exchange documentation when
implementing or verifying external protocol compatibility.

Captured messages may establish compatibility with a previously
observed representation but not necessarily the current protocol.

## 7. REST Verification

Verify applicable REST behavior.

- HTTP method.
- Endpoint construction.
- Query parameters.
- Request headers.
- Response status.
- Response interpretation.
- Pagination.
- Timeouts.
- Rate-limit handling.
- Retry behavior.
- Error propagation.

Use controlled responses for ordinary verification.

Use real requests when establishing actual endpoint availability,
current response compatibility, or exchange-specific behavior.

A successful HTTP response does not independently establish
correct interpretation of its contents.

## 8. WebSocket Verification

Verify applicable WebSocket behavior across the connection
lifecycle.

~~~text
Resolve endpoint
       |
Establish connection
       |
Complete protocol handshake
       |
Send subscription request
       |
Confirm subscription acceptance
       |
Receive relevant market observations
       |
Decode and validate observations
       |
Unsubscribe or disconnect
       |
Release resources
~~~

The exact acceptance sequence depends on the exchange protocol.

Do not require explicit subscription acknowledgments from
protocols that do not provide them.

Distinguish transport connectivity from subscription acceptance
and valid market-data delivery.

## 9. Subscription Acceptance

A subscription test should establish more than successful
connection establishment.

Verify applicable:

- Correct endpoint.
- Correct native subscription request.
- Authoritative acceptance evidence.
- Correct instrument and market category.
- Reception of the requested data type.
- Successful message interpretation.
- Relevant canonical field correctness.

Do not consider unrelated market observations sufficient
evidence of subscription success.

For depth subscriptions, distinguish receiving messages from
successfully reconstructing valid order-book state.

For trade subscriptions, distinguish protocol acceptance from
the occurrence of actual market activity.

## 10. Exchange Compatibility Matrix

Organize real acceptance tests according to supported
exchange capabilities.

Illustrative matrix:

| Exchange | Market | Feed | Result |
|---|---|---|---|
| Bybit | Spot | Trades | PASS |
| Binance | Linear | Depth | PASS |
| OKX | Inverse | Trades | BLOCKED |
| Bitget | Spot | Depth | NOT RUN |

These entries are illustrative, not actual compatibility results.

Select combinations from the current authoritative support
inventory.

Do not assume every exchange supports identical market
categories, feeds, or subscription semantics.

Verify the actual selected instrument and endpoint.

Use representative liquid instruments when market observations
are required to establish acceptance.

Do not select instruments merely because their names appear
similar across exchanges.

## 11. Acceptance Stages

Track meaningful acceptance stages independently.

| Stage | Guarantee |
|---|---|
| Endpoint | Intended service is reachable |
| Transport | Connection established |
| Protocol | Required handshake completed |
| Subscription | Subscription accepted |
| Delivery | Relevant observations received |
| Decoding | Native observations interpreted |
| Semantics | Required financial and data contracts satisfied |
| Cleanup | Test-owned connection released |

Do not report complete acceptance when only an earlier
stage has succeeded.

A timeout while waiting for market activity does not
automatically establish protocol incompatibility.

Report the exact incomplete stage and available evidence.

## 12. Heartbeat Testing

Distinguish heartbeat mechanisms.

Potential mechanisms include:

- WebSocket ping and pong frames.
- Application-level ping messages.
- Application-level pong messages.
- Server-initiated heartbeats.
- Client-initiated heartbeats.
- Activity-based connection liveness.

Verify the actual protocol requirements.

Use controlled local services and time facilities to establish:

- Correct heartbeat construction.
- Required responses.
- Timeout behavior.
- Missed heartbeat handling.
- Reconnection behavior.

Avoid prolonged real waiting periods when controlled time
establishes the same guarantee.

Use actual exchange connections selectively to verify
current heartbeat compatibility.

## 13. Network Failure Injection

Introduce deterministic failures using test-owned endpoints.

| Failure | Verification |
|---|---|
| Connection refusal | Error classification and retry policy |
| Handshake rejection | Failed initialization behavior |
| Unexpected disconnect | Recovery and state invalidation |
| Delayed response | Timeout behavior |
| Malformed message | Rejection and continued operation |
| Missing acknowledgment | Subscription timeout |
| Duplicate acknowledgment | State consistency |
| Stale response | Generation and ownership protection |
| Rate-limit response | Appropriate throttling |
| Consumer interruption | Cleanup and backpressure |

Verify failures at meaningful network boundaries.

Do not deliberately overload real external services to
exercise failure behavior.

## 14. Reconnection & Restoration

Verify the declared recovery contract.

Illustrative scenario:

~~~text
Connect
Subscribe
Receive observations
Disconnect
Reconnect
Restore subscriptions
Receive observations
Verify recovered state
~~~

Verify applicable:

- Retry scheduling.
- Backoff behavior.
- Subscription restoration.
- Duplicate subscription prevention.
- Stale connection cleanup.
- Generation consistency.
- State invalidation.
- Required snapshot recovery.
- Resumption of valid processing.

A restored connection does not necessarily establish
restored market-data correctness.

Prefer controlled transports for deterministic recovery testing.

## 15. Rate Limits & Request Budgets

Respect authoritative external-service limits.

Bound applicable:

- Connection attempts.
- Concurrent connections.
- Subscription requests.
- REST request rates.
- Retry attempts.
- Reconnection frequency.
- Captured observation counts.

Coordinate external resource use across concurrent agents.

Do not execute multiple independent acceptance campaigns
against the same service without accounting for aggregate usage.

Do not bypass restrictions through endpoint rotation,
credential rotation, or other circumvention mechanisms.

Stop or defer verification when external restrictions prevent
safe continuation.

## 16. Timeouts & Retry Policies

Establish explicit execution bounds.

Potential timeout categories include:

- DNS resolution.
- TCP connection.
- TLS handshake.
- WebSocket handshake.
- Subscription acknowledgment.
- First relevant observation.
- Heartbeat response.
- Complete verification duration.

Select timeouts according to protocol expectations,
network conditions, and verification objectives.

Do not establish one universal timeout for all exchanges.

Retries should follow the declared policy and remain bounded.

Do not repeatedly retry until a successful result conceals
an intermittent failure.

Preserve initial failures, retry outcomes, and final status.

## 17. Network Latency

Distinguish latency measurements by their boundaries.

| Measurement | Boundary |
|---|---|
| DNS latency | Resolution request to result |
| Connection latency | Connection initiation to establishment |
| TLS latency | TLS handshake initiation to completion |
| WebSocket handshake latency | Upgrade request to established session |
| Subscription latency | Request transmission to acceptance evidence |
| First-data latency | Subscription initiation to first relevant observation |
| Round-trip latency | Request transmission to corresponding response |
| Receive-to-parse latency | Local reception to decoded observation |
| Processing latency | Defined local processing boundaries |

Measure local durations using an appropriate monotonic clock.

Do not subtract timestamps originating from unrelated clocks
without establishing their synchronization and semantics.

A heartbeat round-trip measurement does not independently
establish market-data delivery latency.

A first-data measurement may include waiting for market activity.

## 18. Exchange-to-Local Latency

When measuring exchange-to-local observation latency,
identify the exact timestamp meanings.

Potential observations include:

- Exchange event timestamp.
- Exchange publication timestamp.
- Local receive timestamp.
- Local processing timestamp.

An estimate based on exchange and local timestamps may include:

- Exchange processing.
- Exchange-side batching.
- Publication delays.
- Network transmission.
- Local receive scheduling.
- Clock synchronization error.

Do not describe this estimate as pure network latency.

Report clock synchronization assumptions and known uncertainty.

Do not infer one-way latency from half the round-trip latency
unless the required symmetry assumptions are justified.

## 19. Feed Frequency & Arrival Behavior

Distinguish:

- Configured exchange publication frequency.
- Observed message arrival frequency.
- Underlying market-event frequency.
- Events contained within each message.
- Local processing throughput.

An exchange advertising a particular update interval does
not necessarily transmit a message during every interval.

Verify the semantics of the selected feed.

Record applicable:

- Message count.
- Event count.
- Inter-arrival intervals.
- Message sizes.
- Burst characteristics.
- Idle periods.
- Observed sequence gaps.

Do not confuse exchange-side batching with local
processing latency.

Do not infer complete market-event coverage from observed
message frequency.

## 20. Network Performance Comparison

When comparing networking configurations, control applicable:

- Exchange endpoint.
- Instrument and feed.
- Geographic execution location.
- Network route where observable.
- TLS configuration.
- Runtime configuration.
- Connection reuse.
- Socket settings.
- Measurement boundaries.
- Workload conditions.

Separate actual measurements from exchange documentation
and theoretical expectations.

External market activity and network conditions may change
between measurements.

Use repeated or interleaved measurements where appropriate.

Report sample counts, distributions, and relevant uncertainty.

Do not claim performance improvements from isolated
observations under incomparable conditions.

Use dedicated performance verification for detailed
latency, throughput, and resource investigations.

## 21. Sustained Network Testing

Extended network tests may establish operational behavior
not observable through short acceptance tests.

Potential objectives include:

- Connection stability.
- Repeated heartbeat handling.
- Long-running subscription consistency.
- Reconnection frequency.
- Resource consumption.
- Duplicate observation handling.
- Recovery reliability.

Sustained tests require an authorized duration and
resource budget.

Do not keep external connections running indefinitely.

Distinguish observed operational behavior from guarantees
about future external-service availability.

## 22. Capture Retention

Retain representative native messages when useful for
future offline verification.

Record relevant:

- Exchange and endpoint identity.
- Market and feed category.
- Instrument.
- Capture date.
- Native message representation.
- Available timestamps.
- Relevant protocol assumptions.

Preserve original bytes when byte-level interpretation
is under verification.

Sanitize sensitive information before retaining or sharing
captures.

Keep large captures outside version control.

Prefer small representative fixtures over indefinitely
accumulating complete network sessions.

## 23. Resource & Security Isolation

Use test-owned connections and temporary resources.

Never expose:

- API keys.
- Authentication tokens.
- Signed request details.
- Private account information.
- Sensitive runtime configuration.

Do not disable TLS certificate validation merely to
make connectivity tests pass.

Use an appropriate local trust configuration when testing
controlled TLS endpoints.

Ensure that test-owned connections, tasks, and child
processes terminate after success, failure, or cancellation.

Do not interfere with unrelated live applications.

## 24. Result Classification

Distinguish actual network outcomes.

| Status | Meaning |
|---|---|
| PASS | Required acceptance criteria satisfied |
| FAIL | Observed violation of the required behavior |
| BLOCKED | Required external or environmental prerequisite unavailable |
| TIMEOUT | Required operation did not complete within its bound |
| NOT RUN | Verification was not executed |
| N/A | Capability is legitimately unsupported or inapplicable |

A timeout may require further investigation before its
underlying cause can be classified.

Do not convert environmental failures into passing results.

Do not silently substitute offline fixtures for failed
real-network verification.

Report offline and real-network outcomes separately.

## 25. Existing MarketForge Tooling

Inspect the current repository before selecting network
verification commands.

Reuse applicable existing:

- Exchange protocol tests.
- REST integration tests.
- WebSocket integration tests.
- Controlled local servers.
- Captured exchange fixtures.
- Exchange acceptance tooling.
- Feature-gated network verification.

Prefer native Cargo and pytest execution.

Do not create a new exchange acceptance framework when
existing tooling establishes the required guarantees.

Do not assume legacy Live test targets remain authoritative
after architectural restructuring.

## 26. Verification Depth

| Profile | Appropriate Verification |
|---|---|
| Focused | Changed protocol behavior using controlled inputs |
| Standard | Relevant offline and controlled transport tests |
| Full | Broad applicable portable network-related verification |
| Extended | Explicit real exchange or sustained network verification |

Full portable verification does not authorize external
network campaigns.

Select external verification according to the required
compatibility guarantees.

## 27. Reporting

Report relevant:

- Exchange and endpoint.
- Market category and instrument.
- Requested feed.
- Acceptance stages.
- Tested implementation revision.
- Execution duration.
- Received message and event counts.
- Retry and failure outcomes.
- Timing boundaries and measurements.
- Resource cleanup status.
- Unverified conditions.

Distinguish actual exchange observations from controlled
test responses.

Reuse existing task reports instead of introducing a
separate network-testing reporting system.

## Core Principle

Establish protocol correctness offline wherever possible.

Use real external services to verify guarantees that
controlled environments cannot establish.

Preserve explicit measurement boundaries, resource limits,
security, and accurate reporting.
