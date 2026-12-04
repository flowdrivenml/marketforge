# lA.segmentation.base

## 0. Purpose

Layer A defines the segmentation rules used to discretize continuous Layer 0 structural streams into bars.  
It determines **when time is cut** and when Layer C internal states are sampled.

Layer A performs no transformation of structural variables — it only defines boundary conditions for aggregation and sampling.

---

## 1. Mathematical Specification

Let:

- \( t \) = continuous clock time  
- \( n \) = trade index  
- \( v_i \) = trade size  
- \( p_i \) = trade price  
- \( \tau_k \) = close time of bar \(k\)

Each bar defines:

\[
(\tau_{k-1}, \tau_k]
\]

Segmentation rules:

**Time Bars**
\[
\tau_k = \tau_{k-1} + \Delta t
\]

**Tick Bars**
\[
\sum_{i \in (\tau_{k-1}, t]} 1 = N_{\text{tick}}
\]

**Volume Bars**
\[
\sum_{i \in (\tau_{k-1}, t]} v_i \ge V_{\text{bar}}
\]

**Dollar Bars**
\[
\sum_{i \in (\tau_{k-1}, t]} p_i v_i \ge D_{\text{bar}}
\]

Outputs:
- Bar boundary timestamps \( \tau_k \)
- Aggregation interval indices

There is no smoothing, filtering, normalization, or inference at this layer.

---

## 2. Detection Logic

Layer A performs no behavioral detection.

A bar closes strictly when its deterministic threshold condition is met.

No adaptive logic.  
No volatility conditioning.  
No state-dependent resizing.

Failure modes:
- Missing trades
- Clock drift
- Non-monotonic timestamps
- Exchange batching artifacts

---

## 3. Hyperparameters

Layer A contains exactly **one active segmentation hyperparameter**, depending on bar type.

| Key | Symbol | Meaning | Low Value Effect | High Value Effect | Typical |
|-----|--------|---------|------------------|------------------|---------|
| Time Interval | \(\Delta t\) | Fixed clock duration | Higher noise, lower latency | Smoother, higher latency | 1s–5m |
| Tick Threshold | \(N_{\text{tick}}\) | Trades per bar | Faster bars in activity spikes | Slower sampling | 100–2000 |
| Volume Threshold | \(V_{\text{bar}}\) | Volume per bar | High sensitivity | Stable microstructure sampling | Asset-dependent |
| Dollar Threshold | \(D_{\text{bar}}\) | Notional per bar | High sensitivity | Cross-regime normalization | Asset-dependent |

Only one of the above is active per configuration.

No decay parameters.  
No smoothing constants.  
No secondary tuning knobs.

---

## 4. Production Configuration

- Required input: trade stream from Layer 0
- Update mode: event-driven
- Warmup: none
- Memory: constant \(O(1)\)
- Deterministic threshold must be fixed ex-ante
- Bar logic must not depend on Layer C outputs
- No adaptive resizing

---

## 5. Structural Data Feature Compatibility

| Structural Feature | Role | Notes |
|-------------------|------|-------|
| Trade Tick (All Trades) | Primary | Required for all bar types |
| Trade Tick (Liquidations) | Derived | Optional aggregation |
| Spread (scaled) | Not Used | — |
| Bucketed Visible Liquidity | Not Used | — |
| Bucketed Liquidity Withdrawal | Not Used | — |
| Bucketed Liquidity Provision | Not Used | — |
| Open Interest Level | Not Used | — |
| Open Interest Change | Not Used | — |
| Funding Rate | Not Used | — |

---

## 6. Core Insight

Segmentation defines the **information clock of the system**.

- Time bars measure chronological evolution.
- Tick bars measure trade activity.
- Volume bars measure participation intensity.
- Dollar bars measure capital turnover.

Layer A determines how continuous microstructure dynamics are discretized for downstream structural operators.

