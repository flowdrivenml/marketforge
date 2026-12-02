# lC.impact.hasbrouck_lambda.var.rls

---

# 0. Purpose

Hasbrouck-type impact coefficient \( \lambda \) measures the sensitivity of price changes to signed trade flow while controlling for lagged returns (VAR-style impact control).

This feature is computed **only from trades + a price series for returns**, using Layer A bar closes as the observation clock.  
Layer C maintains streaming bar accumulators and updates an adaptive regression state at each bar close.

---

# 1. Mathematical Specification

## 1.1 Trade-Side Dollar Flow Aggregation

Let \(B\) denote the current Layer A bar interval.

For each trade \(j \in B\), define:

- \( p_j > 0 \) = trade price  
- \( v_j \ge 0 \) = trade size (contracts / shares)
- \( b_j \in \{-1, +1\} \) = trade direction (buy-initiated \(+1\), sell-initiated \(-1\))

Define trade dollar notional:

\[
q_j = p_j v_j
\]

Units: USD notional (or quote-currency notional)

Define the bar-level signed square-root flow:

\[
Q_B = \sum_{j \in B} b_j \sqrt{q_j}
\]

Units: \(\sqrt{\text{USD}}\)

---

## 1.2 Bar Return Definition

Let \( \tilde p_B \) be the reference price sampled at bar close (e.g., mid-price at bar end).

Define bar log return:

\[
r_B = \log(\tilde p_B) - \log(\tilde p_{B-1})
\]

Units: unitless

---

## 1.3 VAR-Controlled Impact Regression

Let \(L \in \mathbb{N}\) be the number of return lags.

Define regressor vector:

\[
x_B =
\begin{bmatrix}
Q_B \\
r_{B-1} \\
r_{B-2} \\
\vdots \\
r_{B-L}
\end{bmatrix}
\in \mathbb{R}^{1+L}
\]

Define coefficient vector:

\[
\beta_B =
\begin{bmatrix}
\lambda_B \\
\phi_{1,B} \\
\phi_{2,B} \\
\vdots \\
\phi_{L,B}
\end{bmatrix}
\in \mathbb{R}^{1+L}
\]

Regression specification:

\[
r_B = \beta_{B-1}' x_B + \varepsilon_B
\]

Where:

- \( \varepsilon_B \) is regression noise
- \( \lambda_B \) is the impact coefficient of interest

Interpretation of \( \lambda \):

- higher \( \lambda \) → higher price sensitivity per signed flow
- lower \( \lambda \) → deeper liquidity / lower impact

---

## 1.4 Mandatory Half-Life Adaptation (RLS)

Let:

- \( h_\lambda > 0 \) = regression half-life
- Units: bars

Define forgetting factor:

\[
\lambda_f = 2^{-1/h_\lambda}
\]

Where \( \lambda_f \in (0,1) \). Half-life is mandatory.

Define RLS state:

- \( \hat{\beta}_B \in \mathbb{R}^{1+L} \) = coefficient estimate
- \( P_B \in \mathbb{R}^{(1+L)\times(1+L)} \) = covariance matrix

Gain:

\[
K_B = \frac{P_{B-1} x_B}{\lambda_f + x_B' P_{B-1} x_B}
\]

Prediction error:

\[
e_B = r_B - \hat{\beta}_{B-1}' x_B
\]

Coefficient update:

\[
\hat{\beta}_B = \hat{\beta}_{B-1} + K_B e_B
\]

Covariance update:

\[
P_B = \frac{1}{\lambda_f}\left(P_{B-1} - K_B x_B' P_{B-1}\right)
\]

The estimated Hasbrouck-type impact coefficient is:

\[
\hat{\lambda}_B = (\hat{\beta}_B)_1
\]

(first component of \( \hat{\beta}_B \))

---

# 2. Detection Logic

Not applicable. This feature is a continuous-valued estimator, not a classifier.

---

# 3. Hyperparameters

| Symbol | Meaning | Units | Effect |
|--------|----------|--------|--------|
| \( h_\lambda \) | Regression half-life | bars | Controls adaptation speed of coefficients |
| \( L \) | Number of return lags | bars | Controls autoregressive return conditioning |
| \( k \) | Warmup bars | bars | Minimum observations before reporting stable estimates |
| \( \gamma \) | Ridge initialization scale | unitless | Sets \(P_k = \gamma I\) magnitude for numerical stability |

Half-life is mandatory.

---

# 4. Production Configuration

**Required Inputs:**

- Trade ticks: \( (p_j, v_j, b_j) \)
- Bar-close reference price \( \tilde p_B \) (e.g., mid-price at bar end)
- Layer A segmentation clock defining bars \(B\)

**Update Frequency:**

- Continuous accumulation of \(Q_B\) from trades within the current bar
- RLS update occurs once per bar close (one observation per bar)

**Warmup Requirements:**

- Require at least \( k \ge 5(1+L) \) bars before using \( \hat{\lambda}_B \) in downstream models

**Numerical Guards:**

- Enforce \( \lambda_f \in (0,1) \) via \( h_\lambda > 0 \)
- Ensure denominator \( \lambda_f + x_B'P_{B-1}x_B > 0 \)
- If needed, cap \( |Q_B| \) to avoid overflow in ill-conditioned regimes

**Memory Complexity:**

- O\((1+L)^2\) due to \(P_B\)
- O\((1+L)\) due to \(\hat{\beta}_B\)

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \(p_j, v_j, b_j\) for \(Q_B\) |
| Spread (scaled) | Not Used | Not required for this estimator |
| Visible Liquidity | Not Used | Trades-only impact estimator |
| Liquidity Withdrawal | Not Used | Trades-only impact estimator |
| Liquidity Provision | Not Used | Trades-only impact estimator |
| Open Interest Change | Not Used | Not part of impact regression |
| Funding Rate | Not Used | Not part of impact regression |

---

# 6. Core Insight

Hasbrouck-type \( \lambda \) measures effective illiquidity: how much prices move in response to signed trade pressure after controlling for return autocorrelation.

Rising \( \hat{\lambda} \) indicates increasing fragility: smaller signed flows generate larger price responses.

Falling \( \hat{\lambda} \) indicates deeper liquidity: flows are absorbed with minimal displacement.

Extreme values imply a regime where trading costs and adverse selection risk are elevated.

This feature tracks structural price sensitivity, not volatility alone.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Impact Coefficient | \( \hat{\lambda}_B \) | State | Estimated coefficient on signed \(\sqrt{\text{notional}}\) flow |
| AR Coefficients | \( \hat{\phi}_{\ell,B} \) | State | Return-lag control coefficients, \(\ell=1..L\) |
| Coefficient Vector | \( \hat{\beta}_B \) | State | Full regression parameter state |
| Covariance Matrix | \( P_B \) | State | RLS covariance / uncertainty matrix |
| Regression Error | \( e_B \) | Scalar | One-step prediction error at bar close |
| Bar Flow | \( Q_B \) | Scalar | Signed square-root notional aggregated over bar |


