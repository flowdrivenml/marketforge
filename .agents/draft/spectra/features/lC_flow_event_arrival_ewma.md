# lC.intensity.event_arrival.ewma

---

# 0. Purpose

Event Arrival Intensity measures how frequently a structural event of type \(E\) occurs per unit time.

It produces a continuous-time exponentially weighted estimate of arrival rate, enabling detection of activity surges, structural quieting, and regime transitions.

Layer C updates the intensity state continuously on event arrivals and snapshots the state at Layer A bar close.

---

# 1. Mathematical Specification

## 1.1 Event Process Definition

Let:

- \( \{t_i^E\}_{i\ge1} \) denote timestamps of structural events of type \(E\)
- Units: seconds (or milliseconds; must remain consistent)

Define inter-arrival gap:

\[
\Delta t_i = t_i^E - t_{i-1}^E
\]

Units: time

---

## 1.2 Mandatory Half-Life Decay

Let:

- \( h_\lambda > 0 \) = intensity half-life
- Units: time

Define adaptive gain:

\[
\alpha_i = 1 - \exp\left(-\frac{\ln(2)\,\Delta t_i}{h_\lambda}\right)
\]

Properties:

- \( \alpha_i \in (0,1) \) for \( \Delta t_i > 0 \)
- Larger gaps → larger update weight (faster adaptation after inactivity)
- Smaller gaps → smaller update weight (stabilizes during rapid bursts)

---

## 1.3 Streaming EWMA Intensity State

Define instantaneous rate proxy:

\[
r_i = \frac{1}{\Delta t_i}
\]

Units: events per unit time

Define intensity state:

\[
\lambda_i^E = (1-\alpha_i)\lambda_{i-1}^E + \alpha_i r_i
\]

Where \( \lambda_i^E \) is a persistent state updated at each event of type \(E\).

---

## 1.4 State Sampling Rule

Layer C updates on each event arrival of type \(E\).

At Layer A bar close, the current \( \lambda^E \) is snapshotted and assigned to that bar.

---

# 2. Detection Logic

Optional regime interpretation:

- High \( \lambda^E \) → elevated structural activity (surge regime)
- Low \( \lambda^E \) → quiet structural conditions
- Rapid rise in \( \lambda^E \) → onset of activity shock

Failure Modes:

- Extremely small \( h_\lambda \) yields unstable spikes.
- Extremely large \( h_\lambda \) suppresses fast transitions.
- If timestamps are coarse/quantized, \( \Delta t_i \) may collapse to zero.

No new mathematical state is introduced here.

---

# 3. Hyperparameters

| Symbol | Meaning | Units | Effect |
|--------|----------|--------|--------|
| \( h_\lambda \) | Intensity half-life | time | Controls smoothing memory and adaptation rate |
| \( \varepsilon_t \) | Minimum time gap clamp | time | Prevents division blow-up when \( \Delta t_i \to 0 \) |

Half-life is mandatory.

---

# 4. Production Configuration

**Required Inputs:**

- Event-driven timestamp stream \( \{t_i^E\}_{i\ge 1} \) for structural event type \(E\).
- Timestamps MUST be monotonic and expressed in a consistent time unit.

Clock-sampled feeds (fixed cadence) are not suitable inputs, as they induce near-constant \(\Delta t\) and collapse the signal.

---

**Update Frequency:**

- Event-driven: update state once per arrival of event type \(E\).
- At Layer A bar close, snapshot the latest \(\lambda_i^E\) to the bar.
- No intra-bar aggregation occurs inside Layer C.

---

**Warmup / Validity Gate (Production):**

- Initialize \(\lambda_0^E = 0\) (or a configured prior).
- Output SHOULD be treated as invalid (emit `NaN`) until sufficient elapsed time has passed to wash out initialization bias.
- Recommended rule:

  \[
  t_i - t_0 \ge k \cdot h_\lambda
  \]

  where \(k \in [3,5]\) (default \(k=5\)).

This warmup gate does not alter the recursion; it only controls output validity.

---

**Numerical Guards:**

- Enforce \(h_\lambda > 0\).
- Enforce \(\varepsilon_t > 0\).
- Clamp gaps:

  \[
  \Delta t_i \leftarrow \max(\Delta t_i, \varepsilon_t)
  \]

- If timestamps are equal or quantized, the clamp prevents \(r_i = 1/\Delta t_i\) blow-ups.

---

**Memory Complexity:**

- O(1) — maintains a single scalar state \(\lambda^E\) (plus last timestamp for \(\Delta t\)).

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Trade arrival rate intensity |
| Liquidation Tick | Primary | Liquidation arrival rate intensity (cascade activity) |
| Open Interest Delta (Event-Driven) | Primary | Valid only if exchange emits OI on-change updates; fixed-interval OI feeds are not suitable |
| Funding Update (Event-Driven) | Context | Only meaningful if updates are irregular; scheduled funding intervals are not suitable |


---

# 6. Core Insight

Event Arrival Intensity measures the speed of structural activity.

Rising values indicate accelerating participation or stress.

Falling values indicate fading engagement or reduced structural updates.

Extreme values imply burst regimes where microstructure may be dominated by shocks, cascades, or concentrated execution.

This feature captures frequency, not magnitude or direction.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Intensity State | \( \lambda_i^E \) | State | EWMA arrival rate estimate |
| Inter-Arrival Gap | \( \Delta t_i \) | Scalar | Time since last event of type \(E\) |
| Instantaneous Rate | \( r_i \) | Scalar | \(1/\Delta t_i\) instantaneous proxy |


