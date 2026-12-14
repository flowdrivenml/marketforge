# Whole-message ordering

The optional Live feature `ordering` makes these components available to handwritten consumers. No component owns an executor, task, channel, socket or clock. The caller binds stable source indices to subscriptions, fences retired producers and chooses a timestamp for each whole message. Preserve the native precision and the original local availability coordinate. Releasing a frame later never updates either coordinate.

## Guarantees

| Selection | Ordering and progress |
|---|---|
| `direct` | Caller order, including borrowed messages. No retention, validation or cross-source guarantee. |
| `Strict` | One head per open source. Shared K-way selection orders by projected nanoseconds, source index, generation and ordinal. Silence blocks selection indefinitely. Only call `finish` after consuming the source's final head. |
| `Window` | Fixed FIFO per source with a linear scan of available heads. Select the least projected timestamp, then optional original availability, then source index. Deadlines can override this order. |

Both buffered adapters require strictly increasing `(generation, ordinal)` and `(availability.ns, availability.ordinal)` within each source. A newer generation may restart ordinals. Old admitted frames remain FIFO. Cancel and discard a queue if its retained outputs cease to be valid. Consumers must recheck current authority before applying state.

Project either the event timestamp or the local availability nanoseconds. The latter requires one clock domain. Event stamps must align to their precision. Strict also requires a lossless conversion of the projected timestamp to signed 64-bit nanoseconds. Its nondecreasing order applies to accepted message keys, with source regressions rejected. This does not establish synchronized venue clocks, completeness or chronology of individual rows within frames.

## Window policies

- Set `validate_time` to reject projected time regressions on admission. Disabling it preserves source FIFO even across regressions.
- `Immediate` considers available heads. `ActiveHeads` waits for every open non-idle source. An empty source becomes inactive when the elapsed time since start or last admission reaches `idle_ns`. A successful push resumes it. Inactivity never implies exhaustion.
- `advance` declares a nondecreasing exclusive watermark in projected nanoseconds. A head strictly below it may be released without waiting for other sources. The `Watermark` gate requires this condition until a deadline or final drain. Previously queued messages remain eligible. Advancing the frontier depends on external evidence.
- Supply monotonic nanoseconds on admission and polling. Construction and admission reject unrepresentable idle deadlines. Admission also rejects wait deadlines beyond the clock range, returning the message without advancing time. Poll repeatedly until pending. At or after `max_wait_ns` from admission, the oldest expired admission wins even on ties. The bound assumes timely polling and downstream progress. Closing all sources permits a final drain. Only an empty, fully closed window returns exhaustion.
- Messages admitted below the watermark or selected behind the greatest delivered key are returned intact as `Late` or `Rejected`. Both outcomes consume that queue entry. The latter excludes the message from delivery. These policies provide no unconditional global chronology.

## Ownership and checks

The configured source count and per-source capacity bound inline storage. Implement `Retained` for the actual payload to charge all nested allocations by capacity, including backing owners of any subviews. Keep allocations fixed during retention. A byte or slot limit returns the complete unadmitted message for retry or explicit failure. Budget enough bytes for all required heads or admission may stall. Handle rejected depth updates as discontinuities where required by the feed.

The Shared package compiles the existing merge source independently. Lab retains its original module so its inherent domain methods on `MergeKey` keep working. Avoid crossing package boundaries with these distinct Rust types.

| Requirement | Offline evidence |
|---|---|
| E01.1 projection, ranks and source order | `tests/order.rs` checks Shared, a hand-ordered witness and both adapters. |
| E01.2 admission and release | Controlled clocks, watermark equality, deadline ties, idle resumption, retention, retries and final drain in the same suite. |
| E01.3 atomicity and causality | Live `tests/ordering.rs` uses two local C04 peers, a Bybit depth snapshot and an E02 query across reversed release and knowledge order. |

```sh
cargo test --locked -p marketforge-merge-core -p marketforge-ordering
cargo test --locked -p marketforge-live --features ordering,live-trades,decode,causal --test ordering
cargo run --locked --release -p marketforge-ordering --example ordering_cost
```

Run the last command in an isolated measurement window. It measures selection alone and admission through complete delivery for four continuously replenished sources with one inline two-value frame per slot. Both configurations require all heads, validate time, use rank ties and disable deadlines, inactivity and watermarks. Each phase checks 25,000 outputs against an independent sequence. B10 HDR estimates include clock overhead. This synthetic workload excludes decoding, sockets and initialization.
