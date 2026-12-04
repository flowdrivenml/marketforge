# lC.diag.intensity.signed_event_imbalance.ewma

---

## 0. Purpose

Measure directional dominance between positive and negative streams of the same
structural event type by comparing their exponentially weighted intensities.

This feature captures whether event type \(E\) is occurring predominantly on the
positive side or the negative side.

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Signed Event Stream Definition

Let a structural event type \(E\) generate signed occurrences at event time \(t\).

Define signed event indicators:

\[
\mathbf 1_t^{E,+} = \mathbf 1[\text{event }E\text{ occurs with positive sign at }t]
\]

\[
\mathbf 1_t^{E,-} = \mathbf 1[\text{event }E\text{ occurs with negative sign at }t]
\]

Constraints:

\[
\mathbf 1_t^{E,+} \in \{0,1\},\quad \mathbf 1_t^{E,-} \in \{0,1\}
\]

\[
\mathbf 1_t^{E,+}\mathbf 1_t^{E,-} = 0
\]

At most one sign may occur for \(E\) at a single time index \(t\).

Examples:

- Trades: \(E\) = trade tick, sign = aggressor side
- Withdrawal/Provision: \(E\) = liquidity transition, sign = withdrawal vs provision
- ΔOI: \(E\) = open interest change, sign = build vs unwind

---

### 1.2 EWMA Intensity States

Let half-life be:

\[
h > 0
\]

Unit: bars (or ticks; must match the event clock).

Derived EWMA weight:

\[
\alpha(h) = 1 - \exp\!\left(-\frac{\ln 2}{h}\right)
\]

Define positive intensity state:

\[
\lambda_t^{E,+} =
(1-\alpha(h))\lambda_{t-1}^{E,+} + \alpha(h)\mathbf 1_t^{E,+}
\]

Define negative intensity state:

\[
\lambda_t^{E,-} =
(1-\alpha(h))\lambda_{t-1}^{E,-} + \alpha(h)\mathbf 1_t^{E,-}
\]

Range:

\[
\lambda_t^{E,+} \in \mathbb R_{\ge 0},\quad
\lambda_t^{E,-} \in \mathbb R_{\ge 0}
\]

---

### 1.3 Signed Event Imbalance Intensity

Define signed event imbalance intensity:

\[
I_t^{E} =
\frac{\lambda_t^{E,+} - \lambda_t^{E,-}}
{\max(\epsilon, \lambda_t^{E,+} + \lambda_t^{E,-})}
\]

where:

\[
\epsilon > 0
\]

is a numerical stabilizer.

Range:

\[
-1 \le I_t^{E} \le 1
\]

---

## 2. Detection Logic

This feature performs no internal classification.

Interpretation:

- \(I_t^{E} \approx +1\): positive events dominate.
- \(I_t^{E} \approx -1\): negative events dominate.
- \(I_t^{E} \approx 0\): balanced signed activity.

Failure modes:

- Very low activity (\(\lambda_t^{E,+}+\lambda_t^{E,-} \approx 0\)) causes instability.
- Mis-specified event signs invert interpretation.
- Too small half-life produces noisy regime flicker.

No new mathematical state introduced here.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|-----------|--------|---------|----------------|
| Half-life | \(h\) | EWMA half-life (clock units) | 10 – 5000 |
| Epsilon Guard | \(\epsilon\) | Stabilizer for denominator | 1e-12 – 1e-6 |

\(\alpha(h)\) is derived internally.

---

## 4. Production Configuration

**Required Inputs:**

- Signed event indicators
  \[
  \mathbf 1_t^{E,+}, \quad \mathbf 1_t^{E,-}
  \]

where:

\[
\mathbf 1_t^{E,+}, \mathbf 1_t^{E,-} \in \{0,1\}
\]

and at most one may be active per update:

\[
\mathbf 1_t^{E,+}\mathbf 1_t^{E,-} = 0
\]

The signed classification must be defined upstream (e.g., trade side, withdrawal vs provision, build vs unwind).

---

**Update Frequency:**

- Updated at each accepted update of the chosen clock:
  - event clock (e.g., trades, liquidations)
  - depth snapshot clock
  - bar clock (if bar-driven)
- Current state is snapshotted at Layer A bar close.

The half-life parameter \(h\) is defined in the same clock units as the update cadence.

---

**Initialization & Warmup:**

Initial states:

\[
\lambda_0^{E,+} = 0,
\quad
\lambda_0^{E,-} = 0
\]

Recommended validity condition:

\[
N_{\text{updates}} \ge h
\]

Warmup affects emission validity only; recursive updates begin immediately.

---

**Numerical Guards:**

- Enforce
  \[
  h > 0
  \]
- Guard imbalance denominator:

  \[
  \max\!\left(\epsilon, \lambda_t^{E,+} + \lambda_t^{E,-}\right)
  \]

- Recommended:
  \[
  10^{-12} \le \epsilon \le 10^{-6}
  \]

---

**Memory Complexity:**

- O(1) — two EWMA states:

  \[
  \lambda_t^{E,+}, \quad \lambda_t^{E,-}
  \]

No rolling windows or historical buffers are maintained.

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Sign = aggressor side \(s_t\) |
| Trade Tick (Liquidations) | Context | Sign = liquidation side |
| Spread (scaled) | Context | Optional sign by widening vs tightening |
| Visible Liquidity | Context | Optional sign by thickening vs thinning |
| Liquidity Withdrawal | Primary | Negative stream candidate |
| Liquidity Provision | Primary | Positive stream candidate |
| Open Interest Level | Not Used | — |
| Open Interest Change | Context | Sign = build vs unwind |
| Funding Rate | Context | Sign = positive vs negative funding |

---

## 6. Core Insight

Many structural processes are inherently signed.

This feature measures whether one side of the signed process is dominating,
using exponentially weighted event intensity.

Dominance indicates persistent structural pressure:

- Buy vs sell dominance in trades
- Withdrawal vs provision dominance in liquidity
- OI build vs unwind dominance in positioning

This is a scale-free directional activity measure.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Positive Intensity | \(\lambda_t^{E,+}\) | State | EWMA intensity of positive events |
| Negative Intensity | \(\lambda_t^{E,-}\) | State | EWMA intensity of negative events |
| Signed Imbalance Intensity | \(I_t^{E}\) | Scalar | Normalized difference of signed intensities |

