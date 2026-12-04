# lA.segmentation.run

## 0. Purpose

Run bars segment time when directional streaks on one side exceed their statistical expectation.
Rather than measuring imbalance (net signed flow), they measure **dominant-side accumulation**.

Bar length becomes adaptive: persistent one-sided streaks → short bars; alternating flow → long bars.

---

## 1. Run-Based Bar Types

| Category | Bar Type | Segmentation Variable |
|----------|----------|-----------------------|
| Run-Based | Tick Run Bars | Directional streak in signed ticks |
| Run-Based | Volume Run Bars | Directional streak in signed volume |
| Run-Based | Dollar Run Bars | Directional streak in signed dollar flow |
| Run-Based | Absorption Run Bars | Directional streak in dominant absorption side |

All variants share the same stopping principle:
> Close the bar when dominant-side run magnitude exceeds its expected value.

---

## 2. Tick Run Bars (TRB)

Given signed ticks \(b_t \in \{-1,+1\}\).

Define cumulative same-side counts inside the current bar:

\[
N_T^{+} = \sum_{t=1}^{T} \mathbf{1}[b_t=+1],
\qquad
N_T^{-} = \sum_{t=1}^{T} \mathbf{1}[b_t=-1]
\]

Run magnitude:

\[
\theta_T = \max\{N_T^{+}, N_T^{-}\}
\]

Note: Unlike imbalance bars, opposite signs do not offset.
We measure dominance, not net difference.

---

### Expected Run Size

Maintain EWMA estimates at bar start:

\[
\widehat{T}_0 = \mathrm{EWMA}(T_{\text{prior}})
\]

\[
\widehat{p}_0 = \mathrm{EWMA}(\mathbf{1}[b_t=+1])
\]

Expected dominant-side count:

\[
E_0[\theta_T] =
\widehat{T}_0 \cdot \max\{\widehat{p}_0, 1-\widehat{p}_0\}
\]

---

### Stopping Rule

\[
T^* =
\arg\min_T
\left\{
\theta_T
\ge
\widehat{T}_0 \cdot
\max\{\widehat{p}_0, 1-\widehat{p}_0\}
\right\}
\]

Bar closes when one side accumulates more ticks than statistically expected.

---

## 3. Volume and Dollar Run Bars

Extend runs to size-weighted flow.

Let \(v_t\) be trade size (volume or dollar value).

Define dominant-side cumulative flow:

\[
S_T^{+} = \sum_{t=1}^{T} \mathbf{1}[b_t=+1] v_t
\]

\[
S_T^{-} = \sum_{t=1}^{T} \mathbf{1}[b_t=-1] v_t
\]

Run magnitude:

\[
\theta_T = \max\{S_T^{+}, S_T^{-}\}
\]

Expected run magnitude:

\[
E_0[\theta_T] =
\widehat{T}_0 \cdot
\max\{
\widehat{p}_0 \widehat{v}_0^{+},
(1-\widehat{p}_0)\widehat{v}_0^{-}
\}
\]

Where:

\[
\widehat{v}_0^{+} = \mathrm{EWMA}(v_t | b_t=+1),
\qquad
\widehat{v}_0^{-} = \mathrm{EWMA}(v_t | b_t=-1)
\]

Stopping rule:

\[
T^* =
\arg\min_T
\left\{
\theta_T
\ge
E_0[\theta_T]
\right\}
\]

---

## 4. Absorption Run Bars (Depth-Augmented, Explicit)

### Absorption Impulse Stream (No Buckets)

Observe trade ticks:

\[
(p_k, q_k, s_k), \qquad s_k \in \{+1,-1\}
\]

Signed flow impulse:

\[
x_k = s_k q_k
\]

---

### Aggression Smoothing (half-life \(h_V\))

\[
V_k^{+} = (1-\alpha_V)V_{k-1}^{+} + \alpha_V q_k \mathbf{1}[s_k=+1]
\]

