# lC.state.kalman.linear

---

## 0. Purpose

Estimate a latent structural state \(x_t\) from noisy structural observations \(y_t\)
using a linear Gaussian state-space recursion.

This operator is a state estimator, not a detector.

Layer: C (state)

Layer C updates on each observation update of the selected clock.  
The filtered state is snapshotted at Layer A bar close.

No rolling window is used.  
Recursion is strictly state-based.

---

## 1. Mathematical Specification

### 1.1 State-Space Model

Let \(t\) index observation updates.

- Latent state
  \[
  x_t \in \mathbb{R}^n
  \]

- Observation
  \[
  y_t \in \mathbb{R}^m
  \]

State dynamics:
\[
x_t = A x_{t-1} + w_t
\]

Observation model:
\[
y_t = H x_t + v_t
\]

Noise assumptions:
\[
w_t \sim \mathcal{N}(0,Q),\quad Q \in \mathbb{R}^{n\times n},\ Q \succcurlyeq 0
\]
\[
v_t \sim \mathcal{N}(0,R),\quad R \in \mathbb{R}^{m\times m},\ R \succcurlyeq 0
\]

All units must be consistent between \(H x_t\) and \(y_t\).

---

### 1.2 Prediction Step

Given the previous filtered state \(\hat{x}_{t-1}\) and covariance \(P_{t-1}\):

Predicted state:
\[
\hat{x}_t^- = A\hat{x}_{t-1}
\]

Predicted covariance:
\[
P_t^- = A P_{t-1} A' + Q
\]

---

### 1.3 Correction Step

Innovation:
\[
\nu_t = y_t - H\hat{x}_t^-
\]

Innovation covariance:
\[
S_t = H P_t^- H' + R
\]

Kalman gain:
\[
K_t = P_t^- H' S_t^{-1}
\]

Filtered state:
\[
\hat{x}_t = \hat{x}_t^- + K_t \nu_t
\]

Filtered covariance:
\[
P_t = (I - K_t H) P_t^-
\]

---

### 1.4 Univariate Special Case

When \(n=m=1\), with scalars \(a,h,Q,R\):

\[
x_t = a x_{t-1} + w_t
\]
\[
y_t = h x_t + v_t
\]

\[
\hat{x}_t^- = a\hat{x}_{t-1}
\]
\[
P_t^- = a^2 P_{t-1} + Q
\]
\[
K_t = \frac{P_t^- h}{h^2 P_t^- + R}
\]
\[
\hat{x}_t = \hat{x}_t^- + K_t (y_t - h\hat{x}_t^-)
\]
\[
P_t = (1 - K_t h)P_t^-
\]

This form avoids matrix inversion and is preferred for low-latency environments.

---

### 1.5 Sampling Rule

Layer C updates on each observation update.

At Layer A bar close, snapshot:

- filtered state
  \[
  \hat{x}_t
  \]
- covariance
  \[
  P_t
  \]

No bar-based recomputation occurs.

---

## 2. Detection Logic

Not applicable.

This operator produces continuous latent state estimates and their uncertainty.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Notes |
|----------|--------|---------|------|
| Transition matrix | \(A\) | state persistence / drift | \(n\times n\) |
| Process noise | \(Q\) | state adaptability | \(n\times n\), PSD |
| Observation matrix | \(H\) | maps state to observation | \(m\times n\) |
| Observation noise | \(R\) | measurement trust | \(m\times m\), PSD |
| Initial covariance | \(P_0\) | initial uncertainty | \(n\times n\), PSD |

Tuning is governed primarily by the ratio \(Q\) vs \(R\).

---

## 4. Production Configuration

Required Inputs:
- Observation stream
  \[
  y_t
  \]
- Initial state
  \[
  \hat{x}_0
  \]
- Initial covariance
  \[
  P_0
  \]

Update Frequency:
- Event-driven on the selected observation clock

Clock Alignment:
- Observations must be defined on a single clock (trade clock, depth snapshot clock, or bar clock)
- Depth-derived observations are bucketed and must be reduced to a fixed small dimension \(m\) before entering the filter

Warmup Requirements:
- Allow convergence period ≥ several state time constants
- Treat early outputs as low-confidence when \(P_t\) remains large

Numerical Guards:
- Ensure \(S_t\) is invertible by diagonal regularization:
  \[
  S_t \leftarrow S_t + \delta I,\quad \delta > 0
  \]
- Enforce
  \[
  Q \succcurlyeq 0,\quad R \succcurlyeq 0
  \]
- Maintain symmetry of \(P_t\) (symmetrize if needed)

Memory Complexity:
- covariance
  \[
  O(n^2)
  \]
- state
  \[
  O(n)
  \]
Univariate case:
\[
O(1)
\]

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | observations may be trade price, mid sampled at trade time, or derived scalars |
| Trade Tick (Liquidations) | Context | optional observation channels or auxiliary state components |
| Spread (scaled) | Primary | observation channel for microstructure noise regime |
| Visible Liquidity | Primary | depth-derived observations must be reduced from buckets |
| Liquidity Withdrawal | Context | depth-derived; usable only via reduced observation channels |
| Liquidity Provision | Context | depth-derived; usable only via reduced observation channels |
| Open Interest Change | Context | optional observation channel if event-driven |
| Funding Rate | Context | longer-horizon observation; typically separate clock |

Kalman acts on observed structural processes; it does not create new structural inputs.

---

## 6. Core Insight

Kalman filtering estimates hidden structure behind noisy measurements by balancing:

- persistence implied by \(A\) and \(Q\)
- measurement trust implied by \(R\)

High \(Q\) relative to \(R\):
- fast adaptation
- higher noise sensitivity

Low \(Q\) relative to \(R\):
- smoother estimate
- slower reaction

Unlike EWMA, the blending weight is adaptive via the Kalman gain.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Filtered State | \(\hat{x}_t\) | State (vector) | Estimated latent structural state |
| Innovation | \(\nu_t\) | Scalar/Vector | Observation surprise \(y_t - H\hat{x}_t^-\) |
| State Variance (Diagonal) | \(\operatorname{diag}(P_t)\) | State (vector) | Per-component uncertainty of latent state |

Notes:
- The full covariance matrix \(P_t\) is maintained internally but not exposed.
- Only diagonal variance components are emitted for interpretability and stability.
- Innovation \(\nu_t\) provides immediate structural shock information.
- Filtered state \(\hat{x}_t\) is the primary signal of this operator.
