# Connection-Specific Dispatch Specialization

## Objective

Generate minimal message classification, decoding and consumer invocation logic for each resolved connection.

Avoid universal runtime routers and unnecessary dispatch overhead.

## Specialization

Builder knows the selected subscriptions, feed variants, decoders and consumers before compilation.

### Dedicated Connection

Generate direct invocation when only one financial feed requires processing.

```rust
fn process(payload: &[u8]) -> Result<(), Error> {
    trades.process(payload)
}
```

Eliminate unnecessary feed-selection branches while preserving required message identity and control-message validation.

### Multiplexed Connection

Generate dispatch containing only the selected subscriptions.

```rust
fn process(payload: &[u8]) -> Result<(), Error> {
    match classify(payload)? {
        Trade => trades.process(payload),
        Depth => depth.process(payload),
        _ => Err(Error::UnexpectedMessage),
    }
}
```

Classification and decoding should share parsing state wherever possible.

## Dispatch Mechanisms

| Configuration | Candidate mechanism |
|---|---|
| Single subscription | Direct invocation. |
| Few subscriptions | Specialized conditional dispatch. |
| Binary message templates | Integer-based dispatch. |
| Multiple instruments | Specialized symbol or subscription-ID dispatch. |
| Large subscription sets | Generated lookup structures. |

Select mechanisms according to actual subscription composition, protocol requirements and measured performance.

Do not assume dispatch cost increases linearly with branch count.

## Constraints

- Generate only required dispatch branches.
- Avoid repeated payload parsing.
- Avoid mandatory standalone routing components, tasks and queues.
- Exclude runtime component registry lookups.
- Preserve subscription identity and protocol validation.
- Preserve ordering and financial semantics.
- Support dedicated, multiplexed and hybrid connection allocation.

## Verification

Compare generated dispatch against equivalent handwritten implementations.

Evaluate classification cost, branch behaviour, allocation, instruction count and latency using compiled-code inspection and representative benchmarks.

## Architectural Principle

Routing is generated execution wiring rather than a mandatory runtime subsystem.

Builder specializes message processing according to the resolved connection composition.

Concrete code-generation and dispatch-selection mechanisms remain TBD.