\[
V_k^{-} = (1-\alpha_V)V_{k-1}^{-} + \alpha_V q_k \mathbf{1}[s_k=-1]
\]

Dominance:

\[
\mathrm{Dom}_k =
\frac{|V_k^{+} - V_k^{-}|}{V_k^{+} + V_k^{-} + \varepsilon}
\]

---

### Volatility Smoothing + Stickiness Gate (half-life \(h_\sigma\))

Midprice:

\[
m_k = \frac{P^{ask}_{k,1} + P^{bid}_{k,1}}{2}
\]

Volatility proxy:

\[
\sigma_k = (1-\alpha_\sigma)\sigma_{k-1} + \alpha_\sigma |m_k - m_{k-1}|
\]

Stickiness gate:

\[
G_k^{stick} =
\exp\!\left(
-\frac{|m_k - m_{k-1}|}{\sigma_k + \varepsilon}
\right)
\]

---

# Depth Augmentation (Top \(L\) Levels)

### Order Book Snapshot

Bid levels:

\[
(P^{bid}_{k,\ell}, Q^{bid}_{k,\ell}), \qquad \ell=1..L
\]

Ask levels:

\[
(P^{ask}_{k,\ell}, Q^{ask}_{k,\ell}), \qquad \ell=1..L
\]

Distance from mid:

\[
d^{bid}_{k,\ell}= m_k - P^{bid}_{k,\ell},
\qquad
d^{ask}_{k,\ell}= P^{ask}_{k,\ell} - m_k
\]

Depth weights (exponential-by-distance):

\[
w^{bid}_{k,\ell} = \exp(-\lambda_D d^{bid}_{k,\ell}),
\qquad
w^{ask}_{k,\ell} = \exp(-\lambda_D d^{ask}_{k,\ell})
\]

(Alternative simple choice: \(w_\ell = 1/\ell\).)

### Weighted Depth Sums

\[
D^{bid}_k =
\sum_{\ell=1}^{L} w^{bid}_{k,\ell} Q^{bid}_{k,\ell}
\]

\[
D^{ask}_k =
\sum_{\ell=1}^{L} w^{ask}_{k,\ell} Q^{ask}_{k,\ell}
\]

Depth imbalance:

\[
\mathrm{Imb}^D_k =
\frac{D^{bid}_k - D^{ask}_k}{D^{bid}_k + D^{ask}_k + \varepsilon}
\]

### Depth Support Gate (aligned to aggressor)

\[
G^{depth}_k =
\frac{1}{1+\exp\!\left(-\beta\, s_k\, \mathrm{Imb}^D_k\right)}
\]

Interpretation:
- if \(s_k=+1\) (buy) and \(\mathrm{Imb}^D_k>0\) (bid-heavy), then \(G^{depth}_k \uparrow\)
- if \(s_k=-1\) (sell) and \(\mathrm{Imb}^D_k<0\) (ask-heavy), then \(G^{depth}_k \uparrow\)

---


Opposite-side depth:

\[
D^{opp}_k =
\begin{cases}
D^{ask}_k & s_k = +1 \\
D^{bid}_k & s_k = -1
\end{cases}
\]

Depletion ratio (positive means opposite depth is being consumed):

\[
r_k =
\frac{D^{opp}_{k-1} - D^{opp}_k}{|x_k| + \varepsilon}
\]

Refill / absorption-favoring gate (high when depletion is small):

\[
G^{refill}_k =
\exp\!\left(-\gamma \max(r_k,0)\right)
\]

If disabled, set \(G^{refill}_k \equiv 1\).

---


\[
a_k^{(D)} =
-\operatorname{sign}(x_k)\,
|x_k|\,
\mathrm{Dom}_k\,
G_k^{stick}\,
G_k^{depth}\,
G_k^{refill}
\]

Sign convention:
- \(a_k^{(D)} > 0\) → bid-side absorbing
- \(a_k^{(D)} < 0\) → ask-side absorbing

---

## Absorption Run Construction

