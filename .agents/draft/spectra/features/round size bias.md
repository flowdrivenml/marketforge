## Round-Size Bias / Participant Style Detection — Representation Strategy

The distribution of order sizes contains a persistent microstructural signal:
the abnormal frequency of **round trade sizes**.

This signature differentiates:

- GUI / human traders (round-number bias)
- Algorithmic traders (randomized, non-round sizing)

As with TWAP detection, raw trades are not passed directly to models.
Instead, one observation = one Layer A bar, and trades are compressed into
a fixed-length structured representation.

---

## 1. Input Data (Per Bar)

From raw trades inside bar \( B \):

- Timestamp \( t_i \)
- Volume \( v_i \)
- Aggressor side \( s_i \in \{-1, +1\} \)

---

## 2. Simple Ratio Features (Interpretable Layer C Operators)

Define a set of round sizes:

\[
S_{round} = \{5, 10, 20, 25, 50, 100, 200, 500, \dots\}
\]

### Count-Based Ratio

\[
F^{round}_B = 
\frac{\sum_{i \in B} \mathbf{1}[v_i \in S_{round}]}
{|B|}
\]

### Volume-Weighted Ratio

\[
F^{round,vol}_B =
\frac{\sum_{i \in B} v_i \mathbf{1}[v_i \in S_{round}]}
{\sum_{i \in B} v_i}
\]

### Side-Conditioned Ratios

\[
F^{round,+}_B, \quad F^{round,-}_B
\]

These features measure dominance of round-sized execution.

---

## 3. Histogram-Based Structured Representation (AE-Ready)

Instead of checking only round numbers,
construct a fixed-length size-domain profile.

### Size Histogram

Let \( b \) be predefined size bins (linear or logarithmic):

\[
H_B[b] = \sum_{i \in B} \mathbf{1}[v_i \in b]
\]

### Signed Size Histogram

\[
SH_B[b] = \sum_{i \in B} s_i \mathbf{1}[v_i \in b]
\]

### Volume-Weighted Histogram

\[
VH_B[b] = \sum_{i \in B} v_i \mathbf{1}[v_i \in b]
\]

Final per-bar vector:

\[
x_B = [H_B, SH_B, VH_B]
\]

This produces a stable fixed-dimensional representation suitable for:

- Autoencoder latent embeddings
- Clustering of participant styles
- Regime detection
- Anomaly detection

---

## 4. Roundness Projection (Instrument-Agnostic Variant)

Define roundness distance:

\[
r(v) = \min_{k \in S_{round}} |v - k|
\]

Then build histogram over \( r(v) \).

Low average \( r(v) \) → strong round-number bias  
High average \( r(v) \) → randomized sizing behavior  

---

## 5. Interpretation

High round-size concentration:
- Likely GUI / human conviction trading
- Potential for directional continuation

Low round-size concentration:
- Algorithmic slicing or market-making
- Often mean-reverting or liquidity-providing flow

---

## Architectural Insight

This is analogous to TWAP detection:

- TWAP = structure in time phase (histogram over \( t \bmod P \))
- Round-size bias = structure in size domain (histogram over \( v \))

Both follow the same principle:

Raw trades → structured fixed-length tensor → interpretable features + latent embeddings

