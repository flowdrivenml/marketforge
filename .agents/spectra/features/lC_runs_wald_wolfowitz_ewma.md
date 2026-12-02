# lC.diag.runs.wald_wolfowitz.ewma

---

## 0. Purpose

Test randomness of a binary directional sequence using an exponentially weighted
(Wald–Wolfowitz) runs statistic.

This feature detects whether the signed trade-direction stream is:

- clustered / persistent (too few runs)
- random (expected runs)
- alternating / flickering (too many runs)

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Binary Directional Stream

Let trade events be indexed by:

\( t \in \mathbb{Z} \)

Let the binary sign stream be:

\( s_t \in \{-1,+1\} \)

Interpretation (trades):

- \( s_t = +1 \) aggressive buy
- \( s_t = -1 \) aggressive sell

---

### 1.2 Runs and Change Indicator

Define the sign-change indicator:

\[
u_t = \mathbf{1}[s_t \ne s_{t-1}]
\]

A run ends whenever \( u_t = 1 \).

In a finite sample, the number of runs equals:

- 1 plus the number of sign changes

This feature estimates a runs statistic using EWMA-weighted counts.

---

### 1.3 EWMA Count States

Let half-life be:

\( h > 0 \)

Unit: trades.

Derived weight:

\[
\alpha = 1 - \exp\!\left(-\frac{\ln(2)}{h}\right)
\]

Define exponentially weighted counts:

\[
n_{1,t} = (1-\alpha)n_{1,t-1} + \mathbf{1}[s_t = +1]
\]

\[
n_{2,t} = (1-\alpha)n_{2,t-1} + \mathbf{1}[s_t = -1]
\]

Total effective mass:

\[
n_t = n_{1,t} + n_{2,t}
\]

Define EWMA change-count state:

\[
r_t = (1-\alpha)r_{t-1} + u_t
\]

Define EWMA runs proxy:

\[
R_t = 1 + r_t
\]

The constant \(1\) matches the finite-sample identity (runs = 1 + changes).
For large effective sample size, it is negligible.

---

### 1.4 Expected Runs, Variance, and Z-Score

Define expected runs under IID null:

\[
\mathbb{E}[R_t] =
\frac{2n_{1,t}n_{2,t}}{n_t} + 1
\]

Define variance under IID null:

\[
\mathrm{Var}(R_t) =
\frac{2n_{1,t}n_{2,t}\left(2n_{1,t}n_{2,t} - n_t\right)}
{n_t^2\,(n_t - 1)}
\]

Define Z-statistic:

\[
Z_t =
\frac{R_t - \mathbb{E}[R_t]}
{\sqrt{\max(\epsilon, \mathrm{Var}(R_t))}}
\]

where \( \epsilon > 0 \) is a numerical guard.

Interpretation:

- \( Z_t \ll 0 \): too few runs (clustering / persistence)
- \( Z_t \approx 0 \): consistent with randomness
- \( Z_t \gg 0 \): too many runs (alternation / flicker)

---

## 2. Detection Logic

This feature performs no internal classification.

Optional external thresholds:

- \( Z_t < -\tau \) indicates persistent clustering
- \( Z_t > \tau \) indicates alternating / mean-reverting microstructure

Failure modes:

- If one side is rare (\( n_{1,t} \) or \( n_{2,t} \) near zero), the variance formula becomes unstable.
- Very small half-life produces noisy Z flicker.
- Very large half-life mixes regimes and delays response.

No additional state introduced here.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|----------|--------|---------|----------------|
| Half-life | \( h \) | EWMA half-life (trades) | 50 – 50000 |
| Min Effective Count | \( n_{\min} \) | Minimum \( \min(n_{1,t}, n_{2,t}) \) for validity | 20 – 2000 |
| Epsilon Guard | \( \epsilon \) | Variance stabilizer | 1e-12 – 1e-6 |

Only \( h \) controls temporal memory.  
\( \alpha \) is derived internally.

---

## 4. Production Configuration

Required Inputs:
- Trade Tick (All Trades) aggressor sign \( s_t \)

Update Frequency:
- Event-driven (per trade)
- Snapshot at Layer A bar close

Warmup Requirements:
- At least 2 trades to form \( u_t \)
- Require \( \min(n_{1,t}, n_{2,t}) \ge n_{\min} \) before emitting \( Z_t \)

Numerical Guards:
- Enforce \( h > 0 \)
- Guard \( n_t > 1 \) in variance computation
- Guard variance with \( \epsilon \)

Memory Complexity:
- O(1)

No rolling window used.

---

## 5. Structural Data

This feature operates on a binary structural stream
\( x_t \in \{-1, +1\} \)
derived from a selected structural process.

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | \( s_t \) aggressor sign |
| Trade Tick (Liquidations) | Primary (optional) | Liquidation direction sign |
| Spread (scaled) | Not Used | Continuous, not binary |
| Visible Liquidity | Context | Can derive binary liquidity dominance |
| Liquidity Withdrawal | Primary (if selected) | Sign of net withdrawal vs provision |
| Liquidity Provision | Primary (if selected) | Used jointly with withdrawal to define sign |
| Open Interest Level | Not Used | Level only |
| Open Interest Change | Primary (if selected) | Sign of \( \Delta OI_t \) |
| Funding Rate | Not Used | Too slow, not event-level binary |

Valid binary stream constructions:

1. Trade Sign  
   \( x_t = s_t \)

2. Liquidity Dominance  
   \( x_t = \mathrm{sign}( \sum_b (P_t[b] - W_t[b]) ) \)

3. Withdrawal Dominance  
   \( x_t = \mathrm{sign}( \sum_b W_t[b] - \sum_b P_t[b] ) \)

4. Open Interest Change  
   \( x_t = \mathrm{sign}( \Delta OI_t ) \)

The operator is agnostic to the source,
provided the input stream is binary and structurally meaningful.

---

## 6. Core Insight

Runs count how often the sign flips.

If signs cluster (many buys in a row, many sells in a row), the number of runs is too low.
This indicates order splitting or sustained directional pressure.

If signs alternate rapidly, the number of runs is too high.
This indicates flickering flow consistent with market making or short-horizon mean reversion.

The Z-score expresses how far current run behavior deviates from randomness,
under exponential forgetting.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Runs Z-Score | \( Z_t \) | Scalar | EWMA Wald–Wolfowitz runs statistic |
| EWMA Runs Proxy | \( R_t \) | State | \( 1 + r_t \), EWMA run-count proxy |
| EWMA Change State | \( r_t \) | State | EWMA of sign-change indicator \( u_t \) |
| EWMA Buy Count | \( n_{1,t} \) | State | EWMA count of \( s_t = +1 \) |
| EWMA Sell Count | \( n_{2,t} \) | State | EWMA count of \( s_t = -1 \) |
| Total Effective Count | \( n_t \) | State | \( n_{1,t} + n_{2,t} \) |
| Sign-Change Indicator | \( u_t \) | Scalar | 1 if \( s_t \ne s_{t-1} \) |

