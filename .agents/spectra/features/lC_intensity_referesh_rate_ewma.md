# lC.intensity.refresh_rate.ewma

---

# 0. Purpose

Event Refresh / Replacement Rate measures how frequently structural state components are replenished, replaced, or rebuilt.

It quantifies structural turnover in liquidity, positioning, or other state variables.

The operator runs continuously on refresh-type events and snapshots its state at Layer A bar close.

Rolling windows are not permitted.  
Half-life EWMA is mandatory.

---

# 1. Mathematical Specification

## 1.1 Refresh Event Definition

Let:

- \( \{t_i^{R}\}_{i\ge1} \) denote timestamps of refresh / replacement events
- Units: time (seconds or milliseconds; must remain consistent)

A refresh event is defined as a structural replacement of previously consumed or removed state, e.g.:

- Liquidity replenishment after withdrawal
- Order book level refill
- Position rebuild after liquidation
- Depth refresh at a bucket

Define counting index \( i \) over refresh events only.

---

## 1.2 Inter-Arrival Gap

\[
\Delta t_i = t_i^{R} - t_{i-1}^{R}
\]

Units: time

---

## 1.3 Mandatory Half-Life Decay

Let:

- \( h_R > 0 \) = refresh half-life  
- Units: time  

Define adaptive gain:

\[
\alpha_i =
1 - \exp\left(
-\frac{\ln(2)\,\Delta t_i}{h_R}
\right)
\]

Properties:

- \( \alpha_i \in (0,1) \)
- Larger gaps increase adaptation weight
- Smaller gaps stabilize estimate during rapid refill bursts

Half-life is mandatory.

---

## 1.4 Streaming EWMA Refresh Rate

Define instantaneous rate proxy:

\[
r_i = \frac{1}{\Delta t_i}
\]

Units: refresh events per unit time

Define refresh intensity state:

\[
\lambda_i^{R} =
(1-\alpha_i)\lambda_{i-1}^{R}
+
\alpha_i r_i
\]

Where:

- \( \lambda_i^{R} \) is persistent state
- Updated only when refresh events occur

---

## 1.5 State Sampling Rule

Layer C updates per refresh event.

At Layer A bar close, the current \( \lambda^{R} \) is snapshotted and assigned to that bar.

No window aggregation occurs inside Layer C.

---

# 2. Detection Logic

Interpretation:

- High \( \lambda^{R} \) → rapid structural replenishment
- Low \( \lambda^{R} \) → slow structural rebuilding
- Rapid increase → aggressive refill regime
- Rapid decrease → structural exhaustion or fragile liquidity

Failure Modes:

- Extremely small \( h_R \) produces unstable rate spikes.
- Extremely large \( h_R \) masks rapid structural turnover.
- If refresh definition is ambiguous, rate becomes noisy.

No new mathematical state is introduced here.

---

# 3. Hyperparameters

| Symbol | Meaning | Units | Effect |
|--------|----------|--------|--------|
| \( h_R \) | Refresh half-life | time | Controls smoothing and adaptation speed |
| \( \varepsilon \) | Minimum gap clamp | time | Prevents division blow-up when \( \Delta t_i \to 0 \) |

Half-life is mandatory.

---

# 4. Production Configuration

**Required Inputs:**

- Refresh / replacement event timestamps
  \[
  t_i^{R}
  \]

**Update Frequency:**

- Event-driven (updates only on refresh events)

**Product Constraints:**

- Input stream must be event-driven with irregular gaps \( \Delta t_i \)
- Depth-derived features sampled at fixed cadence are not valid inputs unless eventized upstream (emit only on-change / threshold-defined refresh events)

**Warmup Requirements:**

- Recommended observation span ≥
  \[
  5h_R
  \]

**Numerical Guards:**

- Enforce gap clamp
  \[
  \Delta t_i \leftarrow \max(\Delta t_i, \varepsilon)
  \]
- Enforce
  \[
  h_R > 0
  \]

**Memory Complexity:**

- O(1) — single scalar state
  \[
  \lambda_i^{R}
  \]

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Liquidity Provision | Conditional | Suitable only if provision is eventized into true refresh events (not fixed-interval depth snapshots) |
| Liquidity Withdrawal | Context | Often precedes refresh; may be used upstream to define refresh conditions |
| Visible Liquidity | Context | Depth context used to detect restoration upstream; not itself a refresh event stream if clock-sampled |
| Trade Tick (All Trades) | Derived | Can define refresh proxies (e.g., refill after consumption) if event definition is explicit upstream |
| Open Interest Change | Derived | Position rebuild events only if \( \Delta OI_t \) is event-driven (on-change) |
| Funding Rate | Not Used | Too low frequency / scheduled; not a refresh-type event process |

Refresh events must be explicitly defined upstream.

---

# 6. Core Insight

Refresh Rate measures structural rebuilding speed.

Rising values indicate aggressive liquidity replacement or rapid state turnover.

Falling values indicate structural exhaustion or slow replenishment.

High refresh combined with high withdrawal intensity suggests competitive liquidity replacement.

Low refresh during high consumption signals fragile structure.

This feature measures turnover of state, not arrival of generic activity.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Refresh Rate State | \( \lambda_i^{R} \) | State | EWMA refresh intensity |
| Inter-Arrival Gap | \( \Delta t_i \) | Scalar | Time since last refresh event |
| Instantaneous Rate | \( r_i \) | Scalar | \(1/\Delta t_i\) instantaneous proxy |


