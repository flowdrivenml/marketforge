# Footprint-Derived Feature Definitions

This document defines footprint-based features computed per bar from per-level footprint data.
Each feature includes a mathematical definition, a short microstructure interpretation, and
important implementation notes.

---

## Notation

Let a footprint bar consist of $L$ price levels indexed by $i = 1, \dots, L$.

For each level $i$:

- $v_i^{bid}$ : bid-side traded volume  
- $v_i^{ask}$ : ask-side traded volume  
- $\delta_i = v_i^{ask} - v_i^{bid}$ : signed order-flow delta  
- $v_i = v_i^{bid} + v_i^{ask}$ : total traded volume  

Let $p_i$ denote the price (or level index) associated with level $i$.
Let $\mathcal{I} = \{1, \dots, L\}$ be the set of all levels.

---

## A) Order-Flow Imbalance & Pressure

### Total Delta

**Formula**

$$
\text{TotalDelta}
\;=\;
\sum_{i \in \mathcal{I}} \delta_i
$$

**Description / intuition**

Measures the net aggressive order-flow imbalance across the entire footprint bar.

**Important notes**

- Ignores spatial distribution of pressure.
- Best interpreted jointly with concentration or location metrics.

---

### Total Absolute Delta

**Formula**

$$
\text{AbsTotalDelta}
\;=\;
\sum_{i \in \mathcal{I}} |\delta_i|
$$

**Description / intuition**

Measures the total amount of aggressive trading activity, regardless of direction.

**Important notes**

- High values indicate conflict or intensity, not direction.
- Useful as a normalizer for concentration metrics.

---

### Net Imbalance Ratio

**Formula**

