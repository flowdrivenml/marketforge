# Volatility Feature Generator — Feature Definitions (Config-Accurate)

This document defines the volatility feature set using the naming convention:

`_feat__<exec_group>__<family>__<category>__<feature_name>`

Throughout, $\varepsilon$ denotes `cfg.eps`, a small constant for numerical stability.

---

## Notation and Input Columns

Let:

- $\sigma_t$ = volatility_sigma  
- $\sigma_t^2$ = volatility_sigma2  
- $RV_t$ = volatility_realized_var  
- $BV_t$ = volatility_bipower_var  
- $J_t$ = volatility_jump_var  
- $N_t$ = volatility_n_returns  

Shift operator:

- $x_{t-1}$ = previous bar value  

---

# exec_group: vol

---

# family: level

## category: transform

---

### log_sigma — Log EWMA Volatility

$$\log(\sigma_t + \varepsilon)$$

**Description / intuition**

Log-scale representation of the latent EWMA volatility.

**Important notes**

- Robust to heavy tails.
- Preferred space for regime modeling.

---

### log_realized_vol — Log Realized Volatility

$$\log(\sqrt{RV_t} + \varepsilon)$$

**Description / intuition**

Log-scale representation of within-bar realized volatility.

**Important notes**

- Directly comparable to log_sigma.

---

### log_bipower_var — Log Bipower Variation

$$\log(BV_t + \varepsilon)$$

**Description / intuition**

Robust continuous-variation component (less jump-sensitive than $RV_t$).

---

### log_jump_var — Log Jump Variation

$$\log(J_t + \varepsilon)$$

**Description / intuition**

Log representation of discontinuous variance component.

---

# family: shock

## category: ratio

---

### shock_ratio_var — Realized vs EWMA Variance Shock

$$\frac{RV_t}{\sigma_t^2 + \varepsilon}$$

**Description / intuition**

Measures how large realized variance is relative to expected latent variance.

**Important notes**

- $\approx 1$ → expected  
- $\gg 1$ → variance burst  
- $\ll 1$ → quiet bar  

---

### shock_ratio_vol — Realized vs EWMA Volatility Shock

$$\frac{\sqrt{RV_t}}{\sigma_t + \varepsilon}$$

**Description / intuition**

Volatility-level version of the shock ratio.

---

## category: residual

---

### var_residual — Variance Residual

$$RV_t - \sigma_t^2$$

**Description / intuition**

Signed difference between realized and latent variance.

---

### var_residual_norm — Normalized Variance Residual

$$\frac{RV_t - \sigma_t^2}{\sigma_t^2 + \varepsilon}$$

**Description / intuition**

Scale-free residual.

---

### vol_surprise_log — Log Volatility Surprise

$$\log(\sqrt{RV_t} + \varepsilon) - \log(\sigma_t + \varepsilon)$$

**Description / intuition**

Log-scale deviation of realized volatility from its EWMA baseline.

**Important notes**

- Symmetric  
- Regime-stable  
- Strong signal for volatility state transitions  

---

# family: jump

## category: decomposition

---

### cont_var — Continuous Variance Component

$$\max(RV_t - J_t, 0)$$

**Description / intuition**

Continuous (diffusive) component of realized variance after removing jump proxy.

**Important notes**

- Clipped at zero for numerical stability.

---

### cont_ratio — Continuous Share of Variance

$$\frac{\max(RV_t - J_t, 0)}{RV_t + \varepsilon}$$

**Description / intuition**

Fraction of realized variance attributed to continuous variation.

---

## category: ratio

---

### jump_ratio — Jump Share of Variance

$$\frac{J_t}{RV_t + \varepsilon}$$

**Description / intuition**

Fraction of realized variance attributed to jumps.

---

### jump_to_cont — Jump-to-Continuous Ratio

$$\frac{J_t}{\max(RV_t - J_t, 0) + \varepsilon}$$

**Description / intuition**

Relative dominance of discontinuous over continuous variation.

---

### rv_bv_ratio — Realized-to-Bipower Ratio

$$\frac{RV_t}{BV_t + \varepsilon}$$

**Description / intuition**

Detects jump-driven inflation relative to continuous variation.

---

### jump_vs_bv — Jump-to-Bipower Ratio

$$\frac{J_t}{BV_t + \varepsilon}$$

**Description / intuition**

Magnitude of jump component relative to continuous bipower baseline.

---

## category: residual

---

### rv_minus_bv — Realized Minus Bipower

$$RV_t - BV_t$$

**Description / intuition**

Raw divergence between realized and bipower variation.

---

