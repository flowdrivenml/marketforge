# lC.state.volatility.ewma.time_sync

---

## 0. Purpose

Maintain continuous-time EWMA conditional variance of log-price returns under
irregular tick spacing.

The update weight is time-synchronized using a half-life specified in
milliseconds, so decay adapts to variable inter-trade time gaps.

Layer: C (temporal state)

---

## 1. Mathematical Specification

### 1.1 Inputs (Strict)

Trade tick stream provides:

- Trade price \( p_t > 0 \)
- Trade timestamp \( \tau_t \in \mathbb{R} \)

Unit:
- \( \tau_t \): milliseconds

Define log-price:

\[
y_t = \log(p_t)
\]

Define log-return:

\[
r_t = y_t - y_{t-1}
\]

Define time delta:

\[
\Delta t_t = \tau_t - \tau_{t-1}
\]

Constraint:

\( \Delta t_t > 0 \)

---

### 1.2 Time-Synchronized EWMA Weight

Let volatility half-life be:

\( h_\sigma > 0 \)

Unit: milliseconds.

Define time-synchronized update weight:

\[
\alpha_t = 1 - \exp\!\left( -\frac{\Delta t_t \ln(2)}{h_\sigma} \right)
\]

Range:

\( \alpha_t \in (0,1) \) for \( \Delta t_t > 0 \)

---

### 1.3 EWMA Conditional Variance State

Let conditional variance state be:

\( \sigma_t^2 \in \mathbb{R}_{\ge 0} \)

EWMA recursion:

\[
\sigma_t^2 =
(1-\alpha_t)\sigma_{t-1}^2 + \alpha_t r_t^2
\]

Define conditional volatility:

\[
\sigma_t = \sqrt{\max(\epsilon, \sigma_t^2)}
\]

where \( \epsilon > 0 \) is a numerical guard.

---

### 1.4 Multi-Horizon Extension

For multiple horizons indexed by \( i \in \{1,\dots,H\} \), each horizon has its own
half-life \( h_{\sigma,i} \) and state \( \sigma_{t,i}^2 \).

Define:

\[
\alpha_{t,i} = 1 - \exp\!\left( -\frac{\Delta t_t \ln(2)}{h_{\sigma,i}} \right)
\]

Update per horizon:

\[
\sigma_{t,i}^2 =
(1-\alpha_{t,i})\sigma_{t-1,i}^2 + \alpha_{t,i} r_t^2
\]

---

## 2. Detection Logic

This feature performs no classification.

Failure modes:

- Bad timestamps (\( \Delta t_t \le 0 \)) must be ignored or handled upstream.
- Trade-price microstructure noise (bid/ask bounce) can inflate short-horizon variance.
- Extremely small half-life makes variance overly reactive.

No additional state introduced here.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|-----------|--------|---------|----------------|
| Vol Half-life (ms) | \( h_\sigma \) | EWMA half-life in milliseconds | 50 – 3600000 |
| Numerical Guard | \( \epsilon \) | Variance floor | 1e-12 – 1e-6 |
| Use Bipower Variation | — | Enable bipower variation per bar | {true, false} |
| Jump Coefficient | \( c \) | Jump scaling coefficient in jump proxy | 1.0 – 2.0 |

Notes:

- \( h_\sigma \) governs continuous-time EWMA decay.
- \( \alpha_t \) is derived from \( h_\sigma \) and \( \Delta t_t \).
- Bipower variation and jump proxy are computed at bar finalization only.
- Jump proxy is defined as:

\[
J_B = \max\!\left( RV_B - c \cdot BV_B,\, 0 \right)
\]

where:

\[
RV_B = \sum r_i^2
\]

\[
BV_B = \frac{\pi}{2} \sum |r_i||r_{i-1}|
\]

These diagnostics do not affect the continuous EWMA volatility state.


---

## 4. Production Configuration

Required Inputs:
- Trade Tick (All Trades): \( p_t, \tau_t \)

Update Frequency:
- Event-driven (per trade)
- Snapshot at Layer A bar close

Warmup Requirements:
- First tick initializes \( \tau_{t-1}, y_{t-1} \)
- First return requires at least 2 ticks

Numerical Guards:
- Enforce \( p_t > 0 \)
- Enforce \( h_\sigma > 0 \)
- Require \( \Delta t_t > 0 \) for valid update
- Apply variance floor \( \epsilon \)

Memory Complexity:
- O(H) for H horizons
- O(1) per horizon

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \( p_t \) and timestamp \( \tau_t \) |
| Trade Tick (Liquidations) | Context | Optional restriction to liquidation-only trade stream |
| Spread (scaled) | Not Used | — |
| Visible Liquidity | Not Used | — |
| Liquidity Withdrawal | Not Used | — |
| Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

---

## 6. Core Insight

Volatility should decay by real time, not by event count.

When trade arrivals are sparse, the model should forget faster in calendar time.
When arrivals are dense, the model should update frequently but with smaller
effective time decay per tick.

Time-synchronized EWMA volatility preserves consistent half-life semantics
under irregular tick spacing.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Conditional Variance | \( \sigma_t^2 \) | State | Time-synchronized EWMA variance |
| Conditional Volatility | \( \sigma_t \) | State | Square root of variance with floor |
| Per-Horizon Variance (optional) | \( \sigma_{t,i}^2 \) | State | Multi-horizon EWMA variance states |
| Per-Bar Realized Variance (optional) | — | Scalar | Sum of \( r_t^2 \) inside current bar |
| Per-Bar Realized Volatility (optional) | — | Scalar | Square root of realized variance |
| Per-Bar Return Count (optional) | — | Scalar | Number of valid returns in bar |