$$
\text{NetImbalanceRatio}
\;=\;
\frac{\sum_{i \in \mathcal{I}} \delta_i}{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Normalizes net pressure by total traded volume, yielding a scale-free imbalance measure.

**Important notes**

- Bounded in $[-1, 1]$ under clean data.
- Stabilizes Total Delta across regimes.

---

### Mean Level Imbalance

**Formula**

Let the level-wise imbalance ratio be:

$$
r_i = \frac{\delta_i}{v_i}
$$

Then:

$$
\text{MeanLevelImbalance}
\;=\;
\frac{1}{L} \sum_{i \in \mathcal{I}} r_i
$$

**Description / intuition**

Captures the average directional bias per price level.

**Important notes**

- Sensitive to low-volume levels.
- Consider masking levels with very small $v_i$.

---

### Median Level Imbalance

**Formula**

$$
\text{MedianLevelImbalance}
\;=\;
\text{median}\left( \{ r_i \}_{i \in \mathcal{I}} \right)
$$

**Description / intuition**

Robust measure of typical per-level imbalance.

**Important notes**

- Less sensitive to outlier levels than the mean.
- Often more stable in sparse footprints.

---

### Max Level Imbalance Ratio

**Formula**

$$
\text{MaxLevelImbalance}
\;=\;
\max_{i \in \mathcal{I}} r_i
$$

**Description / intuition**

Identifies the most buy-dominant price level.

**Important notes**

- Often occurs at low-volume levels.
- Best combined with volume or absorption filters.

---

### Min Level Imbalance Ratio

**Formula**

$$
\text{MinLevelImbalance}
\;=\;
\min_{i \in \mathcal{I}} r_i
$$

**Description / intuition**

Identifies the most sell-dominant price level.

**Important notes**

- Symmetric to max imbalance.
- Interpretation mirrors buy-side case.

---

### Count of Ask-Dominant Levels

**Formula**

$$
\text{AskDominantCount}
\;=\;
\sum_{i \in \mathcal{I}} \mathbf{1}(\delta_i > 0)
$$

**Description / intuition**

Counts how many price levels experienced net aggressive buying.

**Important notes**

- Measures breadth of buying pressure, not intensity.

---

### Count of Bid-Dominant Levels

**Formula**

$$
\text{BidDominantCount}
\;=\;
\sum_{i \in \mathcal{I}} \mathbf{1}(\delta_i < 0)
$$

**Description / intuition**

Counts how many price levels experienced net aggressive selling.

**Important notes**

- Complements ask-dominant count.

---

### Fraction of Ask-Dominant Levels

**Formula**

$$
\text{AskDominantFrac}
\;=\;
\frac{1}{L} \sum_{i \in \mathcal{I}} \mathbf{1}(\delta_i > 0)
$$

**Description / intuition**

Measures how broadly buying pressure is distributed across the ladder.

**Important notes**

- High values indicate widespread pressure, even if intensity is low.

---

### Fraction of Bid-Dominant Levels

**Formula**

$$
\text{BidDominantFrac}
\;=\;
\frac{1}{L} \sum_{i \in \mathcal{I}} \mathbf{1}(\delta_i < 0)
$$

**Description / intuition**

Measures breadth of selling pressure.

**Important notes**

- Often anticorrelated with ask-dominant fraction.

---

### Delta Concentration

**Formula**

$$
\text{DeltaConcentration}
\;=\;
\frac{\max_{i \in \mathcal{I}} |\delta_i|}{\sum_{i \in \mathcal{I}} |\delta_i|}
$$

**Description / intuition**

Measures how concentrated aggressive pressure is at a single level.

**Important notes**

- High values indicate localized aggression or absorption zones.

---

### Top-3 Delta Concentration

**Formula**

Let $|\delta|_{(1)}, |\delta|_{(2)}, |\delta|_{(3)}$ be the three largest absolute deltas:

$$
\text{Top3DeltaConcentration}
\;=\;
\frac{|\delta|_{(1)} + |\delta|_{(2)} + |\delta|_{(3)}}{\sum_{i \in \mathcal{I}} |\delta_i|}
$$

**Description / intuition**

Captures multi-level clustering of pressure.

**Important notes**

- More stable than max-only concentration.

---

### Delta Center of Mass (Signed)

**Formula**

$$
\text{DeltaCOM}
\;=\;
\frac{\sum_{i \in \mathcal{I}} p_i \, \delta_i}{\sum_{i \in \mathcal{I}} \delta_i}
$$

**Description / intuition**

Locates where directional pressure is centered along the price ladder.

**Important notes**

- Undefined when total delta is near zero.
- Use with guards or fallback values.

---

### Absolute-Delta Center of Mass

**Formula**

$$
\text{AbsDeltaCOM}
\;=\;
\frac{\sum_{i \in \mathcal{I}} p_i \, |\delta_i|}{\sum_{i \in \mathcal{I}} |\delta_i|}
$$

**Description / intuition**

Locates where aggressive conflict is concentrated, regardless of side.

**Important notes**

- Often more stable than signed DeltaCOM.

---

### Distance Between Volume COM and Delta COM

**Formula**

Let:

$$
\text{VolumeCOM}
\;=\;
\frac{\sum_{i \in \mathcal{I}} p_i \, v_i}{\sum_{i \in \mathcal{I}} v_i}
$$

Then:

$$
\text{COMDistance}
\;=\;
\left| \text{VolumeCOM} - \text{DeltaCOM} \right|
$$

**Description / intuition**

Measures mismatch between where trading occurred and where pressure was applied.

**Important notes**

- Large values often indicate absorption or rejection.

---

### Delta Skew Across Levels

**Formula**

$$
\text{DeltaSkew}
\;=\;
\frac{\mathbb{E}\left[(\delta_i - \mu_\delta)^3\right]}{\sigma_\delta^3}
$$

**Description / intuition**

Measures asymmetry in the distribution of delta across levels.

**Important notes**

- Sensitive to outliers.
- Often unstable in low-$L$ bars.

---

### Delta Kurtosis Across Levels

**Formula**

$$
\text{DeltaKurtosis}
\;=\;
\frac{\mathbb{E}\left[(\delta_i - \mu_\delta)^4\right]}{\sigma_\delta^4}
$$

**Description / intuition**

Measures tail-heaviness of the delta distribution.

**Important notes**

- Mostly diagnostic.
- Rarely survives feature selection.

---

### Delta Dispersion (Standard Deviation)

**Formula**

$$
\text{DeltaStd}
\;=\;
\sqrt{\frac{1}{L} \sum_{i \in \mathcal{I}} (\delta_i - \mu_\delta)^2}
$$

**Description / intuition**

Measures how unevenly pressure is distributed across levels.

**Important notes**

- Correlates strongly with AbsTotalDelta.

---

### Delta MAD (Robust Dispersion)

**Formula**

$$
\text{DeltaMAD}
\;=\;
\text{median}\left( |\delta_i - \text{median}(\delta)| \right)
$$

**Description / intuition**

Robust measure of dispersion in per-level pressure.

**Important notes**

- Preferred over standard deviation in sparse or noisy footprints.


## B) Volume & Liquidity Geometry (Per-Level Distribution)

### Total Volume

**Formula**

$$
\text{TotalVolume}
\;=\;
\sum_{i \in \mathcal{I}} v_i
$$

**Description / intuition**

Measures the total traded volume within the footprint bar.

**Important notes**

- Captures activity intensity, not direction.
- Strongly regime-dependent; often used for normalization.

---

### Mean Per-Level Volume

**Formula**

$$
\text{MeanLevelVolume}
\;=\;
\frac{1}{L} \sum_{i \in \mathcal{I}} v_i
$$

**Description / intuition**

Average liquidity transacted per price level.

**Important notes**

- Sensitive to footprint resolution (number of levels).
- Best compared across bars with similar $L$.

---

### Median Per-Level Volume

**Formula**

$$
\text{MedianLevelVolume}
\;=\;
\text{median}\left( \{ v_i \}_{i \in \mathcal{I}} \right)
$$

**Description / intuition**

Typical per-level activity, robust to large volume nodes.

**Important notes**

- Often more stable than the mean in uneven profiles.

---

### Max Per-Level Volume (Largest Footprint Node)

**Formula**

$$
\text{MaxLevelVolume}
\;=\;
\max_{i \in \mathcal{I}} v_i
$$

**Description / intuition**

Identifies the single most active price level in the bar.

**Important notes**

- Often corresponds to liquidity absorption or price acceptance zones.
- Should be interpreted jointly with delta and absorption.

---

### Volume Concentration

**Formula**

$$
\text{VolumeConcentration}
\;=\;
\frac{\max_{i \in \mathcal{I}} v_i}{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Measures how concentrated volume is at a single level.

**Important notes**

- High values indicate strong localization of liquidity.
- Useful for detecting dominant liquidity nodes (“walls”).

---

### Top-3 Volume Concentration

**Formula**

Let $v_{(1)}, v_{(2)}, v_{(3)}$ be the three largest per-level volumes:

$$
\text{Top3VolumeConcentration}
\;=\;
\frac{v_{(1)} + v_{(2)} + v_{(3)}}{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Measures whether volume clusters across a small band of prices.

**Important notes**

- More stable than max-only concentration.
- Often survives feature selection better.

---

### Volume Center of Mass

**Formula**

$$
\text{VolumeCOM}
\;=\;
\frac{\sum_{i \in \mathcal{I}} p_i \, v_i}{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Represents where trading activity is centered along the price ladder.

**Important notes**

- Acts as a footprint-based VWAP proxy.
- Meaningful relative to close, high, or low.

---

### Volume Dispersion (Variance)

**Formula**

$$
\text{VolumeVar}
\;=\;
\frac{1}{L} \sum_{i \in \mathcal{I}} (v_i - \mu_v)^2
$$

where $\mu_v$ is the mean per-level volume.

**Description / intuition**

Measures how unevenly liquidity is distributed across levels.

**Important notes**

- High dispersion implies localized liquidity.
- Correlates with concentration but captures spread effects.

---

### Volume Skewness Across Levels

**Formula**

$$
\text{VolumeSkew}
\;=\;
\frac{\mathbb{E}\left[(v_i - \mu_v)^3\right]}{\sigma_v^3}
$$

**Description / intuition**

Measures asymmetry of the volume profile across levels.

**Important notes**

- Sensitive to outliers.
- Mostly diagnostic.

---

### Volume Kurtosis Across Levels

**Formula**

$$
\text{VolumeKurtosis}
\;=\;
\frac{\mathbb{E}\left[(v_i - \mu_v)^4\right]}{\sigma_v^4}
$$

**Description / intuition**

Measures tail-heaviness of the volume distribution.

**Important notes**

- Rarely predictive on its own.
- Useful for regime characterization.

---

### Thin-Air Fraction

**Formula**

Let $\varepsilon_v$ be a small volume threshold:

$$
\text{ThinAirFrac}
\;=\;
\frac{1}{L} \sum_{i \in \mathcal{I}} \mathbf{1}(v_i < \varepsilon_v)
$$

**Description / intuition**

Measures how many price levels traded with negligible liquidity.

**Important notes**

- High values indicate poor liquidity continuity.
- Threshold should be relative (e.g., percentile-based).

---

### Liquidity Wall Level

**Formula**

$$
i^{\star}
\;=\;
\arg\max_{i \in \mathcal{I}} v_i
$$

**Description / intuition**

Identifies the price level with the strongest liquidity presence.

**Important notes**

- Serves as a structural reference point.
- Often persistent across bars.

---

### Distance from Close Level to Liquidity Wall

**Formula**

Let $i_c$ denote the close-level index:

$$
\text{CloseToWallDist}
\;=\;
| i^{\star} - i_c |
$$

**Description / intuition**

Measures how far price closed from the dominant liquidity node.

**Important notes**

- Small values indicate acceptance near liquidity.
- Large values suggest rejection or traversal.

---

### Distance from Extremes to Liquidity Wall

**Formula**

Let $i_{low}$ and $i_{high}$ denote lowest and highest levels:

$$
\text{ExtremeToWallDist}
\;=\;
\min\left(
| i^{\star} - i_{low} |,
| i^{\star} - i_{high} |
\right)
$$

**Description / intuition**

Measures whether the liquidity wall sits near extremes or centrally.

**Important notes**

- Central walls often stabilize price.
- Extreme walls may act as rejection zones.

---

### Volume Above vs Below Close

**Formula**

$$
\text{VolAbove}
\;=\;
\sum_{i > i_c} v_i,
\quad
\text{VolBelow}
\;=\;
\sum_{i < i_c} v_i
$$

**Description / intuition**

Splits liquidity mass relative to the close.

**Important notes**

- Used to infer resistance vs support structure.
- Directionally meaningful when combined with delta.

---

### Volume Above vs Below VWAP

**Formula**

Let $p_{\text{VWAP}}$ be the bar VWAP:

$$
\text{VolAboveVWAP}
\;=\;
\sum_{p_i > p_{\text{VWAP}}} v_i,
\quad
\text{VolBelowVWAP}
\;=\;
\sum_{p_i < p_{\text{VWAP}}} v_i
$$

**Description / intuition**

Measures liquidity balance around the bar’s value area.

**Important notes**

- Requires VWAP or a close proxy.
- Useful for acceptance vs rejection analysis.

---

### Volume Near Extremes vs Mid

**Formula**

Let $\mathcal{I}_{edge}$ denote top and bottom $k$ levels:

$$
\text{EdgeVolumeFrac}
\;=\;
\frac{\sum_{i \in \mathcal{I}_{edge}} v_i}{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Measures whether activity concentrates at extremes or centrally.

**Important notes**

- High values often precede rejection or failed continuation.
- $k$ should scale with footprint resolution.


## C) Absorption & Two-Sided Trade (Defense vs Continuation)

### Absorption per Level

**Formula**

$$
a_i
\;=\;
\min\!\left(v_i^{bid}, \, v_i^{ask}\right)
$$

**Description / intuition**

Measures how much volume traded **two-sided** at level $i$, i.e. where aggressive buying and selling met.

**Important notes**

- High absorption indicates liquidity **defending** a price level.
- Does not imply direction; only conflict.

---

### Total Absorption

**Formula**

$$
\text{TotalAbsorption}
\;=\;
\sum_{i \in \mathcal{I}} a_i
$$

**Description / intuition**

Measures total two-sided trade across the entire footprint bar.

**Important notes**

- High values often appear in range-bound or defended regimes.
- Should be interpreted relative to total volume.

---

### Absorption Ratio

**Formula**

$$
\text{AbsorptionRatio}
\;=\;
\frac{\sum_{i \in \mathcal{I}} a_i}{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Measures what fraction of trading activity was absorbed rather than directional.

**Important notes**

- Bounded in $[0, 0.5]$ under idealized conditions.
- High ratios imply resistance to price movement.

---

### Absorption Concentration

**Formula**

$$
\text{AbsorptionConcentration}
\;=\;
\frac{\max_{i \in \mathcal{I}} a_i}{\sum_{i \in \mathcal{I}} a_i}
$$

**Description / intuition**

Measures whether absorption is localized at a specific price level.

**Important notes**

- High values indicate a strong defense node (“absorption shelf”).
- Often more informative than total absorption alone.

---

### Absorption Center of Mass

**Formula**

$$
\text{AbsorptionCOM}
\;=\;
\frac{\sum_{i \in \mathcal{I}} p_i \, a_i}{\sum_{i \in \mathcal{I}} a_i}
$$

**Description / intuition**

Locates where two-sided trade is concentrated along the price ladder.

**Important notes**

- Comparing AbsorptionCOM to close reveals whether price moved away from defense.
- Often stable across multiple bars.

---

### High-Volume but Low-Delta Score (Absorption Proxy)

**Formula**

$$
\text{HVLD}
\;=\;
\frac{\sum_{i \in \mathcal{I}} v_i \, \mathbf{1}(|\delta_i| < \varepsilon_\delta)}
{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Measures how much volume occurred without producing meaningful directional pressure.

**Important notes**

- $\varepsilon_\delta$ should scale with typical per-level delta.
- Strong proxy for hidden absorption.

---

### Volume–Delta Mismatch Score

**Formula**

$$
\text{VolDeltaMismatch}
\;=\;
\frac{\sum_{i \in \mathcal{I}} \left(v_i - |\delta_i|\right)}
{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Measures how inefficient volume was at generating directional pressure.

**Important notes**

- High values indicate heavy two-sided trade.
- Closely related to absorption ratio but smoother.

---

### Absorption Near Close

**Formula**

Let $\mathcal{I}_k = \{ i : |i - i_c| \le k \}$:

$$
\text{AbsorptionNearClose}
\;=\;
\sum_{i \in \mathcal{I}_k} a_i
$$

**Description / intuition**

Measures defensive activity near the most recent traded price.

**Important notes**

- High values near close often signal short-term resistance.
- $k$ should be small and resolution-aware.

---

### Absorption at Extremes

**Formula**

Let $\mathcal{I}_{ext}$ denote top and bottom $k$ levels:

$$
\text{AbsorptionAtExtremes}
\;=\;
\sum_{i \in \mathcal{I}_{ext}} a_i
$$

**Description / intuition**

Measures whether highs or lows were actively defended.

**Important notes**

- Often precedes reversals when combined with rejection closes.
- Directionally agnostic without context.

---

### Stop Zone Proximity

**Formula**

Let $\mathcal{I}_{highA} = \{ i : a_i > \tau_a \}$:

$$
\text{StopZoneDist}
\;=\;
\min_{i \in \mathcal{I}_{highA}} |i - i_c|
$$

**Description / intuition**

Measures how close the nearest high-absorption level is to the close.

**Important notes**

- $\tau_a$ should be percentile-based, not absolute.
- Close proximity suggests immediate defense.

---

### Stop Zone Strength

**Formula**

$$
\text{StopZoneStrength}
\;=\;
\max_{i \in \mathcal{I}_{highA}} a_i
$$

**Description / intuition**

Measures the strength of the nearest defensive liquidity shelf.

**Important notes**

- Stronger shelves often persist across bars.
- Best used jointly with stop-zone distance.

---

### Absorption Asymmetry (Above vs Below Close)

**Formula**

$$
\text{AbsAbove}
\;=\;
\sum_{i > i_c} a_i,
\quad
\text{AbsBelow}
\;=\;
\sum_{i < i_c} a_i
$$

**Description / intuition**

Measures whether defense is stronger above or below the current price.

**Important notes**

- Absorption above close implies resistance.
- Absorption below close implies support.


## D) Persistence, Structure, and Stacking  
*(Shape without naming patterns)*

### Delta Sign Flip Count Across Levels

**Formula**

Let $\text{sgn}(x)$ denote the sign function. Then:

$$
\text{FlipCount}
\;=\;
\sum_{i=1}^{L-1}
\mathbf{1}\!\left(
\text{sgn}(\delta_i) \neq \text{sgn}(\delta_{i+1})
\right)
$$

**Description / intuition**

Counts how often directional pressure switches sign as price moves across levels.

**Important notes**

- High values indicate fragmented or conflicted order flow.
- Low values indicate coherent directional pressure.

---

### Longest Contiguous Run of $\delta > 0$ (Ask-Dominant Stacking)

**Formula**

$$
\text{MaxAskRun}
\;=\;
\max_{\text{contiguous } S \subset \mathcal{I}}
|S|
\quad \text{s.t.} \quad \delta_i > 0 \; \forall i \in S
$$

**Description / intuition**

Measures the maximum vertical extent of sustained aggressive buying.

**Important notes**

- Indicates vertical stacking of buy pressure.
- Often precedes continuation if not absorbed.

---

### Longest Contiguous Run of $\delta < 0$ (Bid-Dominant Stacking)

**Formula**

$$
\text{MaxBidRun}
\;=\;
\max_{\text{contiguous } S \subset \mathcal{I}}
|S|
\quad \text{s.t.} \quad \delta_i < 0 \; \forall i \in S
$$

**Description / intuition**

Measures sustained aggressive selling across adjacent price levels.

**Important notes**

- Symmetric to ask-dominant stacking.
- More informative than total delta alone.

---

### Mean Run Length of Same-Sign Delta

**Formula**

Let $\{R_j\}$ be the set of all same-sign contiguous runs:

$$
\text{MeanRunLength}
\;=\;
\frac{1}{|R|}
\sum_{R_j \in R} |R_j|
$$

**Description / intuition**

Measures typical persistence of directional pressure across levels.

**Important notes**

- Penalizes frequent alternation.
- Often more stable than max-run metrics.

---

### Run Concentration

**Formula**

$$
\text{RunConcentration}
\;=\;
\frac{\max(|R_j|)}{L}
$$

**Description / intuition**

Measures how dominant the strongest run is relative to bar height.

**Important notes**

- Values near 1 indicate near-monolithic pressure.
- Useful normalization across different footprint heights.

---

### Alternation Score

**Formula**

$$
\text{AlternationScore}
\;=\;
\frac{\text{FlipCount}}{L - 1}
$$

**Description / intuition**

Normalized measure of how frequently order-flow pressure alternates.

**Important notes**

- Values near 1 indicate heavy churn.
- Values near 0 indicate directional coherence.

---

### Slope of Delta vs Level (Pressure Tilt)

**Formula**

Fit a linear model:

$$
\delta_i = \alpha + \beta p_i + \varepsilon_i
$$

Then:

$$
\text{DeltaSlope} = \beta
$$

**Description / intuition**

Measures whether pressure systematically increases or decreases with price.

**Important notes**

- Positive slope implies stronger buying higher in the ladder.
- Interpretable as directional *tilt* rather than magnitude.

---

### Curvature of Delta Profile (2nd-Order Shape)

**Formula**

Fit a quadratic model:

$$
\delta_i = a + b p_i + c p_i^2 + \varepsilon_i
$$

Then:

$$
\text{DeltaCurvature} = c
$$

**Description / intuition**

Measures whether pressure forms a bowl or peak across levels.

**Important notes**

- Positive curvature suggests pressure concentrated away from mid.
- Sensitive to noise; use cautiously.

---

### Max Delta Gradient Between Adjacent Levels (“Delta Cliff”)

**Formula**

$$
\text{MaxDeltaCliff}
\;=\;
\max_{i=1,\dots,L-1}
|\delta_{i+1} - \delta_i|
$$

**Description / intuition**

Measures the sharpest change in pressure between adjacent prices.

**Important notes**

- Identifies sudden liquidity transitions.
- Often corresponds to stop runs or exhaustion zones.

---

### Max Volume Gradient Between Adjacent Levels (“Volume Cliff”)

**Formula**

$$
\text{MaxVolumeCliff}
\;=\;
\max_{i=1,\dots,L-1}
|v_{i+1} - v_i|
$$

**Description / intuition**

Measures abrupt changes in traded volume across levels.

**Important notes**

- Indicates liquidity gaps or sudden walls.
- Often structurally persistent.

---

### Local Smoothness of Delta Profile

**Formula**

$$
\text{DeltaRoughness}
\;=\;
\frac{1}{L-1}
\sum_{i=1}^{L-1}
(\delta_{i+1} - \delta_i)^2
$$

**Description / intuition**

Measures how jagged or smooth the delta profile is.

**Important notes**

- High values indicate unstable or noisy pressure.
- Low values indicate coherent flow.

---

### Local Smoothness of Volume Profile

**Formula**

$$
\text{VolumeRoughness}
\;=\;
\frac{1}{L-1}
\sum_{i=1}^{L-1}
(v_{i+1} - v_i)^2
$$

**Description / intuition**

Measures continuity of liquidity across the ladder.

**Important notes**

- Smooth profiles indicate well-formed value areas.
- Jagged profiles often precede fast price movement.


## E) Aggressiveness & Execution Style (Tick Counts)

### Total Tick Count

**Formula**

$$
\text{TotalTicks}
\;=\;
\sum_{i \in \mathcal{I}} t_i
$$

where $t_i$ is the total tick count at level $i$.

**Description / intuition**

Measures how many individual executions occurred during the bar.

**Important notes**

- Captures execution *intensity*, not traded size.
- Complements volume-based features.

---

### Uptick Share

**Formula**

$$
\text{UptickShare}
\;=\;
\frac{\sum_{i \in \mathcal{I}} t_i^{up}}{\sum_{i \in \mathcal{I}} t_i}
$$

**Description / intuition**

Measures the fraction of executions occurring at rising prices.

**Important notes**

- Proxy for buy-side execution aggressiveness.
- Sensitive to tick rule definitions.

---

### Downtick Share

**Formula**

$$
\text{DowntickShare}
\;=\;
\frac{\sum_{i \in \mathcal{I}} t_i^{down}}{\sum_{i \in \mathcal{I}} t_i}
$$

**Description / intuition**

Measures the fraction of executions occurring at falling prices.

**Important notes**

- Symmetric to uptick share.
- Often anticorrelated with price momentum.

---

### Uptick–Downtick Imbalance

**Formula**

$$
\text{TickImbalance}
\;=\;
\frac{\sum_{i \in \mathcal{I}} (t_i^{up} - t_i^{down})}{\sum_{i \in \mathcal{I}} t_i}
$$

**Description / intuition**

Measures net execution aggressiveness in tick space.

**Important notes**

- Normalized to lie in $[-1, 1]$.
- Complements volume-based delta.

---

### Aggression Concentration

**Formula**

$$
\text{AggressionConcentration}
\;=\;
\frac{\max_{i \in \mathcal{I}} t_i}{\sum_{i \in \mathcal{I}} t_i}
$$

**Description / intuition**

Measures whether executions cluster at a single price level.

**Important notes**

- High values often indicate localized urgency.
- Can highlight stop runs or liquidity gaps.

---

### Aggression Center of Mass

**Formula**

$$
\text{AggressionCOM}
\;=\;
\frac{\sum_{i \in \mathcal{I}} p_i \, t_i}{\sum_{i \in \mathcal{I}} t_i}
$$

**Description / intuition**

Locates where executions were most frequent along the price ladder.

**Important notes**

- Execution-based analog of VolumeCOM.
- Useful for comparing trade placement vs liquidity.

---

### Aggression Slope vs Level

**Formula**

Fit a linear model:

$$
t_i = \alpha + \beta p_i + \varepsilon_i
$$

Then:

$$
\text{AggressionSlope} = \beta
$$

**Description / intuition**

Measures whether executions become more aggressive at higher or lower prices.

**Important notes**

- Positive slope implies urgency near highs.
- Negative slope implies urgency near lows.

---

### Uptick Dominance Above vs Below Close

**Formula**

$$
\text{UpticksAbove}
\;=\;
\sum_{i > i_c} t_i^{up},
\quad
\text{UpticksBelow}
\;=\;
\sum_{i < i_c} t_i^{up}
$$

**Description / intuition**

Measures where buy-side executions are concentrated relative to the close.

**Important notes**

- Upticks above close often indicate breakout attempts.
- Upticks below close may indicate absorption.

---

### Downtick Dominance Above vs Below Close

**Formula**

$$
\text{DownticksAbove}
\;=\;
\sum_{i > i_c} t_i^{down},
\quad
\text{DownticksBelow}
\;=\;
\sum_{i < i_c} t_i^{down}
$$

**Description / intuition**

Measures where sell-side executions are concentrated.

**Important notes**

- Downticks below close often reinforce downside pressure.
- Context-dependent interpretation.

---

### Aggression vs Volume Ratio

**Formula**

$$
\text{TicksPerVolume}
\;=\;
\frac{\sum_{i \in \mathcal{I}} t_i}{\sum_{i \in \mathcal{I}} v_i}
$$

**Description / intuition**

Measures execution frequency per unit of traded volume.

**Important notes**

- High values indicate many small, urgent trades.
- Low values indicate block-style execution.

---

### Pressure per Execution

**Formula**

$$
\text{DeltaPerTick}
\;=\;
\frac{\sum_{i \in \mathcal{I}} |\delta_i|}{\sum_{i \in \mathcal{I}} t_i}
$$

**Description / intuition**

Measures how much directional pressure each execution produces on average.

**Important notes**

- Low values indicate heavy absorption.
- High values indicate efficient pressure transfer.

---

### Efficiency per Execution

**Formula**

Let $\Delta p_{\text{bar}} = \text{close} - \text{open}$:

$$
\text{PriceMovePerTick}
\;=\;
\frac{|\Delta p_{\text{bar}}|}{\sum_{i \in \mathcal{I}} t_i}
$$

**Description / intuition**

Measures how efficiently executions translate into price movement.

**Important notes**

- Requires OHLC context.
- Strong indicator of regime (trend vs chop).


## F) Bar-Context Coupling (Footprint ↔ OHLC Meaning)

### Footprint–Bar Agreement

**Formula**

Let $\Delta p_{\text{bar}} = \text{close} - \text{open}$:

$$
\text{FootprintBarAgreement}
\;=\;
\text{sgn}\!\left(\sum_{i \in \mathcal{I}} \delta_i\right)
\cdot
\text{sgn}(\Delta p_{\text{bar}})
$$

**Description / intuition**

Measures whether directional order-flow pressure aligns with the realized bar direction.

**Important notes**

- Values in $\{-1, 0, +1\}$.
- Agreement often supports continuation; disagreement flags absorption or late pressure.

---

### Contrarian Footprint

**Formula**

$$
\text{ContrarianFootprint}
\;=\;
\mathbf{1}\!\left(
\text{sgn}\!\left(\sum_{i \in \mathcal{I}} \delta_i\right)
\neq
\text{sgn}(\Delta p_{\text{bar}})
\right)
$$

**Description / intuition**

Flags bars where net pressure and price movement diverge.

**Important notes**

- Common near exhaustion or strong liquidity defense.
- Best interpreted with absorption metrics.

---

### Extreme Pressure at High

**Formula**

Let $\mathcal{I}_{top}$ denote the top $k$ price levels:

$$
\text{ExtremePressureHigh}
\;=\;
\frac{\sum_{i \in \mathcal{I}_{top}} \delta_i}
{\sum_{i \in \mathcal{I}_{top}} v_i}
$$

**Description / intuition**

Measures directional pressure applied near the bar high.

**Important notes**

- Strong positive values indicate breakout attempts.
- Negative values near highs often indicate rejection.

---

### Extreme Pressure at Low

**Formula**

Let $\mathcal{I}_{bot}$ denote the bottom $k$ price levels:

$$
\text{ExtremePressureLow}
\;=\;
\frac{\sum_{i \in \mathcal{I}_{bot}} \delta_i}
{\sum_{i \in \mathcal{I}_{bot}} v_i}
$$

**Description / intuition**

Measures directional pressure applied near the bar low.

**Important notes**

- Symmetric to high-side extreme pressure.
- Often used for reversal detection.

---

### Rejection Signature

**Formula**

$$
\text{Rejection}
\;=\;
\mathbf{1}\!\left(
|\text{ExtremePressure}| > \tau
\;\land\;
|\text{close} - p_{\text{extreme}}| > \varepsilon_p
\right)
$$

**Description / intuition**

Flags cases where strong pressure at extremes fails to hold into the close.

**Important notes**

- $\tau$ should be percentile-based.
- Core footprint-based rejection pattern without naming shapes.

---

### Acceptance Signature

**Formula**

$$
\text{Acceptance}
\;=\;
\mathbf{1}\!\left(
|\text{ExtremePressure}| > \tau
\;\land\;
|\text{close} - p_{\text{extreme}}| \le \varepsilon_p
\right)
$$

**Description / intuition**

Flags cases where pressure at extremes is accepted by price.

**Important notes**

- Often precedes continuation.
- Complementary to rejection signature.

---

### Close Location vs Delta Center of Mass

**Formula**

$$
\text{CloseVsDeltaCOM}
\;=\;
\text{close} - \text{DeltaCOM}
$$

**Description / intuition**

Measures whether price closed above or below the center of directional pressure.

**Important notes**

- Closing away from pressure suggests rejection.
- Closing into pressure suggests acceptance.

---

### Close Location vs Volume Wall

**Formula**

Let $p_{wall}$ be the price of the liquidity wall:

$$
\text{CloseVsWall}
\;=\;
\text{close} - p_{wall}
$$

**Description / intuition**

Measures how price relates to the dominant liquidity node.

**Important notes**

- Closing near the wall suggests balance.
- Closing far from the wall suggests traversal or rejection.

---

### Pressure Near Close vs Far from Close

**Formula**

Let $\mathcal{I}_k = \{ i : |i - i_c| \le k \}$:

$$
\text{PressureNear}
\;=\;
\sum_{i \in \mathcal{I}_k} |\delta_i|,
\quad
\text{PressureFar}
\;=\;
\sum_{i \notin \mathcal{I}_k} |\delta_i|
$$

**Description / intuition**

Compares local pressure near the closing price to distant pressure.

**Important notes**

- Near-close pressure is more immediately actionable.
- Far pressure often reflects failed attempts.

---

### Volume Near Close vs Far from Close

**Formula**

$$
\text{VolumeNear}
\;=\;
\sum_{i \in \mathcal{I}_k} v_i,
\quad
\text{VolumeFar}
\;=\;
\sum_{i \notin \mathcal{I}_k} v_i
$$

**Description / intuition**

Measures where liquidity is concentrated relative to the close.

**Important notes**

- Near-close volume indicates acceptance.
- Far volume often reflects rejection zones.

---

### Imbalance Near Close vs Near Extremes

**Formula**

$$
\text{ImbalanceNearClose}
\;=\;
\frac{\sum_{i \in \mathcal{I}_k} \delta_i}{\sum_{i \in \mathcal{I}_k} v_i},
\quad
\text{ImbalanceAtExtremes}
\;=\;
\frac{\sum_{i \in \mathcal{I}_{ext}} \delta_i}{\sum_{i \in \mathcal{I}_{ext}} v_i}
$$

**Description / intuition**

Compares directional pressure near the closing price to pressure at the extremes.

**Important notes**

- Near-close dominance often governs next-bar behavior.
- Extreme dominance without follow-through suggests rejection.


## G) Distributional / Information-Style Summaries  
*(Robust “meta” features)*

### Entropy of Volume Across Levels

**Formula**

Define volume shares:

$$
s_i^{(v)} = \frac{v_i}{\sum_{j \in \mathcal{I}} v_j}
$$

Then Shannon entropy:

$$\text{VolumeEntropy} = -\sum_{i \in \mathcal{I}} s_i^{(v)} \log\!\left(s_i^{(v)}\right)$$

**Description / intuition**

Measures how evenly volume is distributed across price levels.

**Important notes**

- Low entropy → concentrated liquidity (walls, nodes).
- High entropy → diffuse, uniform activity.
- Often normalized by $\log L$ for comparability.

---

### Entropy of Absolute Delta Across Levels

**Formula**

Define absolute-delta shares:

$$s_i^{(|\delta|)} = \frac{|\delta_i|}{\sum_{j \in \mathcal{I}} |\delta_j|}$$

Then:

$$\text{AbsDeltaEntropy} = -\sum_{i \in \mathcal{I}} s_i^{(|\delta|)} \log\!\left(s_i^{(|\delta|)}\right)$$

**Description / intuition**

Measures how dispersed aggressive pressure is across the ladder.

**Important notes**

- Low entropy indicates localized pressure.
- High entropy indicates broad participation.

---

### Entropy of Delta Signs Across Levels

**Formula**

Let:

$$p_{+} = \frac{1}{L} \sum_{i \in \mathcal{I}} \mathbf{1}(\delta_i > 0), \qquad p_{-} = \frac{1}{L} \sum_{i \in \mathcal{I}} \mathbf{1}(\delta_i < 0)$$

Then:

$$\text{DeltaSignEntropy} = -\left(p_{+}\log(p_{+}) + p_{-}\log(p_{-})\right)$$

**Description / intuition**

Measures uncertainty in directional pressure across levels.

**Important notes**

- Low values imply dominance by one side.
- High values imply mixed or noisy pressure.

---

### Gini Coefficient of Per-Level Volume

**Formula**

Let $\{v_{(i)}\}$ be volumes sorted in ascending order:

$$\text{VolumeGini} = \frac{\sum_{i=1}^{L} (2i - L - 1)\, v_{(i)}}{L \sum_{i=1}^{L} v_i}$$

**Description / intuition**

Measures inequality of liquidity distribution across levels.

**Important notes**

- Values near 0 indicate uniform distribution.
- Values near 1 indicate extreme concentration.

---

### Gini Coefficient of Absolute Delta

**Formula**

Let $\{|\delta|_{(i)}\}$ be sorted absolute deltas:

$$\text{AbsDeltaGini} = \frac{\sum_{i=1}^{L} (2i - L - 1)\, |\delta|_{(i)}}{L \sum_{i=1}^{L} |\delta_i|}$$

**Description / intuition**

Measures inequality of aggressive pressure across price levels.

**Important notes**

- High values indicate localized aggression.
- Often complementary to entropy.

---

### Herfindahl Index of Volume Shares

**Formula**

$$\text{VolumeHHI} = \sum_{i \in \mathcal{I}} \left(s_i^{(v)}\right)^2$$

**Description / intuition**

Measures market concentration of traded volume.

**Important notes**

- High values indicate dominance by few levels.
- Less sensitive to tails than entropy.

---

### Herfindahl Index of Absolute Delta Shares

**Formula**

$$\text{AbsDeltaHHI} = \sum_{i \in \mathcal{I}} \left(s_i^{(|\delta|)}\right)^2$$

**Description / intuition**

Measures concentration of aggressive pressure.

**Important notes**

- Strong signal of focused attack or defense.
- Stable under rescaling.

---

### Quantile Span of Volume Profile (10–90%)

**Formula**

Let $F_v(p)$ be the cumulative volume distribution over price, and define $p_{10}, p_{90}$ such that:

$$F_v(p_{10}) = 0.10, \qquad F_v(p_{90}) = 0.90$$

Then:

$$\text{VolumeQSpan}_{10\text{–}90} = p_{90} - p_{10}$$

**Description / intuition**

Measures the effective price width containing most traded volume.

**Important notes**

- Narrow spans indicate focused value areas.
- Wide spans indicate exploratory or trending behavior.

---

### Quantile Span of Absolute Delta Profile

**Formula**

Define cumulative absolute-delta distribution $F_{|\delta|}(p)$:

$$\text{AbsDeltaQSpan}_{10\text{–}90} = p_{90}^{(|\delta|)} - p_{10}^{(|\delta|)}$$

**Description / intuition**

Measures where aggressive pressure is distributed spatially.

**Important notes**

- Narrow spans indicate localized attacks.
- Wide spans indicate broad engagement.

---

### Interquartile Width of Activity (25–75%)

**Formula**

$$\text{IQRWidth} = p_{75} - p_{25}$$

where $p_q$ are volume-weighted quantiles.

**Description / intuition**

Robust measure of the central activity band.

**Important notes**

- Less sensitive to extremes than 10–90 span.
- Often more stable across regimes.

---

### Node Count Above Percentile Threshold

**Formula**

Let $q_{90}$ be the 90th percentile of $\{v_i\}$:

$$\text{NodeCount}_{p90} = \sum_{i \in \mathcal{I}} \mathbf{1}(v_i \ge q_{90})$$

**Description / intuition**

Counts how many price levels qualify as major liquidity nodes.

**Important notes**

- Distinguishes single-wall vs multi-node structures.
- Percentile-based threshold is preferred to absolutes.


## H) Similarity / Change vs Previous Bar  
*(Flow regime shift)*

Let quantities with superscript $(t)$ denote the current bar and $(t-1)$ the previous bar.

---

### L1 Distance Between Volume Profiles

**Formula**

$$\text{VolumeL1} = \sum_{i \in \mathcal{I}} \left| v_i^{(t)} - v_i^{(t-1)} \right|$$

**Description / intuition**

Measures absolute change in the volume distribution across price levels.

**Important notes**

- Sensitive to total activity changes.
- Often normalized by total volume for regime comparability.

---

### L2 Distance Between Volume Profiles

**Formula**

$$\text{VolumeL2} = \sqrt{\sum_{i \in \mathcal{I}} \left( v_i^{(t)} - v_i^{(t-1)} \right)^2}$$

**Description / intuition**

Emphasizes large localized changes in liquidity.

**Important notes**

- More sensitive to spikes than L1.
- Useful for detecting sudden structural shifts.

---

### Cosine Similarity of Volume Profiles

**Formula**

$$\text{VolumeCosSim} = \frac{\sum_{i \in \mathcal{I}} v_i^{(t)} v_i^{(t-1)}}{\sqrt{\sum_{i \in \mathcal{I}} \left(v_i^{(t)}\right)^2} \; \sqrt{\sum_{i \in \mathcal{I}} \left(v_i^{(t-1)}\right)^2}}$$

**Description / intuition**

Measures similarity of *shape* regardless of scale.

**Important notes**

- Values near 1 indicate stable structure.
- Scale-invariant; complements L1/L2.

---

### Cosine Similarity of Delta Profiles

**Formula**

$$\text{DeltaCosSim} = \frac{\sum_{i \in \mathcal{I}} \delta_i^{(t)} \delta_i^{(t-1)}}{\sqrt{\sum_{i \in \mathcal{I}} \left(\delta_i^{(t)}\right)^2} \; \sqrt{\sum_{i \in \mathcal{I}} \left(\delta_i^{(t-1)}\right)^2}}$$

**Description / intuition**

Measures stability of directional pressure distribution.

**Important notes**

- Sensitive to sign flips.
- Useful for detecting regime persistence vs reversal.

---

### Change in Total Delta

**Formula**

$$\Delta\text{TotalDelta} = \sum_{i \in \mathcal{I}} \delta_i^{(t)} - \sum_{i \in \mathcal{I}} \delta_i^{(t-1)}$$

**Description / intuition**

Measures acceleration or deceleration of net pressure.

**Important notes**

- Raw differences are regime-dependent.
- Often paired with normalization.

---

### Change in Delta Concentration

**Formula**

$$\Delta\text{DeltaConcentration} = \text{DeltaConcentration}^{(t)} - \text{DeltaConcentration}^{(t-1)}$$

**Description / intuition**

Measures whether pressure is becoming more localized or more diffuse.

**Important notes**

- Rising concentration often precedes breakouts or defenses.
- Declining concentration suggests dispersion.

---

### Change in Wall Location

**Formula**

Let $i_\star^{(t)}$ denote the liquidity wall index at time $t$:

$$\Delta\text{WallLocation} = i_\star^{(t)} - i_\star^{(t-1)}$$

**Description / intuition**

Measures how dominant liquidity shifts along the price ladder.

**Important notes**

- Large jumps imply repricing or regime change.
- Small changes indicate structural stability.

---

### Change in Wall Strength

**Formula**

$$\Delta\text{WallStrength} = \max_i v_i^{(t)} - \max_i v_i^{(t-1)}$$

**Description / intuition**

Measures strengthening or weakening of dominant liquidity.

**Important notes**

- Strengthening walls often slow price.
- Weakening walls allow traversal.

---

### Change in Absorption Ratio

**Formula**

$$\Delta\text{AbsorptionRatio} = \text{AbsorptionRatio}^{(t)} - \text{AbsorptionRatio}^{(t-1)}$$

**Description / intuition**

Measures whether two-sided trade is increasing or dissipating.

**Important notes**

- Rising absorption often precedes consolidation.
- Falling absorption often precedes directional moves.

---

### Profile Churn Score

**Formula**

$$\text{ProfileChurn} = \frac{\sum_{i \in \mathcal{I}} \left| v_i^{(t)} - v_i^{(t-1)} \right|}{\sum_{i \in \mathcal{I}} v_i^{(t)}}$$

**Description / intuition**

Measures how fast the footprint *shape* is changing relative to current activity.

**Important notes**

- High values indicate unstable or transitioning regimes.
- Low values indicate structural memory.


## I) Local-Window Indicators Around Close  
*(EWMA per-level state)*

All indicators below are computed by querying a **persistent EWMA per-level map**
(volume, bid/ask, delta, ticks, absorption) in a neighborhood **±k levels around the close**.

Let $i_c$ denote the close-level index, and define the local window:

$$\mathcal{I}_k = \{\, i \in \mathcal{I} \;:\; |i - i_c| \le k \,\}$$

EWMA quantities are denoted with a tilde, e.g. $\tilde{v}_i$, $\tilde{\delta}_i$.

---

### A) Local Activity & Pressure (Baseline)

### Local Total EWMA Volume (±k)

**Formula**

$$\text{LocalVolume} = \sum_{i \in \mathcal{I}_k} \tilde{v}_i$$

**Description / intuition**

Measures the amount of persistent liquidity currently surrounding the closing price.

**Important notes**

- Acts as a local liquidity context for short-horizon price moves.
- More stable than single-bar volume.

---

### Local EWMA Bid Volume (±k)

**Formula**

$$\text{LocalBidVolume} = \sum_{i \in \mathcal{I}_k} \tilde{v}_i^{bid}$$

**Description / intuition**

Measures persistent sell-side liquidity near the close.

**Important notes**

- High values below close often indicate support.
- Interpretation is relative to ask-side volume.

---

### Local EWMA Ask Volume (±k)

**Formula**

$$\text{LocalAskVolume} = \sum_{i \in \mathcal{I}_k} \tilde{v}_i^{ask}$$

**Description / intuition**

Measures persistent buy-side liquidity near the close.

**Important notes**

- High values above close often indicate resistance.
- Best used in ratio form vs bid volume.

---

### Local Total EWMA Delta (±k)

**Formula**

$$\text{LocalDelta} = \sum_{i \in \mathcal{I}_k} \tilde{\delta}_i$$

**Description / intuition**

Measures persistent directional pressure near the most recent traded price.

**Important notes**

- More actionable than bar-level delta.
- Indicates short-term directional bias.

---

### Local Total EWMA Absolute Delta (±k)

**Formula**

$$\text{LocalAbsDelta} = \sum_{i \in \mathcal{I}_k} |\tilde{\delta}_i|$$

**Description / intuition**

Measures persistent aggressive activity regardless of direction near the close.

**Important notes**

- High values indicate sustained conflict.
- Useful as a normalization baseline.

---

### Local EWMA Tick Count (±k)

**Formula**

$$\text{LocalTicks} = \sum_{i \in \mathcal{I}_k} \tilde{t}_i$$

**Description / intuition**

Measures how frequently executions occur near the close over time.

**Important notes**

- Complements volume-based liquidity measures.
- High values indicate execution intensity.

---

### Local EWMA Uptick Count (±k)

**Formula**

$$\text{LocalUpticks} = \sum_{i \in \mathcal{I}_k} \tilde{t}_i^{up}$$

**Description / intuition**

Measures persistent buy-side execution activity near the close.

**Important notes**

- High values indicate ongoing buy aggression.
- Sensitive to tick classification rules.

---

### Local EWMA Downtick Count (±k)

**Formula**

$$\text{LocalDownticks} = \sum_{i \in \mathcal{I}_k} \tilde{t}_i^{down}$$

**Description / intuition**

Measures persistent sell-side execution activity near the close.

**Important notes**

- High values indicate ongoing sell pressure.
- Best interpreted relative to upticks.


### B) Support vs Resistance Asymmetry (Directional)

All quantities are computed from the EWMA per-level state.
Let $\mathcal{I}_k^{+} = \{ i : 1 \le i - i_c \le k \}$ denote levels **above** the close,
and $\mathcal{I}_k^{-} = \{ i : 1 \le i_c - i \le k \}$ denote levels **below** the close.

---

### EWMA Ask Volume Above Close (Resistance Mass)

**Formula**

$$\text{ResistMass} = \sum_{i \in \mathcal{I}_k^{+}} \tilde{v}_i^{ask}$$

**Description / intuition**

Measures persistent sell-side liquidity opposing upward price movement.

**Important notes**

- Large values indicate strong overhead resistance.
- Interpreted relative to support mass below.

---

### EWMA Bid Volume Below Close (Support Mass)

**Formula**

$$\text{SupportMass} = \sum_{i \in \mathcal{I}_k^{-}} \tilde{v}_i^{bid}$$

**Description / intuition**

Measures persistent buy-side liquidity supporting price from below.

**Important notes**

- Large values indicate strong downside support.
- Stability across bars is especially informative.

---

### Resistance / Support Mass Ratio

**Formula**

$$\text{ResistSupportRatio} = \frac{\text{ResistMass}}{\text{SupportMass} + \varepsilon}$$

**Description / intuition**

Compares overhead resistance to underlying support.

**Important notes**

- Values $>1$ indicate resistance-dominated structure.
- $\varepsilon$ prevents division instability.

---

### Resistance Minus Support Mass (Signed)

**Formula**

$$\text{ResistMinusSupport} = \text{ResistMass} - \text{SupportMass}$$

**Description / intuition**

Signed measure of directional liquidity imbalance around the close.

**Important notes**

- Positive values imply overhead pressure.
- Negative values imply underlying support.

---

### EWMA Delta Above Close

**Formula**

$$\text{DeltaAbove} = \sum_{i \in \mathcal{I}_k^{+}} \tilde{\delta}_i$$

**Description / intuition**

Measures persistent directional pressure applied above the close.

**Important notes**

- Negative values above close often indicate sell absorption.
- Positive values may indicate breakout attempts.

---

### EWMA Delta Below Close

**Formula**

$$\text{DeltaBelow} = \sum_{i \in \mathcal{I}_k^{-}} \tilde{\delta}_i$$

**Description / intuition**

Measures persistent directional pressure applied below the close.

**Important notes**

- Positive values below close often indicate buy absorption.
- Negative values reinforce downside continuation.

---

### Delta Asymmetry (Above − Below)

**Formula**

$$\text{DeltaAsymmetry} = \text{DeltaAbove} - \text{DeltaBelow}$$

**Description / intuition**

Measures directional dominance of pressure relative to the close.

**Important notes**

- Large magnitude implies imbalance in control.
- Sign indicates likely direction of resolution.

---

### Fraction of Buy-Dominant Levels Above Close

**Formula**

$$\text{BuyFracAbove} = \frac{1}{|\mathcal{I}_k^{+}|} \sum_{i \in \mathcal{I}_k^{+}} \mathbf{1}(\tilde{\delta}_i > 0)$$

**Description / intuition**

Measures how broadly buy pressure is distributed above the close.

**Important notes**

- Broad dominance matters more than isolated spikes.
- Sensitive to window size $k$.

---

### Fraction of Sell-Dominant Levels Below Close

**Formula**

$$\text{SellFracBelow} = \frac{1}{|\mathcal{I}_k^{-}|} \sum_{i \in \mathcal{I}_k^{-}} \mathbf{1}(\tilde{\delta}_i < 0)$$

**Description / intuition**

Measures how broadly sell pressure is distributed below the close.

**Important notes**

- Broad selling below close often precedes continuation.
- Complements delta asymmetry metrics.


### C) Liquidity Walls & Proximity

All quantities are derived from the EWMA per-level volume state.
Let $\tilde{v}_i$ denote EWMA total volume at level $i$.

Define the local-above and local-below index sets as in Section I.B.

---

### Nearest EWMA Liquidity Wall Distance Above Close

**Formula**

$$\text{WallDistAbove} = \min_{i \in \mathcal{I}_k^{+}} |i - i_c| \quad \text{s.t. } i = \arg\max_{j \in \mathcal{I}_k^{+}} \tilde{v}_j$$

**Description / intuition**

Measures how close the strongest overhead liquidity wall is to the closing price.

**Important notes**

- Small distances imply immediate resistance.
- Distance should be interpreted in level units, not ticks.

---

### Nearest EWMA Liquidity Wall Distance Below Close

**Formula**

$$\text{WallDistBelow} = \min_{i \in \mathcal{I}_k^{-}} |i - i_c| \quad \text{s.t. } i = \arg\max_{j \in \mathcal{I}_k^{-}} \tilde{v}_j$$

**Description / intuition**

Measures proximity of the strongest supporting liquidity below the close.

**Important notes**

- Small distances imply immediate support.
- Often more stable than single-bar wall metrics.

---

### Strength of Nearest Wall Above Close

**Formula**

$$\text{WallStrengthAbove} = \max_{i \in \mathcal{I}_k^{+}} \tilde{v}_i$$

**Description / intuition**

Measures the magnitude of the dominant overhead liquidity wall.

**Important notes**

- High values indicate strong resistance.
- Best interpreted relative to local mean volume.

---

### Strength of Nearest Wall Below Close

**Formula**

$$\text{WallStrengthBelow} = \max_{i \in \mathcal{I}_k^{-}} \tilde{v}_i$$

**Description / intuition**

Measures the magnitude of the dominant supporting liquidity wall.

**Important notes**

- High values indicate strong support.
- Persistence across bars is meaningful.

---

### Difference in Wall Strengths (Above − Below)

**Formula**

$$\text{WallStrengthDiff} = \text{WallStrengthAbove} - \text{WallStrengthBelow}$$

**Description / intuition**

Measures directional dominance of liquidity around the close.

**Important notes**

- Positive values imply stronger resistance than support.
- Negative values imply stronger support than resistance.

---

### Distance to Nearest Ask-Dominant Wall Above Close

**Formula**

Let $\mathcal{I}_k^{+,\;ask} = \{ i \in \mathcal{I}_k^{+} : \tilde{\delta}_i > 0 \}$:

$$\text{AskWallDistAbove} = \min_{i \in \mathcal{I}_k^{+,\;ask}} |i - i_c|$$

**Description / intuition**

Measures proximity of overhead liquidity dominated by buy-side executions.

**Important notes**

- Often associated with failed breakouts or absorption.
- Requires sufficient EWMA depth.

---

### Distance to Nearest Bid-Dominant Wall Below Close

**Formula**

Let $\mathcal{I}_k^{-,\;bid} = \{ i \in \mathcal{I}_k^{-} : \tilde{\delta}_i < 0 \}$:

$$\text{BidWallDistBelow} = \min_{i \in \mathcal{I}_k^{-,\;bid}} |i - i_c|$$

**Description / intuition**

Measures proximity of support dominated by sell-side executions.

**Important notes**

- Often signals defended downside levels.
- Complements absorption-based metrics.

---

### Wall Dominance Ratio

**Formula**

Let $\tilde{v}_{\text{mean}}^{(k)} = \frac{1}{|\mathcal{I}_k|} \sum_{i \in \mathcal{I}_k} \tilde{v}_i$:

$$\text{WallDominanceRatio} = \frac{\max_{i \in \mathcal{I}_k} \tilde{v}_i}{\tilde{v}_{\text{mean}}^{(k)}}$$

**Description / intuition**

Measures how dominant the strongest wall is relative to surrounding liquidity.

**Important notes**

- High values indicate discrete, influential liquidity shelves.
- Low values indicate diffuse liquidity structure.


### D) Absorption-Focused Local Structure

Let EWMA quantities be denoted with a tilde. Define EWMA absorption per level:

$$\tilde{a}_i = \min\!\left(\tilde{v}_i^{bid}, \tilde{v}_i^{ask}\right)$$

---

### Local EWMA Absorption (±k)

**Formula**

$$\text{LocalAbsorption} = \sum_{i \in \mathcal{I}_k} \tilde{a}_i$$

**Description / intuition**

Measures persistent two-sided trade near the close (defense / absorption intensity).

**Important notes**

- High values imply the local area is being actively “worked” by both sides.
- Often pairs well with local delta to distinguish absorption vs continuation.

---

### Absorption Above Close

**Formula**

$$\text{AbsAbove} = \sum_{i \in \mathcal{I}_k^{+}} \tilde{a}_i$$

**Description / intuition**

Measures overhead defense (two-sided trade) above the close.

**Important notes**

- Large values often behave like resistance mass (but “absorbing”, not just “present”).
- Useful with bar direction: up-bar into high AbsAbove can flag exhaustion.

---

### Absorption Below Close

**Formula**

$$\text{AbsBelow} = \sum_{i \in \mathcal{I}_k^{-}} \tilde{a}_i$$

**Description / intuition**

Measures supportive defense below the close.

**Important notes**

- High values below close often indicate a defended base.
- Combine with downside pressure to detect “selling into support”.

---

### Absorption Asymmetry (Above − Below)

**Formula**

$$\text{AbsAsymmetry} = \text{AbsAbove} - \text{AbsBelow}$$

**Description / intuition**

Signed measure of where defense is stronger around the close.

**Important notes**

- Positive: stronger absorption above (overhead defense).
- Negative: stronger absorption below (supporting defense).

---

### Distance to Nearest High-Absorption Level

**Formula**

Let $\mathcal{I}_k^{a} = \{ i \in \mathcal{I}_k : \tilde{a}_i > \tau_a \}$, then:

$$\text{AbsShelfDist} = \min_{i \in \mathcal{I}_k^{a}} |i - i_c|$$

**Description / intuition**

Proximity to the nearest strong absorption shelf (local defense line).

**Important notes**

- Use percentile-based $\tau_a$ (e.g., p90 of $\tilde{a}_i$ within window).
- If $\mathcal{I}_k^{a}$ is empty, return NaN or a sentinel.

---

### Strength of Nearest Absorption Shelf

**Formula**

$$\text{AbsShelfStrength} = \max_{i \in \mathcal{I}_k} \tilde{a}_i$$

**Description / intuition**

Strength of the strongest absorption zone in the local neighborhood.

**Important notes**

- Strong shelves often persist and matter more than diffuse absorption.
- Consider normalizing by local mean volume to compare across regimes.

---

### Absorption / |Delta| Ratio (±k)

**Formula**

$$\text{AbsToDeltaRatio} = \frac{\sum_{i \in \mathcal{I}_k} \tilde{a}_i}{\sum_{i \in \mathcal{I}_k} |\tilde{\delta}_i| + \varepsilon}$$

**Description / intuition**

Measures how much local directional pressure is being “soaked” by two-sided trade.

**Important notes**

- High values: pressure is getting absorbed (range / rejection tendency).
- Low values: pressure is cleaner (trend / continuation tendency).
- $\varepsilon$ prevents division blowups in quiet windows.

---

### Absorption Concentration

**Formula**

$$\text{AbsConcentration} = \frac{\max_{i \in \mathcal{I}_k} \tilde{a}_i}{\sum_{i \in \mathcal{I}_k} \tilde{a}_i}$$

**Description / intuition**

Whether absorption is localized at a single shelf vs spread out.

**Important notes**

- High concentration implies a discrete defendable level.
- Low concentration implies broad two-sided churn.

---

## E) Geometry Inside the Local Window

---

### Local EWMA Volume COM (Relative to Close)

**Formula**

$$\text{LocalVolCOMRel} = \frac{\sum_{i \in \mathcal{I}_k} (i - i_c)\tilde{v}_i}{\sum_{i \in \mathcal{I}_k} \tilde{v}_i}$$

**Description / intuition**

Where persistent liquidity mass sits relative to the close (support vs resistance tilt).

**Important notes**

- Positive: liquidity centered above (overhead mass).
- Negative: liquidity centered below (underlying mass).
- Very stable and interpretable.

---

### Local EWMA Delta COM (Relative to Close)

**Formula**

$$\text{LocalDeltaCOMRel} = \frac{\sum_{i \in \mathcal{I}_k} (i - i_c)\tilde{\delta}_i}{\sum_{i \in \mathcal{I}_k} \tilde{\delta}_i}$$

**Description / intuition**

Where directional pressure is centered relative to the close.

**Important notes**

- Undefined when local delta sum is near zero; guard or return NaN.
- Helps distinguish “pressure above” vs “pressure below” the close.

---

### Distance Between Local Volume COM and Delta COM

**Formula**

$$\text{LocalCOMDistance} = \left|\text{LocalVolCOMRel} - \text{LocalDeltaCOMRel}\right|$$

**Description / intuition**

Mismatch between where liquidity sits and where pressure is applied.

**Important notes**

- Large values can indicate absorption/rejection mechanics.
- Often complements AbsToDeltaRatio.

---

### Local Slope of EWMA Volume vs Level

**Formula**

$$\text{LocalVolSlope} = \beta \;\;\text{from OLS fit } \tilde{v}_i = \alpha + \beta i \text{ over } i \in \mathcal{I}_k$$

**Description / intuition**

Whether liquidity increases toward higher prices or lower prices.

**Important notes**

- Positive slope means more liquidity higher (potential resistance stacking).
- Sensitive to window size $k$; keep $k$ small/moderate.

---

### Local Slope of EWMA Delta vs Level

**Formula**

$$\text{LocalDeltaSlope} = \beta \;\;\text{from OLS fit } \tilde{\delta}_i = \alpha + \beta i \text{ over } i \in \mathcal{I}_k$$

**Description / intuition**

Whether pressure tilts upward or downward locally.

**Important notes**

- Positive: more buy pressure at higher levels (breakout attempts).
- Negative: more sell pressure at lower levels (breakdown attempts).

---

### Local Curvature of EWMA Volume Profile

**Formula**

$$\text{LocalVolCurvature} = c \;\;\text{from OLS fit } \tilde{v}_i = a + b i + c i^2 \text{ over } i \in \mathcal{I}_k$$

**Description / intuition**

Captures “bowl/peak” shape of local liquidity (mid-heavy vs edge-heavy).

**Important notes**

- Use cautiously; can be noisy in sparse windows.
- Often redundant with concentration + COM.

---

### Local Curvature of EWMA Delta Profile

**Formula**

$$\text{LocalDeltaCurvature} = c \;\;\text{from OLS fit } \tilde{\delta}_i = a + b i + c i^2 \text{ over } i \in \mathcal{I}_k$$

**Description / intuition**

Captures whether pressure concentrates toward edges vs center locally.

**Important notes**

- Mostly diagnostic; may be pruned by feature selection.
- Only meaningful with enough populated levels.

---

### Local Volume Dispersion (Variance)

**Formula**

$$\text{LocalVolVar} = \frac{1}{|\mathcal{I}_k|} \sum_{i \in \mathcal{I}_k} (\tilde{v}_i - \mu_{\tilde{v}})^2$$

**Description / intuition**

How uneven local liquidity is across levels.

**Important notes**

- High variance suggests walls/gaps; low variance suggests smooth book activity.
- Closely related to concentration but captures spread-out shapes.

---

### Local |Delta| Dispersion (Variance)

**Formula**

$$\text{LocalAbsDeltaVar} = \frac{1}{|\mathcal{I}_k|} \sum_{i \in \mathcal{I}_k} (|\tilde{\delta}_i| - \mu_{|\tilde{\delta}|})^2$$

**Description / intuition**

How uneven local aggressive activity is across levels.

**Important notes**

- High values indicate localized bursts of aggression.
- Often complements delta concentration.

---

## F) Concentration, Gaps, and Clearance

---

### Local Volume Concentration

**Formula**

$$\text{LocalVolConcentration} = \frac{\max_{i \in \mathcal{I}_k} \tilde{v}_i}{\sum_{i \in \mathcal{I}_k} \tilde{v}_i}$$

**Description / intuition**

How dominant the largest liquidity node is locally.

**Important notes**

- High values indicate a discrete wall near price.
- Good “structure” feature that’s typically stable.

---

### Local |Delta| Concentration

**Formula**

$$\text{LocalAbsDeltaConcentration} = \frac{\max_{i \in \mathcal{I}_k} |\tilde{\delta}_i|}{\sum_{i \in \mathcal{I}_k} |\tilde{\delta}_i|}$$

**Description / intuition**

Whether aggressive activity near price is focused at one level.

**Important notes**

- High values often indicate a single “battle level”.
- Pairs naturally with AbsConcentration.

---

### Number of Empty / Near-Empty Levels (±k)

**Formula**

$$\text{EmptyLevelCount} = \sum_{i \in \mathcal{I}_k} \mathbf{1}(\tilde{v}_i < \varepsilon_v)$$

**Description / intuition**

Measures micro-liquidity continuity around price (gappy vs continuous).

**Important notes**

- Use relative threshold $\varepsilon_v$ (e.g., p10 of local $\tilde{v}$).
- High values can precede fast traversal due to lack of liquidity.

---

### Largest Gap (Consecutive Low-Volume Levels)

**Formula**

$$\text{MaxGap} = \max(\text{consecutive run length of indices in } \mathcal{I}_k \text{ with } \tilde{v}_i < \varepsilon_v)$$

**Description / intuition**

Captures the size of the biggest “air pocket” near price.

**Important notes**

- More informative than EmptyLevelCount (structure matters).
- Sensitive to footprint resolution; keep $k$ scaled appropriately.

---

### Distance to First Non-Trivial Liquidity Above Close

**Formula**

$$\text{FirstLiquidityDistAbove} = \min_{i \in \mathcal{I}_k^{+}} |i - i_c| \;\;\text{s.t.}\;\; \tilde{v}_i > \varepsilon_v$$

**Description / intuition**

How quickly price would meet meaningful liquidity if it moves upward.

**Important notes**

- Small values imply nearby resistance.
- Large values imply “clear air” above.

---

### Distance to First Non-Trivial Liquidity Below Close

**Formula**

$$\text{FirstLiquidityDistBelow} = \min_{i \in \mathcal{I}_k^{-}} |i - i_c| \;\;\text{s.t.}\;\; \tilde{v}_i > \varepsilon_v$$

**Description / intuition**

How quickly price would meet meaningful liquidity if it moves downward.

**Important notes**

- Small values imply nearby support.
- Large values imply “clear air” below.

---

### Clearance Index Above Close

**Formula**

$$\text{ClearanceIndexAbove} = \frac{1}{\sum_{i \in \mathcal{I}_k^{+}} \tilde{v}_i + \varepsilon}$$

**Description / intuition**

Inverse-mass measure of overhead liquidity (higher = easier upward traversal).

**Important notes**

- Works well as a monotone “ease-of-move” proxy.
- Interpret jointly with pressure (local delta).

---

### Clearance Index Below Close

**Formula**

$$\text{ClearanceIndexBelow} = \frac{1}{\sum_{i \in \mathcal{I}_k^{-}} \tilde{v}_i + \varepsilon}$$

**Description / intuition**

Inverse-mass measure of downside liquidity (higher = easier downward traversal).

**Important notes**

- Symmetric to above-clearance.
- Helpful for risk asymmetry framing.

---

## G) Structural Stability & Memory (EWMA Dynamics)

---

### Local-Window State Churn (Volume Vector L1)

**Formula**

$$\text{LocalStateChurn} = \sum_{i \in \mathcal{I}_k} \left|\tilde{v}_i^{(t)} - \tilde{v}_i^{(t-1)}\right|$$

**Description / intuition**

Measures how much the local liquidity state changed since the previous bar.

**Important notes**

- High churn = unstable regime / moving liquidity.
- Low churn = persistent structure (support/resistance memory).

---

### Local-Window Volume Churn

**Formula**

$$\text{LocalVolChurn} = \sum_{i \in \mathcal{I}_k} \left|\tilde{v}_i^{(t)} - \tilde{v}_i^{(t-1)}\right|$$

**Description / intuition**

Same as LocalStateChurn here (explicitly “volume-only” churn).

**Important notes**

- If you later include more state channels, keep this as the volume-only component.

---

### Local-Window Delta Churn

**Formula**

$$\text{LocalDeltaChurn} = \sum_{i \in \mathcal{I}_k} \left|\tilde{\delta}_i^{(t)} - \tilde{\delta}_i^{(t-1)}\right|$$

**Description / intuition**

How much local directional pressure distribution changed.

**Important notes**

- High churn can precede reversals or regime transitions.
- Often more “signal-like” than volume churn.

---

### Persistence of Nearest Wall

**Formula**

Let $i_\star^{(t)} = \arg\max_{i \in \mathcal{I}_k} \tilde{v}_i^{(t)}$, then:

$$\text{WallPersistence} = \mathbf{1}\!\left(i_\star^{(t)} = i_\star^{(t-1)}\right)$$

**Description / intuition**

Whether the dominant local liquidity wall stayed at the same level.

**Important notes**

- Persistent walls often anchor short-horizon behavior.
- Non-persistence can indicate liquidity migration.

---

### Persistence of Dominant Side (Above vs Below)

**Formula**

Let $\text{ResistMass}^{(t)} = \sum_{i \in \mathcal{I}_k^{+}} \tilde{v}_i^{ask}$ and $\text{SupportMass}^{(t)} = \sum_{i \in \mathcal{I}_k^{-}} \tilde{v}_i^{bid}$, then:

$$\text{DominantSide}^{(t)} = \mathbf{1}\!\left(\text{ResistMass}^{(t)} > \text{SupportMass}^{(t)}\right)$$

and

$$\text{SidePersistence} = \mathbf{1}\!\left(\text{DominantSide}^{(t)} = \text{DominantSide}^{(t-1)}\right)$$

**Description / intuition**

Whether the local liquidity dominance (resistance vs support) stayed consistent.

**Important notes**

- Useful as a regime memory bit.
- Combine with churn: persistence + low churn is very “structured”.

---

### EWMA of Local Sign Stability

**Formula**

$$\text{LocalSignStability} = \frac{1}{|\mathcal{I}_k|} \sum_{i \in \mathcal{I}_k} \mathbf{1}\!\left(\text{sgn}(\tilde{\delta}_i^{(t)}) = \text{sgn}(\tilde{\delta}_i^{(t-1)})\right)$$

and track its EWMA over bars:

$$\text{SignStabilityEWMA} = \text{EWMA}\!\left(\text{LocalSignStability}\right)$$

**Description / intuition**

Measures whether local pressure direction is stable over time.

**Important notes**

- High stability often supports continuation.
- Low stability suggests chop / noisy regime.

---

### EWMA of Local Imbalance Magnitude

**Formula**

$$\text{LocalImbalanceMag} = \frac{\sum_{i \in \mathcal{I}_k} |\tilde{\delta}_i|}{\sum_{i \in \mathcal{I}_k} \tilde{v}_i + \varepsilon}$$

and:

$$\text{ImbalanceMagEWMA} = \text{EWMA}\!\left(\text{LocalImbalanceMag}\right)$$

**Description / intuition**

Persistent strength of local aggressive pressure relative to local liquidity.

**Important notes**

- Helps detect sustained “pressure regime” vs quiet regime.
- Naturally scale-robust due to normalization.

---

## H) Bar-Context Coupling (Local, Optional but Powerful)

---

### Agreement (Local Delta × Bar Direction)

**Formula**

$$\text{LocalAgreement} = \text{sgn}\!\left(\sum_{i \in \mathcal{I}_k} \tilde{\delta}_i\right)\cdot \text{sgn}(\text{close} - \text{open})$$

**Description / intuition**

Whether local persistent pressure aligns with realized bar direction.

**Important notes**

- Agreement supports continuation hypotheses.
- Disagreement often indicates absorption or late pressure.

---

### Local Resistance Above + Up-Bar (Continuation Risk)

**Formula**

$$\text{ResistUpFlag} = \mathbf{1}\!\left(\text{ResistMass} > q_{\text{hi}}(\text{ResistMass}) \;\land\; (\text{close} - \text{open}) > 0\right)$$

**Description / intuition**

Up-move into unusually strong resistance suggests limited follow-through.

**Important notes**

- Use quantile threshold $q_{\text{hi}}$ (e.g., rolling p80/p90).
- Works best paired with AbsAbove or ClearanceIndexAbove.

---

### Local Resistance Above + Down-Bar (Rejection Likelihood)

**Formula**

$$\text{ResistDownFlag} = \mathbf{1}\!\left(\text{ResistMass} > q_{\text{hi}}(\text{ResistMass}) \;\land\; (\text{close} - \text{open}) < 0\right)$$

**Description / intuition**

Strong overhead resistance coinciding with a down bar supports rejection narrative.

**Important notes**

- Often redundant with rejection signatures but more “state-aware”.
- Consider using as an interaction feature, not a hard rule.

---

### Local Support Below + Down-Bar (Continuation Risk)

**Formula**

$$\text{SupportDownFlag} = \mathbf{1}\!\left(\text{SupportMass} > q_{\text{hi}}(\text{SupportMass}) \;\land\; (\text{close} - \text{open}) < 0\right)$$

**Description / intuition**

Down-move into strong support suggests limited downside follow-through.

**Important notes**

- Strong if paired with absorption below + low clearance below.
- Treat as context feature rather than a trigger.

---

### Local Support Below + Up-Bar (Rejection Likelihood)

**Formula**

$$\text{SupportUpFlag} = \mathbf{1}\!\left(\text{SupportMass} > q_{\text{hi}}(\text{SupportMass}) \;\land\; (\text{close} - \text{open}) > 0\right)$$

**Description / intuition**

Up-bar with strong support indicates base-building / defended regime.

**Important notes**

- Often signals stability rather than immediate direction.
- Useful for regime labeling (trend vs range).

---

### Close Position Relative to Local Volume COM

**Formula**

Let $\text{LocalVolCOM} = \frac{\sum_{i \in \mathcal{I}_k} p_i \tilde{v}_i}{\sum_{i \in \mathcal{I}_k} \tilde{v}_i}$, then:

$$\text{CloseVsLocalVolCOM} = \text{close} - \text{LocalVolCOM}$$

**Description / intuition**

Whether price is trading above or below the local value center.

**Important notes**

- Acts like a local “value vs price” feature.
- Often stable and interpretable.

---

### Close Position Relative to Nearest Wall

**Formula**

Let $p_{\text{wall}}$ be the price at $i_\star = \arg\max_{i \in \mathcal{I}_k} \tilde{v}_i$, then:

$$\text{CloseVsNearestWall} = \text{close} - p_{\text{wall}}$$

**Description / intuition**

Distance from current price to the dominant nearby liquidity wall.

**Important notes**

- Near zero implies price is pinned to liquidity.
- Larger distances imply traversal or rejection away from the wall.


## J) Function-Fit Geometry  
*(Compact shape coefficients)*

These features compress the per-level footprint profile into a small number of
shape parameters. They are best treated as **secondary / optional** features and
are expected to face aggressive pruning during feature selection.

Let $x_i$ denote the centered level coordinate (e.g., $x_i = i - i_c$).

---

### Low-Order Polynomial Fit (Volume Profile)

**Formula**

Fit a degree-$d$ polynomial ($d \in \{1,2\}$):

$$\tilde{v}_i = a_v + b_v x_i + c_v x_i^2 + \varepsilon_i$$

**Description / intuition**

Approximates the local liquidity shape with a simple functional form.

**Important notes**

- $b_v$ captures tilt (liquidity skew).
- $c_v$ captures bowl vs peak structure.
- Use very low degree only.

---

### Low-Order Polynomial Fit (|Delta| Profile)

**Formula**

$$|\tilde{\delta}_i| = a_{|\delta|} + b_{|\delta|} x_i + c_{|\delta|} x_i^2 + \varepsilon_i$$

**Description / intuition**

Summarizes where aggressive activity concentrates spatially.

**Important notes**

- Less noisy than signed delta.
- Often redundant with concentration + COM.

---

### Low-Order Polynomial Fit (Signed Delta Profile)

**Formula**

$$\tilde{\delta}_i = a_\delta + b_\delta x_i + c_\delta x_i^2 + \varepsilon_i$$

**Description / intuition**

Captures directional pressure tilt and curvature in one compact form.

**Important notes**

- Highly sensitive to noise.
- Guard against near-zero denominators and sparse windows.

---

### Slope / Curvature Summary (Tilt + Bowl/Peak)

**Formula**

From the quadratic fit:

$$\text{Tilt} = b,\qquad \text{Curvature} = c$$

**Description / intuition**

Separates first-order directional bias (tilt) from second-order structure.

**Important notes**

- Tilt often overlaps with COM metrics.
- Curvature often overlaps with concentration / dispersion.

---

### DCT Low-Frequency Coefficients (Volume Profile)

**Formula**

Let $\{V_k\}$ be the discrete cosine transform of $\{\tilde{v}_i\}$:

$$V_k = \sum_{i=1}^{L} \tilde{v}_i \cos\!\left(\frac{\pi k (i - 1/2)}{L}\right)$$

Retain only low-frequency terms $k \in \{1,2\}$.

**Description / intuition**

Captures coarse shape of the volume profile while ignoring noise.

**Important notes**

- Low-frequency coefficients describe global structure.
- High-frequency terms are usually discarded.

---

### DCT Low-Frequency Coefficients (|Delta| Profile)

**Formula**

$$D_k = \sum_{i=1}^{L} |\tilde{\delta}_i| \cos\!\left(\frac{\pi k (i - 1/2)}{L}\right)$$

**Description / intuition**

Summarizes where aggressive activity clusters at a coarse scale.

**Important notes**

- More stable than signed delta DCT.
- Often correlated with entropy / Gini.

---

### Piecewise-Linear Slopes (Below vs Above Close)

**Formula**

Fit two linear models:

$$\tilde{v}_i = \alpha_- + \beta_- x_i \quad (x_i < 0), \qquad \tilde{v}_i = \alpha_+ + \beta_+ x_i \quad (x_i > 0)$$

**Description / intuition**

Separates liquidity slope below and above the close.

**Important notes**

- Captures asymmetry missed by global fits.
- Works best with moderate window size.

---

### Asymmetry Between Left/Right Slopes

**Formula**

$$\text{SlopeAsymmetry} = \beta_+ - \beta_-$$

**Description / intuition**

Measures whether liquidity or pressure builds more strongly on one side of price.

**Important notes**

- Positive values indicate stronger buildup above the close.
- Negative values indicate stronger buildup below.
- Often interpretable as resistance vs support skew.

