# lC.state.volatility.realized_garch.trades

---

## 0. Purpose

Model conditional variance using a latent GARCH process jointly with a
realized volatility measurement equation.

Realized-GARCH links:

- Latent variance dynamics
- High-frequency realized variance (per bar)

Layer: C (temporal state with measurement layer)

---

## 1. Mathematical Specification

### 1.1 Trade-Driven Log Returns

Let trade price:

\( p_t > 0 \)

Log-price:

\[
y_t = \log(p_t)
\]

Return:

\[
r_t = y_t - y_{t-1}
\]

Unit: log-return per trade or per aggregation interval.

---

### 1.2 Latent Variance Equation

Define latent conditional variance:

\( \sigma_t^2 \in \mathbb{R}_{\ge 0} \)

GARCH-type recursion:

\[
\sigma_t^2 =
\omega
+
\alpha r_{t-1}^2
+
\beta \sigma_{t-1}^2
\]

Constraints:

- \( \omega > 0 \)
- \( \alpha \ge 0 \)
- \( \beta \ge 0 \)
- \( \alpha + \beta < 1 \)

Long-run variance:

\[
\sigma_\infty^2 =
\frac{\omega}{1 - \alpha - \beta}
\]

---

### 1.3 Realized Variance Measurement

Let realized variance over aggregation interval \( B_t \) be:

\[
RV_t =
\sum_{i \in B_t} r_i^2
\]

Unit: squared log-return per bar.

Measurement equation:

\[
RV_t =
\xi
+
\phi \sigma_t^2
+
u_t
\]

where:

- \( \xi \in \mathbb{R} \)
- \( \phi > 0 \)
- \( u_t \) is measurement noise

This links observable realized variance to latent conditional variance.

---

### 1.4 Optional Log-Linear Form

Often implemented in log form:

\[
\log RV_t =
\xi
+
\phi \log \sigma_t^2
+
u_t
\]

This stabilizes variance of the measurement error.

---

## 2. Detection Logic

This feature performs no classification.

Failure modes:

- Poor sampling frequency biases \( RV_t \).
- Microstructure noise inflates realized variance.
- Miscalibrated measurement equation weakens linkage.

No additional state introduced beyond latent variance.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|-----------|--------|---------|----------------|
| Constant | \( \omega \) | Latent variance intercept | 1e-12 – 1e-3 |
| ARCH Weight | \( \alpha \) | Shock response | 0.01 – 0.30 |
| GARCH Weight | \( \beta \) | Persistence | 0.60 – 0.99 |
| Measurement Intercept | \( \xi \) | Realized variance bias term | -1 – 1 |
| Measurement Loading | \( \phi \) | Coupling between latent and realized variance | 0.1 – 2.0 |
| Numerical Guard | \( \epsilon \) | Variance floor | 1e-12 – 1e-6 |

All parameters require offline maximum likelihood calibration.

---

## 4. Production Configuration

Required Inputs:

- Trade Tick (All Trades): \( p_t \)
- Realized variance per bar: \( RV_t \)

Update Frequency:

- Latent variance: per trade
- Measurement update: per Layer A bar

Warmup Requirements:

- At least 2 trades for first return
- At least 1 completed bar for realized variance

Numerical Guards:

- Enforce \( p_t > 0 \)
- Enforce \( \alpha + \beta < 1 \)
- Apply variance floor \( \epsilon \)

Memory Complexity:

- O(1)

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides returns \( r_t \) |
| Trade Tick (Liquidations) | Context | Optional restriction |
| Spread (scaled) | Context | May explain measurement error |
| Visible Liquidity | Not Used | — |
| Liquidity Withdrawal | Not Used | — |
| Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

Realized variance \( RV_t \) is derived from the same trade stream.

---

## 6. Core Insight

Standard GARCH models latent variance only.

Realized-GARCH improves variance estimation by incorporating
high-frequency realized volatility as an observed proxy.

The model:

- Uses returns to evolve latent variance.
- Uses realized variance to anchor and correct latent state.

This reduces filtering error and improves volatility forecasting.

It is particularly useful when high-frequency data is available.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Latent Variance | \( \sigma_t^2 \) | State | GARCH variance state |
| Latent Volatility | \( \sigma_t \) | State | Square root of latent variance |
| Realized Variance | \( RV_t \) | Scalar | Sum of squared returns per bar |
| Measurement Residual | \( u_t \) | Scalar | Realized minus fitted variance |
| Log Return | \( r_t \) | Scalar | Trade log-return |

