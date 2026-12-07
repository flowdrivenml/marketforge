# Network & External-Service Testing

## 1. Execution Policy

Verify network communication, protocol compatibility, exchange connectivity, and external-service interactions through controlled, reproducible, resource-bounded testing independent of production infrastructure.

Prefer offline and controlled transport verification. Use real external services only when establishing guarantees unavailable through controlled environments.

| Category | Guarantee |
|---|---|
| Offline protocol | Message construction and interpretation |
| Controlled transport | Actual communication with test-owned services |
| Captured protocol | Compatibility with recorded native messages |
| Real network | Current external-service compatibility |
| Operational | Sustained connectivity, recovery, resource behavior |
| Network performance | Communication latency and throughput |

### Verification Depth

| Profile | Scope |
|---|---|
| Focused | Changed protocol behavior using controlled inputs |
| Standard | Relevant offline and controlled transport tests |
| Full | Broad applicable portable network verification |
| Extended | Explicit real exchange or sustained network verification |

Full portable verification does not authorize external network campaigns.

Inspect current repository configuration and reuse existing protocol tests, REST/WebSocket integration tests, controlled servers, captured fixtures, acceptance tooling, and feature-gated verification.

Prefer native Cargo and pytest. Avoid redundant acceptance frameworks. Resolve actual test targets after architectural restructuring rather than assuming legacy Live targets remain authoritative.

## 2. Authorization & Resource Budgets

Real external-network verification requires explicit authorization or an assignment clearly requesting it.

Restrict execution to authorized services, endpoints, exchanges, market categories, instruments, feeds, connection counts, request rates, and durations.

Public market-data verification does not authorize:

- Placing, modifying, or cancelling orders.
- Accessing private account information.
- Transferring funds.
- Changing exchange account settings.
- Using production trading credentials.

Authenticated and trading-related verification requires separately established scope and an appropriate test environment.

Respect authoritative service limits. Bound connection attempts, concurrent connections, subscription requests, REST rates, retries, reconnection frequency, and captured observation counts.

Coordinate aggregate resource consumption across concurrent agents. Never bypass restrictions through endpoint rotation, credential rotation, or other circumvention mechanisms.

Stop or defer execution when external restrictions prevent safe continuation.

## 3. Protocol & Transport Verification

Derive expected behavior from authoritative protocol requirements, not existing implementation behavior.

Inspect current exchange documentation when implementing or verifying compatibility. Captured messages establish compatibility with previously observed representations, not necessarily current protocols.

| Dimension | Applicable verification |
|---|---|
| Transport | TCP, TLS, HTTP, WebSocket |
| Endpoint | Market-specific service resolution |
| Encoding | JSON, binary, compression, framing |
| Subscription | Native topics, instrument identifiers, subscription/unsubscription construction |
| Acknowledgment | Acceptance, rejection, interpretation |
| Message | Native decoding and representation |
| Heartbeat | Application/transport-level liveness |
| Sequence | Metadata, continuity, ordering |
| Timestamp | Exchange-specific timestamp semantics |
| Error | Native rejection, classification, propagation |

### Offline Verification

Use small synthetic and representative captured messages to verify applicable protocol behavior without external connections.

### Controlled Transport

Use test-owned HTTP/WebSocket servers, TCP endpoints, and deterministic failure-producing transports.

Verify connection establishment, request transmission, response interpretation, framing, subscription lifecycle, heartbeat, termination, failure propagation, and reconnection.

Use actual production transport mechanisms when transport behavior is under verification. Do not mock the boundary whose behavior must be established.

### REST

Verify HTTP methods, endpoint construction, query parameters, headers, status codes, response interpretation, pagination, timeouts, rate limits, retries, and error propagation.

Prefer controlled responses. Use real requests to establish current endpoint availability, response compatibility, or exchange-specific behavior.

Successful HTTP responses do not independently establish correct content interpretation.

### WebSocket

Verify the applicable connection lifecycle:

~~~text
Endpoint resolution → Connection → Handshake
    → Subscription → Acceptance → Relevant observations
    → Decoding → Semantic validation → Cleanup
