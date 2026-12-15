# MarketForge Lab — Price action and candlestick features

Research outline · Companion to [Bar research](bar-research.md).

Start with completed OHLCV bars. Describe each candle, its relationship to earlier bars and its interaction with structures already visible to the trader. Preserve continuous measurements alongside overlapping rule-based labels. Study agreement with a trader and predictive value separately.

## Feature catalogue

For bar `t`, define range `R = H − L`, signed body `B = C − O`, upper wick `U = H − max(O, C)` and lower wick `D = min(O, C) − L`. Use `s = median(R[t−n:t])` as one candidate price scale. The slice excludes `t`. Record the horizon and units.

| Family | Candidate measurements |
|---|---|
| Candle geometry | `B/R`, `abs(B)/R`, `U/R`, `D/R`, `(D−U)/R`, open and close positions within the range, body midpoint displacement from range midpoint |
| Relative size | Range, body and each wick divided by `s`, true range relative to prior ATR, trailing percentile ranks, distance from prior median in MAD units |
| Adjacent bars | Opening gap from previous close, full-range gap, high and low extensions, body and range overlap as intersection over union, inside/outside bars, body engulfment, close beyond previous extreme |
| Sequences | Directional run length, sign reversals, consecutive higher lows or lower highs, nested ranges, compression duration, expansion after compression, cumulative body displacement |
| Price movement | Multi-horizon returns, realized volatility, downside variation, drawdown, rebound, distance from rolling extremes, directional efficiency `abs(C[t]−C[t−n]) / sum(abs(ΔC))` over the same interval |
| Volume | Relative volume, same-session-slot percentile over prior sessions, volume surprise, range per unit volume, high-volume narrow-range bars, volume change on successive tests |
| Pivots and swings | Peak prominence, width, plateau length, confirmation lag, age, persistence across scales, swing amplitude and duration, retracement fraction, higher-high/lower-low sequence |
| Levels and zones | Distance to nearest support and resistance, zone width, touch count, time since last touch, penetration depth, close back inside, bars spent beyond, retest delay |
| Trendlines and channels | Slope in scale units per bar, anchor separation, fit residuals, channel width and position, convergence rate, wick penetration, close distance, prior violations |
| Broader context | Position in prior session range, distance to session open, elapsed session time, prior completed higher-timeframe trend, agreement across horizons |

Select a small subset per hypothesis. For `R > 0`, `abs(B)/R + U/R + D/R = 1`. Avoid counting dependent measurements as independent evidence. Keep zero-range bars identifiable. Mask undefined ratios, missing history and invalid windows. Distinguish missing bars from observed zero volume. OHLCV alone cannot establish intrabar event order or aggressor flow.

## Structure and timing

- Store pivot ID, side, scale, source bar, confirmation bar and `available_at`. A pivot at `t` requiring three right-hand bars becomes eligible only once `t+3` is available. Keep full-sample prominence and width retrospective unless computed from a defined, observed window.
- Build candidate lines from confirmed anchors. Record anchor IDs, fit window, coefficients, tolerance, version, availability and invalidation. Evaluate bar `t` against the line version frozen before that bar. Apply updates afterward.
- Count a new touch only after price leaves the tolerance zone and returns. If a breakout fails three bars later, emit the failure then. Preserve the original breakout event.
- Join by instrument, interval and information availability. Require `available_at <= decision_time` for every input. Verify that appending or changing future bars leaves earlier decisions unchanged.

## First classification experiment

Freeze resistance at `P = max(H[t−20:t])` and tolerance at `ε = 0.1s` using the preceding 20 bars. These thresholds are illustrative.

| Label | Rule |
|---|---|
| `long_upper_wick` | `R > 0` and `U/R >= 0.5` |
| `resistance_excursion` | `O <= P` and `H > P + ε` |
| `resistance_rejection` | Both labels above and `C < P` |

With `O=99, H=102, L=98, C=98.5`, the upper wick occupies 75% of the range. At `P=100, s=4` all three labels apply. At `P=103` only the shape label remains. Save the reference level, normalized penetration, close distance and rule version so each classification can be inspected.

## Scientific methods to test

| Library | Experiment |
|---|---|
| [Polars](https://docs.pola.rs/api/python/stable/reference/expressions/api/polars.Expr.rolling_median.html), NumPy | Vectorize geometry and rolling baselines. Shift reference windows by one bar. |
| [SciPy signal](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.find_peaks.html) | Detect peaks on highs and negated lows. Compare prominence, width and plateau filters across bounded windows. |
| [SciPy statistics](https://docs.scipy.org/doc/scipy/reference/generated/scipy.stats.theilslopes.html) | Estimate robust Theil–Sen slopes on confirmed highs and lows separately. Compare against two-anchor lines. |
| [statsmodels](https://www.statsmodels.org/stable/generated/statsmodels.regression.quantile_regression.QuantReg.html) | Fit conditional upper and lower quantiles against bar index. Measure channel width and out-of-sample crossings. |
| [PyWavelets](https://pywavelets.readthedocs.io/en/latest/ref/cwt.html) | Compare wavelet energy across scales on trailing returns. Test sensitivity to window boundaries. |
| [AntroPy](https://raphaelvallat.com/antropy/generated/antropy.perm_entropy.html) | Measure rolling permutation entropy of returns. Vary embedding order and delay, and document tie handling. |
| [STUMPY](https://stumpy.readthedocs.io/en/latest/api.html) | Use `mass` to compare the latest subsequence with earlier non-overlapping windows. Store match distance, location and age. |

## Study and placement

1. In `workspace/research/<project>/notebooks/`, show charts ending at the decision bar. Collect the trader’s anchors, zones, labels and uncertain cases before revealing later bars.
2. Compare geometry alone, geometry plus levels, then confirmed swing and trendline context. Measure per-label precision, recall and coverage on later periods. Evaluate future outcomes separately under fixed execution assumptions.
3. Keep experimental helpers in the project’s `src/`. Promote reusable measurements to `forge/features/` and shared structure detection, annotation and evaluation tools to `forge/lab/price_action/` as reuse emerges.
4. Introduce ML only for a defined objective. A model consuming the same features still pays their computation cost. For acceleration, benchmark a reduced-input model against incremental rules from raw bars through final labels, including latency and disagreement.
