# lC.impact.kyle_lambda.rls

---

# 0. Purpose

Kyle-type Impact Coefficient \( \lambda \) measures instantaneous price sensitivity to signed order size.

It estimates how much price changes per unit of signed traded volume, serving as a direct proxy for market depth and effective liquidity.

This operator uses trades only (plus a price series for returns).  
Layer C accumulates signed flow per bar and updates an adaptive regression at each Layer A bar close.

Half-life adaptation is mandatory.

---

# 1. Mathematical Specification

## 1.1 Trade-Level Signed Volume

For each trade \( t \):

- \( p_t > 0 \) = trade price  
- \( V_t \ge 0 \) = trade size  
- \( b_t \in \{-1,+1\} \) = aggressor flag  

Define signed volume:

\[
q_t = b_t V_t
\]

Units: contracts or shares (must remain consistent)

---

## 1.2 Bar Aggregation

Let \( B \) denote the current Layer A bar interval.

Define bar-level signed volume:

\[
Q_B = \sum_{t \in B} q_t
\]

Units: contracts (or shares)

Let \( \tilde p_B \) be reference price at bar close (e.g., mid-price).

Define bar price change:

\[
\Delta p_B = \tilde p_B - \tilde p_{B-1}
\]

or log-return:

\[
r_B = \log(\tilde p_B) - \log(\tilde p_{B-1})
\]

Choice must be fixed in production. Units must remain consistent.

---

## 1.3 Kyle Linear Impact Model

Specification:

\[
\Delta p_B = \lambda_B Q_B + \varepsilon_B
\]

or equivalently (log-return version):

\[
r_B = \lambda_B Q_B + \varepsilon_B
\]

Where:

- \( \lambda_B \) = impact coefficient (price change per unit signed volume)
- \( \varepsilon_B \) = regression residual

Units of \( \lambda_B \):

- (price units) per contract  
- or (log-return units) per contract  

---

## 1.4 Mandatory Half-Life Adaptation (RLS)

Let:

- \( h_\lambda > 0 \) = regression half-life  
- Units: bars  

Define forgetting factor:

\[
\lambda_f = 2^{-1/h_\lambda}
\]

Half-life is mandatory.

Define regression state:

- \( \hat{\lambda}_B \in \mathbb{R} \)
- \( P_B \in \mathbb{R} \) (scalar covariance, since single regressor)

Initialize at \( B = k \):

- \( \hat{\lambda}_k \)
- \( P_k > 0 \)

For \( B > k \):

Gain:

\[
K_B = \frac{P_{B-1} Q_B}{\lambda_f + Q_B^2 P_{B-1}}
\]

Prediction error:

\[
e_B = \Delta p_B - \hat{\lambda}_{B-1} Q_B
\]

Coefficient update:

\[
\hat{\lambda}_B =
\hat{\lambda}_{B-1}
+
K_B e_B
\]

Covariance update:

\[
P_B = \frac{1}{\lambda_f}\left(P_{B-1} -
K_B Q_B P_{B-1}
\right)
\]

---

## 1.5 State Sampling Rule

Layer C accumulates \( Q_B \) intra-bar.

At bar close:

1. Compute \( \Delta p_B \)
2. Update RLS state
3. Snapshot \( \hat{\lambda}_B \)

No rolling window is permitted.

---

# 2. Detection Logic

Not applicable.  
This is a continuous liquidity estimator.

---

# 3. Hyperparameters

| Symbol | Meaning | Units | Effect |
|--------|----------|--------|--------|
| \( h_\lambda \) | Regression half-life | bars | Controls adaptation speed |
| \( k \) | Warmup bars | bars | Minimum stable initialization |
| \( \gamma \) | Initial covariance scale | unitless | Sets \( P_k = \gamma \) |

Half-life is mandatory.

---

# 4. Production Configuration

**Required Inputs:**

- Trade ticks \( (b_t, V_t, p_t) \)
- Bar-close reference price \( \tilde p_B \)
- Layer A segmentation clock

**Update Frequency:**

- Signed volume accumulated per trade
- RLS update once per bar close

**Warmup Requirements:**

- \( k \ge 5 \) bars minimum
- Prefer \( k \ge 5h_\lambda \) for stable adaptation

**Numerical Guards:**

- Ensure denominator \( \lambda_f + Q_B^2 P_{B-1} > 0 \)
- Cap extreme \( Q_B \) if necessary
- Enforce \( h_\lambda > 0 \)

**Memory Complexity:**

- O(1) — scalar regression state

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides signed volume \( b_t V_t \) |
| Spread (scaled) | Not Used | Not required |
| Visible Liquidity | Not Used | Trades-only estimator |
| Liquidity Withdrawal | Not Used | Not used |
| Liquidity Provision | Not Used | Not used |
| Open Interest Change | Not Used | Not part of model |
| Funding Rate | Not Used | Not part of model |

This operator is strictly trade-based.

---

# 6. Core Insight

Kyle’s \( \lambda \) is the exchange rate between volume and price.

High \( \hat{\lambda} \):

- Small signed volume causes large price movement
- Illiquid or fragile regime
- Elevated adverse selection risk

Low \( \hat{\lambda} \):

- Large volume absorbed with minimal displacement
- Deep, resilient liquidity

Rising \( \hat{\lambda} \) often precedes volatility spikes and liquidity voids.

This feature measures instantaneous price sensitivity, not flow imbalance.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Impact Coefficient | \( \hat{\lambda}_B \) | State | Estimated price sensitivity per unit signed volume |
| Covariance | \( P_B \) | State | Uncertainty estimate of coefficient |
| Regression Error | \( e_B \) | Scalar | Bar-level residual |
| Bar Signed Volume | \( Q_B \) | Scalar | Net signed volume within bar |
| Bar Price Change | \( \Delta p_B \) | Scalar | Observed price displacement |


