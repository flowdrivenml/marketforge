# MarketForge Lab — Multiscale trendlines and confluence

Research outline · Extends [Price action](price-action.md) and [Bar research](bar-research.md).

Study three questions separately. Can we reproduce the trader’s drawings? Can we reconstruct which alignments prompt a trade? Does confluence add predictive value beyond candle geometry and a single trendline?

## Capture the drawing process

Start with interactive replay of completed OHLCV bars. Hide future observations across every timeframe. Allow the trader to zoom, switch intervals and retain drawings across views.

| Record | Capture |
|---|---|
| View | Instrument, replay cutoff, timeframe, visible time and price ranges, linear or log scale |
| Drawing | Stable ID, revision, create/edit/delete action, anchors in time and price, wick/body/free placement, extension direction, source view |
| Decision | Replay cutoff, event sequence, selected line revisions, reason for alignment, trade/pass/uncertain, direction if applicable |

Preserve edits as events. A line drawn now through two old lows becomes usable now. Record explicit passes at sampled decision points. Leave unreviewed bars unlabeled.

## Generate candidate lines

Vary bar interval, visible history and pivot sensitivity independently. An initial grid could use 5m, 15m and 1h bars with 50, 100 and 250 visible bars. Zoom changes which anchors are visible. It must preserve existing drawings in market coordinates.

Begin with pairs of confirmed swing lows for support and swing highs for resistance. Retain the source bars, confirmation times, fit window, method, parameters, availability and invalidation of each revision. Rank using prior touches, anchor separation, age, residuals and violations. Count a retest only after price leaves the zone and returns.

| Optional experiment | Candidate method |
|---|---|
| Salient pivots across scales | SciPy peak prominence, PyWavelets |
| Outer boundaries and repeated alignments | Convex hull, Hough transform |
| Robust line fits | Theil–Sen, RANSAC |
| Channel boundaries | Quantile regression |
| Similar line families | DBSCAN over normalized slopes and projected prices |

## Define alignment

Project all active lines onto a common time axis. For elapsed time `x` from a shared origin, use `L(x) = a·x + b` in price or log-price coordinates. Convert projections back to price before measuring distances. Compare slopes in common units. Screen angles depend on zoom.

Keep distinct interpretations of alignment available for annotation and testing.

| Interpretation | Measurement |
|---|---|
| Price confluence | Spread of same-side projections divided by prior ATR on the decision timeframe |
| Directional agreement | Sign and dispersion of normalized slopes |
| Future convergence | Projected intersection `x* = (b₂ − b₁)/(a₁ − a₂)` for compatible coordinates, excluding near-parallel pairs and intersections outside the forward horizon |
| Compression | Width and rate of narrowing between projected support and resistance |

Deduplicate lines derived from the same underlying pivots across views. Report raw line count, distinct anchor families and contributing timeframes separately. Preserve shared-anchor provenance.

## First experiment

Before each 5m bar, freeze eligible line revisions and the prior 5m ATR. Project them to the upcoming close. Use only higher-timeframe bars already completed and available at freeze time.

Sort same-side projections by price. Start at the lowest remaining projection and include all prices within `0.25 ATR` of it. Repeat with the remaining projections. Skip normalized comparisons when ATR is unavailable or zero.

For example, support projections of `100.09`, `100.12` and `100.18` with ATR `0.40` span `0.225 ATR`. If two drawings repeat the same anchors, the cluster contains at most two distinct families.

At close, label a candidate support rejection when the bar opens above the zone, its low reaches or crosses the zone, and it closes above the upper boundary. Record penetration, lower-wick fraction and participating line revisions. Mirror for resistance. Treat thresholds as experimental.

## Evaluation and placement

- First replay the trader’s own drawings through the classifier. Then substitute generated lines while holding the decision rules fixed. This isolates errors in anchor selection.
- Compare manual and generated lines by one-to-one matching on projected price and slope. Measure trade/pass agreement separately on reviewed decisions.
- Compare candles alone, one line and multiscale confluence on later periods with identical execution assumptions. Include randomized lines matched by count and scale to estimate how often dense drawings align by chance.
- Verify that future bars, later edits and duplicate views cannot change prior decisions or inflate the distinct-family count.
- Keep studies and Optuna objectives in `workspace/research/<project>/notebooks/` and experimental helpers in the project’s `src/`. Promote reusable annotation, trendline, confluence and visualization code to `forge/lab/price_action/` as reuse emerges.
