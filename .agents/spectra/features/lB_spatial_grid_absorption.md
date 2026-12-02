# lA.spacial.grid.absorption

---

## 0. Purpose

Aggregate microstructure absorption derived strictly from Trade Tick (All Trades) and Depth (best bid/ask price and size) into discrete price buckets.

Absorption scoring logic is fully defined in:

`lC.flow.absorption.ewma`

This feature only performs spatial aggregation of that signal.

No other data sources are used.

---

## 1. Mathematical Specification

### 1.1 Inputs (Strict)

From `lC.flow.absorption.ewma`:

- Absorption intensity
  \[
  \mathcal A_{s,k}
  \]

- Defended price location
  \[
  p^\star_{s,k}
  \]

Where:

- \(s \in \{+1,-1\}\)
- Events originate only from:
  - Trade ticks \((p_k, q_k, s_k, t_k)\)
  - Best bid/ask price and size updates

---

### 1.2 Price Bucket Grid

Define fixed bucket set:

\[
\mathcal B = \{b^{(1)}, b^{(2)}, \dots, b^{(N)}\}
\]

Mapping operator:

\[
b_k = \pi(p^\star_{s,k})
\]

Each defended quote level is assigned to one bucket.

---

### 1.3 Bucket Accumulation

For bucket \(b\) and side \(s\):

\[
A_s[b] =
\sum_{k}
\mathcal A_{s,k}
\mathbf 1[p^\star_{s,k} \in b]
\]

If running continuously with decay:

\[
A_{s,k}[b] =
\gamma^A_k A_{s,k-1}[b]
+
\mathbf 1[b = \pi(p^\star_{s,k})]\mathcal A_{s,k}
\]

Decay parameter is inherited from `lC.flow.absorption.ewma`.

No additional smoothing is introduced here.

---

## 2. Detection Logic

This layer performs no detection.

It only aggregates absorption intensity spatially.

Behavior:

- If no absorption → bucket values remain near zero.
- If sustained defense → specific buckets accumulate intensity.
- If quote yields → decay reduces stored intensity over time.

Failure Modes:

- Bucket width too coarse → loss of structural resolution.
- Bucket width too fine → noisy fragmentation.

---

## 3. Production Configuration

Required Inputs:
- Absorption intensity stream
- Defended price localization

Update Frequency:
- Every absorption event

Memory Complexity:
- O(N buckets per side)

No additional hyperparameters.
All dynamic behavior inherited from parent feature.

---

## 4. Structural Data

This feature is computed directly from Trade Tick (All Trades) and Depth (best bid/ask price and size).
All other structural sources are not used.

| Structural Feature | Role | Notes |
|-------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \((p_k,q_k,s_k,t_k)\) for aggressive flow and localization |
| Trade Tick (Liquidations) | Not Used | Excluded; liquidation flag not ingested |
| Spread (scaled) | Derived | Optional diagnostic only; not required for computation |
| Visible Liquidity (Best Bid/Ask) | Primary | Provides \((b_k,a_k,B_k,A_k)\) for stickiness and depletion |
| Liquidity Withdrawal | Not Used | Not computed or consumed |
| Liquidity Provision | Not Used | Not computed or consumed |
| Open Interest Level | Not Used | Outside microstructure scope |
| Open Interest Change | Not Used | Outside microstructure scope |
| Funding Rate | Not Used | Outside microstructure scope |

---

## 5. Core Insight

This feature captures:

- The exact price levels where absorption occurred.
- The accumulated defensive effort at each level.
- Side-specific structural defense (bid vs ask).
- The spatial persistence of defended zones.

It is a pure spatial projection of absorption derived exclusively from trade ticks and depth.

---

## 6. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Bucketed Bid Absorption | \(A_{-}[b]\) | Field | Accumulated bid-side absorption per bucket |
| Bucketed Ask Absorption | \(A_{+}[b]\) | Field | Accumulated ask-side absorption per bucket |
| Net Absorption | \(A_{\text{net}}[b] = A_{+}[b] - A_{-}[b]\) | Field | Directional structural imbalance |
| Total Absorption | \(A_{\text{tot}}[b] = A_{+}[b] + A_{-}[b]\) | Field | Absolute structural defense intensity |

---

### What Is Stored Inside Each Bucket

Each bucket contains:

- Cumulative absorption intensity.
- Integrated aggressive pressure absorbed at that price.
- Side-separated defensive effort.
- Decaying structural memory of defended liquidity.

No external contextual variables are embedded.

This is a pure trade-and-depth-derived absorption footprint across price.

