# Trade and Liquidation Integrity Composition

## 1. Protocol Constraints

Integrity compatibility is determined by native feed contracts.

| Property | Protocol-defined constraint |
|---|---|
| Identity | Numerical, opaque, composite, aggregate or unavailable. |
| Identity scope | Instrument, market, stream or exchange-defined domain. |
| Ordering | Consecutive, monotonic, cross-sequence or unsequenced. |
| Coverage | Complete, aggregated, sampled, bounded or unverified. |
| Recovery | Supported historical acquisition and reconciliation capabilities. |

These properties are compatibility constraints, not freely selectable optimization parameters.

## 2. Composition Patterns

| Native contract | Compatible integrity implementation |
|---|---|
| Strictly ordered unique numerical identities | High-water mark. |
| Consecutive numerical identities | High-water mark with discontinuity detection. |
| Numerical identities with bounded reordering | Bitmap window or bounded hash window. |
| Opaque or composite identities | Bounded hash window. |
| Conflicting identity detection required | Content-aware identity tracking. |
| Cross-sequence metadata | Protocol-compatible regression and equality checks. |
| No reliable identity | No identity-based deduplication. |
| Optional integrity disabled | Zero-sized disabled policies. |

Combine compatible policies where multiple guarantees are required.

Do not infer identity or continuity guarantees from numerical representation alone.

## 3. Selectable Parameters

- Enabled integrity capabilities.
- Compatible deduplication implementation.
- Identity representation.
- Retention capacity and eviction policy.
- Maximum batch size.
- Conflict-detection policy.
- Coverage evaluation policy.
- Integrity response policy.

The end user determines required guarantees. Builder selects compatible implementations and parameters without weakening those guarantees.

## 4. Static Specialization

- Eliminate unused identity and sequence extraction.
- Eliminate unused metadata storage and integrity state.
- Exclude disabled checks and response machinery.
- Share identity lookup and ordering computations where equivalent.
- Discard metadata after its final required consumer.
- Avoid redundant allocations, synchronization and dynamic dispatch.

Do not impose a universal integrity controller.

## 5. State Ownership

Maintain independent state for each authoritative identity domain.

Reuse integrity state across consumers only when identity scope, admission semantics, retention requirements and lifecycle are compatible.

Preserve applicable integrity history across reconnections.

Coordinate generation transitions and recovery without accepting obsolete results.

## 6. Recovery Compatibility

Resolve recovery compatibility independently of integrity detection.

Do not generate recovery paths for unsupported historical endpoints or unverifiable reconciliation contracts.

Preserve native aggregation, sampling and coverage limitations.

## 7. Selection Evidence

Compare implementations under equivalent integrity guarantees using Workshop conformance and benchmarking evidence.

Evaluate processing latency, memory consumption, allocation frequency, identity lookup and eviction costs.

Reject incompatible compositions before execution.

See [Trade and Liquidation Integrity](../../live/Integrity/trade-liquidation-integrity.md).
