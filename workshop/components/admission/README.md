# Trade and liquidation admission

`marketforge-admission` checks one authoritative stream at a time. Core depends only on the [SDK](../../sdk/src/admission.rs). Enable `trades` for [C03](../parsing/trades/README.md#normalization) or `liquidations` for [D12](../parsing/observations/README.md). Live selects the optional [typed consumer](../../../engine/src/live/tests/admission.rs).

## Binding and coverage

Construct a `TradeGate` from the exact route and instrument, including revision and contract terms. Pass a validated C03 `detailed()` batch and its acquisition generation to `admit`. A successful result contains one decision per native ordinal. Publish only accepted ordinals after the entire call succeeds. With all optional checks disabled, use `check` directly on a normalized batch without metadata or allocation for decisions. C03 still validates the frame.

Keep a gate across reconnects using strictly increasing generations. Older and unannounced generations cannot mutate the gate. Reconnect preserves the financial baseline, retention and any suspension. Create a fresh gate when the authoritative domain changes. Do not mix independent sources or assume a common identity space between REST and streaming.

| Stream | Identity and available order evidence |
| --- | --- |
| [Binance](https://raw.githubusercontent.com/binance/binance-spot-api-docs/master/web-socket-streams.md) | Numeric individual and aggregate IDs have separate gates. Raw and combined envelopes of the same stream share history. Aggregate member bounds remain content. |
| [Bybit](https://bybit-exchange.github.io/docs/v5/websocket/public/trade) | Opaque trade ID. Optional cross-sequence check allows equality across rows and messages. |
| [Bitget](https://www.bitget.com/docs/uta/websocket/public/New-Trades-Channel) | Execution ID, separate from link ID. Spot and each product including USDC stay scoped. Canonical unsigned decimal strings can match numeric SBE IDs. Other text stays opaque. No monotonicity assumption. |
| [OKX](https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-trades-channel) | Grouped last ID and individual trade ID have distinct scopes. Count and source describe the group. Grouped seqId may repeat. |
| [Gate spot](https://www.gate.com/docs/developers/apiv4/ws/en/) | Use growing per-pair id_market. The optional market-range check requires ranges ending at that ID when present. A jump gives suspicion only. No completeness claim for filtered, unified or aggregated data. [Futures](https://www.gate.com/docs/developers/futures/ws/en/) use contract-scoped IDs with canonical decimal matching as for Bitget. |
| Existing C03 REST pages | Retain exact route, market, symbol and identifier. No ordering or cross-route equivalence assumed. |

`LiquidationGate` consumes a D12 frame with independent numerical settings and an authoritative instrument resolver. Resolve every actual symbol, including on product-wide [Bitget](https://www.bitget.com/docs/uta/websocket/public/Liquidation-Channel) and OKX inputs. OKX contract orientation comes from the resolved instrument. Native admission accepts absent terms. Any supplied multiplier must be positive and denominated in base for linear contracts or quote for inverse contracts. All supported liquidation projections lack proven stable keys. Preserve repeated observations and D12 reporting semantics, including latest order, largest per direction, [500 ms reports](https://bybit-exchange.github.io/docs/v5/websocket/public/all-liquidation), bounded pages and public orders. Neither a sample interval nor equal values prove loss or duplication. Interval totals are outside this order projection.

## Selection and failure

- `NoDeduplication` and `Unordered` are zero-sized. Explicit candidate identities still undergo shape checks. The disabled policy accepts up to 65,535 bytes of text per supplied key and retains none.
- `HighWaterMark` requires growing numeric IDs. Only equality with the retained maximum proves a repeat. `BitmapWindow` retains a configurable numeric interval and permits reordering inside it. Older IDs have unknown membership.
- `HashWindow` retains exact numeric, text or two-part keys with FIFO or least-recently-accepted eviction. Configure key bytes and entry count. Numeric keys require eight bytes. After eviction a miss has unknown historical membership. An identity-only duplicate says nothing about content equality.
- `ContentAwareWindow<TradeContent>` checks exact selected evidence, including event nanoseconds, aggressor, price, quantity, unit, group, links and flags. One native or converted destination is supported within exact Decimal range. Each retained auxiliary string is bounded by the key limit. Changed optional metadata availability or token spelling can conflict under this strict projection. Keep the projection consistent. Receipt clocks and cross-sequences do not participate. Hash collisions still require key and proof equality.
- Configure a positive maximum batch size. Comparisons see all retained pre-batch evidence plus staged identities, even if the commit will evict a key. Policy errors commit no identities, baselines or outputs. Staging is bounded by batch size. Reported conflicts preserve original evidence. Suppression requires a retained or in-batch duplicate.
- `ReportAndContinue` admits flagged rows. `DiscardDuplicate` suppresses repeats and rejects conflicts. `RejectInvalid` also rejects regressions and discontinuities. `SuspendAdmission` blocks until explicit resolution and current-generation resume. `RequestRecovery` falls back to suspension without applicable authority. No built-in venue binding promises consecutive allocation or recovery. The lower-level `Gate` requires the caller to establish its domain, contract and bounded proof type. Consecutive continuity and confirmed gaps apply only to explicitly attested adjacent sequence positions. Their tests use a scripted source. Recovery execution belongs to the caller.

Use `Gate::suspend` to record an external interruption on the current
generation without inferring an ID gap. [Offline trade recovery](../trade-recovery/README.md)
stages a full batch on a clone of the suspended gate after establishing a
compatible join in tests. It keeps the original gate until delivery succeeds.
Native Binance spot streams remain in separate identity domains.

## Verification

The admission contract revision 1 uses [shared numeric, atomicity and policy checks](tests/contract.rs), [C03 cases](tests/trades.rs) and [D12 wildcard cases](tests/liquidations.rs). Run from the workspace root.

~~~sh
cargo test --locked -p marketforge-admission --all-features
cargo test --locked -p marketforge-live --features admission --test admission
cargo run --locked -p marketforge-admission --all-features --example verify_admission -- "$HOME/.local/share/marketforge/fixtures"
cargo test --locked --release -p marketforge-admission --lib profile -- --nocapture
~~~

[Offline replay](examples/verify_admission.rs) pins three Bitget frames. Repeats and generation changes are scripted. Retain all [D12 gaps](../parsing/observations/COVERAGE.md). The [bounded diagnostic](src/history/profile.rs) compares FIFO and bitmap retention only on equivalent dense increasing keys, including one repeat per batch. It reports 512 latency samples per operation, inline bytes and occupied heap payload bytes excluding allocator overhead, spare capacity, hash control bytes and temporary staging. Timer overhead affects short operations. These measurements establish no production throughput guarantee.
