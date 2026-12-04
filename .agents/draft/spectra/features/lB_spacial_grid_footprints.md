# lB.spatial.footprint

---

## 0. Purpose

Construct a spatial trade footprint over a predefined price grid using trade ticks only.

This feature aggregates signed traded volume into price buckets, producing a directional execution map across price levels.

No depth, open interest, or external data sources are used.

---

## 1. Mathematical Specification

### 1.1 Inputs

Trade Tick (All Trades):

\[
T_k = (t_k, p_k, v_k, s_k)
\]

Where:

- \(p_k\) — trade price  
- \(v_k > 0\) — traded volume  
- \(s_k \in \{+1,-1\}\) — aggressor side  

---

### 1.2 Price Grid

Define fixed spatial grid:

\[
\mathcal B = \{b^{(1)}, b^{(2)}, \dots, b^{(N)}\}
\]

Mapping operator:

\[
b_k = \pi(p_k)
\]

Each trade is assigned to a bucket based on execution price.

---

### 1.3 Signed Volume Aggregation

Directional footprint per bucket:

\[
V[b] =
\sum_{k}
s_k v_k \; \mathbf 1[p_k \in b]
\]

This produces net aggressive volume per price level.

Optional separation by side:

\[
V_{+}[b] = \sum_{k} v_k \mathbf 1[s_k=+1,\, p_k \in b]
\]

\[
V_{-}[b] = \sum_{k} v_k \mathbf 1[s_k=-1,\, p_k \in b]
\]

And:

\[
V[b] = V_{+}[b] - V_{-}[b]
\]

---

## 2. Detection Logic

This feature performs no structural inference.

It records where aggressive trading occurred and its direction.

Normal behavior:
- Distributed signed volume across buckets.

Directional behavior:
- Positive concentration → aggressive buyers dominant.
- Negative concentration → aggressive sellers dominant.

Failure Modes:
- Extremely thin trading → sparse buckets.
- Large bucket width → structural blur.
- Very fine bucket width → fragmentation.

---

## 3. Production Configuration

Required Inputs:
- Trade Tick (All Trades)

Update Frequency:
- Every trade event

Memory Complexity:
- O(N price buckets)

No smoothing, no decay, no hyperparameters unless externally specified.

---

## 4. Structural Data Feature Compatibility

| Structural Feature | Role | Notes |
|-------------------|------|-------|
| Trade Tick (All Trades) | Primary | Sole required input |
| Trade Tick (Liquidations) | Not Used | Liquidation flag ignored |
| Spread (scaled) | Not Used | No role |
| Visible Liquidity (Best Bid/Ask) | Not Used | Depth not consumed |
| Liquidity Withdrawal | Not Used | Not computed |
| Liquidity Provision | Not Used | Not computed |
| Open Interest Level | Not Used | Outside scope |
| Open Interest Change | Not Used | Outside scope |
| Funding Rate | Not Used | Outside scope |

---

## 5. Core Insight

This feature captures:

- Where aggressive trading occurred.
- How much net directional pressure was executed at each price.
- Side-specific execution dominance.
- Spatial distribution of trade intensity.

It is a pure execution footprint —  
a signed volume map across price without any depth interpretation.

---

## 6. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Buy Volume | \(V_{+}[b]\) | Field | Total aggressive buy volume per bucket |
| Sell Volume | \(V_{-}[b]\) | Field | Total aggressive sell volume per bucket |
| Net Signed Volume | \(V[b]\) | Field | \(V_{+}[b] - V_{-}[b]\) |
| Total Volume | \(V_{\text{tot}}[b] = V_{+}[b] + V_{-}[b]\) | Field | Absolute traded volume per bucket |

This is a spatial execution intensity map derived strictly from trades.

