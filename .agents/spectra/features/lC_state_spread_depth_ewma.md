# lC.state.spread_depth

---

## 0. Purpose

Track a depth-aware spread liquidity state using **depth ticks (L2 updates)** as the update clock.

This operator maintains a **continuous-time EWMA state** of spread (raw and/or scaled) computed on every depth event.  
At bar close, the current state is snapshotted for bar-level context.

This is a **regime/state tracker**, not a bar-averaged TWAP and not a spatial grid feature.

---

## 1. Mathematical Specification

## 1.1 Depth Tick Inputs (Event-Time)

On each depth update at time \( t_i \):

Best bid/ask:
\[
P^b_{t_i}, \; P^a_{t_i}
\]

Mid:
\[
m_{t_i} = \frac{P^a_{t_i} + P^b_{t_i}}{2}
\]

Tick size \( \tau > 0 \), numerical guard \( \varepsilon > 0 \).

---

## 1.2 Instantaneous Spread

Raw spread:
\[
\mathrm{Spr}_{t_i} = P^a_{t_i} - P^b_{t_i}
\]

Scaled spread:
\[
\mathrm{Spr}^{\text{scaled}}_{t_i} =
\frac{\mathrm{Spr}_{t_i}}{m_{t_i} + \varepsilon} \cdot \kappa
\]

---

## 1.3 Continuous-Time Half-Life EWMA (Depth Clock)

Let half-life \( h > 0 \) in **time units (seconds)**.

For consecutive depth ticks:

\[
\Delta t_i = \max(t_i - t_{i-1}, \varepsilon_t)
\]

If \( h \le 1 \):

\[
x_{t_i} = \mathrm{Spr}_{t_i}
\]

(No smoothing — pass-through.)

If \( h > 1 \):

\[
\alpha_i = 1 - \exp\left(-\ln(2)\frac{\Delta t_i}{h}\right)
\]

\[
x_{t_i} =
(1-\alpha_i)x_{t_{i-1}}
+
\alpha_i \mathrm{Spr}_{t_i}
\]

Where \( x_{t_i} \) may represent:

- Raw spread state
- Scaled spread state

Initial condition:
\[
x_{t_0} = \mathrm{Spr}_{t_0}
\]

---

## 1.4 Bar Snapshot (No Bar Smoothing)

At bar close time \( t_B \):

\[
\mathrm{Spr}^{\text{state}}_B = x_{t_B}
\]

There is **no averaging across bars**.  
Bars only snapshot the current depth-time EWMA state.

---

## 2. Interpretation

Normal liquidity regime:
- Stable and tight EWMA spread state
- Low scaled spread

Degraded liquidity regime:
- Persistent widening of EWMA spread
- Sustained elevated scaled spread

Failure modes:
- Quote flicker → mitigated naturally by depth-time EWMA
- Extremely sparse updates → handled by time-adaptive decay

---

## 3. Hyperparameters

| Key | Symbol | Meaning | Low Value Effect | High Value Effect | Typical |
|-----|--------|---------|------------------|-------------------|---------|
| Half-Life | \(h\) | Memory in seconds (depth clock) | Reactive | Slow regime | 3–10s |
| Spread Scale | \(\kappa\) | Scaling for normalized spread | Smaller magnitudes | Larger magnitudes | 1.0 |
| Time Clamp | \(\varepsilon_t\) | Min Δt for stability | Sensitive | Stable | 1e-3 |
| Epsilon | \(\varepsilon\) | Mid normalization guard | Instability | Stable | 1e-8 |

Convention:
- \( h \le 1 \) → no smoothing (pass-through)
- \( h > 1 \) → exponential half-life smoothing

---

## 4. Production Configuration

### Update Clock

- **Primary clock:** Depth ticks (L2 updates, event-driven in time)
- The EWMA state updates on **every depth event**
- Bars do **not** drive the recursion

---

### Bar Interaction

- At bar close \( t_B \):
  - Snapshot the current depth-time state:
    \[
    \mathrm{Spr}^{\text{state}}_B = x_{t_B}
    \]
- No bar-time averaging
- No cross-bar smoothing
- Bars are strictly **read-only consumers** of the state

---

### Required Inputs

- Event-driven depth stream
- Best bid \( P^b_t \)
- Best ask \( P^a_t \)
- Timestamps with sub-second resolution

Optional:
- Mid price (if not computed internally)
- Scaled spread parameters \( \kappa, \varepsilon \)

---

### Warmup / Validity Gate

State is valid only after:

\[
\text{elapsed\_time} \ge \text{warmup\_multiple} \cdot h
\]

Typical:
- `warmup_multiple = 3.0`

This gate affects emission only —  
it does **not** modify the internal recursion.

---

### Numerical Guards

- Clamp:
  \[
  \Delta t_i = \max(t_i - t_{i-1}, \varepsilon_t)
  \]
- Use \( \varepsilon \) when normalizing by mid price
- Optional clipping of extreme spread spikes (instrument-dependent)

---

### Memory / Complexity

- O(1) state per instance
- No rolling windows
- Pure recursive half-life EWMA

---

### Operational Guarantees

- Stable under irregular event spacing
- Naturally suppresses quote flicker
- Consistent with other Δt-adaptive intensity operators

---

## 5. Structural Data Feature Compatibility

Computed directly from Depth (L2).

| Structural Feature | Role | Notes |
|-------------------|------|-------|
| Trade Tick | Not Used | No trades required |
| Spread (scaled) | Derived | Output |
| Visible Liquidity | Not Required | Touch only |

---

## 6. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Raw Spread State | \( \mathrm{Spr}^{\text{state}}_B \) | Scalar ≥ 0 | Depth-time EWMA spread (snapshotted at bar close) |
| Scaled Spread State | \( \mathrm{Spr}^{\text{scaled,state}}_B \) | Scalar ≥ 0 | Normalized EWMA spread (if enabled) |
| Instantaneous Spread | \( \mathrm{Spr}_{t_i} \) | Scalar ≥ 0 | Per-depth-tick raw spread |
| Mid Price | \( m_{t_i} \) | Scalar > 0 | Mid at depth tick |

---

## Important Distinction

- `spread_ewma` → **Depth tick EWMA state**, snapshotted at bars.
- `bar_spread_shape` → **Within-bar time-weighted average of multi-level spread geometry**.

They operate on different clocks and serve different purposes.
