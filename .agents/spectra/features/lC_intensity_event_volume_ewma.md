# lC.intensity.event_volume.ewma

---

# 0. Purpose

Event Volume Intensity measures magnitude-weighted activity of structural event type \(E\) per unit time.

Unlike arrival intensity (event count rate), this operator measures how much total volume (or notional, or size) flows through the event stream per unit time.

Layer C updates continuously at each event of type \(E\).  
The state is snapshotted at Layer A bar close.

Rolling windows are not permitted.  
Half-life EWMA is mandatory.

---

# 1. Mathematical Specification

## 1.1 Event and Volume Definition

Let:

- \( \{t_i^E\}_{i\ge1} \) denote timestamps of events of type \(E\)
- \( q_i^E \ge 0 \) denote magnitude of event \(i\)  
- Units of \( q_i^E \): contracts, USD notional, shares, etc. (must remain consistent)

Define inter-arrival gap:

\[
\Delta t_i = t_i^E - t_{i-1}^E
\]

Units: time

---

## 1.2 Instantaneous Volume Rate

Define instantaneous magnitude rate:

\[
r_i^{vol} = \frac{q_i^E}{\Delta t_i}
\]

Units:

- (volume units) per unit time  
  e.g., contracts/sec, USD/sec

This represents the instantaneous magnitude flow intensity.

---

## 1.3 Mandatory Half-Life Decay

Let:

- \( h_{vol} > 0 \) = volume intensity half-life  
- Units: time  

Define adaptive gain:

\[
\alpha_i =
1 - \exp\left(
-\frac{\ln(2)\,\Delta t_i}{h_{vol}}
\right)
\]

Properties:

- \( \alpha_i \in (0,1) \)
- Larger time gaps increase adaptation weight
- Smaller gaps stabilize estimate during rapid bursts

Half-life is mandatory.

---

## 1.4 Streaming EWMA Volume Intensity State

Define persistent state:

\[
\lambda_i^{E,vol} =
(1-\alpha_i)\lambda_{i-1}^{E,vol}
+
\alpha_i r_i^{vol}
\]

Where:

- \( \lambda_i^{E,vol} \) = magnitude-weighted intensity
- Units: volume per unit time

State is updated only when event \(E\) occurs.

---

## 1.5 State Sampling Rule

Layer C updates per event of type \(E\).

At Layer A bar close, the current \( \lambda^{E,vol} \) is snapshotted.

No rolling window aggregation occurs.

---

# 2. Detection Logic

Interpretation:

- High \( \lambda^{E,vol} \) → large magnitude flow concentrated in time
- Low \( \lambda^{E,vol} \) → weak magnitude flow
- Rapid increase → aggressive structural pressure
- Sustained elevation → persistent magnitude dominance

Failure Modes:

- Extremely small \( h_{vol} \) produces unstable spikes.
- Extremely large \( h_{vol} \) masks fast regime transitions.
- Large isolated events may dominate estimate temporarily.

No new mathematical state is introduced here.

---

# 3. Hyperparameters

| Symbol | Meaning | Units | Effect |
|--------|----------|--------|--------|
| \( h_{vol} \) | Volume intensity half-life | time | Controls smoothing memory |
| \( \varepsilon \) | Minimum gap clamp | time | Prevents division blow-up when \( \Delta t_i \to 0 \) |

Half-life is mandatory.

---

# 4. Production Configuration

Required Inputs:
- Event timestamps \( t_i^E \)
- Event magnitudes \( q_i^E \)

Update Frequency:
- Event-driven (per event \(E\))
- Snapshot at Layer A bar close

Warmup Requirements:
- Recommended observation span ≥ \( 5h_{vol} \)

Numerical Guards:
- Enforce \( \Delta t_i \leftarrow \max(\Delta t_i, \varepsilon) \)
- Enforce \( h_{vol} > 0 \)
- Enforce \( q_i^E \ge 0 \)
- Ensure magnitude units are consistent across the stream

Modes:
- scalar: \( q_i^E \) provided directly by an event field (e.g., size, notional, |ΔOI|)
- reduced: \( q_i^E \) derived by reducing depth bucket vectors over a defined bucket scope
- bucketwise: per-bucket magnitude \( q_i^E[b] \) with one intensity state per bucket index

Memory Complexity:
- scalar / reduced: O(1)
- bucketwise: O(K), where \(K\) is number of active buckets

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Trade volume intensity |
| Trade Tick (Liquidations) | Primary | Liquidation magnitude flow |
| Liquidity Withdrawal | Primary | Volume of removed liquidity |
| Liquidity Provision | Primary | Volume of added liquidity |
| Open Interest Change | Primary | Position size intensity |
| Funding Rate | Not Used | Not a magnitude event stream |

Magnitude definition must be explicitly defined upstream.

---

# 6. Core Insight

Event Volume Intensity measures how much structural magnitude flows through the system per unit time.

It differs from arrival intensity:

- Arrival intensity measures frequency.
- Volume intensity measures size-weighted pressure.

High values indicate concentrated structural force.

Low values indicate weak or dispersed activity.

Extreme sustained values imply structural stress or dominant participation.

This feature captures magnitude speed, not direction.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Volume Intensity State | \( \lambda_i^{E,vol} \) | State | EWMA magnitude-weighted intensity |
| Inter-Arrival Gap | \( \Delta t_i \) | Scalar | Time since last event |
| Instantaneous Volume Rate | \( r_i^{vol} \) | Scalar | \( q_i^E / \Delta t_i \) instantaneous flow |

