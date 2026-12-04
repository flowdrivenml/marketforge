# lC.diag.execution.twap_regulariry.ewma

---

## 0. Purpose

Detect evenly spaced execution patterns (TWAP-like behavior) in trade timestamps
by measuring temporal regularity of inter-arrival times.

This feature operates strictly on Trade Tick (All Trades) timestamps and
uses EWMA-based statistics only (no rolling windows).

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Trade Timestamp Process

Let trade ticks be indexed by event time:

\[
t \in \mathbb Z
\]

Let timestamp of trade \(t\) be:

\[
\tau_t \in \mathbb R
\]

Unit: seconds (or milliseconds; must be fixed).

Define inter-arrival time:

\[
\Delta \tau_t = \tau_t - \tau_{t-1}
\]

Constraint:

\[
\Delta \tau_t > 0
\]

---

### 1.2 EWMA Inter-Arrival Moments

Let half-life be:

\[
h > 0
\]

Unit: trades.

Derived weight:

\[
\alpha(h) = 1 - \exp\!\left(-\frac{\ln 2}{h}\right)
\]

Define EWMA mean inter-arrival time:

\[
\mu_t =
(1-\alpha(h))\mu_{t-1} + \alpha(h)\Delta \tau_t
\]

Define EWMA second moment:

\[
m2_t =
(1-\alpha(h))m2_{t-1} + \alpha(h)(\Delta \tau_t)^2
\]

Define EWMA variance:

\[
\sigma_t^2 = m2_t - \mu_t^2
\]

Constraint:

\[
\sigma_t^2 \ge 0
\]

---

### 1.3 Regularity Score (Coefficient of Variation)

Define coefficient of variation:

\[
CV_t = \frac{\sqrt{\sigma_t^2}}{\max(\epsilon, \mu_t)}
\]

where:

\[
\epsilon > 0
\]

is a numerical guard.

TWAP-like execution implies:

\[
CV_t \approx 0
\]

Define regularity score:

\[
R_t^{TWAP} = 1 - \min(1, CV_t)
\]

Range:

\[
0 \le R_t^{TWAP} \le 1
\]

High value indicates highly regular spacing.

---

### 1.4 Periodicity Reinforcement (Optional)

Define deviation from EWMA mean:

\[
d_t = \Delta \tau_t - \mu_{t-1}
\]

Define EWMA absolute deviation:

\[
A_t =
(1-\alpha(h))A_{t-1} + \alpha(h)|d_t|
\]

Alternative regularity score:

\[
R_t^{dev} = 1 - \frac{A_t}{\max(\epsilon, \mu_t)}
\]

This penalizes systematic spacing deviation.

---

## 2. Detection Logic

This feature performs no automatic classification.

Interpretation:

- High \(R_t^{TWAP}\): evenly spaced trade arrivals.
- Low \(R_t^{TWAP}\): irregular, bursty activity.

Failure modes:

- Naturally low-activity regimes may appear regular.
- High-frequency bursts distort regularity score.
- News-driven clustering reduces interpretability.

No rolling window used.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|-----------|--------|---------|----------------|
| Half-life | \(h\) | EWMA half-life (trades) | 50 – 5000 |
| Epsilon Guard | \(\epsilon\) | Division stabilizer | 1e-12 – 1e-6 |

All temporal memory governed solely by \(h\).

---

## 4. Production Configuration

Required Inputs:
- Trade Tick (All Trades) timestamps \(\tau_t\)

Update Frequency:
- Event-driven (per trade)
- Snapshot at Layer A bar close

Warmup Requirements:
- At least 2 trades to compute first \(\Delta \tau_t\)
- States initialized before emission

Numerical Guards:
- Guard \(\Delta \tau_t > 0\)
- Guard denominator with \(\epsilon\)
- Guard \(h > 0\)

Memory Complexity:
- O(1)

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides timestamp \(\tau_t\) |
| Trade Tick (Liquidations) | Context | Optional restriction to liquidation-only stream |
| Spread (scaled) | Not Used | — |
| Visible Liquidity | Not Used | — |
| Liquidity Withdrawal | Not Used | — |
| Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

---

## 6. Core Insight

TWAP execution attempts to split a large order into evenly spaced child trades.

Even spacing reduces market impact and hides intent.

This feature measures temporal regularity of trade arrivals using
exponentially weighted statistics.

High regularity indicates structured execution behavior.
Low regularity indicates natural, bursty, or news-driven flow.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| EWMA Mean Inter-Arrival | \(\mu_t\) | State | EWMA mean of \(\Delta \tau_t\) |
| EWMA Variance | \(\sigma_t^2\) | State | EWMA variance of \(\Delta \tau_t\) |
| Coefficient of Variation | \(CV_t\) | Scalar | Relative dispersion of arrivals |
| TWAP Regularity Score | \(R_t^{TWAP}\) | Scalar | Regularity indicator in [0,1] |
| Absolute Deviation State | \(A_t\) | State | EWMA absolute deviation from mean spacing |