## category: state

---

### jump_flag — Jump Regime Flag

$$\mathbf{1}\left[\frac{J_t}{RV_t + \varepsilon} > \theta\right]$$

**Description / intuition**

Binary indicator of jump-dominated bars.

**Important notes**

- $\theta$ configurable (e.g. 0.3).  
- Output is 0.0 / 1.0.

---

# family: dynamics

## category: difference

---

### d_log_sigma — First Difference

$$\log(\sigma_t + \varepsilon) - \log(\sigma_{t-1} + \varepsilon)$$

**Description**

Volatility momentum.

---

### d_log_realized_vol — First Difference

$$\log(\sqrt{RV_t} + \varepsilon) - \log(\sqrt{RV_{t-1}} + \varepsilon)$$

**Description**

Change in realized volatility.

---

### d_jump_ratio — Jump Ratio Change

$$\frac{J_t}{RV_t + \varepsilon} - \frac{J_{t-1}}{RV_{t-1} + \varepsilon}$$

**Description**

Change in discontinuity dominance.

---

### dd_log_sigma — Volatility Acceleration

$$\left[\log(\sigma_t + \varepsilon) - \log(\sigma_{t-1} + \varepsilon)\right] - \left[\log(\sigma_{t-1} + \varepsilon) - \log(\sigma_{t-2} + \varepsilon)\right]$$

**Description**

Second derivative of log volatility.

---

# family: instability

## category: rolling

---

### vol_of_vol — Volatility of Volatility (window $w$)

Let:

$$D_t = \log(\sigma_t + \varepsilon) - \log(\sigma_{t-1} + \varepsilon)$$

Mean:

$$\bar{D}_{t,w} = \frac{1}{w}\sum_{i=0}^{w-1} D_{t-i}$$

Then:

$$\sqrt{\frac{1}{w}\sum_{i=0}^{w-1}\left(D_{t-i} - \bar{D}_{t,w}\right)^2}$$

**Description**

Instability of volatility momentum.

---

### surprise_vol_of_vol — Surprise Instability (window $w$)

Let:

$$S_t = \log(\sqrt{RV_t} + \varepsilon) - \log(\sigma_t + \varepsilon)$$

Mean:

$$\bar{S}_{t,w} = \frac{1}{w}\sum_{i=0}^{w-1} S_{t-i}$$

Then:

$$\sqrt{\frac{1}{w}\sum_{i=0}^{w-1}\left(S_{t-i} - \bar{S}_{t,w}\right)^2}$$

**Description**

Instability of volatility shocks.

---

### jumpiness — Jump Clustering Proxy (window $w$)

Let:

$$R_t = \frac{J_t}{RV_t + \varepsilon}$$

Then:

$$\frac{1}{w}\sum_{i=0}^{w-1} R_{t-i}$$

**Description**

Measures clustering of discontinuous variation.

---

# family: activity

## category: normalization

---

### var_per_return

$$\frac{RV_t}{N_t + \varepsilon}$$

**Description**

Average squared log-return per execution inside the bar.

---

### vol_per_sqrt_n

$$\frac{\sqrt{RV_t}}{\sqrt{N_t} + \varepsilon}$$

**Description**

Scale-adjusted realized volatility per return count.

**Important notes**

- Separates many-small-moves from few-large-moves regimes.


---

# family: quantile

This family contains non-parametric regime features derived from rolling empirical distributions.

Unlike HMM (model-based), quantile features:

- Make no distributional assumptions
- Are fully scale-free
- Are stable under heavy tails
- Adapt automatically to structural shifts

All quantile ranks are computed over a rolling window of length $w$.

---

## category: rank

---

### vol_quantile_rank — Rolling Quantile Rank of Log Sigma (window $w$)

Let:

$$X_t = \log(\sigma_t + \varepsilon)$$

Then:

$$q_t = \frac{1}{w}\sum_{i=0}^{w-1}\mathbf{1}\left[X_{t-i} \le X_t\right]$$

**Description**

Relative percentile position of volatility within recent history.

**Interpretation**

- $q_t \approx 0$ → extremely low volatility
- $q_t \approx 0.5$ → typical regime
- $q_t \approx 1$ → extreme volatility

**Important notes**

- Output is bounded in $[0,1]$
- Fully scale-free
- Robust to heavy tails
- Preferred over z-scores in non-Gaussian environments

---

### surprise_quantile_rank — Rolling Rank of Volatility Surprise (window $w$)

Let:

$$S_t = \log(\sqrt{RV_t} + \varepsilon) - \log(\sigma_t + \varepsilon)$$

