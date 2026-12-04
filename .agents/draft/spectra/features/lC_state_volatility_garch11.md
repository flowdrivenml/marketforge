# lC.state.volatility.garch11.trades

---

## 0. Purpose

Maintain a GARCH(1,1) conditional variance state for trade-driven log returns.

This feature models volatility clustering with autoregressive persistence in
variance and innovation magnitude.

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

Unit: log-return per trade.

---

### 1.2 GARCH(1,1) Conditional Variance

Let conditional variance state be:

\( \sigma_t^2 \in \mathbb{R}_{\ge 0} \)

GARCH(1,1) recursion:

\[
\sigma_t^2 =
\omega + \alpha\, r_{t-1}^2 + \beta\, \sigma_{t-1}^2
\]

where:

- \( \omega > 0 \)
- \( \alpha \ge 0 \)
- \( \beta \ge 0 \)

Stationarity constraint:

\[
\alpha + \beta < 1
\]

Define conditional volatility:

\[
\sigma_t = \sqrt{\max(\epsilon, \sigma_t^2)}
\]

where \( \epsilon > 0 \) is a numerical guard.

---

### 1.3 Innovation Normalization (Optional Derived Quantity)

Define standardized innovation:

\[
z_t = \frac{r_t}{\max(\epsilon, \sigma_t)}
\]

This quantity is not required for variance recursion but is commonly logged for diagnostics.

---

## 2. Detection Logic

This feature performs no classification.

Failure modes:

- Using trade price can inflate variance due to bid/ask bounce.
- Parameter choices with \( \alpha + \beta \ge 1 \) cause variance to diverge.
- Very small \( \omega \) can cause variance collapse without a guard.

No additional state introduced here.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|-----------|--------|---------|----------------|
| GARCH Constant | \( \omega \) | Long-run variance intercept | 1e-12 – 1e-3 |
| ARCH Weight | \( \alpha \) | Reaction to recent shocks | 0.01 – 0.30 |
| GARCH Weight | \( \beta \) | Variance persistence | 0.60 – 0.99 |
| Numerical Guard | \( \epsilon \) | Variance floor | 1e-12 – 1e-6 |

Constraints:
- \( \omega > 0 \)
- \( \alpha \ge 0 \)
- \( \beta \ge 0 \)
- \( \alpha + \beta < 1 \)

---

## 4. Production Configuration

Required Inputs:
- Trade Tick (All Trades): trade price \( p_t \)

Update Frequency:
- Event-driven (per trade)
- Snapshot at Layer A bar close

Warmup Requirements:
- At least 2 trades to form first return
- Initialize \( \sigma_0^2 \) before first update

Numerical Guards:
- Enforce \( p_t > 0 \)
- Enforce constraints on \( \omega, \alpha, \beta \)
- Apply variance floor \( \epsilon \)

Memory Complexity:
- O(1)

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \( p_t \) for returns |
| Trade Tick (Liquidations) | Context | Optional restriction to liquidation-only stream |
| Spread (scaled) | Context | May be used externally to filter microstructure noise |
| Visible Liquidity | Not Used | — |
| Liquidity Withdrawal | Not Used | — |
| Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

---

## 6. Core Insight

GARCH volatility increases after large shocks and decays slowly afterward.

It captures volatility clustering:

- Large returns increase conditional variance immediately.
- Variance persists due to autoregressive memory.

When \(\beta\) is high, volatility decays slowly.
When \(\alpha\) is high, volatility reacts strongly to new shocks.

This provides a structured volatility state beyond simple EWMA variance.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Conditional Variance | \( \sigma_t^2 \) | State | GARCH(1,1) variance state |
| Conditional Volatility | \( \sigma_t \) | State | Square root of variance with floor |
| Standardized Innovation (optional) | \( z_t \) | Scalar | Return normalized by volatility |
| Log Return | \( r_t \) | Scalar | Trade log-return |

