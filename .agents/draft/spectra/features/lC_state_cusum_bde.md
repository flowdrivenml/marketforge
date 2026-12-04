# lC.regime.cusum.bde.rls

---

# 0. Purpose

The Adaptive Brown–Durbin–Evans (BDE) CUSUM operator detects structural breaks in a predictive relationship using **Recursive Least Squares (RLS) with mandatory half-life decay**.

It monitors cumulative drift in standardized recursive residuals while allowing the regression coefficients to adapt with controlled memory.

The operator runs continuously on structural streams and its state is snapshotted at Layer A bar close.

---

# 1. Mathematical Specification

## 1.1 Model Definition

Let:

- \( t = 1, \dots, T \) denote discrete event index  
- \( x_t \in \mathbb{R}^p \) = feature vector  
- \( y_t \in \mathbb{R} \) = target variable  

Linear model:

\[
y_t = \beta_t' x_t + \varepsilon_t
\]

The goal is to detect instability in the mapping \( x_t \rightarrow y_t \).

---

## 1.2 Mandatory Half-Life Decay

Let:

- \( h_\beta > 0 \) = regression half-life  
- Units: events  

Define forgetting factor:

\[
\lambda = 2^{-1/h_\beta}
\]

Properties:

- \( \lambda \in (0,1) \)
- After \( h_\beta \) events, contribution weight halves
- Infinite memory is not allowed (no expanding window variant here)

Decay is mandatory.

---

## 1.3 Recursive Least Squares (RLS)

Define:

- \( \hat{\beta}_t \) = coefficient estimate
- \( P_t \in \mathbb{R}^{p \times p} \) = covariance matrix

Initialize at \( t = k \):

- \( \hat{\beta}_k \)
- \( P_k \succ 0 \)

For \( t > k \):

Gain vector:

