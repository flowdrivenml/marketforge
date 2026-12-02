# lC.diag.lz.complexity.ewma

---

## 0. Purpose

Measure sequential compressibility (structural regularity) of a discrete symbol stream using
Lempel–Ziv match-length statistics computed on a rolling symbol history, with optional EWMA
temporal smoothing.

Low values indicate repetitive or highly structured regimes.  
High values indicate weakly compressible or near-random regimes.

**Important architectural note:**
Exact LZ match statistics require access to a rolling symbol history window.
This operator therefore maintains an explicit history buffer of length \(n\).

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Discrete Symbol Stream

Let time be indexed by integer bars or ticks:

\[
t \in \mathbb Z
\]

Unit: bars (or ticks; must match upstream clock).

Let the input sequence over a finite alphabet be:

\[
s_t \in \mathcal A
\]

where:

- \(\mathcal A\) is a finite symbol alphabet  
- \(|\mathcal A| \ge 2\)

History length:

\[
n \in \mathbb N, \quad n \ge 2
\]

Unit: symbols.

Define the rolling history at time \(t\):

\[
H_t^n = (s_{t-n+1}, \dots, s_t)
\]

Length: \(n\) symbols.

The input must be discretized upstream.

---

### 1.2 Longest Match Length

At time \(t\), define the longest backward match within history \(H_{t-1}^n\).

Let \(\ell_t\) be the maximum integer \(\ell \ge 0\) such that the forward substring

\[
(s_t, s_{t+1}, \dots, s_{t+\ell-1})
\]

matches a contiguous substring occurring inside \(H_{t-1}^n\).

Define the match-length statistic:

\[
L_t = 1 + \ell_t
\]

Constraint:

\[
1 \le L_t \le n + 1
\]

If no match exists, then \(\ell_t = 0\) and \(L_t = 1\).

Unit: symbols.

---

### 1.3 Normalized Instantaneous Contribution

Define the normalized contribution:

\[
u_t = \frac{L_t}{\log(n)}
\]

where:

- \(\log\) denotes natural logarithm unless a fixed alternative base is specified
- \(n\) is history length (symbols)

\[
u_t \in \mathbb R^+
\]

Log base must remain fixed.

---

### 1.4 Optional EWMA Smoothing and Entropy-Rate Proxy

This operator can emit either:

- **Unsmooth LZ proxy** computed directly from \(u_t\), or
- **EWMA-smoothed LZ proxy** for regime stability.

EWMA recursion (if enabled):

\[
m_t = (1 - \alpha)m_{t-1} + \alpha u_t
\]

where:

- \(m_t \in \mathbb R^+\) is the smoothed match-length statistic
- \(\alpha \in (0,1]\) is the EWMA update weight

Define entropy-rate proxy output:

\[
H_{LZ}^{EWMA}(t) = \frac{1}{m_t}
\]

Constraint:

\[
m_t > 0
\]

If EWMA smoothing is disabled, define the instantaneous proxy:

\[
H_{LZ}(t) = \frac{1}{u_t}
\]

---

Half-life parameterization (if EWMA smoothing is enabled):

Let \(h > 0\) denote half-life in update units (bars or ticks).

\[
\alpha = 1 - \exp\!\left( -\frac{\ln(2)}{h} \right)
\]

Only one of \(\{\alpha, h\}\) may be primary configuration parameter.  
If \(h\) is specified, \(\alpha\) is derived.

---

## 2. Detection Logic

This feature performs no internal classification.

Optional external thresholds (for smoothed output):

Structured regime:

\[
H_{LZ}^{EWMA}(t) < \tau_{low}
\]

Random regime:

\[
H_{LZ}^{EWMA}(t) > \tau_{high}
\]

Failure Modes:

- Small \(n\) increases variance (insufficient history).
- Alphabet collapse (\(|\mathcal A| \approx 1\)) biases complexity downward.
- Non-stationary symbolization distorts interpretability.
- Extremely small \(h\) (large \(\alpha\)) produces jitter; extremely large \(h\) lags transitions.

No new mathematical state introduced beyond \((H_t^n)\) and optional \(m_t\).

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|----------|--------|---------|----------------|
| History Length | \(n\) | Rolling symbol history length | 50 – 5000 |
| EWMA Weight | \(\alpha\) | Smoothing weight (if enabled) | 0.001 – 1.0 |
| Half-life | \(h\) | EWMA half-life (if enabled) | 5 – 2000 |
| Log Base | — | \(\{e, 2\}\) | fixed |
| Smoothing Mode | — | {none, ewma} | fixed |

Constraints:

- \(n \ge 2\)
- If smoothing mode = `ewma`, either \(\alpha\) or \(h\) must be specified.
- Log base must remain constant.

---

## 4. Production Configuration

### 4.1 Required Inputs

