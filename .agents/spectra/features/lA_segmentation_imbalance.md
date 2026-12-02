# lA.segmentation.imbalance

## 0. Purpose

Imbalance bars segment time when signed order flow deviates from its expected value.  
Rather than sampling by clock time or raw activity, they sample when **realized directional pressure exceeds statistical expectation**.

Bar length becomes adaptive: strong asymmetric trading → short bars; balanced flow → long bars.

---

## 1. Imbalance-Based Bar Types

| Category | Bar Type | Segmentation Variable |
|----------|----------|-----------------------|
| Imbalance-Based | Tick Imbalance Bars | Cumulative signed tick imbalance |
| Imbalance-Based | Volume Imbalance Bars | Cumulative signed volume imbalance |
| Imbalance-Based | Dollar Imbalance Bars | Cumulative signed dollar imbalance |
| Imbalance-Based | Absorption Imbalance Bars | Cumulative signed absorption score |

All variants share the same stopping principle:  
> Close the bar when realized signed imbalance exceeds its expected magnitude.

---

## 2. Tick Imbalance Bars (TIB)

Given ticks \((p_t, v_t)\), define the tick rule:

\[
\Delta p_t = p_t - p_{t-1}
\]

\[
b_t =
\begin{cases}
b_{t-1}, & \text{if } \Delta p_t = 0 \\
\dfrac{\Delta p_t}{\lvert \Delta p_t \rvert}, & \text{if } \Delta p_t \ne 0
\end{cases}
\quad,\quad b_t \in \{-1, +1\}
\]

Boundary condition:

\[
b_0 = \text{terminal } b_T \text{ of previous bar}
\]

Cumulative imbalance inside the current bar:

\[
\theta_T = \sum_{t=1}^{T} b_t
\]

Expectations are computed via EWMA parameterized by **half-life** \(h\):

\[
\alpha = 1 - 2^{-1/h}
\]

\[
\widehat{T}_0 = (1-\alpha_T)\widehat{T}_{0,prev} + \alpha_T T_{prev}
\]

\[
\widehat{\mu}_{b,0} = (1-\alpha_b)\widehat{\mu}_{b,0,prev} + \alpha_b b_t
\]

Expected cumulative imbalance:

\[
E_0[\theta_T] = \widehat{T}_0 \cdot \widehat{\mu}_{b,0}
\]

Stopping rule:

\[
T^* =
\arg\min_T
\left\{
\lvert \theta_T \rvert
\ge
\widehat{T}_0 \cdot \lvert \widehat{\mu}_{b,0} \rvert
\;\land\;
T \ge T_{\min}
\;\land\;
\sum_{t=1}^{T} v_t \ge V_{\min}
\right\}
\]

---

## 3. Volume and Dollar Imbalance Bars

Extend imbalance to signed size:

\[
\theta_T = \sum_{t=1}^{T} b_t v_t
\]

- \(v_t\) = trade size → Volume Imbalance Bar  
- \(v_t = p_t v_t\) → Dollar Imbalance Bar  

EWMA expectations (half-life parameterized):

\[
\widehat{T}_0 = (1-\alpha_T)\widehat{T}_{0,prev} + \alpha_T T_{prev}
\]

\[
\widehat{\mu}_{bv,0} = (1-\alpha_{bv})\widehat{\mu}_{bv,0,prev} + \alpha_{bv}(b_t v_t)
\]

Expected cumulative imbalance:

\[
E_0[\theta_T] = \widehat{T}_0 \cdot \widehat{\mu}_{bv,0}
\]

Stopping rule:

\[
T^* =
\arg\min_T
\left\{
\lvert \theta_T \rvert
\ge
\widehat{T}_0 \cdot \lvert \widehat{\mu}_{bv,0} \rvert
\;\land\;
T \ge T_{\min}
\;\land\;
\sum_{t=1}^{T} v_t \ge V_{\min}
\right\}
\]

---

## 4. Absorption Imbalance Bars (Depth-Augmented)

### Absorption Impulse Stream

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
\frac{|V_k^{+} - V_k^{-}|}
{V_k^{+} + V_k^{-} + \varepsilon}
\]

---

### Volatility Smoothing (half-life \(h_\sigma\))

Midprice:

\[
m_k = \frac{P^{ask}_{k,1} + P^{bid}_{k,1}}{2}
\]

Volatility:

\[
\sigma_k = (1-\alpha_\sigma)\sigma_{k-1} + \alpha_\sigma |m_k - m_{k-1}|
\]

Stickiness gate:

\[
G_k^{stick} =
\exp\!\left(
-\frac{|m_k - m_{k-1}|}
{\sigma_k + \varepsilon}
\right)
\]

---


## Order Book Snapshot (Top \(L\) Levels)

Bid levels:

\[
(P^{bid}_{k,\ell}, Q^{bid}_{k,\ell}),
\quad \ell=1..L
\]

Ask levels:

\[
(P^{ask}_{k,\ell}, Q^{ask}_{k,\ell}),
\quad \ell=1..L
\]

Distance from mid:

\[
d^{bid}_{k,\ell}= m_k - P^{bid}_{k,\ell}
\]

\[
d^{ask}_{k,\ell}= P^{ask}_{k,\ell} - m_k
\]

Depth weight (example exponential):

\[
w_{k,\ell} = \exp(-\lambda d_{k,\ell})
\]

---

## Depth Aggregation

