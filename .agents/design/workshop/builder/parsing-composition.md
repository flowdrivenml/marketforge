# Parsing Pipeline Composition

## 1. Composition Strategies

Builder must support:

| Strategy | Pipeline |
|---|---|
| Native | Wire → Native representation → Consumer |
| Separated | Wire → Native representation → Canonical representation → Consumer |
| Fused | Wire → Canonical representation → Consumer |

Canonical financial semantics are mandatory. Canonical representation materialization is optional.

## 2. Optimization Dimensions

| Dimension | Candidate selection |
|---|---|
| Classification | Specialized native message identification. |
| Decoder | Compatible decoding implementations. |
| Representation | Native or canonical representations. |
| Normalization | Omitted, separate or fused. |
| Numerical representation | Contract-compatible numerical types. |
| Execution topology | Inline, dedicated or parallel processing. |
| Partitioning | Connection, feed or instrument. |
| Communication | Direct invocation or inter-thread transfer. |
| Ownership | Borrowed or owned representations. |

Evaluate these dimensions jointly rather than optimizing individual components independently.

## 3. Compatibility Resolution

Resolve candidates against:

- Financial contracts and required fields.
- Input and output representation compatibility.
- Ownership and lifetime constraints.
- Thread-safety requirements imposed by selected topology.
- Ordering and state dependencies.
- Verified implementation guarantees.

Introduce transformations only where required for compatibility.

Reject invalid compositions before execution.

## 4. Specialization

Generate statically composed pipelines.

Eliminate unnecessary classification, decoding, normalization, materialization and communication wherever contractual semantics permit.

Share classification and decoding work.

Do not impose a universal intermediate representation, runtime router or mandatory thread boundary.

See [Dispatch Specialization](dispatch-specialization.md).

## 5. Optimization Evidence

Use Workshop conformance and benchmarking evidence to evaluate feasible compositions.

Measure:

- End-to-end processing latency and tail latency.
- Sustainable throughput.
- CPU and memory consumption.
- Allocation and communication overhead.

Do not assume native, fused, separated or parallel execution is inherently superior.

Select compositions according to configured optimization objectives and resource constraints.

Inline processing constitutes the initial comparison baseline.
