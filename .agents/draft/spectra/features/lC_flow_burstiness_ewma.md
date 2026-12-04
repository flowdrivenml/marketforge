# lC.intensity.burstiness.ewma

---

# 0. Purpose

The Burstiness Index measures clustering irregularity in structural event arrivals.  
It distinguishes steady, Poisson-like flow from temporally concentrated bursts such as information shocks, liquidation cascades, or execution flurries.

The operator runs continuously on event timestamps and its state is snapshotted at Layer A bar close.

---

# 1. Mathematical Specification

## 1.1 Event Time Definitions

Let event index \( i \) denote arrival order of a structural event.

Let:

- \( t_i \) = timestamp of event \( i \)  
- Units: seconds (or milliseconds; must remain consistent)

Define inter-arrival gap:

\[
\Delta t_i = t_i - t_{i-1}
\]

Units: time

---

## 1.2 Recursive Moment Estimation

Let:

- \( h > 0 \) = half-life (units: events)
- \( \alpha = 1 - 2^{-1/h} \)

State variables:

- \( m_i \) = EWMA mean of gaps
- \( s_i \) = EWMA second moment
- \( v_i \) = variance estimate

Recursive updates:

\[
m_i = (1 - \alpha)m_{i-1} + \alpha \Delta t_i
\]

\[
s_i = (1 - \alpha)s_{i-1} + \alpha (\Delta t_i)^2
\]

\[
v_i = \max(s_i - m_i^2, 0)
\]

All states are persistent and updated at each structural event.

---

## 1.3 Burstiness Ratio

Let:

- \( \varepsilon > 0 \) = numerical guard (units: time)

Define burstiness:

\[
B_i = \frac{\sqrt{v_i}}{m_i + \varepsilon}
\]

Properties:

- \( B_i \ge 0 \)
- Low values → steady arrival rhythm
- High values → clustered arrivals (irregular timing)

---

## 1.4 State Sampling Rule

Layer C updates continuously per event.

At Layer A bar close, the latest \( B_i \) is snapshotted and assigned to that bar.

No aggregation occurs inside Layer C.

---

# 2. Detection Logic

Optional regime classification:

- High intensity + Low burstiness → steady high-frequency activity  
- High intensity + High burstiness → aggressive clustered shocks  
- Low intensity + Low burstiness → calm, Poisson-like regime  
- Low intensity + High burstiness → sparse but erratic updates  

Failure Modes:

- Extremely small \( h \) produces unstable variance estimates.
- Very large \( h \) suppresses shock detection.
- Long inactivity gaps may inflate \( m_i \) and distort normalization.

No new state is introduced here.

---

# 3. Hyperparameters

| Symbol | Meaning | Range | Effect |
|--------|----------|--------|--------|
| \( h \) | Event half-life | \( (0,\infty) \) | Controls temporal memory in event units |
| \( \varepsilon \) | Numerical guard | Small positive constant | Prevents division instability |

All decay constants must be defined here.

---

# 4. Production Configuration

## 4.1 Required Inputs

**Core Input:**
- A monotonic stream of event-driven structural updates with timestamps \( t_i \).

Burstiness consumes only timestamps.  
Event magnitude, size, direction, or state values are not used.

Clock-sampled feeds with fixed cadence (e.g., updates every 5 seconds) are not suitable inputs, as constant inter-arrival times produce near-zero burstiness.

---

## 4.2 Event Stream Definition

Burstiness operates directly on the native event stream of the product.

Each structural update is treated as one event.

Supported products include event-driven streams such as:

- Trades
- Liquidations
- OI deltas (only if exchange emits on-change updates)
- Funding updates (only if irregular / event-driven)

No additional filtering, gating, or aggregation is performed inside this operator.

---

## 4.3 State Update Logic

For each event:

1. Compute inter-arrival gap:

   \[
   \Delta t_i = t_i - t_{i-1}
   \]

2. Update recursive EWMA moments:

   \[
   m_i = (1 - \alpha)m_{i-1} + \alpha \Delta t_i
   \]

   \[
   s_i = (1 - \alpha)s_{i-1} + \alpha (\Delta t_i)^2
   \]

3. Compute variance estimate:

   \[
   v_i = \max(s_i - m_i^2, 0)
   \]

4. Compute burstiness ratio:

   \[
   B_i = \frac{\sqrt{v_i}}{m_i + \varepsilon}
   \]

If only one event has occurred, state initialization must precede burstiness computation.

---

## 4.4 Update Frequency

- Event-driven.
- State updates occur strictly on event arrival.
- No time-based sampling.
- No internal aggregation inside Layer C.

---

## 4.5 Layer A Snapshot Rule

At Layer A bar close:

- The latest available \( B_i \) is snapshotted.
- No averaging or intra-bar aggregation occurs inside Layer C.
- If no events occur within a bar, the previous state persists.

---

## 4.6 Warmup Requirements

- Recommended minimum ≥ \(5h\) accepted events.
- Before sufficient warmup, moment estimates may be unstable.

Warmup is defined in event units, not time units.

---

## 4.7 Numerical Guards

- Enforce \( v_i \ge 0 \).
- Enforce \( \varepsilon > 0 \).
- Ensure timestamps are strictly monotonic.
- If \( m_i \) becomes very small, normalization is stabilized by \( \varepsilon \).

---

# 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Measures clustering of trade arrivals |
| Liquidation Tick | Primary | Detects liquidation cascades via clustered liquidation events |
| Liquidity Withdrawal Event | Not used | Measures clustering of withdrawal events (if emitted as discrete updates) |
| Liquidity Provision Event | Not used | Measures clustering of provision events (if emitted as discrete updates) |
| Open Interest Delta (Event-Driven) | Primary | Valid only if exchange emits OI on-change updates; fixed-interval OI feeds are not suitable |
| Funding Update (Event-Driven) | Context | Only meaningful if funding updates are irregular; scheduled funding intervals are not suitable |
| Spread Snapshot | Not Used | Clock-sampled spread updates do not form a valid event process |

---

# 6. Core Insight

Burstiness measures irregularity of event timing rather than magnitude.

Rising values indicate that events are arriving in concentrated clusters rather than evenly spaced intervals.

Low values indicate rhythmically stable, memoryless flow.

High burstiness combined with high intensity signals information shocks or forced execution.

High burstiness with low intensity indicates unstable liquidity or sporadic updates.

Burstiness captures timing unpredictability, not directional imbalance.

---

# 7. Output Variables

| Output Variable | Symbol | Type | Description |
|-----------------|--------|------|-------------|
| Burstiness State | \( B_i \) | State | Recursive clustering irregularity measure |
| Mean Gap | \( m_i \) | State | EWMA mean inter-arrival time |
| Variance Gap | \( v_i \) | State | EWMA variance of inter-arrival times |
| Instant Gap | \( \Delta t_i \) | Scalar | Current inter-arrival duration |