\[
D^{bid}_k =
\sum_{\ell=1}^{L}
w_{k,\ell} Q^{bid}_{k,\ell}
\]

\[
D^{ask}_k =
\sum_{\ell=1}^{L}
w_{k,\ell} Q^{ask}_{k,\ell}
\]

Depth imbalance:

\[
\mathrm{Imb}^D_k =
\frac{D^{bid}_k - D^{ask}_k}
{D^{bid}_k + D^{ask}_k + \varepsilon}
\]

---

## Depth Gate

\[
G^{depth}_k =
\frac{1}
{1 + \exp(-\beta s_k \mathrm{Imb}^D_k)}
\]

---


Opposite-side depth:

\[
D^{opp}_k =
\begin{cases}
D^{ask}_k & s_k = +1 \\
D^{bid}_k & s_k = -1
\end{cases}
\]

Depletion ratio:

\[
r_k =
\frac{D^{opp}_{k-1} - D^{opp}_k}
{|x_k| + \varepsilon}
\]

Refill gate:

\[
G^{refill}_k =
\exp(-\gamma \max(r_k,0))
\]

---



## Full Version (with Refill)

\[
a_k^{(D)} =
-\operatorname{sign}(x_k)
|x_k|
\mathrm{Dom}_k
G_k^{stick}
G_k^{depth}
G_k^{refill}
\]

### Absorption Imbalance Sampling Rule

\[
\Theta_T = \sum_{k=1}^{T} a_k
\]

\[
\widehat{T}_0 = (1-\alpha_T)\widehat{T}_{0,prev} + \alpha_T T_{prev}
\]

\[
\widehat{\mu}_{a,0} = (1-\alpha_a)\widehat{\mu}_{a,0,prev} + \alpha_a a_k
\]

Expected cumulative absorption:

\[
E_0[\Theta_T] = \widehat{T}_0 \cdot \widehat{\mu}_{a,0}
\]

Stopping rule:

\[
T^* =
\arg\min_T
\left\{
\lvert \Theta_T \rvert
\ge
\widehat{T}_0 \cdot \lvert \widehat{\mu}_{a,0} \rvert
\;\land\;
T \ge T_{\min}
\;\land\;
\sum_{k=1}^{T} q_k \ge V_{\min}
\right\}
\]

Direct analogue:

- TIB → \(b_t\)  
- VIB/DIB → \(b_t v_t\)  
- Absorption Imbalance → \(a_t\)

No buckets. Pure stream. Pure imbalance.

---

## 5. Properties

- Bar length is stochastic and information-driven.
- Sampling frequency increases under one-sided informed trading.
- Produces approximately information-homogeneous bars.
- Naturally adapts to volatility and participation regimes.
- No fixed bar size; thresholds evolve via half-life smoothing.

---

## 6. Architectural Role

- Layer 0 provides signed ticks and structural flows.
- Layer C may produce derived impulses (e.g., absorption).
- Layer A monitors cumulative imbalance and triggers segmentation.

---

## 7. Core Insight

Imbalance bars are **information clocks**.

They measure deviation from expected directional pressure.

Short bars → strong asymmetry.  
Long bars → balanced flow.

---

## Hyperparameters

Below is the consolidated hyperparameter table for imbalance-based bars, including Absorption Imbalance Bars.

All smoothing parameters are specified as **half-life** \(h\) (in ticks/events). The corresponding EWMA update uses:

\[
\alpha = 1 - 2^{-1/h}
\]

| Hyperparameter | Symbol | Tick Imbalance | Volume Imbalance | Dollar Imbalance | Absorption Imbalance |
|----------------|--------|----------------|------------------|------------------|----------------------|
| Expected bar size EWMA (half-life) | \(h_T\) | ✓ | ✓ | ✓ | ✓ |
| Signed flow EWMA (half-life) | \(h_b\) | ✓ | — | — | — |
| Signed volume EWMA (half-life) | \(h_{bv}\) | — | ✓ | ✓ | — |
| Signed absorption EWMA (half-life) | \(h_a\) | — | — | — | ✓ |
| Aggression smoothing (half-life) | \(h_V\) | — | — | — | ✓ |
| Volatility smoothing (half-life) | \(h_\sigma\) | — | — | — | ✓ |
| Absorption stickiness gate | \(G^{stick}\) | — | — | — | ✓ |
| Tolerance | \(\varepsilon\) | ✓ | ✓ | ✓ | ✓ |
| Optional refill weight | \(\lambda\) | — | — | — | ✓ |
| Minimum ticks per bar (optional) | \(T_{\min}\) | ✓ | ✓ | ✓ | ✓ |
| Minimum cumulative volume per bar (optional) | \(V_{\min}\) | — | ✓ | ✓ | ✓ |
| Depth levels | \(L\) | — | — | — | ✓ |
| Depth decay weight | \(\lambda_D\) | — | — | — | ✓ |
| Depth gate sharpness | \(\beta\) | — | — | — | ✓ |
| Volatility EWMA time half-life | \(h_{\sigma}^{(t)}\) | — | — | — | ✓ |
| Volatility variance floor | \(\varepsilon_{\sigma}\) | — | — | — | ✓ |
| Enable bipower variation estimator | — | — | — | — | ✓ |
| Jump detection scaling coefficient | \(c_J\) | — | — | — | ✓ |

Legend:
- ✓ = used
- — = not used
