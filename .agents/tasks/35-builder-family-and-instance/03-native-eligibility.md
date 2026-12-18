# 03 · Establish the native allocation boundary

**Verified on local main.** See the [execution evidence](RESULT.md).

**H03. Dependency-ready witness; broader allocation requires a decision.** Own the H03 evidence in this assignment and narrowly scoped native subscription controls if one of the assertions below is missing. No shared Builder schema, exporter or generator edits. Use [Builder DESIGN §§6.2, 6.12](../../design/workshop/builder/DESIGN.md) and [dispatch specialization §§1, 5](../../design/workshop/builder/dispatch-specialization.md).

- [x] Trace `exchanges/src/okx.rs` under `workshop/components/connectivity`, subscription `Plan::new`, the Registry trade declaration and Live native preparation. Exercise the existing protocol test `local_and_native_limits_and_incompatible_selections`. From the same native catalog, establish that each OKX spot singleton can be prepared, identify its actual endpoint/request and record the precise reason the combined group fails. Use the existing public trades and business trades-all feeds. They have different financial semantics. Preserve both intents.
- [x] Cross-check the current Builder input and candidate path in `trade_choice.py` and `plan.py`: a homogeneous same-feed pair can be allocated, the mixed endpoint witness cannot be expressed as that request. Preserve the existing generated OKX pair allocation, dispatch indices, deadlines and sibling cancellation as the positive control. Reuse its targeted selector. Distinguish a caller's 77/118-byte boundary, native request splitting and native inability to share a socket.
- [x] Record what the witness proves at each layer. Do not add a catch-all fallback for native failures, artificial long symbols or a synthetic max-count policy. Without representative allocation through the generated entry point H03 stays at 0.75. Route any requested extension to the decision in the batch README.

## Execution evidence

The native catalog independently prepared both OKX spot JSON singletons. Grouped trades on BTC-USDT used `wss://ws.okx.com/ws/v5/public`, while individual trades on ETH-USDT used `wss://ws.okx.com/ws/v5/business`. Each produced a subscribe request with ID 1, its selected channel and its selected instrument. With the same settings, the two distinct instruments together returned `Error::Profile`. Both resolved successfully with the same encoding. The URL equality check in `Plan::new` rejects the second route. Registry's trade declaration calls Live's `prepare`, which invokes that same native constructor.

Builder's `Trades.feed` applies to the whole request. Its `okx_pair` allows spot JSON public trades for two base instruments, and `TradeRequest` offers only supported homogeneous candidates. The existing generated comparison exercises a shared socket and dedicated sockets for that same intent. A caller's outbound 77/118-byte boundary prunes a candidate on local resource policy, while the Bybit spot 11-item control splits two requests on one plan. Neither accounts for this OKX mixed-endpoint refusal.

The exact native selector in `marketforge-subscription --test protocol` passed (1 selected, 10 filtered). Targeted Clippy with warnings denied and Rustfmt passed. The generated positive control is `test_okx_pair.py::test_releases`, which invokes `generated::pair::okx_pair::allocations` with both generated binaries and requires one passing case. See the combined B execution record for its integrated runs.

H03 remains 0.75. An end-to-end allocator change would need an approved representative scope and an input preserving each consumer's financial intent. This witness changes only the native protocol test. Skills applied were tasks, testing, local Git and documentation against the design sections above.
