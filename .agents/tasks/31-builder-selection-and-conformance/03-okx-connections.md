# 03 — H03.7 Choose shared or dedicated OKX trade connections

**Verified on local main.** See the [execution evidence](RESULT.md#acceptance).

## Objective and dependencies

Extend the two-symbol allocation choice to OKX spot JSON `trades`.
B04, C04, C06, H03.4 and T06.3 are available. The [trade export](../../../workshop/components/declarations/examples/registry/trades.rs)
already prepares one and two OKX bindings. The allocation guards and
[historical reader](../../../forge/tui/build_inventory.py) restrict
multi-owner requests to Bitget. Start independently.

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#5-two-okx-trade-subscriptions)
  §§1–1.2, 5 and [compatibility](../../design/workshop/builder/COMPATIBILITY.md)
  §§1, 2.2, 3, 6.
- [Builder](../../design/workshop/builder/DESIGN.md) §§6.2–6.2.1, 8.5,
  10.2–10.6, 11.5–11.6, [subscription](../../design/live/networking/subscription-protocol.md)
  §§3–6.1 and [TUI](../../design/workspace/TUI.md) §§16.2–16.5.

## Skills and ownership

Use [batch skills](README.md#skills) with Python, Rust, protocol lifecycle,
differential and headless checks. Own `Trades` allocation validation in
`plan.py`, [trade_choice.py](../../../workshop/builder/trade_choice.py),
Forge trade topology recognition and their tests. Own an OKX peer under
`engine/src/live/tests/combined/` and its [test entry](../../../engine/src/live/tests/live_trades.rs).
Keep `combined/generated.rs` with 06. Reuse existing generation and launcher.

## Requirements

Permit `one_connection` and `dedicated` for exactly two distinct native
base symbols on `feed="okx"` under §5. Validate every concrete alternative
and its actual ordered groups. Preserve explicit isolation, ceilings,
preferences, canonical evidence checks and fresh re-resolution. Keep
the existing shared entry contract and dedicated loopback guard. Extend
historical inspection narrowly. Exclude `okx-all`, derivatives, SBE and
trios from the extension. Never dial the catalog or infer venue capacity.

## Acceptance criteria

- [x] For BTC-USDT and ETH-USDT verify groups `((0, 1),)` and `((0,), (1,))`,
  one versus two sockets, one writer and four lines. Isolation selects
  dedicated when allowed. One socket plus isolation or three lines
  admits neither. Check ties, preferences, duplicate symbols, conflicting
  decoder types, unsupported routes and stale losing evidence.
- [x] Match generated releases to handwritten C04 peers by native request.
  Reverse acknowledgments, fence early data and check exact scales,
  group count, source, logical indices, atomic malformed-tail refusal,
  independent caps and shared exhaustion before final confirmation.
- [x] Reject wrong ID and sibling argument. Check local zero on logical
  one, sibling cancellation, no success summaries and joint drain.
  Refuse non-loopback dedicated invocation through both entry points.
- [x] Compare real receipt topology in Forge without running artifacts.
  Keep invalid and legacy controls. Run the new driver via pytest,
  affected `test_allocation.py`, `test_trade_choice.py`, Bitget dedicated
  and hybrid controls and `test_build_inventory.py` / `test_build_views.py`.
  Supply C with receipts and the Rust test selector.