~~~

Adapt acceptance requirements to the actual exchange protocol. Do not require explicit acknowledgments from protocols that do not provide them.

Distinguish transport connectivity, subscription acceptance, and valid market-data delivery.

## 4. Exchange Acceptance

Construct the compatibility matrix from the authoritative support inventory:

~~~text
Exchange × Market × Feed × Selected instrument
~~~

Do not assume identical market categories, feed availability, or subscription semantics across exchanges.

Verify actual endpoint and instrument identity. Prefer representative liquid instruments when market observations are necessary. Similar instrument names do not establish equivalent market semantics.

### Acceptance Stages

| Stage | Required guarantee |
|---|---|
| Endpoint | Intended service reachable |
| Transport | Connection established |
| Protocol | Required handshake completed |
| Subscription | Correct native request and authoritative acceptance evidence |
| Delivery | Requested feed, instrument, and market observations received |
| Decoding | Native observations successfully interpreted |
| Semantics | Required canonical, financial, and data contracts satisfied |
| Cleanup | Test-owned connection released |

Do not report complete acceptance when only earlier stages succeed. Unrelated observations do not establish subscription success.

For depth feeds, distinguish message reception from valid order-book reconstruction. For trade feeds, distinguish subscription acceptance from actual market activity.

A first-observation timeout does not automatically establish protocol incompatibility. Report the exact incomplete stage and available evidence.

## 5. Heartbeat, Failure & Recovery

### Heartbeat

Distinguish WebSocket ping/pong frames, application-level ping/pong messages, server/client initiation, and activity-based liveness.

Verify protocol-specific construction, required responses, timeouts, missed-heartbeat handling, and reconnection.

Prefer controlled local services and time facilities over prolonged real waiting. Use actual exchange connections selectively to establish current heartbeat compatibility.

### Failure Injection

Inject deterministic failures at meaningful test-owned network boundaries.

| Failure | Verification |
|---|---|
| Connection refusal | Error classification, retry policy |
| Handshake rejection | Failed initialization |
| Unexpected disconnect | Recovery, state invalidation |
| Delayed response | Timeout behavior |
| Malformed message | Rejection, continued operation |
| Missing acknowledgment | Subscription timeout |
| Duplicate acknowledgment | State consistency |
| Stale response | Generation and ownership protection |
| Rate-limit response | Throttling |
| Consumer interruption | Cleanup, backpressure |

Never deliberately overload real external services to exercise failure behavior.

### Reconnection & Restoration

Verify the declared recovery contract:

~~~text
Connect → Subscribe → Receive → Disconnect
    → Reconnect → Restore → Receive → Validate recovered state
~~~

Verify retry scheduling, backoff, subscription restoration, duplicate prevention, stale connection cleanup, generation consistency, state invalidation, required snapshot recovery, and resumption of valid processing.

A restored connection does not independently establish restored market-data correctness.

Prefer controlled transports for deterministic recovery verification.

### Timeouts & Retries

Establish explicit bounds for applicable DNS resolution, TCP connection, TLS/WebSocket handshakes, subscription acknowledgment, first relevant observation, heartbeat response, and complete execution duration.

Select timeouts according to protocol expectations, network conditions, and verification objectives. Avoid universal exchange-independent timeouts.

Follow bounded retry policies. Do not retry until success conceals intermittent failures. Preserve initial failures, retry outcomes, and final status.

## 6. Network Performance

### Measurement Boundaries

| Metric | Boundary |
|---|---|
| DNS latency | Resolution request → result |
| Connection latency | Connection initiation → establishment |
| TLS latency | Handshake initiation → completion |
| WebSocket handshake | Upgrade request → established session |
| Subscription latency | Request transmission → acceptance evidence |
| First-data latency | Subscription initiation → first relevant observation |
| Round-trip latency | Request transmission → corresponding response |
| Receive-to-parse | Local reception → decoded observation |
| Processing latency | Explicit local processing boundaries |

Measure local durations using appropriate monotonic clocks.

