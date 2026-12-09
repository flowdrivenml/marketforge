# Native Decoding

## 0. Scope

Native decoding applies to both WebSocket messages and HTTP/REST responses across market-data acquisition and execution connectivity.

Support applicable:

- Public market-data streams.
- Order book snapshots and historical data responses.
- Instrument metadata responses.
- Subscription and protocol control messages.
- Authenticated order responses and private financial streams for Bybit and OKX Demo/Testnet.

Support JSON, SBE and other native encodings where required.

Decoding and normalization contracts must remain transport-independent. Reuse implementations across WebSocket and REST wherever native representations and financial semantics permit.

Preserve transport-specific framing, response envelopes, error semantics and metadata where contractually relevant.

Apply the same composition, fixture acquisition, conformance and benchmarking requirements to both transports.

## 1. Composition Strategies

Support three independently selectable composition strategies:

| Strategy | Data flow |
|---|---|
| Native | Wire → Native representation → Consumer |
| Separated | Wire → Native representation → Canonical representation → Consumer |
| Fused | Wire → Canonical representation → Consumer |

Canonical financial semantics remain authoritative. Canonical representation materialization is optional.

Builder resolves representation compatibility, required transformations and execution topology.

## 2. Component Ownership

| Domain | Responsibility |
|---|---|
| `engine/shared` | Canonical financial definitions and representations. |
| `workshop/sdk` | Decoding, normalization and representation compatibility contracts. |
| `workshop/components/parsing` | Native representations, decoders, normalizers and fused implementations. |

Allow multiple native representations and decoding implementations for equivalent financial feeds.

Native representations may include borrowed views, concrete structures, partially decoded messages and schema-generated binary representations.

## 3. Implementation Strategy

For each selected exchange feed:

1. Study official protocol documentation and applicable binary schemas.
2. Capture representative native messages.
3. Establish expected financial semantics independently of the candidate decoder.
4. Implement native representations and decoding contracts.
5. Implement normalization where required.
6. Establish reusable conformance cases.
7. Introduce alternative and fused implementations where justified.
8. Benchmark implementations and composition strategies.

Do not derive new implementations or fixtures from legacy Live.

## 4. Fixture Acquisition

Provide a reusable capture utility for recording actual exchange responses independently of candidate decoders.

Support:

- WebSocket text and binary messages.
- HTTP response bodies where applicable.
- Subscription acknowledgments and protocol messages.
- Financial snapshots and incremental updates.
- Representative message sequences and burst conditions.

Capture complete application-level messages before classification, decoding or normalization.

Preserve exact payload bytes, message boundaries and sequence order. Do not parse and reserialize captured payloads.

Record fixture provenance:

- Exchange, environment, endpoint and feed.
- Instrument and market category.
- Encoding and applicable schema version.
- Capture timestamp and subscription configuration.
- Relevant response metadata.

Keep captures bounded and representative.

Authenticated execution fixtures must originate exclusively from approved Demo/Testnet environments. Never persist credentials, signatures or sensitive account information in repository fixtures.

## 5. Fixture Coverage

| Category | Purpose |
|---|---|
| Authentic | Verify actual exchange representations. |
| Sequential | Verify ordering and state-dependent semantics. |
| Synthetic | Exercise documented edge cases absent from captures. |
| Negative | Verify malformed, truncated and unsupported input handling. |
| Regression | Preserve previously discovered decoding failures. |
| Benchmark | Provide representative payload distributions and sizes. |

Distinguish authentic captures from generated or modified fixtures.

Store fixtures and associated expected results as reproducible Workshop verification assets.

Expected results must be independently established from protocol specifications, manual verification or independent reference implementations.

Do not generate expected results exclusively using the implementation under test.

## 6. Conformance

Verify applicable:

- Native message classification.
- Required field extraction.
- Numerical precision and range handling.
- Instrument and feed identity.
- Financial semantic equivalence.
- Optional and missing fields.
- Malformed and unsupported input handling.
- Equivalence across native, separated and fused strategies.

Reuse contract-specific conformance cases across compatible implementations.

Normal test execution must be deterministic and offline.

Live capture and exchange compatibility checks remain explicitly invoked integration operations.

## 7. Execution Topology

Decoders must not impose execution topology.

Builder may select:

- Inline decoding and normalization.
- Dedicated parsing threads.
- Parallel workers.
- Partitioned processing pipelines.

Preserve applicable ordering and state dependencies.

Do not impose `Send`, `Sync`, allocation, synchronization or inter-thread communication unless required by the selected topology.

## 8. Performance Constraints

- Share classification and decoding work.
- Avoid redundant parsing and materialization.
- Borrow input data where compatible with ownership requirements.
- Decode and normalize only contractually required information.
- Preserve numerical semantics.
- Prefer static specialization.
- Avoid mandatory intermediate representations.

Benchmark isolated decoding, normalization, fused implementations and complete composed pipelines.

Use preloaded fixtures to exclude capture, filesystem and network overhead from isolated decoding benchmarks.

Establish optimization decisions empirically rather than assuming fused, native or parallel execution is inherently superior.