\[
K_t = \frac{P_{t-1} x_t}{\lambda + x_t' P_{t-1} x_t}
\]

Coefficient update:

\[
\hat{\beta}_t = \hat{\beta}_{t-1} + K_t (y_t - \hat{\beta}_{t-1}' x_t)
\]

Covariance update:

\[
P_t = \frac{1}{\lambda} \left( P_{t-1} -
K_t x_t' P_{t-1}
\right)
\]

---

## 1.4 Recursive Residual

Define one-step-ahead prediction error:

\[
v_t = y_t - \hat{\beta}_{t-1}' x_t
\]

Standardized recursive residual:

\[
\hat{\omega}_t = \frac{v_t}
{\sqrt{1 + x_t' P_{t-1} x_t}}
\]

Under local stability, residuals should fluctuate around zero.

---

## 1.5 Adaptive CUSUM Statistic

Define cumulative drift:

\[
S_t = S_{t-1} + \hat{\omega}_t
\]

Optional one-sided forms:

\[
S_t^+ = \max(0, S_{t-1}^+ + (\hat{\omega}_t - k_c))
\]

\[
S_t^- = \min(0, S_{t-1}^- + (\hat{\omega}_t + k_c))
\]

Where:

- \( k_c > 0 \) = drift allowance parameter

Persistent drift indicates regime instability.

---

## 1.6 State Sampling Rule

Layer C updates per structural event.

At Layer A bar close, the current CUSUM state is snapshotted.

No bar aggregation occurs inside Layer C.

---

# 2. Detection Logic

Break signal if:

\[
|S_t| > c
\]

Where:

- \( c > 0 \) = detection threshold

Interpretation:

- Stable regime → residuals fluctuate symmetrically.
- Structural break → residuals exhibit persistent directional bias.
- Positive drift → model systematically underpredicts.
- Negative drift → model systematically overpredicts.

Failure Modes:

- Extremely small \( h_\beta \) suppresses detection (model adapts too fast).
- Extremely large \( h_\beta \) delays adaptation.
- Multicollinearity destabilizes \( P_t \).

No additional state introduced here.

---

# 3. Hyperparameters

| Symbol | Meaning | Units | Effect |
|--------|----------|--------|--------|
| \( h_\beta \) | Regression half-life | events | Controls model memory |
| \( k \) | Warmup size | events | Minimum data for initialization |
| \( k_c \) | Drift allowance | residual units | Suppresses minor bias |
| \( c \) | Break threshold | residual units | Detection sensitivity |

Half-life is mandatory.

---
# 4. Production Configuration

Unlike other Layer C operators (intensity, imbalance, entropy, etc.),  
this operator performs a **direct adaptive OLS fit** at every update.

It estimates the predictive relationship

\[
y_t = \beta_t' x_t + \varepsilon_t
\]

using **Recursive Least Squares (RLS)** with mandatory exponential forgetting.

This is not a transformation of a single structural stream.  
It is a streaming parametric regression model whose stability is monitored via CUSUM on standardized recursive residuals.

---

### Required Inputs

- Target stream \( y_t \)  
  (typically mid log-return on the chosen clock)

- Feature vector stream \( x_t \in \mathbb{R}^p \)

Both must be aligned on the same update clock (trade, depth snapshot, or bar).

---

### Update Frequency

- Event-driven on the selected clock  
- State updated at every event  
- Current states snapshotted at Layer A bar close  

---

### Warmup Requirements

- \( k \ge 5p \) recommended before relying on break signals  
- Initialize covariance matrix:

\[
P_k = \gamma I, \quad \gamma > 0
\]

- CUSUM states initialized to zero  

---

### Numerical Guards

- Enforce \( h_\beta > 0 \)  
- Ensure \( P_t \) remains positive definite  
- Guard denominator \( \lambda + x_t' P_{t-1} x_t \)  
- Guard residual standardization denominator  
- Optional ridge regularization if multicollinearity is present  

---

### Memory Complexity

- \( O(p^2) \) for covariance matrix  
- \( O(p) \) for coefficient vector  
- \( O(1) \) for residual and CUSUM states  

---

This operator evaluates the **stability of a predictive structural mapping**,  
not the intensity of activity and not volatility directly.

---

### Required Inputs

- Target stream \( y_t \)  
  (typically mid log-return on the chosen clock)

- Feature vector stream \( x_t \in \mathbb{R}^p \)

Both must be aligned on the same update clock (trade, depth snapshot, or bar).

---

### Update Frequency

- Event-driven on the selected clock  
- State updated at every event  
- Current states snapshotted at Layer A bar close  

---

### Warmup Requirements

- \( k \ge 5p \) recommended before relying on break signals  
- Initialize covariance matrix:

\[
P_k = \gamma I, \quad \gamma > 0
\]

- CUSUM states initialized to zero  

---

### Numerical Guards

- Enforce \( h_\beta > 0 \)  
- Ensure \( P_t \) remains positive definite  
- Guard denominator \( \lambda + x_t' P_{t-1} x_t \)  
- Guard residual standardization denominator  
- Optional ridge regularization if multicollinearity is present  

---

### Memory Complexity

- \( O(p^2) \) for covariance matrix  
- \( O(p) \) for coefficient vector  
- \( O(1) \) for residual and CUSUM states  

---

This operator evaluates the **stability of a predictive structural mapping**,  
not the intensity of activity and not volatility directly.

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | For impact modeling |
| Visible Liquidity | Primary | For liquidity → return mapping |
| Liquidity Withdrawal | Derived | Structural pressure signals |
| Liquidity Provision | Derived | Replenishment signals |
| Open Interest Change | Context | Positioning regime |
| Funding Rate | Context | Longer-horizon regime |

The operator evaluates stability of a predictive mapping over structural streams.

---

# 6. Core Insight

This operator detects when a predictive structure deteriorates.

It does not react to volatility alone.

It reacts when the relationship between structural features and the target becomes biased.

Short half-life focuses on abrupt breaks.

Long half-life detects slow structural erosion.

Persistent cumulative drift implies regime transition.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Coefficient Vector | \( \hat{\beta}_t \) | State | Adaptive regression parameters |
| Recursive Residual | \( \hat{\omega}_t \) | Scalar | Standardized one-step error |
| CUSUM State | \( S_t \) | State | Cumulative structural drift |
| Positive Drift | \( S_t^+ \) | State | One-sided break detector |
| Negative Drift | \( S_t^- \) | State | Opposite-side detector |