Do not subtract timestamps from unrelated clocks without establishing synchronization and timestamp semantics.

Heartbeat RTT does not establish market-data delivery latency. First-data latency may include waiting for market activity.

### Exchange-to-Local Latency

Distinguish exchange event, exchange publication, local receive, and local processing timestamps.

Exchange-to-local estimates may include exchange processing, batching, publication delays, network transmission, local receive scheduling, and clock synchronization error.

Do not describe such estimates as pure network latency. Report synchronization assumptions and known uncertainty.

Do not estimate one-way latency as RTT/2 unless the required symmetry assumptions are justified.

### Feed Frequency & Arrival Behavior

Distinguish:

- Configured exchange publication frequency.
- Observed message arrival frequency.
- Underlying market-event frequency.
- Logical events per message.
- Local processing throughput.

An advertised update interval does not guarantee transmission during every interval.

Verify feed semantics. Record applicable message/event counts, inter-arrival intervals, message sizes, bursts, idle periods, and sequence gaps.

Do not confuse exchange-side batching with local processing latency or infer complete market-event coverage from observed message frequency.

### Comparative Methodology

Control applicable endpoint, instrument, feed, geographic location, observable network route, TLS/runtime configuration, connection reuse, socket settings, measurement boundaries, and workload conditions.

External activity and network conditions may vary between runs. Use repeated or interleaved measurements where appropriate.

Report sample counts, distributions, and uncertainty. Distinguish measured results, documented exchange behavior, and theoretical expectations.

Do not claim improvements from isolated observations under incomparable conditions. Use dedicated performance verification for detailed latency, throughput, and resource investigations.

## 7. Sustained Verification & Captures

### Sustained Network Testing

Use extended execution when short acceptance tests cannot establish connection stability, repeated heartbeat handling, subscription consistency, reconnection frequency, resource consumption, duplicate handling, or recovery reliability.

Require authorized duration and resource budgets. Never retain external connections indefinitely.

Observed operational behavior does not guarantee future external-service availability.

### Capture Retention

Retain representative native messages when useful for future offline verification.

Record exchange/endpoint identity, market/feed category, instrument, capture date, native representation, available timestamps, and protocol assumptions.

Preserve original bytes when byte-level interpretation is under verification.

Sanitize sensitive information before retention or sharing. Keep large captures outside version control. Prefer small representative fixtures over indefinitely accumulating complete sessions.

## 8. Security & Resource Isolation

Use test-owned connections and temporary resources.

Never expose API keys, authentication tokens, signed request details, private account information, or sensitive runtime configuration.

Do not disable TLS certificate validation to obtain successful connectivity. Use appropriate local trust configuration for controlled TLS endpoints.

Ensure test-owned connections, tasks, and child processes terminate after success, failure, or cancellation.

Do not interfere with unrelated live applications.

## 9. Classification & Reporting

| Status | Meaning |
|---|---|
| PASS | Required acceptance criteria satisfied |
| FAIL | Observed violation of required behavior |
| BLOCKED | Required external/environmental prerequisite unavailable |
| TIMEOUT | Required operation incomplete within its bound |
| NOT RUN | Verification not executed |
| N/A | Legitimately unsupported or inapplicable capability |

Timeouts may require investigation before their underlying cause can be classified.

Never convert environmental failures into passing results or silently substitute offline fixtures for failed real-network verification.

Report applicable:

- Exchange, endpoint, market, instrument, and requested feed.
- Implementation revision and individual acceptance stages.
- Execution duration and received message/event counts.
- Initial failures, retries, and final outcomes.
- Timing boundaries, measurements, and uncertainty.
- Resource cleanup status and unverified conditions.

Distinguish controlled responses from actual exchange observations. Report offline and real-network outcomes separately.

Reuse existing task reports rather than introducing independent reporting infrastructure.

## Core Invariant

Establish protocol correctness offline wherever possible.
Use real external services only for guarantees unavailable
through controlled environments.

Preserve protocol semantics, explicit measurement boundaries,
authorization, resource limits, security, and accurate reporting.
