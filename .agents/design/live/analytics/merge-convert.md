# Merge and Convert

## 1. Component Model

| Family | Responsibility |
|---|---|
| Merge | Combine multiple financial observation streams according to declared ordering semantics. |
| Convert | Transform financial values between currency denominations using applicable reference observations. |

Reuse existing transport-independent implementations:

- `engine/src/shared/merge/`
- `engine/src/shared/conversion/`

Preserve existing implementations and historical consumers.

Introduce Workshop-compatible adapters and alternative implementations where required. Define reusable capability-specific contracts within SDK.

## 2. Merge

Reuse existing K-way merge logic and deterministic ordering semantics.

Support independently selectable implementations and policies for:

- Timestamp selection.
- Equal-timestamp ordering.
- Source ordering validation.
- Head selection.
- Buffering.
- Inactive source handling.
- Late observations.
- Bounded waiting and watermark-based ordering where applicable.

Historical merging may wait for every active source to provide its next observation.

Live merging must explicitly distinguish temporarily inactive sources from exhausted sources.

Do not impose strict chronological ordering when consumers do not require it.

Do not claim globally chronological output without sufficient ordering guarantees.

Preserve atomic financial message boundaries, particularly depth updates.

## 3. Convert

Reuse existing:

- Currency conversion graphs and paths.
- Reference-price selection.
- Causal reference evaluation.
- Reference staleness validation.
- Exact rational conversion arithmetic.
- Trade and depth conversion algorithms.

Support independently selectable:

- Numerical representations.
- Conversion arithmetic implementations.
- Reference selection policies.
- Reference freshness requirements.
- Output precision and rounding policies.

Allow reuse of evaluated conversion ratios across compatible observations.

Recompute cached ratios when relevant reference observations change.

Do not require conversion through existing canonical numerical representations.

Preserve currency denomination, financial semantics and causal reference selection.

Do not silently substitute future, missing or stale reference observations.

## 4. Execution Topology

Merge and Convert implementations must remain thread-agnostic.

Do not introduce a dedicated processing pool.

Builder determines compatible execution topology, including:

- Inline processing.
- Dedicated processing threads.
- Independent instrument or stream-group partitioning.
- Parallel batch processing.

Preserve ordering, causality and state ownership requirements.

Do not impose unconditional `Send`, `Sync` or `'static` bounds.

Avoid mandatory tasks, queues, synchronization, allocation and dynamic dispatch.

## 5. Static Specialization

- Resolve compatible implementations and policies statically.
- Eliminate unused ordering and conversion machinery.
- Support direct consumption of native and compact representations.
- Share equivalent conversion state and intermediate computations where compatible.
- Avoid redundant numerical conversions and materialization.
- Preserve required financial guarantees.

## 6. Verification

Reuse applicable existing conformance cases.

Verify ordering, deterministic tie-breaking, message boundaries, causal reference selection, conversion correctness, numerical precision and failure semantics.

Extend verification for live-source inactivity, late observations, bounded buffering and reference updates.

Benchmark isolated algorithms and complete composed pipelines under equivalent financial contracts.
