# lC.diag.intensity.relative_ratio

---

## 0. Purpose

Measure the relative activity between two structural **event-driven** processes by comparing their exponentially weighted arrival rates.

This feature detects dominance shifts between competing structural processes  
(e.g., withdrawal vs provision shocks, aggressive buy vs sell trades, liquidation vs normal trades).

This operator is based on **continuous-time arrival-rate estimation** using inter-arrival gaps \( \Delta t \).

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Event Processes (Event-Driven Only)

Let two structural event types be defined:

\[
E_1, \quad E_2
\]

Each generates timestamped arrivals:

\[
\{ t_i^{(1)} \}, \quad \{ t_j^{(2)} \}
\]

**Important constraint:**

This operator requires **irregular, event-driven timestamps**.

It does **not** work on clock-sampled depth snapshots  
(e.g., depth sampled every 1 second), because:

- \( \Delta t \) becomes constant,
- intensity collapses to sampling rate,
- ratio becomes structurally meaningless.

If depth is to be used, it must first be **eventized** upstream  
(e.g., withdrawal/provision triggers, L1 change thresholds, shock gates).

---

### 1.2 Continuous-Time EWMA Intensity

For each event stream \(E_k\), define:

Inter-arrival gap:

\[
\Delta t_i^{(k)} = t_i^{(k)} - t_{i-1}^{(k)}
\]

Clamp:

\[
\Delta t_i^{(k)} \leftarrow \max(\Delta t_i^{(k)}, \varepsilon_t)
\]

Instantaneous rate proxy:

\[
r_i^{(k)} = \frac{1}{\Delta t_i^{(k)}}
\]

Let:

\[
h_\lambda > 0
\]

be the intensity half-life (time units).

Adaptive gain:

\[
\alpha_i^{(k)} =
1 - \exp\!\left( -\frac{\ln(2)\,\Delta t_i^{(k)}}{h_\lambda}
\right)
\]

Recursive intensity state:

\[
\lambda_i^{(k)} =
(1-\alpha_i^{(k)})\lambda_{i-1}^{(k)} + \alpha_i^{(k)} r_i^{(k)}
\]

Where:

\[
\lambda_i^{(k)} \ge 0
\]

Interpretation:

\(\lambda_i^{(k)}\) estimates arrival rate (events per unit time)  
under exponential forgetting.

---

### 1.3 Relative Intensity Ratio

Define:

\[
R_i^{E_1/E_2} =
\frac{\lambda_i^{(1)}}
{\max(\epsilon, \lambda_i^{(2)})}
\]

where:

\[
\epsilon > 0
\]

Optional log form:

\[
\tilde R_i^{E_1/E_2} =
\log
\left(
\frac{\lambda_i^{(1)}}
{\max(\epsilon, \lambda_i^{(2)})}
\right)
\]

---

## 2. Detection Logic

Interpretation:

- \(R > 1\): \(E_1\) firing faster than \(E_2\)
- \(R < 1\): \(E_2\) firing faster than \(E_1\)
- Persistent drift → structural dominance shift

Failure modes:

- Very low activity regimes amplify noise.
- Extremely small \(h_\lambda\) causes instability.
- Extremely large \(h_\lambda\) masks regime shifts.
- Clock-sampled feeds invalidate arrival-rate modeling.

No additional mathematical state is introduced.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Units |
|-----------|--------|---------|-------|
| Half-life | \(h_\lambda\) | Intensity half-life | time |
| Gap Clamp | \(\varepsilon_t\) | Minimum allowed Δt | time |
| Ratio Guard | \(\epsilon\) | Denominator stabilizer | rate units |
| Ratio Mode | — | {linear, log} | — |

Half-life is mandatory.

---

## 4. Production Configuration

### Required Inputs

- Two **event-driven timestamp streams**:
  - \( \{ t_i^{(1)} \} \)
  - \( \{ t_j^{(2)} \} \)

Each must represent genuine structural triggers.

Not allowed:

- Fixed-interval depth snapshots
- Scheduled funding updates
- Regular polling feeds

Allowed:

- Trade ticks
- Liquidation ticks
- Withdrawal/provision events
- On-change OI updates
- Any upstream-defined event gate

---

### Update Frequency

- Event-driven.
- Each stream updates independently on its own arrivals.
- Ratio is evaluated whenever either state updates.
- At Layer A bar close, latest states are snapshotted.
- No intra-bar aggregation inside Layer C.

---

### Warmup / Validity Gate

Initialize:

\[
\lambda_0^{(1)} = 0, \quad \lambda_0^{(2)} = 0
\]

Outputs SHOULD be treated as invalid (emit `NaN`) until:

\[
\text{elapsed\_time} \ge k \cdot h_\lambda
\]

Recommended:

\[
k \in [3,5], \quad \text{default } k=5
\]

Warmup does not modify recursion;  
it only gates output validity.

---

### Numerical Guards

- Enforce \(h_\lambda > 0\)
- Enforce \(\varepsilon_t > 0\)
- Enforce \(\epsilon > 0\)
- Clamp \( \Delta t \leftarrow \max(\Delta t, \varepsilon_t) \)

---

### Memory Complexity

- O(1)
- Two scalar intensity states
- One ratio scalar

No rolling buffers required.

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Trade arrival dominance |
| Trade Tick (Liquidations) | Primary | Forced-flow dominance |
| Liquidity Withdrawal | Primary | Withdrawal shock rate |
| Liquidity Provision | Primary | Provision shock rate |
| Open Interest Change | Context | OI update intensity (if event-driven) |
| Visible Liquidity (raw snapshots) | Not Supported | Must be eventized upstream |
| Funding Rate (scheduled) | Not Supported | Fixed cadence invalidates Δt modeling |

---

## 6. Core Insight

This operator measures **relative speed**, not magnitude.

It captures:

- Which structural process is accelerating
- Which structural process is fading
- Regime shifts in activity dominance

It does not measure:

- Volume
- Direction
- Flow imbalance
- Spatial defense

It purely measures **arrival-rate dominance**.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Intensity \(E_1\) | \( \lambda^{(1)} \) | State | EWMA arrival rate of event \(E_1\) |
| Intensity \(E_2\) | \( \lambda^{(2)} \) | State | EWMA arrival rate of event \(E_2\) |
| Relative Ratio | \( R^{E_1/E_2} \) | Scalar | Arrival-rate dominance |
| Log Ratio (optional) | \( \tilde R^{E_1/E_2} \) | Scalar | Log intensity ratio |

