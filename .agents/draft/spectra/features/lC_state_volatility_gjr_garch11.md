# lC.state.volatility.gjr_garch11.trades

---

## 0. Purpose

Maintain a GJR-GARCH(1,1) conditional variance state for trade-driven
log returns.

This model extends GARCH(1,1) by introducing asymmetric response to shocks,
capturing the leverage effect: negative returns increase volatility more than
positive returns of the same magnitude.

Layer: C (temporal state)

---

## 1. Mathematical Specification

### 1.1 Trade-Driven Log Returns

Let trade events be indexed by:

\( t \in \mathbb{Z} \)

Trade price:

\( p_t > 0 \)

Log-price:

\[
y_t = \log(p_t)
\]

Log-return:

\[
r_t = y_t - y_{t-1}
\]

Unit: log-return per event.

---

### 1.2 GJR-GARCH(1,1) Conditional Variance

Let conditional variance state be:

\( \sigma_t^2 \in \mathbb{R}_{\ge 0} \)

Define indicator for negative shock:

\[
\mathbf{1}_{t-1} =
\mathbf{1}[r_{t-1} < 0]
\]

GJR-GARCH recursion:

\[
\sigma_t^2 =
\omega
+ \alpha r_{t-1}^2
+ \gamma r_{t-1}^2 \mathbf{1}_{t-1}
+ \beta \sigma_{t-1}^2
\]

where:

- \( \omega > 0 \)
- \( \alpha \ge 0 \)
- \( \gamma \ge 0 \)
- \( \beta \ge 0 \)

Interpretation:

- \( \alpha \) measures symmetric shock response.
- \( \gamma \) measures additional volatility from negative shocks.
- \( \beta \) controls volatility persistence.

---

### 1.3 Stationarity Condition

For covariance stationarity:

\[
\alpha + \frac{\gamma}{2} + \beta < 1
\]

This ensures finite long-run variance.

Long-run variance:

\[
\sigma_\infty^2 =
\frac{\omega}{1 - \alpha - \frac{\gamma}{2} - \beta}
\]

---

### 1.4 Conditional Volatility

Define volatility:

\[
\sigma_t =
\sqrt{\max(\epsilon, \sigma_t^2)}
\]

where \( \epsilon > 0 \) is a numerical guard.

Optional standardized innovation:

\[
z_t = \frac{r_t}{\max(\epsilon, \sigma_t)}
\]

---

## 2. Detection Logic

This feature performs no classification.

Failure modes:

- Using trade price inflates variance via bid/ask bounce.
- Poor parameter calibration leads to unstable variance.
- If \( \gamma = 0 \), model reduces to standard GARCH(1,1).
- Violation of stationarity condition causes divergence.

No additional state introduced here.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|-----------|--------|---------|----------------|
| Constant | \( \omega \) | Long-run variance intercept | 1e-12 – 1e-3 |
| ARCH Weight | \( \alpha \) | Symmetric shock response | 0.01 – 0.30 |
| Asymmetry Weight | \( \gamma \) | Extra response to negative shocks | 0.01 – 0.30 |
| GARCH Weight | \( \beta \) | Variance persistence | 0.60 – 0.99 |
| Numerical Guard | \( \epsilon \) | Variance floor | 1e-12 – 1e-6 |

Constraints:

- \( \omega > 0 \)
- \( \alpha, \gamma, \beta \ge 0 \)
- \( \alpha + \frac{\gamma}{2} + \beta < 1 \)

Parameters must be calibrated offline via maximum likelihood.

---

## 4. Production Configuration

Required Inputs:
- Trade Tick (All Trades): trade price \( p_t \)

Update Frequency:
- Event-driven (per trade)
- Snapshot at Layer A bar close

Warmup Requirements:
- At least 2 trades for first return
- Initialize \( \sigma_0^2 \)

Numerical Guards:
- Enforce \( p_t > 0 \)
- Enforce stationarity constraint
- Apply variance floor \( \epsilon \)

Memory Complexity:
- O(1)

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \( p_t \) |
| Trade Tick (Liquidations) | Context | Optional restriction to liquidation-only stream |
| Spread (scaled) | Context | May explain asymmetry externally |
| Visible Liquidity | Not Used | — |
| Liquidity Withdrawal | Not Used | — |
| Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

This model operates strictly on trade-driven returns.

---

## 6. Core Insight

Standard GARCH treats positive and negative shocks symmetrically.

GJR-GARCH introduces asymmetric volatility response:

- Negative returns increase future variance more strongly.
- Positive returns have weaker effect.

This captures leverage effect and crash-driven volatility expansion.

The model separates:

- Immediate shock impact (\( \alpha \))
- Additional negative-shock amplification (\( \gamma \))
- Persistence (\( \beta \))
- Long-run variance level (\( \omega \))

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Conditional Variance | \( \sigma_t^2 \) | State | GJR-GARCH variance state |
| Conditional Volatility | \( \sigma_t \) | State | Square root of variance |
| Standardized Innovation (optional) | \( z_t \) | Scalar | Return normalized by volatility |
| Log Return | \( r_t \) | Scalar | Trade log-return |
| Negative Shock Indicator | \( \mathbf{1}_{t} \) | Scalar | 1 if \( r_t < 0 \) |

