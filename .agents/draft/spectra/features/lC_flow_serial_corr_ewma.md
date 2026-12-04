# lC.diag.flow.serial_corr.ewma

---

## 0. Purpose

Measure persistence in signed order flow by estimating the lag-\(k\) autocorrelation
of a signed trade-derived stream using EWMA state updates.

This feature detects organized directional execution such as order splitting and
herding by identifying positive serial dependence in trade direction (or signed volume).

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Trade-Derived Signed Flow Stream

Let trades be indexed by event time:

\[
t \in \mathbb Z
\]

Each trade provides aggressor side:

\[
s_t \in \{-1,+1\}
\]

Optional trade size:

\[
v_t > 0
\]

Define the analysis stream \(x_t\) by mode:

Signed sign mode:

\[
x_t = s_t
\]

Signed volume mode:

\[
x_t = s_t v_t
\]

Units:
- If \(x_t = s_t\): unitless
- If \(x_t = s_t v_t\): volume units

---

### 1.2 Lag-\(k\) Serial Correlation Target

Let lag be:

\[
k \in \mathbb N,\quad k \ge 1
\]

Define lagged stream:

\[
x_{t-k}
\]

Define the population lag-\(k\) autocorrelation:

\[
\rho_t(k) = \frac{Cov(x_t, x_{t-k})}{Var(x_t)}
\]

This feature estimates \(\rho_t(k)\) online using EWMA moments.

---

### 1.3 EWMA Moment States

Let half-life be:

\[
h > 0
\]

Unit: trades.

Derived EWMA weight:

\[
\alpha(h) = 1 - \exp\!\left(-\frac{\ln 2}{h}\right)
\]

Define EWMA mean state:

\[
\mu_t = (1-\alpha(h))\mu_{t-1} + \alpha(h)x_t
\]

Define EWMA second-moment state:

\[
m2_t = (1-\alpha(h))m2_{t-1} + \alpha(h)x_t^2
\]

Define EWMA cross-moment state at lag \(k\):

\[
c_t^{(k)} =
(1-\alpha(h))c_{t-1}^{(k)} + \alpha(h)\,x_t x_{t-k}
\]

All states are scalars.

The lagged value \(x_{t-k}\) is obtained from a fixed lag buffer of length \(k\).

---

### 1.4 EWMA Autocorrelation Estimate

Define EWMA variance estimate:

\[
\sigma_t^2 = m2_t - \mu_t^2
\]

Constraint:

\[
\sigma_t^2 \ge 0
\]

Define EWMA covariance estimate:

\[
\gamma_t^{(k)} = c_t^{(k)} - \mu_t^2
\]

Define lag-\(k\) serial correlation estimate:

\[
\hat\rho_t(k) =
\frac{\gamma_t^{(k)}}{\max(\epsilon, \sigma_t^2)}
\]

where:

\[
\epsilon > 0
\]

is numerical guard.

---

## 2. Detection Logic

This feature performs no internal classification.

Interpretation:

- High positive \(\hat\rho_t(k)\): persistent directional flow (order splitting, herding).
- Near-zero \(\hat\rho_t(k)\): noisy or balanced flow.
- Negative \(\hat\rho_t(k)\): flickering reversal behavior (market making / pinging).

Failure modes:

- Small \(h\) increases noise sensitivity.
- Very large \(k\) increases delay and weakens signal in fast markets.
- If \(x_t\) is heavy-tailed (signed volume), variance may be dominated by outliers.

No new mathematical state introduced here.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|-----------|--------|---------|----------------|
| Lag | \(k\) | Trade lag distance | 1 – 5000 |
| Half-life | \(h\) | EWMA half-life (trades) | 50 – 20000 |
| Flow Mode | — | {sign, signed_volume} | fixed |
| Epsilon Guard | \(\epsilon\) | Division stabilizer | 1e-12 – 1e-6 |

\(\alpha(h)\) is derived internally.

---

## 4. Production Configuration

### Required Inputs
- **Trade Tick (All Trades)** providing:
  - Aggressor side \(s_t \in \{-1,+1\}\)

### Optional Inputs
- **Trade size \(v_t\)**  
  - Required only if `mode = signed_volume`
  - If unavailable, only `mode = sign` is valid

---

## State Variables (Explicit)

The operator maintains two categories of state:

### 1️⃣ Lag Buffer (Structural Memory)

A fixed-length circular buffer storing:

\[
\{x_{t-1}, x_{t-2}, \dots, x_{t-k}\}
\]

- Size = \(k\)
- Purpose: provide direct access to \(x_{t-k}\)
- Updated every trade
- No decay applied

