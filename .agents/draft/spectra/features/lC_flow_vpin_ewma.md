# lC.diag.flow.vpin.ewma

---

## 0. Purpose

Measure order flow toxicity using volume-synchronized imbalance,
implemented with exponentially weighted aggregation (no rolling buckets).

VPIN quantifies how imbalanced aggressive buy and sell volume is,
normalized by total traded volume.

High values indicate toxic, one-sided flow.
Low values indicate balanced flow.

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Trade Flow Process

Let trade events be indexed by:

\( t \in \mathbb{Z} \)

Each trade provides:

- Price \( p_t > 0 \)
- Size \( v_t > 0 \)
- Aggressor sign \( s_t \in \{-1,+1\} \)

Define signed volume increment:

\[
\Delta x_t = s_t v_t
\]

Define absolute volume increment:

\[
\Delta v_t = v_t
\]

Unit: contracts or shares.

---

### 1.2 EWMA Volume States

Let half-life be:

\( h > 0 \)

Unit: trades.

Derived weight:

\[
\alpha = 1 - \exp\!\left(-\frac{\ln(2)}{h}\right)
\]

Define EWMA buy volume:

\[
V_t^+ =
(1-\alpha)V_{t-1}^+ + \alpha\, v_t \mathbf{1}[s_t = +1]
\]

Define EWMA sell volume:

\[
V_t^- =
(1-\alpha)V_{t-1}^- + \alpha\, v_t \mathbf{1}[s_t = -1]
\]

Define EWMA total volume:

\[
V_t =
(1-\alpha)V_{t-1} + \alpha\, v_t
\]

All states are non-negative.

---

### 1.3 VPIN Toxicity Measure

Define imbalance magnitude:

\[
I_t = |V_t^+ - V_t^-|
\]

Define VPIN:

\[
VPIN_t =
\frac{I_t}{\max(\epsilon, V_t)}
\]

where:

\( \epsilon > 0 \) is a numerical guard.

Range:

\[
0 \le VPIN_t \le 1
\]

---

## 2. Detection Logic

This feature performs no classification internally.

Interpretation:

- High \( VPIN_t \): strongly one-sided aggressive volume.
- Low \( VPIN_t \): balanced two-sided trading.

Persistent high values indicate toxic flow and elevated adverse selection risk.

Failure modes:

- Very low activity regimes distort normalization.
- Large single trades may temporarily dominate EWMA states.
- Does not measure price impact directly, only imbalance.

No additional state introduced.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|------------|--------|----------|----------------|
| Half-life | \( h \) | EWMA half-life (trades) | 100 – 50000 |
| Epsilon Guard | \( \epsilon \) | Division stabilizer | 1e-12 – 1e-6 |

Only \( h \) is configurable.  
\( \alpha \) is derived internally.

---

## 4. Production Configuration

### Required Inputs
- **Trade Tick (All Trades)** providing:
  - Trade size \( v_t > 0 \)
  - Aggressor side \( s_t \in \{-1, +1\} \)

No sub-stream restriction is applied.  
All aggressive trades must be included.

---

## State Variables (Explicit)

The operator maintains three exponentially weighted states:

- EWMA Buy Volume:
  \[
  V_t^+
  \]

- EWMA Sell Volume:
  \[
  V_t^-
  \]

- EWMA Total Volume:
  \[
  V_t
  \]

All states are non-negative and updated per trade.

No rolling buckets or discrete volume bins are used.

---

## Per-Trade Update Algorithm (Explicit)

At each trade \( t \):

### Step 1 — Validate Input
- Enforce \( v_t > 0 \)
- Enforce \( s_t \in \{-1, +1\} \)

---

### Step 2 — Compute EWMA Weight

Let half-life \( h > 0 \) (in trades).

\[
\alpha = 1 - \exp\!\left(-\frac{\ln(2)}{h}\right)
\]

Constraint:
\[
h > 0
\]

---

### Step 3 — Update Volume States

\[
V_t^+ =
(1-\alpha)V_{t-1}^+
+
\alpha\, v_t \mathbf{1}[s_t = +1]
\]

\[
V_t^- =
(1-\alpha)V_{t-1}^-
+
\alpha\, v_t \mathbf{1}[s_t = -1]
\]

\[
V_t =
(1-\alpha)V_{t-1}
+
\alpha\, v_t
\]

No historical iteration occurs.
All prior information is compressed recursively.

---

### Step 4 — Compute Imbalance

\[
I_t = |V_t^+ - V_t^-|
\]

---

### Step 5 — Compute VPIN

\[
VPIN_t =
\frac{I_t}{\max(\epsilon, V_t)}
\]

Constraint:
\[
\epsilon > 0
\]

Range guarantee:
\[
0 \le VPIN_t \le 1
\]

---

## Update Frequency

- Internal state update: **every trade**
- Output emission: **snapshot at Layer A bar close**

States are continuous across bars.
No reset at bar boundaries.

---

## Warmup Requirements

Emission valid only after:

\[
N_t \ge \text{warmup\_multiple} \cdot h
\]

(if configured)

Before validity:
- Emit NaN

Warmup affects emission only.
State updates always continue.

---

## Numerical Guards

- Enforce \( v_t > 0 \)
- Enforce \( h > 0 \)
- Enforce \( \epsilon > 0 \)
- Guard denominator:
  \[
  V_t \ge 0
  \]

If \( V_t \approx 0 \):
- Emit 0 or NaN (implementation-defined but consistent)

---

## Memory Complexity

\[
O(1)
\]

Three scalar EWMA states.
No rolling windows.
No fixed-volume buckets.
No historical storage beyond recursive states.

---

## Determinism Requirements

- α must be derived strictly from configured half-life \( h \)
- Floating-point updates must be consistent across runs
- No implicit smoothing beyond EWMA recursion
- No trade filtering or sub-stream restriction

---

This implementation is purely trade-flow based and volume-synchronized via exponential decay.
No classical bucketed VPIN structure is used.

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \( v_t, s_t \) |
| Trade Tick (Liquidations) | Context | Optional restriction to liquidation-only trades |
| Spread (scaled) | Not Used | — |
| Visible Liquidity | Not Used | — |
| Liquidity Withdrawal | Not Used | — |
| Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

VPIN is strictly trade-flow based.

---

## 6. Core Insight

VPIN measures how unbalanced aggressive trading is relative to total volume.

When aggressive volume becomes strongly one-sided,
liquidity providers face elevated adverse selection risk.

Rising VPIN indicates increasing flow toxicity.
Falling VPIN indicates balanced, two-sided trading.

Unlike simple signed imbalance,
VPIN normalizes imbalance by total activity,
capturing proportional toxicity rather than raw pressure.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|------------------|--------|------|-------------|
| VPIN Toxicity | \( VPIN_t \) | Scalar | Normalized imbalance magnitude |
| EWMA Buy Volume | \( V_t^+ \) | State | EWMA of aggressive buy volume |
| EWMA Sell Volume | \( V_t^- \) | State | EWMA of aggressive sell volume |
| EWMA Total Volume | \( V_t \) | State | EWMA of total traded volume |
| Imbalance Magnitude | \( I_t \) | Scalar | Absolute difference \( |V_t^+ - V_t^-| \) |

