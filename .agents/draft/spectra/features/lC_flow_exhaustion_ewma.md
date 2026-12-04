# lC.flow.exhaustion.ewma

---

# 0. Purpose

The Exhaustion Indicator detects collapse of one-sided structural pressure after a persistent imbalance regime.

It measures when a previously dominant flow intensity rapidly decays, indicating conviction loss, depletion of aggressive participation, or potential reversal.

Layer C updates continuously on structural flow events.
States are snapshotted at Layer A bar close.

Rolling windows are not permitted.
Half-life EWMA is mandatory.

---

# 1. Mathematical Specification

## 1.1 Instantaneous Flow Definition

Let event index \( t \) denote structural update index.

Let:

\[
f_t \in \mathbb{R}
\]

be instantaneous signed flow intensity.

Examples:

- Trades: Buy volume − Sell volume
- Depth: Adds − Cancels
- Open Interest: \( \Delta OI_t \)
- Liquidations: Long − Short liquidations

Units: must remain consistent across time.

---

## 1.2 Flow EWMA State

Let:

- \( h_\Phi > 0 \) = flow half-life
- Units: events or time (must be explicitly chosen)

Define decay coefficient:

\[
\alpha = 1 - 2^{-1/h_\Phi}
\]

Define smoothed flow state:

\[
\Phi_t = (1-\alpha)\Phi_{t-1} + \alpha f_t
\]

Where:

- \( \Phi_t \in \mathbb{R} \)
- State is persistent

---

## 1.3 Continuous Exhaustion Strength

Define exhaustion strength:

\[
E_t =
\max
\left(
0,
\frac{\Phi_{t-1} - \Phi_t}{|\Phi_{t-1}| + \varepsilon}
\right)
\]

Where:

- \( \varepsilon > 0 \) = numerical guard
- \( E_t \in [0,1] \)

Properties:

- \( E_t = 0 \) → no decay or strengthening
- Large \( E_t \) → rapid collapse of prior flow

This measures relative contraction of structural pressure.

---

## 1.4 Optional Binary Exhaustion Flag

Let:

- \( q_p > 0 \) = high-flow threshold
- \( \beta \in (0,1) \) = minimum drop fraction
- \( \Delta P_t \) = price change over same update interval

Define binary exhaustion indicator:

\[
\text{ExhaustFlag}_t =
\mathbf{1}
\Big[
|\Phi_{t-1}| > q_p,
\quad
|\Phi_t| < (1-\beta)|\Phi_{t-1}|,
\quad
\Phi_{t-1} \cdot \Delta P_t \le 0
\Big]
\]

Interpretation:

- Flow was strong
- Flow collapsed materially
- Price failed to continue in same direction

---

## 1.5 State Sampling Rule

Layer C updates at each structural flow event.

At Layer A bar close, \( \Phi_t \), \( E_t \), and optional flag are snapshotted.

No rolling window aggregation occurs.

---

# 2. Detection Logic

Interpretation:

- High \( |\Phi_t| \) → strong directional conviction
- Rising \( E_t \) → rapid decay of conviction
- Sustained high \( E_t \) → structural fatigue
- Binary flag → exhaustion event

Failure Modes:

- Extremely small \( h_\Phi \) produces noisy reversals.
- Extremely large \( h_\Phi \) masks rapid collapses.
- If \( f_t \) is not properly normalized, exhaustion scale becomes unstable.
- Without price confirmation, flow decay alone may represent temporary pause.

No new mathematical state is introduced here.

---

# 3. Hyperparameters

| Symbol | Meaning | Units | Effect |
|--------|----------|--------|--------|
| \( h_\Phi \) | Flow half-life | events or time | Controls persistence memory |
| \( \beta \) | Drop fraction threshold | unitless | Sensitivity of binary trigger |
| \( q_p \) | High-flow threshold | same as \( \Phi \) | Defines burst regime |
| \( \varepsilon \) | Numerical guard | same as \( \Phi \) | Prevents division instability |

Half-life is mandatory.

---

# 4. Production Configuration

**Required Inputs:**

- Signed flow stream \( f_t \in \mathbb{R} \), defined per structural update.
  - For scalar products (e.g., trades, OI delta):
    - \( f_t \) is either directly provided (field) or derived as net flow (Side A − Side B).
  - For depth-derived products:
    - `mode: reduced` → bucket vectors are reduced to scalars \(A_t, B_t\), then \( f_t = A_t - B_t \).
    - `mode: bucketwise` → per-bucket signed flow \( f_t[j] = A_t[j] - B_t[j] \) and state is maintained per bucket index.

- Optional price change \( \Delta P_t \) if binary exhaustion confirmation is enabled.

All flow units must remain consistent over time.

---

**Update Frequency:**

- Event-driven.
- State updates on every accepted structural flow update.
- At Layer A bar close, the latest \( \Phi_t \), \( E_t \), and optional flag are snapshotted.
- No rolling windows or intra-bar aggregation occur inside Layer C.

---

**Warmup / Validity Gate (Production):**

- Initialize \( \Phi_0 = 0 \) (or configured prior).
- Output SHOULD be treated as invalid (emit `NaN`) until sufficient updates have washed out initialization bias.
- Recommended rule:

  \[
  N_{\text{events}} \ge k \cdot h_\Phi
  \]

  where \( k \in [3,5] \) (default \( k=5 \)).

This warmup gate does not alter the recursion.

---

**Numerical Guards:**

- Enforce \( h_\Phi > 0 \).
- Enforce \( \varepsilon > 0 \).
- Clamp denominator in exhaustion strength:

  \[
  |\Phi_{t-1}| + \varepsilon
  \]

- Optional: skip updates if \( |f_t| \) is below a configured minimum threshold to avoid noise injection (especially in bucketwise mode).

---

**Memory Complexity:**

- `mode: reduced` or scalar flow:
  - O(1) — single persistent flow state \( \Phi_t \) plus exhaustion metric.

- `mode: bucketwise`:
  - O(K) — one persistent state per active bucket index.

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Aggressive taker exhaustion |
| Liquidity Withdrawal | Primary | Withdrawal pressure collapse |
| Liquidity Provision | Primary | Refill exhaustion |
| Open Interest Change | Primary | Position build fatigue |
| Liquidation Ticks | Primary | Cascade termination detection |
| Visible Liquidity | Context | Optional normalization |

Flow definition must be explicitly defined upstream.

---

# 6. Core Insight

Exhaustion measures when structural pressure runs out of fuel.

It detects fading participation after a sustained imbalance.

High exhaustion values indicate that the dominant side is no longer reinforcing the move.

When exhaustion occurs without price continuation, it signals potential reversal or absorption.

This operator captures decay of conviction, not direction itself.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Flow State | \( \Phi_t \) | State | Smoothed signed flow intensity |
| Exhaustion Strength | \( E_t \) | Scalar | Relative contraction of flow |
| Exhaustion Flag | \( \text{ExhaustFlag}_t \) | Scalar | Binary exhaustion event indicator |