### Separate by Side

\[
A_T^{+} =
\sum_{k=1}^{T}
\mathbf{1}[a_k^{(D)} > 0]\,
|a_k^{(D)}|
\]

\[
A_T^{-} =
\sum_{k=1}^{T}
\mathbf{1}[a_k^{(D)} < 0]\,
|a_k^{(D)}|
\]

Run magnitude:

\[
\theta_T = \max\{A_T^{+}, A_T^{-}\}
\]

---

## Expected Absorption Run (EWMA Estimates)

Maintain EWMA estimates:

\[
\widehat{T}_0 = \mathrm{EWMA}(T_{\text{prior}})
\]

\[
\widehat{\pi}_0 = \mathrm{EWMA}(\mathbf{1}[a_k^{(D)} > 0])
\]

\[
\widehat{a}_0^{+} = \mathrm{EWMA}(|a_k^{(D)}| \mid a_k^{(D)} > 0)
\]

\[
\widehat{a}_0^{-} = \mathrm{EWMA}(|a_k^{(D)}| \mid a_k^{(D)} < 0)
\]

Expected dominant absorption:

\[
E_0[\theta_T] =
\widehat{T}_0 \cdot
\max\left\{
\widehat{\pi}_0 \widehat{a}_0^{+},
(1-\widehat{\pi}_0)\widehat{a}_0^{-}
\right\}
\]

---

## Stopping Rule

\[
T^* =
\arg\min_T
\left\{
\theta_T
\ge
E_0[\theta_T]
\right\}
\]

Bar closes when one side persistently absorbs more than expected under the current depth-aware regime.


---

## 5. Properties

- Measures streak dominance rather than net imbalance.
- More sensitive to persistent directional behavior.
- Does not offset opposite-side flow.
- Produces shorter bars during sweeping or layered defense.
- Complements imbalance bars (different structural signal).

---

## 6. Hyperparameters

| Hyperparameter | Symbol | Tick Run | Volume Run | Dollar Run | Absorption Run |
|----------------|--------|----------|------------|------------|----------------|
| Expected bar size EWMA | \(\widehat{T}_0\) | ✓ | ✓ | ✓ | ✓ |
| Buy probability EWMA | \(\widehat{p}_0\) | ✓ | ✓ | ✓ | — |
| Mean buy size EWMA | \(\widehat{v}_0^{+}\) | — | ✓ | ✓ | — |
| Mean sell size EWMA | \(\widehat{v}_0^{-}\) | — | ✓ | ✓ | — |
| Absorption side probability | \(\widehat{\pi}_0\) | — | — | — | ✓ |
| Absorption magnitude EWMA (+) | \(\widehat{a}_0^{+}\) | — | — | — | ✓ |
| Absorption magnitude EWMA (−) | \(\widehat{a}_0^{-}\) | — | — | — | ✓ |
| Numerical guard | \(\varepsilon\) | ✓ | ✓ | ✓ | ✓ |
| Minimum ticks per bar (optional) | \(T_{\min}\) | ✓ | ✓ | ✓ | ✓ |
| Minimum cumulative volume per bar (optional) | \(V_{\min}\) | — | ✓ | ✓ | ✓ |
| Depth levels | \(L\) | — | — | — | ✓ |
| Depth decay weight | \(\lambda_D\) | — | — | — | ✓ |
| Depth gate sharpness | \(\beta\) | — | — | — | ✓ |
| Volatility EWMA time half-life | \(h_{\sigma}^{(t)}\) | — | — | — | ✓ |
| Volatility variance floor | \(\varepsilon_{\sigma}\) | — | — | — | ✓ |
| Enable bipower variation estimator | — | — | — | — | ✓ |
| Jump detection scaling coefficient | \(c_J\) | — | — | — | ✓ |

Legend: ✓ = required.

---

Run bars measure **directional persistence**, not imbalance.

Imbalance bars → net deviation.
Run bars → dominant-side accumulation.