Then:

$$q^{(S)}_t = \frac{1}{w}\sum_{i=0}^{w-1}\mathbf{1}\left[S_{t-i} \le S_t\right]$$

**Description**

Percentile position of volatility shock relative to recent shocks.

**Interpretation**

- High value → unusually large surprise
- Low value → unusually suppressed volatility

**Notes**

- Extremely useful for detecting volatility regime breaks
- Often spikes before structural transitions

---

### jump_quantile_rank — Rolling Rank of Jump Ratio (window $w$)

Let:

$$R_t = \frac{J_t}{RV_t + \varepsilon}$$

Then:

$$q^{(J)}_t = \frac{1}{w}\sum_{i=0}^{w-1}\mathbf{1}\left[R_{t-i} \le R_t\right]$$

**Description**

Relative extremeness of jump dominance within recent history.

**Interpretation**

- High value → jump-driven bar
- Low value → continuous regime

**Notes**

- Distinguishes discontinuous shocks from diffusive volatility

---

## category: extreme_flags

These features isolate tail events.

---

### vol_top_decile_flag

$$\mathbf{1}[q_t > 0.9]$$

**Description**

Flags top 10% volatility regimes.

**Usage**

- Risk reduction
- Strategy de-leveraging
- Crisis detection

---

### vol_bottom_decile_flag

$$\mathbf{1}[q_t < 0.1]$$

**Description**

Flags extremely compressed volatility.

**Usage**

- Breakout preparation
- Volatility expansion anticipation

---

### surprise_extreme_flag

$$\mathbf{1}[q^{(S)}_t > 0.9]$$

**Description**

Extreme volatility shock event.

**Notes**

- Often precedes regime reclassification
- Can be used as structural reset trigger

---

### jump_extreme_flag

$$\mathbf{1}[q^{(J)}_t > 0.9]$$

**Description**

Extreme jump-dominated bar.

**Notes**

- Useful for isolating discontinuous risk
- Important for high-frequency or leveraged systems

---

## category: state

Quantile ranks are converted into discrete regimes.

---

### vol_quantile_state

Define thresholds $q_{lo}$ and $q_{hi}$ (e.g., 0.33, 0.66).

$$
s_t =
\begin{cases}
0 & q_t < q_{lo} \\
1 & q_{lo} \le q_t \le q_{hi} \\
2 & q_t > q_{hi}
\end{cases}
$$

**Description**

Discrete volatility regime: Low / Neutral / High.

**Important notes**

- Deterministic
- No model fitting required
- Stable across refits

---

### jump_quantile_state

Same structure applied to $q^{(J)}_t$.

**Description**

Discrete jump regime classification.

---

## category: transitions

---

### vol_state_change_flag

$$\mathbf{1}[s_t \ne s_{t-1}]$$

**Description**

Detects volatility regime transitions.

**Notes**

- High informational value
- Often coincides with structural break

---

### jump_state_change_flag

$$\mathbf{1}[j_t \ne j_{t-1}]$$

**Description**

Detects jump-regime transitions.

---

## category: duration

---

### vol_quantile_duration

Number of consecutive bars spent in current volatility regime.

**Description**

Measures persistence of volatility clustering.

**Interpretation**

- High duration → stable structural regime
- Low duration → unstable switching regime

---

### jump_duration

Number of consecutive bars spent in current jump regime.

---

## category: rolling

---

### high_vol_fraction (window $w$)

Let:

$$I_t = \mathbf{1}[s_t = 2]$$

Then:

$$\frac{1}{w}\sum_{i=0}^{w-1} I_{t-i}$$

**Description**

Clustering intensity of high-volatility states.

**Interpretation**

- Close to 1 → sustained crisis regime
- Close to 0 → calm regime

**Notes**

- Strong structural risk measure
- Often smoother than raw sigma

---

### low_vol_fraction (window $w$)

Let:

$$L_t = \mathbf{1}[s_t = 0]$$

Then:

$$\frac{1}{w}\sum_{i=0}^{w-1} L_{t-i}$$

**Description**

Persistence of compressed volatility regime.

---

## Structural Advantages of Quantile Layer

- Fully non-parametric
- Immune to distributional misspecification
- Automatically adapts to regime drift
- Stable under structural breaks
- No refitting required

---

## Recommended Usage Hierarchy

If dimensionality must be reduced:

1. vol_quantile_rank
2. high_vol_fraction
3. vol_quantile_state
4. vol_state_change_flag
5. surprise_quantile_rank
6. jump_quantile_rank

Quantile ranks are generally more stable than z-score normalization.




