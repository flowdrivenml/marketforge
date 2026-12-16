## TWAP / Periodic Execution Detection — Representation Strategy

For detection of TWAP-like or periodic execution algorithms, raw trades
should **not** be passed directly into an autoencoder.

Instead:

**One observation = one Layer A bar.**

Within each bar, raw trade ticks are transformed into a **fixed-length structured representation**.
This ensures stationarity, dimensional consistency, and robustness.

---

### 1. Input Data (Per Bar)

From raw trades inside bar \( B \):

- Timestamp \( t_i \)
- Volume \( v_i \)
- Aggressor side \( s_i \in \{-1, +1\} \)

Optional:
- Mid price
- Spread
- Volatility proxy

---

### 2. Phase-Conditioned Aggregations

Define clock phase:

\[
\theta_i = t_i \bmod P
\]

where \( P \) is a chosen period (e.g., 60 seconds).

Construct fixed-length vectors:

- **Phase Volume Profile**
\[
V_B[\theta] = \sum_{i \in B} v_i \;\; \text{s.t.} \;\; \theta_i = \theta
\]

- **Signed Phase Volume Profile**
\[
SV_B[\theta] = \sum_{i \in B} s_i v_i \;\; \text{s.t.} \;\; \theta_i = \theta
\]

- **Phase Trade Count**
\[
N_B[\theta] = \# \{ i \in B : \theta_i = \theta \}
\]

Optional multi-period extension:
- Repeat for \( P \in \{5, 10, 30, 60, 300\} \)

---

### 3. Derived Scalar Diagnostics (Optional)

- Phase entropy
\[
H_B = -\sum_\theta p_B(\theta) \log p_B(\theta)
\]

- Start-window imbalance (e.g., first 3 seconds of each minute)

- Peak-to-mean ratio of \( V_B[\theta] \)

---

### 4. Final Observation Vector

Concatenate into fixed-length vector:

\[
x_B = \left[ V_B[\theta],\; SV_B[\theta],\; N_B[\theta],\; \text{scalars} \right]
\]

This produces a stable representation:

\[
x_B \in \mathbb{R}^d
\]

---

### 5. Autoencoder Usage

Feed \( x_B \) into an autoencoder:

- Latent embedding \( z_B \) captures execution style.
- Reconstruction error \( \|x_B - \hat{x}_B\| \) signals unusual behavior.

---

### Rationale

- Avoids variable-length raw trade sequences.
- Preserves periodic structure (TWAP signature).
- Enforces clock-phase conditioning.
- Compatible with Layer A sampling and Layer C operator logic.
- Computationally efficient and robust to noise.

---

### Interpretation

TWAP-like execution produces:

- Concentrated volume at specific clock phases.
- Persistent directional imbalance.
- Low phase entropy.
- Stable periodic structure across bars.

The above representation makes such behavior linearly and nonlinearly detectable.

