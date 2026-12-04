# lC.diag.entropy.shannon.ewma

---

## 0. Purpose

Measure the unpredictability of a discrete structural process using
EWMA-updated empirical probabilities.

Higher entropy indicates broader, more uniform symbol usage.
Lower entropy indicates concentration, regime structure, or predictability.

This implementation avoids rolling windows and maintains only
recursive exponential state.

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Discrete Symbol Stream

Let time be indexed by integer bars or ticks:

\[
t \in \mathbb Z
\]

Let the input stream be:

\[
s_t \in \mathcal A
\]

where:

- \(\mathcal A\) is a finite alphabet  
- \(|\mathcal A| \ge 2\)

The symbolization mapping

\[
\phi : \text{Structural Stream} \rightarrow \mathcal A
\]

must be defined upstream.

---

### 1.2 EWMA Probability State

Let half-life be:

\[
h > 0
\]

Unit: bars (or ticks).

Derived EWMA weight:

\[
\alpha(h) = 1 - \exp\!\left(-\frac{\ln 2}{h}\right)
\]

For each symbol \(a \in \mathcal A\), define an EWMA mass state:

\[
c_t(a) \in \mathbb R_{\ge 0}
\]

Indicator of current symbol:

\[
\mathbf 1_t(a) = \mathbf 1[s_t = a]
\]

EWMA recursion:

\[
c_t(a) =
(1-\alpha(h))c_{t-1}(a) + \alpha(h)\mathbf 1_t(a)
\]

Define total mass:

\[
C_t = \sum_{a \in \mathcal A} c_t(a)
\]

Constraint:

\[
C_t > 0
\]

Define EWMA empirical probability:

\[
\hat p_t(a) = \frac{c_t(a)}{C_t}
\]

Normalization:

\[
\sum_{a \in \mathcal A} \hat p_t(a) = 1
\]

---

### 1.3 Shannon Entropy

Define Shannon entropy:

\[
H_t = -\sum_{a \in \mathcal A}
\hat p_t(a)\,\log\!\big(\hat p_t(a)\big)
\]

Log base:

- If \(\log\) is natural log → units are nats.
- If \(\log_2\) is used consistently → units are bits.

Maximum entropy:

\[
H_{max} = \log(|\mathcal A|)
\]

Minimum entropy:

\[
H_{min} = 0
\]

---

### 1.4 Redundancy (Optional Derived Quantity)

Define redundancy:

\[
R_t = 1 - \frac{H_t}{\log(|\mathcal A|)}
\]

Range:

\[
0 \le R_t \le 1
\]

High redundancy implies structural concentration.

---

## 2. Detection Logic

This feature performs no internal classification.

Interpretation:

- High \(H_t\): near-uniform distribution; random-like regime.
- Low \(H_t\): concentrated distribution; structured regime.
- Rising entropy: increasing unpredictability.
- Falling entropy: emerging structure or dominance.

Failure modes:

- Very small alphabet artificially constrains entropy range.
- Extremely small half-life produces noisy estimates.
- Extremely large half-life lags regime shifts.

No new smoothing beyond EWMA state.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|-----------|--------|---------|----------------|
| Half-life | \(h\) | EWMA half-life (bars) | 10 – 5000 |
| Log Base | — | {e, 2} | fixed |
| Epsilon Guard | \(\epsilon\) | Numerical stabilizer | 1e-12 – 1e-6 |

\(\alpha(h)\) is derived internally.

No rolling window parameter exists.

---

## 4. Production Configuration

**Required Inputs:**

- Discrete symbol stream \( s_t \in \mathcal A \) produced by an upstream symbolizer \( \phi \).
- Alphabet \( \mathcal A \) MUST be finite and fixed in production (no runtime expansion).

---

**Update Frequency:**

- Event-driven Layer C update: update state once per incoming symbol observation.
- At Layer A bar close, snapshot the latest \(H_t\) (and optional \(R_t\)) to the bar.
- No intra-bar aggregation occurs inside Layer C.

---

**Warmup / Validity Gate (Production):**

- Initialize all symbol masses \(c_0(a)=0\).
- Output SHOULD be treated as invalid (emit `NaN`) until sufficient updates have accumulated to wash out initialization bias.
- Recommended rule:

  \[
  N_{\text{updates}} \ge k \cdot h
  \]

  where \(k \in [3,5]\) (default \(k=5\)) and \(h\) is the EWMA half-life in update units.

This warmup gate does not alter the recursion; it only controls when downstream consumers trust the emitted values.

---

**Numerical Guards:**

- Enforce \(\epsilon > 0\).
- Ensure \(C_t > 0\). If \(C_t = 0\) (no observations), emit `NaN`.
- When computing \(\log(\hat p_t(a))\), ignore zero-mass symbols or clamp via \(\hat p_t(a) \leftarrow \max(\hat p_t(a), \epsilon)\).
- Log base must be fixed and consistent across runtime and backtest.

---

**Memory Complexity:**

- O\!\left(|\mathcal A|\right) — stores one EWMA mass per symbol plus scalar total mass \(C_t\).