- Discrete symbol stream \(s_t\) produced by a configured upstream symbolizer \( \phi \).
- Alphabet \(\mathcal A\) MUST be finite and fixed in production (no runtime expansion).

This operator consumes **symbols**, not magnitudes.

---

### 4.2 Update Semantics

- The operator updates on every new symbol observation (bar/tick clock).
- At each update:
  1. Append \(s_t\) to the rolling history buffer \(H_t^n\) (drop oldest symbol if full).
  2. If \(|H_t^n| < n\), output is invalid (warmup) and match search is skipped or deferred.
  3. Compute longest backward match length \(L_t\) within \(H_{t-1}^n\).
  4. Compute \(u_t = L_t / \log(n)\).
  5. If smoothing mode = `ewma`, update \(m_t\) and emit \(H_{LZ}^{EWMA}(t)=1/m_t\).
     Otherwise emit \(H_{LZ}(t)=1/u_t\).

At Layer A bar close, the latest emitted value is snapshotted.
No intra-bar aggregation occurs inside Layer C.

---

### 4.3 Match Search Implementation Notes

Exact LZ match length requires substring matching in the history buffer.

Production implementations may choose one of:

- **Naive search:** O(n²) worst-case per update (not recommended for large \(n\)).
- **Suffix automaton / suffix array / Z-alg style structures:** lower amortized cost, higher complexity.
- **Hashed substring search:** rolling hash with bounded max match length; practical compromise.

Recommended production guards:

- `max_match_len`: cap \(\ell_t\) to limit worst-case work (keeps \(L_t\) bounded).
- `n_max`: cap \(n\) per instance to prevent pathological memory/cpu usage.
- Prefer small alphabets (\(|\mathcal A| \le 10\)) to keep match behavior stable.

---

### 4.4 Warmup / Validity Gate (Production)

- History warmup: require at least \(n\) observed symbols to form \(H_t^n\).
- If smoothing mode = `ewma`, also require sufficient EWMA stabilization.

Recommended validity rule:

\[
N_{\text{updates}} \ge
\begin{cases}
n, & \text{smoothing = none}\\
\max(n,\; k\cdot h), & \text{smoothing = ewma}
\end{cases}
\]

where \(k \in [3,5]\) (default \(k=5\)).

Before warmup is satisfied, emit `NaN`.

Warmup does not alter match computation; it only gates output validity.

---

### 4.5 Numerical Guards

- Enforce \(n \ge 2\).
- Enforce \(|\mathcal A| \ge 2\) (if the effective alphabet collapses, emit `NaN`).
- Guard \(\log(n) > 0\).
- Guard denominators before inversion:
  - if smoothing = none: require \(u_t > 0\)
  - if smoothing = ewma: require \(m_t > 0\)

---

### 4.6 Memory Complexity

- O(n) for history buffer \(H_t^n\).
- If smoothing mode = `ewma`, additional O(1) state for \(m_t\).
- Runtime cost depends on match-search implementation and configured caps.

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Symbolize trade direction, size bins, or return sign |
| Trade Tick (Liquidations) | Primary | Liquidation-side motif detection |
| Spread (scaled) | Context | Discretize spread regime into symbols |
| Visible Liquidity | Context | Only via discrete symbolization (e.g., vector_topk patterns); raw vectors not supported |
| Liquidity Withdrawal | Context | Symbolize withdrawal dominance / pattern states |
| Liquidity Provision | Context | Symbolize provision dominance / pattern states |
| Open Interest Change | Context | Discretize \(\Delta OI_t\) into symbols |
| Funding Rate | Not Used | Typically too slow / scheduled |

Symbolization mapping:

\[
\phi : \text{Structural Stream} \rightarrow \mathcal A
\]

must be defined upstream.

---

## 6. Core Insight

This feature measures how difficult the recent structural sequence is to compress.

Long repeating motifs increase match length and reduce complexity.

Rising values indicate:
- Increasing randomness
- Reduced structural persistence
- Regime fragmentation

Falling values indicate:
- Emerging regularity
- Persistent structural repetition
- Regime locking

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|------------------|--------|------|-------------|
| LZ Complexity (EWMA) | \(H_{LZ}^{EWMA}(t)\) | Scalar | \(1/m_t\) if smoothing enabled |
| LZ Complexity (Instant) | \(H_{LZ}(t)\) | Scalar | \(1/u_t\) if smoothing disabled |
| Instant Match Length | \(L_t\) | Scalar | \(1 + \ell_t\) |
| Instant Contribution | \(u_t\) | Scalar | \(L_t / \log(n)\) |
| EWMA State | \(m_t\) | State | EWMA state (only if smoothing enabled) |
| History Window | \(H_t^n\) | State | Rolling discrete symbol history (length \(n\)) |

