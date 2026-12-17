# 02 · Select connections by relationships between subscriptions

**Verified on local main.** See the [execution result](RESULT.md).

H03. Own `workshop/builder/trade_choice.py` and its focused tests. Read [allocation §3 and request bytes §9](../../design/workshop/builder/COMPATIBILITY.md) and [dispatch §§3–5](../../design/workshop/builder/dispatch-specialization.md). Use the [batch constraints](README.md).

Today `require_isolated` demands a singleton. An application can require two streams to be on different sockets while allowing either to share a third. Accept optional same-owner and different-owner pairs of original logical positions. Evaluate the caller's permitted partitions using the actual `Trades.groups` for each alternative. Include the violated relation and positions in the refusal. Keep generation and physical layout identity with the concrete plan.

- [x] Normalize pair order and list order. Refuse invalid indices, booleans, self-pairs, duplicates and a pair directly required both ways. Valid constraints with no permitted partition yield an incompatible decision. Omitted constraints preserve existing decision bytes.
- [x] For Bitget A/B/C, separating A and B admits the two appropriate hybrids and dedicated trio when permitted. Also requiring A with C leaves just the hybrid isolating B. Without a preference, preserve ambiguity among admitted alternatives. Check legacy singleton isolation, sockets, output limits and request bytes conjunctively.
- [x] On the existing OKX pair the shared request requires 118 bytes and dedicated requires 77. A co-location demand at 77 bytes admits neither. With separation and sufficient sockets, construct the ordinary dedicated receipt. Change a relation or losing-owner evidence and refuse stale import/build. Run affected trade-choice, request-bytes and OKX differential controls. No new layout, native routing rule or venue quota.
