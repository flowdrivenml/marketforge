# lC.diag.entropy.plugin.ewma

---

## 0. Purpose

Estimate Shannon entropy (and optional entropy rate) of a discrete symbol stream using
an EWMA-updated empirical word distribution.

This is the plug-in (maximum-likelihood) estimator applied to an exponentially
forgetting dictionary, avoiding rolling-window recomputation.

High values indicate broad, diverse word usage (high unpredictability).
Low values indicate concentration on a small set of repeating words.

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Discrete Symbol Stream

Let time be indexed by integer bars or ticks:

\[
t \in \mathbb Z
\]

Unit: bars (or ticks; must match upstream clock).

Let the input stream be:

\[
s_t \in \mathcal A
\]

where:

- \(\mathcal A\) is a finite alphabet
- \(|\mathcal A| \ge 2\)

---

### 1.2 Word Extraction (Order-\(w\) Blocks)

Let word length be:

\[
w \in \mathbb N,\quad w \ge 1
\]

Define the extracted word at time \(t\):

\[
y_t = (s_{t-w+1}, \dots, s_t)
\]

This requires:

\[
t \ge w
\]

Define the word space:

\[
\mathcal A^w
\]

---

### 1.3 EWMA Word-Count State

For each word \(y \in \mathcal A^w\), define an EWMA count state:

\[
c_t(y) \in \mathbb R_{\ge 0}
\]

Define the indicator of the current word:

\[
\mathbf 1_t(y) = \mathbf 1[y_t = y]
\]

Let half-life be:

\[
h > 0
\]

Unit: bars.

Define the derived EWMA weight:

\[
\alpha(h) = 1 - \exp\!\left(-\frac{\ln 2}{h}\right)
\]

EWMA recursion:

\[
c_t(y) = \big(1 - \alpha(h)\big)c_{t-1}(y) + \alpha(h)\mathbf 1_t(y)
\]

Define total mass:

\[
C_t = \sum_{y \in \mathcal A^w} c_t(y)
\]

Constraint:

\[
C_t > 0
\]

Half-life \(h\) is the only temporal hyperparameter.
\(\alpha(h)\) is derived and not configurable.


---

### 1.4 EWMA Plug-In Entropy and Entropy Rate

Define EWMA empirical word probabilities:

\[
\hat p_t(y) = \frac{c_t(y)}{C_t}
\]

Normalization:

\[
\sum_{y \in \mathcal A^w} \hat p_t(y) = 1
\]

Define plug-in entropy of the EWMA word distribution:

\[
\hat H_t = -\sum_{y \in \mathcal A^w} \hat p_t(y)\,\log\!\big(\hat p_t(y)\big)
\]

Define per-symbol entropy rate estimate:

\[
\hat h_t = \frac{1}{w}\hat H_t
\]

Log base:

- If \(\log\) is natural log, units are nats per symbol.
- If \(\log_2\) is used consistently, units are bits per symbol.

Log base must be fixed in production.

---

## 2. Detection Logic

This feature performs no internal classification.

Optional external thresholds:

Low entropy regime:

\[
\hat h_t < \tau_{low}
\]

High entropy regime:

\[
\hat h_t > \tau_{high}
\]

Failure modes:

- If \(w\) is too large, the effective word space is sparse and the estimate becomes noisy.
- If \(\alpha\) is too large, the estimator is overly reactive and unstable.
- If \(\alpha\) is too small, the estimator lags and mixes regimes.
- Non-stationary symbolization distorts interpretability.

No new mathematical state introduced here.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|----------|--------|---------|----------------|
| Word Length | \(w\) | Word/block length | 1 – 10 |
| Half-life | \(h\) | EWMA half-life (bars) | 5 – 2000 |
| Log Base | — | \(\{e, 2\}\) | fixed |
| Epsilon Guard | \(\epsilon\) | Numerical stabilizer | 1e-12 – 1e-6 |

Constraints:

- \(w \ge 1\)
- Either \(\alpha\) or \(h\) must be specified.
- Log base must remain constant.

No rolling-window length parameter exists in this feature.

---

---

## 4A. Practical Symbolization & Configuration Notes

This operator does **not** define the alphabet internally.  
The discrete alphabet \(\mathcal A\) is produced by a configurable **symbolizer** applied to a selected structural product stream.

Entropy behavior therefore depends critically on:

- The selected structural product
- The side selection (if depth-derived)
- The symbolization method
- The alphabet size induced by configuration

---

### 4A.1 Product Selection

The entropy input stream is selected via:

- `product ∈ { trades, liquidity, withdrawals, provision, oi_delta, spread }`
- `product_side ∈ { imbalance, bid, ask }`  
  (only applicable for bucketed depth-derived products)

Interpretation:

- **trades** → event-level trade stream (side, size, etc.)
- **liquidity** → visible depth snapshot vector \(D_t[b]\)
- **withdrawals** → liquidity withdrawal flow \(W_t[b]\)
- **provision** → liquidity provision flow \(P_t[b]\)
- **oi_delta** → open interest change stream
- **spread** → scalar spread state

