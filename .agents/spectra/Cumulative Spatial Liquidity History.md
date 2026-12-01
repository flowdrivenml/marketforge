### Cumulative Spatial Liquidity History

Aggregate liquidity can remain stable while individual price levels experience substantial churn. Periodic order book sampling may completely miss these dynamics.

**Architectural principles:**

- Process every available market event sequentially.
- Decouple event processing from feature sampling.
- Maintain a cumulative historical state for each price level, including depleted levels.
- Support time-based, event-based and threshold-based sampling.

**Price-level state:**

- Current liquidity and cumulative additions/removals.
- Executed volume and estimated cancellations.
- Level births, deaths and replenishment.
- Level lifetime, occupancy and persistence.
- Liquidity variability and turnover.

**Spatial representations:**

- Absolute price map for historical liquidity memory.
- Relative price map for liquidity dynamics around the mid-price.

**Temporal memory:**

- Cumulative statistics.
- Rolling windows.
- Exponentially decaying statistics.
- Multiple temporal scales.

**Core principle:** Sampling determines when features are emitted, not which market events are processed.

This architecture preserves observable microstructure dynamics while allowing flexible feature extraction and alternative bar construction.

**Limitation:** Native L2 feed resolution determines what can be observed. Individual order lifetimes and activity hidden by exchange-side batching cannot be reconstructed reliably.
