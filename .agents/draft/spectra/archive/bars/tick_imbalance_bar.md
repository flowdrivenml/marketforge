A tick imbalance bar closes when cumulative tick direction becomes large relative to its expected value.
## Contents

- [1. Purpose](#1-purpose)
- [2. Parameters](#2-parameters)
- [3. Research Basis and Design Decision](#3-research-basis-and-design-decision)
  - [3.1 Source Method](#31-source-method)
  - [3.2 Why This Bar Is Included](#32-why-this-bar-is-included)
  - [3.3 Project-Specific Decisions](#33-project-specific-decisions)
- [4. Mathematical Specification](#4-mathematical-specification)
  - [4.1 Tick Rule](#41-tick-rule)
  - [4.2 Expected Tick Direction](#42-expected-tick-direction)
  - [4.3 Expected Bar Size](#43-expected-bar-size)
  - [4.4 Cumulative Tick Imbalance](#44-cumulative-tick-imbalance)
  - [4.5 Bar Threshold](#45-bar-threshold)
  - [4.6 Stopping Rule](#46-stopping-rule)
  - [4.7 Bar Statistics](#47-bar-statistics)
- [5. Input](#5-input)
- [6. Initialization and Warmup](#6-initialization-and-warmup)
- [7. Interpretation and Limitations](#7-interpretation-and-limitations)
- [8. Configuration](#8-configuration)
- [9. References](#9-references)

---

## 1. Purpose

Tick imbalance bars divide a trade stream according to directional price changes rather than fixed time or a fixed number of trades.

Each trade receives a tick sign:

- `+1` after an upward price change.
- `-1` after a downward price change.
- The previous sign when the price is unchanged.

These signs are accumulated inside the current bar.

The bar closes when the absolute cumulative imbalance becomes large relative to the expected imbalance.

Bars therefore tend to close faster during persistent directional movement and slower when upward and downward ticks offset each other.

This method comes from López de Prado's *Advances in Financial Machine Learning* [1].

---

## 2. Parameters

| Parameter | Meaning | Why it matters |
|---|---|---|
| `h_T` | Half-life of expected bar size | Controls how quickly the expected number of ticks per bar adapts |
| `h_b` | Half-life of expected tick direction | Controls how quickly directional expectations adapt |
| `T_init` | Initial expected number of ticks per bar | Determines the starting scale of the bars |
| `mu_b_init` | Initial expected signed tick | Determines the initial imbalance threshold |
| `T_min` | Minimum number of trades per bar | Prevents extremely short bars |

Parameter constraints:

$$
h_T > 0
$$

$$
h_b > 0
$$

$$
T_{\mathrm{init}} > 0
$$

$$
-1 \le \mu_{b,\mathrm{init}} \le 1
$$

$$
T_{\min} \ge 1
$$

The first bars depend more strongly on `T_init` and `mu_b_init`.

Their influence decreases as the exponentially weighted estimates adapt to observed data.

---

## 3. Research Basis and Design Decision

### 3.1 Source Method

López de Prado defines tick imbalance bars from the cumulative direction of tick-price changes [1].

Let:

$$
b_t \in \{-1,+1\}
$$

be the tick sign.

The cumulative imbalance after $T$ trades is:

$$
\theta_T
=
\sum_{t=1}^{T} b_t.
$$

Its expected value is approximated by:

$$
\mathbb{E}_0[\theta_T]
=
\mathbb{E}_0[T]\,
\mathbb{E}_0[b_t].
$$

Because:

$$
\mathbb{E}_0[b_t]
=
2\Pr[b_t=+1]-1,
$$

the expected imbalance depends on:

- The expected number of ticks per bar.
- The expected direction of each tick.

The bar closes when:

$$
|\theta_T|
\ge
\mathbb{E}_0[T]
\left|
\mathbb{E}_0[b_t]
\right|.
$$

Both expectations are estimated from observed data.

---

### 3.2 Why This Bar Is Included

Consider two sequences containing the same number of trades:

```text
Balanced:    +1, -1, +1, -1, +1, -1
Directional: +1, +1, +1, +1, +1, +1
```

A fixed-tick bar treats them equally.

Their cumulative imbalances are very different:

$$
\theta_{\mathrm{balanced}} = 0
$$

$$
\theta_{\mathrm{directional}} = 6.
$$

Tick imbalance bars therefore adapt not only to the number of trades, but also to directional persistence.

They provide an event-driven and adaptive sampling clock without requiring fixed chronological intervals.

---

### 3.3 Project-Specific Decisions

The main method follows López de Prado's construction.

A few implementation choices are made explicit.

The expected states use half-life based exponential updates.

The bar threshold is calculated when the bar starts:

$$
\tau_k
=
\max
\left(
1,\,
\widehat{T}_k
\left|
\widehat{\mu}^{\mathrm{open}}_{b,k}
\right|
\right).
$$

The threshold stays fixed until the bar closes.

The lower bound:

$$
\tau_k \ge 1
$$

prevents a zero expected imbalance from creating an immediate zero threshold.

The trade that crosses the threshold belongs completely to the closing bar.

An unfinished final bar is not emitted.

---

## 4. Mathematical Specification

### 4.1 Tick Rule

Let trade prices be:

$$
p_t > 0.
$$

Define the price change:

$$
\Delta p_t
=
p_t-p_{t-1}.
$$

The tick sign is:

$$
b_t
=
\begin{cases}
+1, & \Delta p_t>0, \\
-1, & \Delta p_t<0, \\
b_{t-1}, & \Delta p_t=0.
\end{cases}
$$

Therefore:

$$
b_t \in \{-1,+1\}.
$$

If the price does not change, the previous tick sign is carried forward.

At the beginning of the dataset, the first non-zero price change establishes the initial tick sign.

---

### 4.2 Expected Tick Direction

Let:

$$
\widehat{\mu}_{b,t}
$$

be the expected signed tick.

Its half-life is:

$$
h_b > 0.
$$

The exponential update weight is:

$$
\alpha_b
=
1-2^{-1/h_b}.
$$

The state is updated as:

$$
\widehat{\mu}_{b,t}
=
(1-\alpha_b)\widehat{\mu}_{b,t-1}
+
\alpha_b b_t.
$$

The state remains bounded by:

$$
-1
\le
\widehat{\mu}_{b,t}
\le
1.
$$

---

### 4.3 Expected Bar Size

Let:

$$
\widehat{T}_k
$$

be the expected number of ticks when bar $k$ begins.

Its half-life is:

$$
h_T > 0.
$$

The update weight is:

$$
\alpha_T
=
1-2^{-1/h_T}.
$$

If bar $k$ closes with $T_k$ trades:

$$
\widehat{T}_{k+1}
=
(1-\alpha_T)\widehat{T}_k
+
\alpha_T T_k.
$$

The initial value is:

$$
\widehat{T}_1
=
T_{\mathrm{init}}.
$$

---

### 4.4 Cumulative Tick Imbalance

Let $s_k$ be the first trade in bar $k$.

After $T$ trades:

$$
\theta_{k,T}
=
\sum_{j=1}^{T}
b_{s_k+j-1}.
$$

Positive values indicate upward tick dominance.

Negative values indicate downward tick dominance.

---

### 4.5 Bar Threshold

At the start of bar $k$, store the current expected tick direction:

$$
\widehat{\mu}^{\mathrm{open}}_{b,k}.
$$

The stopping threshold is:

$$
\tau_k
=
\max
\left(
1,\,
\widehat{T}_k
\left|
\widehat{\mu}^{\mathrm{open}}_{b,k}
\right|
\right).
$$

The threshold remains unchanged while the bar is active.

---

### 4.6 Stopping Rule

The bar closes at the first $T$ satisfying:

$$
T \ge T_{\min}
$$

and:

$$
|\theta_{k,T}|
\ge
\tau_k.
$$

Equivalently:

$$
T_k
=
\inf
\left\{
T:
T\ge T_{\min}
\quad\land\quad
|\theta_{k,T}|
\ge
\tau_k
\right\}.
$$

The trade that first satisfies the condition belongs to the closing bar.

Because the cumulative imbalance is integer-valued while the threshold can be continuous:

$$
|\theta_{k,T_k}|
\ge
\tau_k
$$

is sufficient.

No interpolation is required.

---

### 4.7 Bar Statistics

For trades belonging to bar $k$:

$$
O_k
=
p_{s_k}
$$

$$
H_k
=
\max p_t
$$

$$
L_k
=
\min p_t
$$

$$
C_k
=
p_{e_k}
$$

where $e_k$ is the closing trade.

Total volume is:

$$
V_k
=
\sum_{t=s_k}^{e_k} v_t.
$$

Tick count is:

$$
N_k
=
T_k.
$$

Final tick imbalance is:

$$
\Theta_k
=
\theta_{k,T_k}.
$$

Volume is part of the resulting bar but does not affect the stopping condition.

---

## 5. Input

| Field | Required | Description |
|---|---|---|
| `ts` | Yes | Trade timestamp |
| `price_i` | Yes | Trade price |
| `volume_i` | Yes | Trade volume |
| `sequence` | No | Optional ordering for trades with identical timestamps |

Input is assumed to already be correctly ordered and preprocessed.

If `sequence` is not provided, the existing record order is used.

The tick imbalance calculation itself uses trade prices.

Trade volume is only accumulated into the resulting bar.

---

## 6. Initialization and Warmup

The expected states start from:

$$
\widehat{T}_1
=
T_{\mathrm{init}}
$$

and:

$$
\widehat{\mu}_{b,0}
=
\mu_{b,\mathrm{init}}.
$$

These values act as the initial warm state.

The first bars therefore depend more strongly on the chosen initial values.

As observations accumulate, their influence decays exponentially.

No separate warmup period is required.

The first valid tick sign is established by the first non-zero price change.

State continues across bar boundaries.

Closing a bar does not reset:

- Previous trade price.
- Previous tick sign.
- Expected tick direction.
- Expected bar size.

Only the current bar accumulators are reset.

An incomplete final bar is discarded.

---

## 7. Interpretation and Limitations

A short bar means the directional tick imbalance reached its expected threshold after relatively few trades.

A long bar means directional ticks offset each other for longer, or the expected threshold was larger.

A positive final imbalance:

$$
\Theta_k>0
$$

means upward ticks dominated.

A negative final imbalance:

$$
\Theta_k<0
$$

means downward ticks dominated.

Important limitations:

- Tick direction is inferred from price changes, not directly from aggressor side.
- Equal-price trades inherit the previous direction.
- Results depend on the market's tick size.
- Early bars depend on initialization.
- Small half-lives adapt quickly but produce more variable thresholds.
- Large half-lives produce smoother but slower adaptation.
- A short bar does not imply future price direction or informed trading.

The bar defines a sampling rule, not a trading signal.

---

## 8. Configuration

```yaml
bar:
  tick_imbalance_bar:
    h_T: 20
    h_b: 10_000
    T_init: 20_000
    mu_b_init: 0.05
    T_min: 1
```

The values above are examples and should be calibrated for the market being analyzed.

---

## 9. References

1. López de Prado, Marcos.  
   *Advances in Financial Machine Learning*. Wiley, 2018. Chapter 2.  
   Introduces tick imbalance bars and their expected-imbalance stopping condition.

2. Easley, David, Marcos M. López de Prado, and Maureen O'Hara.  
   “The Volume Clock: Insights into the High-Frequency Paradigm.”  
   *The Journal of Portfolio Management*, 39(1), 19–29, 2012.  
   DOI: `10.3905/jpm.2012.39.1.019`  
   Provides broader motivation for activity-based market clocks.

3. Lee, Charles M. C., and Mark J. Ready.  
   “Inferring Trade Direction from Intraday Data.”  
   *The Journal of Finance*, 46(2), 733–746, 1991.  
   DOI: `10.1111/j.1540-6261.1991.tb02683.x`  
   Provides background on inferring trade direction from price and quote behavior.**