For depth-derived products:

- `bid` → use bid-side buckets only
- `ask` → use ask-side buckets only
- `imbalance` → use derived imbalance across sides

---

### 4A.2 Symbolizer Variants

The symbolizer defines the mapping:

\[
\phi : \text{Structural Product} \rightarrow \mathcal A
\]

Supported variants:

#### 1️⃣ `enum_map` (Categorical Mapping)

Maps discrete categorical fields into integer symbols.

Use cases:
- Trade side (buy/sell)
- Discrete state flags
- Regime labels

Produces small, controlled alphabets.

---

#### 2️⃣ `bin` (Numeric Discretization)

Maps a numeric scalar field into bins defined by edges.

Use cases:
- Trade size
- Signed flow magnitude
- OI delta magnitude
- Imbalance scalar

Each bin corresponds to one symbol.

Important:
Alphabet size = number of bins.

---

#### 3️⃣ `compose` (Multi-Factor Symbol)

Combines multiple symbolizers into one joint symbol.

Example:
- (side × size_bin)
- (imbalance_sign × magnitude_bin)

Alphabet size becomes multiplicative across components.

Risk:
Large composed alphabets increase sparsity and entropy instability.

---

#### 4️⃣ `vector_topk` (Vector → Categorical Pattern)

For vector products (liquidity / withdrawals / provision):

1. Optionally restrict to nearest `search_top_n` buckets.
2. Select top-`k` dominant buckets.
3. Encode their indices as a categorical token.

This converts high-dimensional depth structure into a discrete structural pattern.

This method:
- Preserves spatial dominance structure
- Avoids scalar collapse
- Keeps entropy interpretable

---

### 4A.3 Alphabet Size Control

Entropy stability depends heavily on effective alphabet size.

If:

- Alphabet is too small → entropy saturates quickly.
- Alphabet is too large → sparse counts cause instability.

Practical guidance:

- Prefer small alphabets (2–10 symbols) for stability.
- Avoid excessive composition unless justified.
- Keep \(w\) small when alphabet is large.

---

### 4A.4 Word Length Interaction

The effective word space size is:

\[
|\mathcal A|^w
\]

Even moderate alphabets grow exponentially with \(w\).

Guideline:

- Large alphabet → small \(w\)
- Small alphabet → moderate \(w\)

---

### 4A.5 Depth-Derived Streams

For depth-based products:

- Avoid using full raw bucket vectors directly.
- Use `vector_topk` or scalar reductions before symbolization.
- Restrict search domain (`search_top_n`) to near-mid buckets to avoid structural bias from distant levels.

Entropy over full depth vectors without reduction is not supported.

---

### 4A.6 Snapshot Semantics

Layer C updates continuously.

At Layer A bar close:

- The current entropy state \(\hat H_t\) or entropy rate \(\hat h_t\) is snapshotted.
- No intra-bar aggregation occurs inside Layer C.

---

### Core Implementation Principle

Entropy measures **vocabulary diversity of a discretized structural stream**.

The entropy operator itself is simple.

The interpretability and stability of the feature depend almost entirely on:

- Proper structural product selection
- Controlled symbolization
- Alphabet size discipline


---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Symbolize trade direction, discretized returns, or size bins into \(\mathcal A\) |
| Trade Tick (Liquidations) | Context | Optional sub-stream entropy |
| Spread (scaled) | Context | Can be discretized into symbols |
| Visible Liquidity | Context | \(D_t[b]\) can be discretized into symbols |
| Liquidity Withdrawal | Context | \(W_t[b]\) event stream can be symbolized |
| Liquidity Provision | Context | \(P_t[b]\) event stream can be symbolized |
| Open Interest Level | Not Used | — |
| Open Interest Change | Context | \(\Delta OI_t\) can be discretized |
| Funding Rate | Context | Can be discretized into symbols |

Symbolization mapping:

\[
\phi : \text{Structural Stream} \rightarrow \mathcal A
\]

must be defined upstream.

---

## 6. Core Insight

This feature measures how diverse the recent vocabulary is, with exponential forgetting.

High entropy indicates:
- Broad, varied word usage
- Weak repetition
- More random-like structure

Low entropy indicates:
- Concentration on a small subset of repeating words
- Structured regimes
- Increased predictability

Increasing \(w\) tests longer motifs but increases sparsity risk.
Half-life \(h\) controls how quickly the vocabulary adapts to new regimes.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| EWMA Plug-in Entropy | \(\hat H_t\) | Scalar | Entropy of EWMA word distribution |
| EWMA Entropy Rate | \(\hat h_t\) | Scalar | Per-symbol entropy estimate \(\hat H_t / w\) |
| Word Mass | \(C_t\) | State | Total EWMA mass of word counts |
| EWMA Word Counts | \(c_t(\cdot)\) | State | EWMA counts over observed words in \(\mathcal A^w\) |
| Current Word | \(y_t\) | State | Most recent extracted word of length \(w\) |

