# D10 — Complete Live order book composition

## Objective and dependencies

Add an independently selectable handwritten Live depth path. Compose B01, B04 and B05 with [D02](../../../workshop/components/parsing/depth/README.md), [D08](../../../workshop/components/integrity/README.md), [D09](../../../workshop/components/recovery/README.md) and [D03–D06 stores and checks](../../../workshop/components/books/README.md). Reuse applicable [C04 socket behavior](../../../engine/src/live/README.md) without a trade dependency.

## References

[WebSocket](../../design/live/networking/websocket-transport.md) §§4–6, [subscriptions](../../design/live/networking/subscription-protocol.md) §§3–8, [heartbeat](../../design/live/networking/heartbeat.md) §§2–5, [depth integrity](../../design/live/integrity/depth-integrity.md) §§2–9, [recovery](../../design/live/recovery/recovery.md) §§3, 5–8 and [order books](../../design/live/market-state/order-book.md) §§2–6, 9–11.

## Skills

`tasks` for planning only.

## Requirements

- Bind exact venue, market, instrument revision, schema, depth, cadence, units, numerical settings and store before I/O. Cover applicable JSON and eligible SBE feeds with text controls. Route once, keeping ordinary and RPI authority separate. Preserve Gate futures fractional-size negotiation on both transports.
- Distinguish bounded observations, WebSocket images, incremental reconstruction and REST-compatible bridges. Keep monotonic-only evidence separate from authority. Publish complete validated batches and changes only within known coverage. Invalidate affected state on gaps, loss or disconnection. Fence old generations and attempts through reconnect and resubscription.
- Drive the actual socket during bounded recovery. Maintain independent protocol deadlines, shared request budgets, backing allocation limits and cancellation semantics. Preserve D09 polling progress under sustained input, ready-tail validation and same-generation freshness. Define overflow, backpressure, retry exhaustion and disabled behavior.

## Acceptance criteria

- [ ] Run the executable with loopback WebSocket and HTTP peers across supported venue families. Verify exact levels, sequence, coverage and subsequent mutations for image and incremental routes, including REST and WebSocket recovery. Keep incompatible routes closed.
- [ ] Exercise stalled and interrupted operations, continuously ready deltas, malformed tails, checksum failures where applicable, resets, stale completions and reconnects. No tentative state escapes. Verify isolation of unaffected subscriptions and RPI variants.
- [ ] Replay equivalent cases through BTreeBook, both DenseBook traversals and both SortedVecBook lookups. Compare exact state and traversal within common domains. Reject incompatible ranges or capacity without clipping. Separate scripted bridges from authentic fixture evidence.

## Out of scope

Builder specialization, new storage algorithms and restoration of missed history. Apply [batch exclusions](README.md#out-of-scope).