No rolling buffers required.


---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Trade direction, return bins, or size bins can define symbols |
| Trade Tick (Liquidations) | Context | Optional entropy of liquidation-only stream |
| Spread (scaled) | Context | Can be discretized into spread regimes |
| Visible Liquidity | Context | \(D_t[b]\) discretized into states |
| Liquidity Withdrawal | Context | \(W_t[b]\) event symbols |
| Liquidity Provision | Context | \(P_t[b]\) event symbols |
| Open Interest Level | Not Used | — |
| Open Interest Change | Context | \(\Delta OI_t\) discretized |
| Funding Rate | Context | Discretized regime states |

---

## 6. Core Insight

Entropy measures the unpredictability of the active structural process.

When entropy is high:
- Activity is broadly distributed across states.
- No dominant structural force.

When entropy is low:
- A small subset of states dominates.
- The market is in a structured or directional regime.

Entropy provides a scale-free measure of structural randomness.

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|----------------|--------|------|-------------|
| Shannon Entropy | \(H_t\) | Scalar | EWMA Shannon entropy |
| Redundancy | \(R_t\) | Scalar | Normalized predictability measure |
| EWMA Mass | \(C_t\) | State | Total probability mass |
| Symbol Masses | \(c_t(a)\) | State | EWMA mass per symbol |


# Suggested Symbolizations for Structural Features

This table proposes production-grade symbolizations for entropy, LZ, and
serial-correlation features based on existing Layer 0 structural inputs.

Each symbolization requires:

1. Explicit mapping \( \phi \)
2. Fixed finite alphabet \( \mathcal A \)
3. Declared cardinality \( |\mathcal A| \)

Alphabet size should remain small (recommended \( |\mathcal A| \le 10 \)).

---

## Structural Feature → Symbolization Suggestions

| Structural Feature | Suggested Symbolization | Alphabet \( \mathcal A \) | What It Measures | Suitability |
|-------------------|------------------------|---------------------------|------------------|-------------|
| **Trade Tick (All Trades)** | Trade Direction | \(\{-1,+1\}\) | Flow dominance / order splitting | ✅ Strong |
| | Signed Volume Regime | \{LS, SS, SB, LB\} | Institutional vs retail execution | ✅ Strong |
| | Trade Size Bucket | \{micro, retail, block\} | Participation diversity | ✅ Good |
| | Return Sign | \(\{-1,0,+1\}\) | Price efficiency | ⚠ Classical |
| **Trade Tick (Liquidations)** | Liquidation Side | \(\{-1,+1\}\) | Panic direction persistence | ✅ Strong |
| | Liquidation vs Normal | \{liq, normal\} | Stress regime detection | 🔥 Very Strong |
| **Spread (scaled)** | Spread Regime | \{tight, neutral, wide\} | Liquidity stress state | ✅ Good |
| **Visible Liquidity** | Depth Regime | \{thin, normal, thick\} | Liquidity stability | ⚠ Requires stable binning |
| **Liquidity Withdrawal** | Withdrawal Dominance | \{-1,0,+1\} | Liquidity stress direction | 🔥 Very Strong |
| **Liquidity Provision** | Provision Dominance | \{-1,0,+1\} | Liquidity support persistence | 🔥 Very Strong |
| **Open Interest Level** | OI Regime | \{low, neutral, high\} | Position crowding | ⚠ Slow-moving |
| **Open Interest Change** | ΔOI Sign | \{-1,0,+1\} | Position build vs unwind | ✅ Good |
| **Funding Rate** | Funding Regime | \{negative, neutral, positive\} | Perpetual bias state | ⚠ Macro-scale |

---

## Best Entropy / LZ Candidates (Ranked)

| Rank | Structural Process | Why It’s Strong |
|------|-------------------|-----------------|
| 🥇 | Trade Direction | Direct fingerprint of order splitting and flow persistence |
| 🥈 | Withdrawal vs Provision | Detects liquidity stress and imbalance regimes |
| 🥉 | Liquidation vs Normal | Captures panic and forced-flow structure |
| 4 | Signed Volume Regime | Identifies execution style heterogeneity |
| 5 | ΔOI Sign | Detects position build/unwind structure |

---

## Avoid Direct Continuous Inputs

Do NOT apply entropy directly to:

- Raw spread values
- Raw depth magnitudes
- Raw funding rate
- Raw OI level

Entropy requires a finite discrete alphabet.

Continuous variables must be discretized first.

---

## Advanced Structural Symbol (Optional)

You may combine structural states into a joint symbol:

Example:

\[
s_t = (\text{trade sign}, \text{withdrawal dominance})
\]

Alphabet size:

\[
|\mathcal A| = 2 \times 3 = 6
\]

This measures interaction complexity between flow and liquidity stress.

Use carefully to avoid excessive alphabet growth.

---

## Architectural Rule

For every entropy or LZ feature:

- Define \( \phi \) explicitly
- Declare \( \mathcal A \) explicitly
- Fix cardinality
- Keep alphabet small
- Do not allow runtime expansion of symbols

