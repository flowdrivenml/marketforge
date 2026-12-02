# lC.flow.absorption.ewma

---

## 0. Purpose

Detect continuous microstructural absorption: sustained one-sided aggressive trading that fails to move the impacted best quote and is optionally accompanied by liquidity refill.  
Produces a continuously updating per-price absorption intensity field using event-driven exponential decay parameterized by half-life, without bars or fixed windows.

---

## 1. Mathematical Specification

### 1.1 Event Stream

Ordered event stream:

\[
\mathcal E_k = \text{next(trade or depth update)}
\]

Trade:
\[
T_k = (t_k, p_k, q_k, s_k), \quad s_k \in \{+1,-1\}
\]

Best quotes:
\[
(b_k, a_k), \quad (B_k, A_k)
\]

Side price and size:
\[
P_{+,k}=a_k,\quad P_{-,k}=b_k
\]
\[
Q_{+,k}=A_k,\quad Q_{-,k}=B_k
\]

Tick size: \(\tau > 0\)  
Small constant: \(\varepsilon > 0\)

---

### 1.2 Event-Driven Exponential Decay (Half-Life Form)

For any state \(x\) with half-life \(h_x\):

\[
\gamma_k = 2^{-\Delta t_k / h_x}, 
\quad \Delta t_k = t_k - t_{k-1}
\]

\[
x_k = \gamma_k x_{k-1} + (1-\gamma_k)\tilde{x}_k
\]

Interpretation: in the absence of new input, the state decays by 50% every \(h_x\) seconds.

---

### 1.3 Aggressive Volume Memory

Instantaneous observed flow:

\[
\tilde v_{s,k} = q_k \mathbf 1[s_k=s]
\]

\[
V_{s,k} = \gamma^V_k V_{s,k-1} + (1-\gamma^V_k)\tilde v_{s,k}
\]

Half-life parameter: \(h_V\)

---

### 1.4 One-Sided Dominance

\[
\mathrm{Dom}_k =
\frac{|V_{+,k} - V_{-,k}|}
{V_{+,k} + V_{-,k} + \varepsilon}
\]

Range: \([0,1]\)

---

### 1.5 Stickiness (Quote Non-Movement)

\[
S^{\text{stick}}_{s,k} =
\frac{1}
{1 + \frac{|P_{s,k} - P_{s,k-1}|}{\tau}}
\]

High when the impacted quote does not move under pressure.

---

### 1.6 Depletion / Refresh Proxy

Best-size change:

\[
\Delta Q_{s,k} = Q_{s,k} - Q_{s,k-1}
\]

Depletion magnitude:

\[
\tilde d_{s,k} = \max(0, -\Delta Q_{s,k})
\]

EWMA depletion memory:

\[
D_{s,k} = \gamma^D_k D_{s,k-1} + (1-\gamma^D_k)\tilde d_{s,k}
\]

Half-life parameter: \(h_D\)

Refresh ratio:

\[
R_{s,k} = \frac{V_{s,k}}{D_{s,k} + \varepsilon}
\]

Optional transform:

\[
\Phi(R) = \log(1+R)
\]

---

### 1.7 Absorption Intensity

\[
\mathcal A_{s,k} =
V_{s,k}
\cdot
\mathrm{Dom}_k
\cdot
S^{\text{stick}}_{s,k}
\cdot
\big(1 + \lambda \Phi(R_{s,k})\big)
\]

Range: non-negative  
Side-specific (bid and ask tracked independently).

---

### 1.8 Price Localization and Absorption Map

Fixed price grid:

\[
\mathcal P = \{p^{(1)},\dots,p^{(N)}\}
\]

Assign absorption to defended quote level:

\[
p^\star_{s,k} = \pi(P_{s,k})
\]

Per-side absorption field with half-life \(h_A\):

\[
M_{s,k}(p) =
\gamma^A_k M_{s,k-1}(p)
+
\mathbf 1[p=p^\star_{s,k}] \mathcal A_{s,k}
\]

Initial condition:

\[
M_{s,0}(p) = 0
\]

Boundary condition:
- Pure exponential decay
- No negative values

**Implementation Note (Bar Context)**  
The spatial map \(M_{s,k}(p)\) is defined on the global price grid and evolves continuously event-by-event.  
For bar-level features, the absorption map emitted for a bar is the terminal state \(M_{s,k}(p)\) at bar close.  
No intra-bar spatial aggregation is performed; only the last state within the bar interval is captured.

---

## 2. Detection Logic

### Normal Behavior
- Balanced flow (Dom ≈ 0)
- Quotes move under pressure
- Displayed depth drains proportionally to executions

### Absorption Regime
- High one-sided dominance
- Quote does not move despite pressure
- Executed volume exceeds visible depletion

### Optional Event Flag

\[
\mathrm{Dom}_k \ge d_0
\quad \land \quad
S^{\text{stick}}_{s,k} \ge s_0
\]

### Failure Modes
- Hidden midpoint executions
- Queue priority shifts misclassified as refill
- Extremely thin markets

---

## 3. Hyperparameters (Half-Life & Structural)

