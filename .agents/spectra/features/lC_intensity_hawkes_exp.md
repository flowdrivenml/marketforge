# lC.intensity.hawkes.exp

---

# 0. Purpose

The Hawkes-style Intensity Estimator models endogenous clustering of structural events.

Unlike simple arrival intensity (frequency smoothing), this operator captures **self-excitation**: past events increase the probability of near-future events.

It estimates whether activity bursts are externally driven or internally self-reinforcing.

Layer C updates continuously at each event arrival.  
The state is snapshotted at Layer A bar close.

Half-life decay is mandatory.

---

# 1. Mathematical Specification

## 1.1 Event Process Definition

Let:

- \( \{t_i\}_{i\ge1} \) denote timestamps of structural events
- Units: time (seconds or milliseconds; must remain consistent)

Define counting process:

\[
N_t = \text{number of events up to time } t
\]

---

## 1.2 Hawkes Intensity Model (Exponential Kernel)

The conditional intensity process is defined as:

\[
\lambda_t = \mu + \sum_{t_i < t} \alpha e^{-\beta (t - t_i)}
\]

Where:

- \( \mu > 0 \) = baseline (exogenous) intensity
- \( \alpha > 0 \) = excitation strength
- \( \beta > 0 \) = decay rate
- Units:
  - \( \lambda_t \): events per unit time
  - \( \mu \): events per unit time
  - \( \beta \): inverse time

---

## 1.3 Half-Life Parameterization (Mandatory)

Instead of using \( \beta \) directly, define:

- \( h_H > 0 \) = excitation half-life  
- Units: time

\[
\beta = \frac{\ln(2)}{h_H}
\]

Half-life is mandatory.

---

## 1.4 Recursive Streaming Form

Define excitation state:

\[
Z_t = \sum_{t_i < t} e^{-\beta (t - t_i)}
\]

Instead of recomputing the full sum, use recursive update.

Let:

\[
\Delta t_i = t_i - t_{i-1}
\]

Decay factor:

\[
\phi_i = e^{-\beta \Delta t_i}
\]

Recursive update:

\[
Z_i = \phi_i Z_{i-1} + 1
\]

Then intensity:

\[
\lambda_i = \mu + \alpha Z_i
\]

Where:

- \( Z_i \ge 0 \)
- \( \lambda_i > 0 \)

This provides O(1) update per event.

---

## 1.5 Stability Condition

For stationary Hawkes process:

\[
\frac{\alpha}{\beta} < 1
\]

Equivalently:

\[
\alpha h_H < \ln(2)
\]

This ensures non-explosive behavior.

---

## 1.6 State Sampling Rule

Layer C updates at each event arrival.

At Layer A bar close, snapshot:

- \( \lambda_t \)
- \( Z_t \)

No rolling window is used.

---

# 2. Detection Logic

Interpretation:

- High \( \lambda_t \) relative to \( \mu \) → endogenous clustering
- If \( \lambda_t \approx \mu \) → activity primarily exogenous
- Rapid growth in \( Z_t \) → cascade regime
- Sustained elevated \( \lambda_t \) → self-exciting burst

Failure Modes:

- If \( \alpha \) too large → explosive intensity
- If \( h_H \) too small → overly short memory
- If timestamps coarse → underestimation of clustering

No new state introduced beyond defined variables.

---

# 3. Hyperparameters

| Symbol | Meaning | Units | Effect |
|--------|----------|--------|--------|
| \( \mu \) | Baseline intensity | events/time | Exogenous activity floor |
| \( \alpha \) | Excitation strength | events/time | Magnitude of self-excitation |
| \( h_H \) | Excitation half-life | time | Memory of past events |

Half-life is mandatory.

---

# 4. Production Configuration

**Required Inputs:**

- Event timestamps
  \[
  t_i
  \]

**Update Frequency:**

- Event-driven (updates only on accepted event arrivals)

**Product Constraints:**

- Valid only for event-driven structural streams with irregular \( \Delta t_i \)
- Depth-derived features (Spread, Visible Liquidity, Withdrawal, Provision) are typically sampled at fixed cadence and are **not valid inputs** unless **eventized upstream** (emit only on-change / threshold)

**Warmup Requirements:**

- Recommended observation span ≥
  \[
  5h_H
  \]

**Numerical Guards:**

- Enforce
  \[
  h_H > 0
  \]
- Enforce
  \[
  \alpha > 0,\quad \mu > 0
  \]
- Enforce stability constraint
  \[
  \alpha h_H < \ln(2)
  \]
- Enforce minimum gap clamp (timestamp precision / burst protection)
  \[
  \Delta t_i \leftarrow \max(\Delta t_i, \varepsilon)
  \]

**Memory Complexity:**

- O(1) — single excitation state
  \[
  Z_t
  \]

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Event-driven; suitable for clustering |
| Trade Tick (Liquidations) | Primary | Event-driven; suited for cascade regimes |
| Open Interest Change | Conditional | Suitable only if \( \Delta OI_t \) is event-driven (on-change), not fixed-interval sampling |
| Liquidity Withdrawal | Conditional | Depth-derived; must be eventized upstream to avoid fixed-cadence degeneracy |
| Liquidity Provision | Conditional | Depth-derived; must be eventized upstream to avoid fixed-cadence degeneracy |
| Spread (scaled) | Not Used | Depth-sampled; not an event stream unless eventized upstream |
| Visible Liquidity | Not Used | Depth-sampled; not an event stream unless eventized upstream |
| Funding Rate | Not Used | Too low frequency / scheduled updates; not a suitable event stream |

---

# 6. Core Insight

Hawkes intensity distinguishes between:

- Random activity (Poisson-like)
- Self-exciting cascades

If activity is self-reinforcing, the intensity grows because events cause future events.

High endogenous intensity implies fragile structural regime prone to cascades.

Low endogenous component implies externally driven flow.

This feature captures structural reflexivity, not just frequency.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Intensity State | \( \lambda_t \) | State | Conditional event intensity |
| Excitation State | \( Z_t \) | State | Decayed cumulative excitation |
| Baseline Intensity | \( \mu \) | Scalar | Exogenous activity floor |


