# l0.structural.base

## 0. Purpose

Layer 0 defines the canonical raw structural data streams used by all higher-layer operators.  
It provides continuous-time state and event primitives describing executed trades, visible liquidity, liquidity transitions, and derivatives positioning state.

Layer 0 performs **no detection, smoothing, normalization, filtering, or inference**. It strictly defines mechanical microstructure inputs.

---

## 1. Mathematical Specification

### Event Streams

**Trade Tick (All Trades)**  
\[
(p_t, v_t, s_t, t)
\]

**Trade Tick (Liquidations)**  
\[
(p_t, v_t, s_t, t, \ell_t), \quad \ell_t \in \{0,1\}
\]

Where:  
- \(p_t\) = execution price  
- \(v_t\) = executed volume  
- \(s_t\) = aggressor side  
- \(t\) = event time  
- \(\ell_t\) = liquidation flag  

---

### Scalar State

**Spread (scaled)**  
\[
S_t = \frac{ask_t - bid_t}{mid_t} \cdot \kappa
\]

**Open Interest Level**
\[
OI_t
\]

**Open Interest Change**
\[
\Delta OI_t = OI_t - OI_{t-1}
\]

**Funding Rate**
\[
F_t
\]

---

### Snapshot & Bucketing

Depth snapshots are taken every:

\[
\Delta t_{\text{snap}}
\]

At each snapshot time \(t\), the order book is mapped into fixed BPS-distance buckets:

\[
b \in \{1,\dots,N_b\}
\]

Bucket assignment:

\[
b = f\!\left(\left|\frac{px_i - mid_t}{mid_t}\right|\right)
\]

---

### Bucketed Visible Liquidity

\[
D_t[b] = \sum_i size_i \quad \text{s.t.} \quad px_i \in b
\]

---

### Trade-Aligned Transition Terms

Let:

\[
T_t[b]
\]

denote trade volume attributed to bucket \(b\) over:

\[
(t-\Delta t_{\text{snap}},\, t]
\]

Net state change:

\[
\Delta(D_t[b]-T_t[b]) =
(D_t[b]-T_t[b]) -
(D_{t-\Delta t_{\text{snap}}}[b]-T_{t-\Delta t_{\text{snap}}}[b])
\]

Liquidity withdrawal:

\[
W_t[b] = \max(-\Delta(D_t[b]-T_t[b]),\,0)
\]

Liquidity provision:

\[
P_t[b] = \max(\Delta(D_t[b]-T_t[b]),\,0)
\]

---

## 2. Detection Logic

Layer 0 performs **no detection**.  
There are no trigger conditions, thresholds, or reset rules.

All outputs are mechanical structural states or first differences.

Failure modes are purely data-quality related:
- Missing snapshots  
- Timestamp disorder  
- Partial depth feeds  
- Exchange-side trade misclassification  

---

## 3. Hyperparameters

Layer B supports two grid construction modes.

---

### A) Fixed Absolute Interval (Uniform Price Grid)

| Hyperparameter | Symbol | Required |
|----------------|--------|----------|
| Bucket size (absolute price interval) | \(\Delta p\) | ✓ |
| Grid origin price | \(p_0\) | ✓ |

Bucket mapping:

\[
b = \left\lfloor \frac{p - p_0}{\Delta p} \right\rfloor
\]

Characteristics:

- Constant resolution across price
- Linear spacing
- Stable and simple
- Best when price scale is stable

---

### B) Symmetric Percentage Grid (Return-Space Bucketing)

Used when buckets are defined relative to bar close \(C\).

Common structural parameters:

| Hyperparameter | Symbol | Required |
|----------------|--------|----------|
| Total span (in bps) | \(\text{bps\_span}\) | ✓ |
| Buckets per side | \(N_b\) | ✓ |
| Close price reference | \(C\) | ✓ |
| Exponential growth factor (optional) | \(\rho\) | Optional |

Define:

\[
\text{span} = \frac{\text{bps\_span}}{10\,000}
\]

---

#### 1️⃣ Linear (Equal BPS Width)

Step size:

\[
\text{step}_{bps} = \frac{\text{bps\_span}}{N_b}
\]

BPS edges per side:

\[
E_k = k \cdot \text{step}_{bps}, \quad k = 0..N_b
\]

Price edges:

\[
P_{up}(k) = C \left(1 + \frac{E_k}{10\,000}\right)
\]

\[
P_{dn}(k) = C \left(1 - \frac{E_k}{10\,000}\right)
\]

Characteristics:

- Equal spacing in bps
- Simple and interpretable
- Lower resolution near close

---

#### 2️⃣ Log / Geometric (Equal Ratio in Price)

Compute ratio:

\[
r = (1 + \text{span})^{1/N_b}
\]

Price edges:

\[
P_{up}(k) = C \cdot r^k
\]

\[
P_{dn}(k) = \frac{C}{r^k}
\]

Characteristics:

- Equal spacing in log-price
- Symmetric in returns
- Medium near-close resolution

---

#### 3️⃣ Exponential Distance from Close

Define growth parameter \(\rho > 1\).

Distance from close:

\[
d_k = \text{span} \cdot \frac{\rho^k - 1}{\rho^{N_b} - 1}
\]

Price edges:

\[
P_{up}(k) = C (1 + d_k)
\]

\[
P_{dn}(k) = C (1 - d_k)
\]

Characteristics:

- Very tight buckets near close
- Rapid widening outward
- High near-close microstructure resolution

---

### Structural Comparison

| Method | Uniform In | Tail Growth | Near-Close Resolution |
|--------|------------|------------|-----------------------|
| Linear | BPS | Linear | Low |
| Log / Geometric | Log price | Smooth | Medium |
| Exponential | Distance from close | Aggressive | High |

---

For spatial blending and tensor construction, all Layer B features must share identical grid parameters.

---

## 4. Production Configuration

- Required inputs:
  - Full trade stream (with aggressor side)
  - Liquidation flags (if available)
  - Full depth snapshots
  - Open interest feed
  - Funding rate feed
- Update frequency:
  - Trades: event-driven
  - Depth: every \(\Delta t_{\text{snap}}\)
- Warmup: none
- Numerical guards:
  - Mid-price must be strictly positive
  - Clip spread if bid ≥ ask
  - Guard division by zero in bucket mapping
- Memory:
  - Store previous snapshot state per bucket
  - Memory complexity: \(O(N_b)\)

---

## 5. Structural Data Feature Compatibility

| Structural Feature | Role | Notes |
|-------------------|------|-------|
| Trade Tick (All Trades) | Primary | Event stream |
| Trade Tick (Liquidations) | Primary | Event stream |
| Spread (scaled) | Primary | Scalar state |
| Bucketed Visible Liquidity | Primary | Snapshot state |
| Bucketed Liquidity Withdrawal | Primary | Transition flow |
| Bucketed Liquidity Provision | Primary | Transition flow |
| Open Interest Level | Primary | Scalar state |
| Open Interest Change | Primary | First difference |
| Funding Rate | Primary | Scalar state |

---

## 6. Core Insight

Layer 0 represents the raw mechanical microstructure state:

- Trades → aggression  
- Depth → passive intent  
- Withdrawal → defensive behavior  
- Provision → liquidity replenishment  
- OI → leverage positioning  
- Funding → directional crowd bias  

All higher-layer operators are structural transformations of these primitives.