| Key | Symbol | Meaning | Low Value Effect | High Value Effect | Typical |
|------|--------|----------|------------------|------------------|----------|
| Volume Half-Life | \(h_V\) | Memory of aggressive flow | Noisy | Slow reaction | 1–10s |
| Depletion Half-Life | \(h_D\) | Memory of depth depletion | Reactive | Stable | 1–10s |
| Map Half-Life | \(h_A\) | Spatial persistence | Fast fading | Long structural zones | 10–60s |
| Volatility Half-Life (time-based) | \(h_{\sigma}^{(t)}\) | Time-synchronized variance memory (if stickiness normalized by σ) | Highly reactive | Smooth regime scaling | 5–60s |
| Refresh Weight | \(\lambda\) | Importance of refill term | Pure stickiness | Iceberg-sensitive | 0–1 |
| Dominance Threshold | \(d_0\) | Optional event filter | Many false positives | Only extreme | 0.6–0.8 |
| Stickiness Floor | \(s_0\) | Optional filter | Sensitive | Strict | 0.7–0.9 |
| Epsilon | \(\varepsilon\) | Numerical guard | Instability | Stable | 1e-8 |

Latency vs Stability:
- Short half-life → fast but noisy.
- Long half-life → structural regime detection.

---

## 4. Production Configuration

**Required Inputs:**

- Trade ticks: \((t_k, p_k, q_k, s_k)\)
- Best bid/ask quotes and sizes: \((b_k, a_k)\), \((B_k, A_k)\)
- Tick size \(\tau > 0\)
- Price grid \(\mathcal P\) (fixed bucketization for map output)

**Update Frequency:**

- Event-driven.
- Update on every trade event.
- Update on every best-quote update required to evaluate stickiness and depletion.
- Time-based decay uses \(\Delta t_k = t_k - t_{k-1}\) between consecutive processed events.

**Warmup / Validity Gate (Production):**

- Outputs SHOULD be treated as invalid (emit `NaN`) until sufficient time has elapsed to wash out initialization.
- Define warmup horizon:

  \[
  T_{warm} = k \cdot \max(h_V, h_D, h_A)
  \]

  with recommended \(k \in \{3, 5\}\).

- Mark output valid once:

  \[
  t_k - t_0 \ge T_{warm}
  \]

This warmup gate does not alter the recursion; it only controls when downstream consumers trust the emitted states.

**Numerical Guards:**

- Guard all denominators with \(\varepsilon > 0\).
- Clamp negative depletion input: \(\tilde d_{s,k} = \max(0, -\Delta Q_{s,k})\).
- Optional cap on refresh ratio \(R_{s,k}\) to prevent extreme spikes from small \(D_{s,k}\).

**Memory Complexity:**

- O(N) per side for the absorption map on the fixed price grid \(|\mathcal P| = N\).
- O(1) additional scalar states per side (\(V_{s,k}\), \(D_{s,k}\)) and global scalars (e.g., \(Dom_k\)).

---

## 5. Structural Data Feature Compatibility

| Structural Feature | Role | Notes |
|-------------------|------|-------|
| Trade Tick (All Trades) | Primary | Required for aggressive flow memory |
| Trade Tick (Liquidations) | Not Used | Rare stress events; not required structurally |
| Spread (scaled) | Context | Regime filter only |
| Visible Liquidity | Primary | Required for depletion and stickiness |
| Liquidity Withdrawal | Derived | Distinguishes absorption vs liquidity fleeing |
| Liquidity Provision | Derived | Improves refill detection |
| Open Interest Level | Not Used | Stock variable; not microstructural |
| Open Interest Change | Context | Disambiguates new positioning vs closing |
| Funding Rate | Not Used | Macro funding regime only |

---

## 6. Core Insight

Rising values:
- One side absorbs sustained pressure.
- Structural defense at specific price level.

Falling values:
- Defense resolved or quote yielded.

Extreme values:
- Strong iceberg or institutional defense.
- Potential exhaustion or pivot zone.

Contribution:
Defines a continuous microstructure defense field used for structural regime analysis.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Aggressive Volume Memory (Buy) | \(V_{+,k}\) | State | Half-life smoothed buy flow |
| Aggressive Volume Memory (Sell) | \(V_{-,k}\) | State | Half-life smoothed sell flow |
| Dominance | \(\mathrm{Dom}_k\) | Scalar [0,1] | One-sided flow imbalance |
| Stickiness | \(S^{\text{stick}}_{s,k}\) | Scalar [0,1] | Quote defense intensity |
| Depletion Memory | \(D_{s,k}\) | State | Half-life smoothed visible depletion |
| Refresh Ratio | \(R_{s,k}\) | Scalar ≥ 0 | Executed vs visible depletion |
| Absorption Intensity | \(\mathcal A_{s,k}\) | Scalar ≥ 0 | Instantaneous absorption effort |
| Absorption Map (Bid) | \(M_{-,k}(p)\) | Field | Continuous defended bid levels |
| Absorption Map (Ask) | \(M_{+,k}(p)\) | Field | Continuous defended ask levels |

---

### What This Indicator Captures

1. Flow imbalance persistence  
2. Quote defense under pressure  
3. Visible liquidity response (drain vs refill)  
4. Spatial defense structure across price  
5. Temporal persistence of defended zones  

This is a continuous microstructure state — not a standalone trading signal.

