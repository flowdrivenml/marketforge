# Batch 07 implementation review

**ACCEPTABLE** after corrections. Four independent reviewers inspected each assignment against its design references and approved constraints. Each revisited the correction on a detached worktree. Original baseline `1825cd8c97c0b91d03df537d2d1a92a9862d9a31`. Original implementation `a6aac92ee975d49059567816b20ff273ce0cc871`. See [execution evidence](RESULT.md) for combined checks.

## Findings and resolutions

All five were required corrections. No open required findings.

| ID and reviewed revision | Problem and impact | Resolution and independent verification |
|---|---|---|
| C04-01 · `1cecbdb7` | Derived JSON structs also accepted positional arrays. A malformed Bitget argument could confirm a subscription. An array after a valid trade could publish both rows. | [Socket projection](../../../workshop/components/parsing/trades/src/json/socket.rs) requires named objects in the original deserialization pass. Reproduced both CLI failures before the fix. At `a6aac92e` both probes failed closed. Ten C04 tests including malformed envelopes and two paired consumer checks passed. |
| C07-01 · `b571cdec` | A product-wide resolver could attach nonpositive or wrongly denominated contract terms to an admitted liquidation. | [Liquidation admission](../../../workshop/components/admission/src/liquidations.rs) shares D12 instrument validation. At `90a3a333` mixed linear and inverse OKX cases rejected incompatible terms and accepted valid terms. Fifteen admission, sixteen observation and one Live tests plus pinned Bitget replay passed. |
| D09-01 · `9dbf2793` | A matching update could cause publication despite a ready interruption or invalid tail queued during HTTP completion. | [Replay](../../../workshop/components/recovery/src/lib.rs) drains ready events up to the first pending poll under the same deadline and replay limits. At `f7ef685f` the independent interruption probe rejected publication. Tests cover new generations, invalid data and valid follow-up updates. |
| D09-02 · `9dbf2793` | Discarding the last published position let a linked but obsolete snapshot move a stream from ID 11 to 9 after interruption. | The [bridge](../../../workshop/components/integrity/src/bridge.rs) retains the prior position through failed attempts. At `f7ef685f` the rollback probe failed closed. Catch-up, new generations and Bybit full resets passed. Review reran 51 depth component tests and one Live check. |
| E02-01 · `a628ab8f` | Malformed currency spelling could bypass pair equality or pass through an empty path. | [Instrument and path checks](../../../workshop/components/conversion/src/causal.rs) mirror Shared currency syntax. At `d917098f` thirteen conversion tests including invalid and digit-bearing codes and three combined Live cases passed. |

## Acceptance and limits

| Scope | Assessment |
|---|---|
| C04 | PASS. Static venue selection, per-subscription settings, single-pass inspection, frame atomicity, interrupted operations and independent consumers. |
| C07 | PASS. Identity history survives reconnects. Bounded policy evidence remains scoped to the source contract. |
| D09 | PASS. Bounded, generation-fenced reconciliation protects candidate state and current authority. |
| E02 | PASS. Selection uses event time and availability. Every leg binds source, policy, decision and orientation. |

Review covered local peers, existing samples and declared contracts. Successful REST bridges, negotiated fractional Gate JSON, recovery requests and reset behavior have scripted evidence. No new venue qualification, historical completeness or production performance claims follow.

## D09 scheduling revision

**ACCEPTABLE** at `3f9f5225` relative to `a79d31d8`. Independent read-only review of the incremental change and surrounding D09 logic found no remaining required corrections.

**D09-03 — Resolved.** Continuously ready input could prevent [Buffer::during](../../../workshop/components/recovery/src/lib.rs) from polling HTTP until overflow. The scheduler now polls the pinned operation after each retained or ignored item and yields after eight pending iterations. The reviewer confirmed that deadlines, capacity checks, cancellation, generation fencing and the publication boundary remain intact.

The reviewer ran all 20 recovery tests, formatting, compilation and whitespace checks. The new cases exercise sustained ready input against a local HTTP peer with a queued successor and check one operation poll per stale input through 32 items before interruption. The bound concerns polling opportunities. HTTP completion still depends on peer progress and the existing limits.
