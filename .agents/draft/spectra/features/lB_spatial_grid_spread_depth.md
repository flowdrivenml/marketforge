# lA.spatial.grid.spread

---

## 0. Purpose

Aggregate quoted spread into discrete price buckets using bar-end (or bar-local) spread snapshots.  
This feature produces a spatial field of liquidity tightness by mapping each bar’s spread observation to the current near-touch price bucket.

It is a spatial projection of spread only.  
No depth beyond best bid/ask is required.

---

## 1. Specification (Bucketed Spread)

### 1.1 Inputs (Strict)

Per bar \(B\) at bar end time \(t_B\):

- Best bid/ask prices:
  - \(P^b_{t_B}\), \(P^a_{t_B}\)

Derived:

- Spread:
  - \(\mathrm{Spr}_B = P^a_{t_B} - P^b_{t_B}\)

- Mid:
  - \(m_B = (P^a_{t_B} + P^b_{t_B})/2\)

---

### 1.2 Price Bucket Grid

Define fixed bucket set:

\[
\mathcal B = \{b^{(1)}, b^{(2)}, \dots, b^{(N)}\}
\]

Map the bar to a bucket by mid:

\[
b_B = \pi(m_B)
\]

---

### 1.3 Bucket Accumulation

For each bar, assign the observed spread to its mapped bucket.

Two standard storage modes:

**(A) Last-Value Per Bucket (snapshot map)**  
\[
S[b_B] \leftarrow \mathrm{Spr}_B
\]

**(B) Half-Life Smoothed Per Bucket (state map)**  
\[
S_B[b] = \gamma_B S_{B-1}[b] + \mathbf 1[b=b_B]\,(1-\gamma_B)\,\mathrm{Spr}_B
\]

If used, half-life decay is inherited from the parent state feature:

`lC.state.ewma.spread_depth`

No new smoothing rules are introduced here.

---

## 2. Detection Logic

This layer performs no detection.

It only aggregates spread spatially.

Behavior:

- Tight markets → low values near active buckets.
- Wide markets → elevated values in the active price region.
- Regime shifts → migration of higher/lower spread values across buckets as price moves.

Failure Modes:

- Buckets too coarse → spread regimes blur across price.
- Buckets too fine → sparse field with discontinuities.

---

## 3. Production Configuration

Required Inputs:
- Best bid/ask prices per bar (bar-end snapshot)

Update Frequency:
- Once per bar

Memory Complexity:
- O(N buckets)

No additional hyperparameters beyond bucket grid definition and any inherited decay.

---

## 4. Structural Data

This feature is computed directly from best bid/ask prices (L1).

| Structural Feature | Role | Notes |
|-------------------|------|-------|
| Trade Tick (All Trades) | Not Used | Spread is quoted, not traded |
| Trade Tick (Liquidations) | Not Used | Not ingested |
| Spread (scaled) | Primary / Derived | Spread computed from best bid/ask; scaling optional upstream |
| Visible Liquidity (Best Bid/Ask) | Primary | Provides \(P^b_{t_B}, P^a_{t_B}\) |
| Liquidity Withdrawal | Not Used | Not computed |
| Liquidity Provision | Not Used | Not computed |
| Open Interest Level | Not Used | Outside scope |
| Open Interest Change | Not Used | Outside scope |
| Funding Rate | Not Used | Outside scope |

---

## 5. Core Insight

This feature captures:

- Where (in price space) spreads are widening or tightening.
- Spatial localization of liquidity regime (tight vs stressed).
- A lightweight liquidity context field aligned with the active trading region.

It is a pure spatial projection of quoted spread across price buckets.

---

## 6. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Bucketed Spread | \(S[b]\) | Field | Spread value assigned/accumulated per bucket |
| Bucketed Smoothed Spread (if enabled) | \(S^{\text{hl}}[b]\) | Field | Half-life smoothed spread state per bucket |

