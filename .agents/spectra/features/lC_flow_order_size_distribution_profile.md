# lC.diag.order_size_distribution.profile

---

## 0. Purpose

Characterize the statistical structure of order sizes in the trade stream to infer
execution style (human vs algorithmic) and regime structure.

This feature measures:

- Empirical distribution moments of the chosen size-space
- Round-size concentration with tolerance
- Heaping ratios around specified levels with tolerance
- Directional concentration of round-like activity

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Trade Stream and Size Space

Let trades be indexed by events \(j = 1,2,\dots\).

Each trade provides:

\[
(p_j, q_j, s_j, t_j)
\]

where:

- \(p_j > 0\) is trade price
- \(q_j > 0\) is trade size (contracts or units)
- \(s_j \in \{+1,-1\}\) is aggressor side
- \(t_j \in \mathbb R^+\) is event time

Define notional:

\[
d_j = p_j q_j
\]

Define the measurement space selector:

\[
x_j =
\begin{cases}
q_j & \text{if space = size} \\
d_j & \text{if space = notional}
\end{cases}
\]

Active evaluation set at time \(t\) contains \(N_t\) trades and their \(\{x_j\}\).

---

### 1.2 Empirical Distribution and Moments

Define empirical PMF over observed values:

\[
p_t(x) = \frac{\#\{j : x_j = x\}}{N_t}
\]

Support:

\[
\mathcal X_t = \{ x_j \}
\]

Mean:

\[
\mu_t = \sum_{x} x\,p_t(x)
\]

Variance:

\[
\sigma_t^2 = \sum_{x} (x - \mu_t)^2 p_t(x)
\]

Skewness:

\[
Skew_t = \frac{1}{\sigma_t^3}
\sum_{x} (x - \mu_t)^3 p_t(x)
\]

---

### 1.3 Tolerance-Aware Proximity Operator

Define relative proximity of a value \(x\) to a level \(L>0\):

\[
\delta(x,L) = \frac{|x - L|}{L}
\]

Define tolerance membership indicator with tolerance \(\tau > 0\):

\[
\mathbf 1_{\tau}(x \approx L) =
\mathbf 1\big[\delta(x,L) \le \tau\big]
\]

This treats values near a level as belonging to that level.

Example: \(x = 499.5\), \(L=500\) is included if \(\tau \ge 0.001\).

---

### 1.4 Round and Heaping Definitions

Let round-level set be:

\[
\mathcal L^{rnd} = \{L^{rnd}_1,\dots,L^{rnd}_{M_r}\}
\]

with tolerance \(\tau_{rnd} > 0\).

Round predicate:

\[
\mathbf 1_{rnd}(x) =
\mathbf 1\Big[\exists L \in \mathcal L^{rnd} :
\delta(x,L) \le \tau_{rnd}\Big]
\]

Let heaping-level set be:

\[
\mathcal L^{hp} = \{L^{hp}_1,\dots,L^{hp}_{M_h}\}
\]

with tolerance \(\tau_{hp} > 0\).

Heaping predicate:

\[
\mathbf 1_{hp}(x) =
\mathbf 1\Big[\exists L \in \mathcal L^{hp} :
\delta(x,L) \le \tau_{hp}\Big]
\]

Round count:

\[
N_t^{rnd} = \sum_j \mathbf 1_{rnd}(x_j)
\]

Round notional volume:

\[
D_t^{rnd} = \sum_j d_j \mathbf 1_{rnd}(x_j)
\]

Directional round-notional components:

\[
D_{t,buy}^{rnd} =
\sum_j d_j \mathbf 1_{rnd}(x_j)\mathbf 1_{s_j=+1}
\]

\[
D_{t,sell}^{rnd} =
\sum_j d_j \mathbf 1_{rnd}(x_j)\mathbf 1_{s_j=-1}
\]

Round share (count):

\[
R_t^{count} = \frac{N_t^{rnd}}{\max(1,N_t)}
\]

Round share (dollar):

\[
R_t^{dollar} = \frac{D_t^{rnd}}{\max(\epsilon, D_t)}
\]

Round dollar imbalance:

\[
I_t^{rnd} =
\frac{D_{t,buy}^{rnd} - D_{t,sell}^{rnd}}
{\max(\epsilon, D_t^{rnd})}
\]

Heaping share (count):

\[
H_t^{count} = \frac{\sum_j \mathbf 1_{hp}(x_j)}{\max(1,N_t)}
\]

Heaping share (dollar):

\[
H_t^{dollar} =
\frac{\sum_j d_j \mathbf 1_{hp}(x_j)}{\max(\epsilon, D_t)}
\]

---

## 2. Detection Logic

This feature performs no internal classification.

Interpretation:

- Higher \(R_t^{count}\) or \(R_t^{dollar}\) indicates stronger concentration near round levels.
- Higher \(H_t^{count}\) indicates clustering near heaping levels.
- Strong \(I_t^{rnd}\) indicates directional dominance of round-like activity.

Failure modes:

- Too small tolerances undercount human-like near-round prints.
- Too large tolerances overcount and blur size structure.
- Using notional vs size changes interpretation across price regimes.

No new mathematical state introduced here.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|------------|--------|----------|----------------|
| Round Space | — | {size, notional} | fixed |
| Round Levels | \(\mathcal L^{rnd}\) | Round reference levels | user-defined |
| Round Tolerance | \(\tau_{rnd}\) | Relative tolerance for round | 0.001 – 0.02 |
| Heaping Space | — | {size, notional} | fixed |
| Heaping Levels | \(\mathcal L^{hp}\) | Heaping reference levels | user-defined |
| Heaping Tolerance | \(\tau_{hp}\) | Relative tolerance for heaping | 0.0005 – 0.01 |
| Epsilon Guard | \(\epsilon\) | Stabilizer for division | 1e-12 – 1e-6 |

No implicit smoothing allowed.

---

## 4. Production Configuration

### Required Inputs
- **Trade Tick (All Trades)** providing:
  - Price \(p_j\)
  - Size \(q_j\)
  - Timestamp \(t_j\)

### Optional Inputs
- **Aggressor side \(s_j\)**  
  - Required only if emitting:
    - Round Dollar Imbalance \(I_t^{rnd}\)  
  - If unavailable:
    - Directional outputs are omitted
    - All non-directional metrics remain valid

---

### Update Frequency
- **Event-driven update** on every accepted trade tick  
- **Snapshot emission** at:
  - Layer A bar close
  - Or downstream consumer request

No internal smoothing or decay is applied.

---

### Warmup & Validity

- Require:
  \[
  N_t \ge \text{min\_trades}
  \]

- Until threshold is met:
  - Moments
  - Shares
  - Imbalance metrics  

  must emit **NaN**

Warmup affects validity only.  
No state resets or recursion modifications occur.

---

### Numerical Guards

The following guards must be enforced:

- \(N_t > 0\) before computing shares
- \(D_t > 0\) before computing dollar-based ratios
- \(\epsilon > 0\) for all denominators
- Level sets:
  - If `round.levels` empty → round metrics disabled
  - If `heaping.levels` empty → heaping metrics disabled
- Variance guard:
  - If \(\sigma_t = 0\) → skewness emits 0 (or NaN, implementation-defined but consistent)

---

### Memory Model

Two implementation modes:

#### Full PMF Mode
- Track full empirical frequency map of \(x_j\)
- Memory complexity:
  \[
  O(|\mathcal X_t|)
  \]

#### Streaming Moment Mode (Recommended)
Maintain only:

- Running count \(N_t\)
- Running mean
- Running central moments (for variance + skew)
- Round count accumulator
- Heaping count accumulator
- Round notional accumulator
- Directional round accumulators

Memory complexity:
\[
O(1)
\]

This is the recommended production implementation.

---

### Determinism Requirements

- Membership tests must use **relative tolerance**
  \[
  \delta(x,L) = \frac{|x-L|}{L}
  \]
- Floating-point comparisons must be consistent across runs
- No implicit binning or rounding unless explicitly configured upstream

---

### Computational Complexity

Per trade update:

\[
O(M_r + M_h)
\]

Where:
- \(M_r\) = number of round levels
- \(M_h\) = number of heaping levels

This is bounded and stable under fixed configuration.


This operator introduces no cross-layer dependencies and remains purely diagnostic within Layer C.
---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \(p_j, q_j, s_j\), notional \(d_j\) derived |
| Trade Tick (Liquidations) | Context | Optional sub-stream analysis |
| Spread (scaled) | Not Used | — |
| Visible Liquidity | Not Used | — |
| Liquidity Withdrawal | Not Used | — |
| Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

---

## 6. Core Insight

Human flow tends to cluster around psychologically round levels, but prints may be
slightly off due to fees, partial fills, and venue-specific rounding.

Tolerance-aware round detection captures this near-round behavior robustly.

Notional-space and size-space reveal different behaviors:

- Notional-space highlights “budget” execution patterns.
- Size-space highlights unit-based execution and contract conventions.

The distribution shape and clustering provide a fingerprint of who is active.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Mean in Space | \(\mu_t\) | Scalar | Mean of \(x_j\) in selected space |
| Variance in Space | \(\sigma_t^2\) | Scalar | Variance of \(x_j\) |
| Skewness in Space | \(Skew_t\) | Scalar | Skewness of \(x_j\) |
| Round Share (Count) | \(R_t^{count}\) | Scalar | Fraction of trades near round levels |
| Round Share (Dollar) | \(R_t^{dollar}\) | Scalar | Dollar share of near-round trades |
| Round Dollar Imbalance | \(I_t^{rnd}\) | Scalar | Directional imbalance of near-round dollar flow |
| Heaping Share (Count) | \(H_t^{count}\) | Scalar | Fraction of trades near heaping levels |
| Heaping Share (Dollar) | \(H_t^{dollar}\) | Scalar | Dollar share of heaping-near trades |
| Round Count | \(N_t^{rnd}\) | Scalar | Count of near-round trades |
| Round Dollar Volume | \(D_t^{rnd}\) | Scalar | Dollar volume of near-round trades |

