# lC.flow.asymmetry.flow_synced

---

# 0. Purpose

The Asymmetry Index (Flow-Synchronized) measures directional dominance between two opposing structural flow streams in continuous time.  
It produces a recursive state representing persistent one-sided pressure (e.g., aggressive buying vs selling) and is sampled at Layer A bar close.

This feature quantifies toxic flow, liquidity stress, or structural imbalance intensity.

---

# 1. Mathematical Specification

## 1.1 Definitions

Let event index \( t \) denote structural event time (tick-level or snapshot-level).

Let:

- \( A_t \ge 0 \) = Side A flow magnitude at event \( t \)  
- \( B_t \ge 0 \) = Side B flow magnitude at event \( t \)  
- Units: contracts, USD notional, or volume (must be identical for both sides)

Let:

- \( \varepsilon > 0 \) = numerical guard constant  
- Units: same as \( A_t + B_t \)

Let:

- \( \Delta F_t = A_t + B_t \)  
- Units: flow units (contracts, USD, etc.)

---

## 1.2 Instantaneous Asymmetry

Define instantaneous imbalance:

\[
i_t = \frac{A_t - B_t}{A_t + B_t + \varepsilon}
\]

Properties:

- Range: \( (-1, 1) \)
- \( i_t = 0 \) → perfectly balanced
- \( i_t > 0 \) → Side A dominance
- \( i_t < 0 \) → Side B dominance

---

## 1.3 Flow-Synchronized Recursive State

Let:

- \( \tau_F > 0 \) = flow half-life (units: flow units)

Define adaptive gain:

\[
\alpha_t = 1 - \exp\left(-\frac{\ln(2)\,\Delta F_t}{\tau_F}\right)
\]

Recursive state:

\[
AI_t = (1 - \alpha_t) AI_{t-1} + \alpha_t i_t
\]

Where:

- \( AI_t \in (-1,1) \)
- State is persistent and updated at each structural event

---

## 1.4 State Sampling Rule

Layer C runs continuously over structural streams.

At the moment a Layer A bar closes, the current \( AI_t \) is snapshotted and assigned to that bar.

No aggregation occurs inside Layer C.

---

# 2. Detection Logic

Optional regime classification:

- If \( AI_t > \theta_{high} \) → persistent Side A dominance  
- If \( AI_t < -\theta_{high} \) → persistent Side B dominance  
- If \( |AI_t| < \theta_{flat} \) → balanced regime  

Failure Modes:

- If \( A_t + B_t \approx 0 \), signal becomes noise-dominated.
- If units between \( A_t \) and \( B_t \) are mismatched, boundedness is violated.
- Extremely small \( \tau_F \) produces jittery, non-persistent state.

No additional state is introduced here.

---

# 3. Hyperparameters

| Symbol | Meaning | Range | Effect |
|--------|----------|--------|--------|
| \( \tau_F \) | Flow half-life | \( (0, \infty) \) | Controls persistence in flow units |
| \( \varepsilon \) | Numerical guard | Small positive constant | Prevents division instability |
| \( \theta_{high} \) | Dominance threshold | \( (0,1) \) | Regime classification sensitivity |
| \( \theta_{flat} \) | Neutral threshold | \( (0,1) \) | Balanced regime sensitivity |

All decay constants must be defined here.

---

# 4. Production Configuration

**Required Inputs:**

- Two nonnegative opposing flow magnitudes per update \( (A_t, B_t) \) with identical units.
  - Examples: buy vs sell trade flow, bid vs ask withdrawals, bid vs ask provision, long vs short liquidations.
- The operator requires that \(A_t\) and \(B_t\) represent the same *type* of quantity (e.g., both contracts, both notional).
  Mixed units invalidate boundedness and comparability.

For bucketed (depth-derived) products:

- `mode: reduced` MUST define a `bucket_scope` and `reduce` rule to map bucket vectors into scalar \(A_t, B_t\).
- `mode: bucketwise` treats each bucket index as its own stream and maintains one state per bucket; outputs must include `bucket_idx`.

---

**Update Frequency:**

- Event-driven, updated on each structural update of the underlying product stream.
- This operator is flow-synchronized: persistence is controlled by cumulative flow \(\Delta F_t = A_t + B_t\), not clock time.

No internal resampling occurs inside Layer C.

---

**Warmup Requirements:**

- Recommended cumulative flow \(\sum \Delta F_t \ge 5\tau_F\) before treating \(AI_t\) as stable.
- Warmup is defined in flow units, not event count and not time.

---

**Numerical Guards:**

- Enforce \(\varepsilon > 0\).
- Enforce \(A_t \ge 0\), \(B_t \ge 0\).
- If \(A_t + B_t\) is extremely small, the instantaneous imbalance \(i_t\) becomes noise-dominated; implementations MAY skip updates when \(\Delta F_t < F_{\min}\) (optional) to avoid injecting noise.
- Clamp \(\alpha_t\) into \([0, 1]\) to protect against overflow / invalid inputs.

---

**Memory Complexity:**

- `mode: scalar` and `mode: reduced`:
  - O(1) — stores a single scalar state \(AI_t\).
- `mode: bucketwise`:
  - O(K) — stores one scalar state per active bucket index in scope.

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Aggressive buy vs sell flow |
| Trade Tick (Liquidations) | Derived | Long vs short liquidation imbalance |
| Visible Liquidity | Context | If applied to liquidity replenishment |
| Liquidity Withdrawal | Primary | Bid vs ask withdrawal comparison |
| Liquidity Provision | Primary | Bid vs ask provision comparison |
| Open Interest Change | Primary | New longs vs new shorts |
| Funding Rate | Not Used | Not a two-sided flow process |

---

# 6. Core Insight

The Asymmetry Index measures whether the market is a fair contest or structurally one-sided.

Rising positive values indicate sustained dominance of Side A (e.g., aggressive buyers overwhelming sellers).

Rising negative values indicate sustained dominance of Side B.

Values near zero indicate balanced flow and competitive two-sided interaction.

Extreme values imply toxic flow conditions where liquidity providers may face adverse selection risk.

Persistent asymmetry suggests regime pressure rather than isolated bursts.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Asymmetry State | \( AI_t \) | State | Recursive flow-synchronized asymmetry level |
| Instantaneous Imbalance | \( i_t \) | Scalar | Event-level signed imbalance |
| Adaptive Gain | \( \alpha_t \) | Scalar | Flow-scaled update coefficient |