Memory complexity:
\[
O(k)
\]

---

### 2️⃣ EWMA Moment States (Statistical Memory)

Three scalar accumulators:

- EWMA mean:
\[
\mu_t
\]

- EWMA second moment:
\[
m2_t
\]

- EWMA cross moment (lag \(k\)):
\[
c_t^{(k)}
\]

Memory complexity:
\[
O(1)
\]

---

## Per-Trade Update Algorithm (Explicit)

At each trade \(t\):

### Step 1 — Construct analysis stream

\[
x_t =
\begin{cases}
s_t & \text{if mode = sign} \\
s_t v_t & \text{if mode = signed\_volume}
\end{cases}
\]

---

### Step 2 — Retrieve lagged value

If \(t > k\):

\[
x_{t-k} = \text{LagBuffer}[k]
\]

Otherwise:
- Insufficient history (warmup phase)

---

### Step 3 — Form lag product

\[
y_t = x_t \cdot x_{t-k}
\]

This is the only structural pairing performed.

---

### Step 4 — Compute EWMA weight

\[
\alpha = 1 - \exp\!\left(-\frac{\ln 2}{h}\right)
\]

Constraint:
\[
h > 0
\]

---

### Step 5 — Update EWMA states

\[
\mu_t = (1-\alpha)\mu_{t-1} + \alpha x_t
\]

\[
m2_t = (1-\alpha)m2_{t-1} + \alpha x_t^2
\]

\[
c_t^{(k)} = (1-\alpha)c_{t-1}^{(k)} + \alpha y_t
\]

No historical looping occurs.
All prior information is compressed in these scalars.

---

### Step 6 — Compute derived quantities

Variance estimate:

\[
\sigma_t^2 = m2_t - \mu_t^2
\]

Covariance estimate:

\[
\gamma_t^{(k)} = c_t^{(k)} - \mu_t^2
\]

Lag-\(k\) serial correlation:

\[
\hat\rho_t(k) =
\frac{\gamma_t^{(k)}}{\max(\epsilon, \sigma_t^2)}
\]

Constraint:
\[
\epsilon > 0
\]

---

### Step 7 — Update Lag Buffer

Push \(x_t\) into circular buffer.
Drop oldest value if buffer is full.

---

## Warmup Requirements

Emission valid only when:

1. Lag buffer populated:
\[
N_t \ge k
\]

2. EWMA sufficiently stabilized:
\[
N_t \ge \text{warmup\_multiple} \cdot h
\]
(if configured)

Before validity:
- Emit NaN

Warmup affects emission only.
State updates always continue.

---

## Update Frequency

- Internal state update: **every trade**
- Output emission: **at Layer A bar close** (or downstream snapshot)

State remains continuous across bars.
No reset at bar boundaries.

---

## Numerical Guards

- Guard \(k \ge 1\)
- Guard \(h > 0\)
- Guard \(\epsilon > 0\)
- Guard denominator:
\[
\sigma_t^2 \ge 0
\]

If \(\sigma_t^2 \le 0\):
- Emit 0 or NaN (implementation-defined but consistent)

---

## Memory Complexity Summary

\[
O(k) \text{ for structural lag buffer}
\]

\[
O(1) \text{ for EWMA states}
\]

No rolling window.
No historical recomputation.
All history compressed into exponential states.

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \(s_t\) and optional \(v_t\) |
| Trade Tick (Liquidations) | Context | Optional restriction to liquidation sub-stream |
| Spread (scaled) | Not Used | — |
| Visible Liquidity | Not Used | — |
| Liquidity Withdrawal | Not Used | — |
| Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

---

## 6. Core Insight

Trade direction is not random at short horizons.

Persistent positive autocorrelation indicates organized execution such as order splitting,
where a large participant feeds many child orders in the same direction.

Low autocorrelation indicates balanced, noisy flow.

Negative autocorrelation indicates rapid alternation consistent with market making
or short-horizon mean-reversion strategies.

This feature measures how structured and persistent the tape is.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Serial Correlation | \(\hat\rho_t(k)\) | Scalar | EWMA lag-\(k\) autocorrelation estimate |
| EWMA Mean | \(\mu_t\) | State | EWMA mean of \(x_t\) |
| EWMA Second Moment | \(m2_t\) | State | EWMA of \(x_t^2\) |
| EWMA Cross Moment | \(c_t^{(k)}\) | State | EWMA of \(x_t x_{t-k}\) |
| Lag Buffer | — | State | Stored \(x_{t-k}\) values of length \(k\) |

