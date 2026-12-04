# Bar Representation Optimization and Validation

!!! info "Status: experimental"

    This page defines the intended methodology for bar optimization in `mlfindgen`. Numerical thresholds, several temporal-alignment rules, and the final implementation boundary remain under design and are marked explicitly as `TBD`.

## Summary

Bar optimization selects a market representation for a declared deployment task. It does not attempt to identify a universally superior bar type. A candidate is useful only when it satisfies the operational sampling contract, supports reliable out-of-sample evaluation, and exposes predictive information that remains reasonably stable through time.

The procedure separates calibration from selection. Calibration makes different bar types operationally comparable by matching their production rate to a fixed target frequency. Selection then compares those frequency-matched candidates using the same features, target, predictive probe, chronological folds, loss, and baseline. Each parameterized bar type is optimized independently before its finalists enter a common outer comparison.

!!! warning "Frequency is an invariant"

    Target bar frequency is fixed by the deployment contract. It is never optimized within a bar study. A different target frequency defines a different deployment contract and therefore requires a separate study.

The scalar search objective guides exploration but does not determine the winner by itself. Finalists are drawn from a competitive set and assessed using temporal stability, coverage, probability quality, model dependence, structural diagnostics, and the stability of the surrounding parameter region. Inner parameter selection, outer bar-type comparison, and final confirmation must use distinct data roles.

## Purpose and Scope

The method answers the following question:

> Which bar type and parameter region produces a structurally valid, predictively useful, and temporally stable representation for a specified deployment task?

It covers frequency-matched calibration, candidate eligibility, statistical profiling, fixed-probe evaluation, chronological parameter selection, bar-type comparison, and finalist retention. The current concrete evaluation profile uses binary return-direction prediction with log loss as its primary metric, while the general procedure permits other predeclared targets and target-aligned losses.

The method does not establish that a selected bar configuration is economically profitable. Feature-bank optimization, production-label optimization, joint feature-model tuning, transaction-cost analysis, execution simulation, and the final trading decision belong to later stages. Mechanical correctness of each bar builder must also be verified independently; predictive validation cannot compensate for an incorrect implementation.

The optimization is orchestrated in Python over candidate bar data. The exact ownership of fold-local bar generation and adaptive-state handling between Rust and Python is not yet specified.

## Formal Problem Definition

### Deployment Contract

The deployment contract, denoted by $\mathcal{C}$, fixes the operational sampling resolution against which every bar candidate is calibrated. It defines both the target production rate and the permissible deviation from that target; frequency is therefore a constraint on the study rather than an optimization objective.

The frequency component of the contract is:

$$
\mathcal{C}_{\mathrm{frequency}}
=
\left(
\Delta_{\mathrm{bar}}^*,
\mathcal{A},
S_{\mathrm{rate}},
\rho
\right),
$$

where $\Delta_{\mathrm{bar}}^*$ is the target average bar duration, $\mathcal{A}$ defines active market time, $S_{\mathrm{rate}}$ is the statistic used to summarize observed bar production, and $\rho>1$ is the accepted multiplicative tolerance.

| Parameter                 | Role                                                           |
| ------------------------- | -------------------------------------------------------------- |
| $\Delta_{\mathrm{bar}}^*$ | Fixed target sampling resolution                               |
| $\mathcal{A}$             | Definition of active periods and excluded market closures      |
| $S_{\mathrm{rate}}$       | Robust summary of bar production across calibration periods    |
| $\rho$                    | Maximum accepted multiplicative deviation from the target rate |

For a target duration $\Delta_{\mathrm{bar}}^*$, the target bar-production rate is:

$$
R^*
=
\frac{1}{\Delta_{\mathrm{bar}}^*}.
$$

For an active period of length $T_{\mathrm{active}}$, the corresponding target number of bars is:

$$
N^*
=
R^*T_{\mathrm{active}}
=
\frac{T_{\mathrm{active}}}{\Delta_{\mathrm{bar}}^*}.
$$

At a five-minute resolution, this gives $N^*=288$ bars for a continuous 24-hour market and $N^*=78$ bars for a 6.5-hour trading session.

Because active periods may differ in length, observed production is compared through rates. For calibration period $p$, let $N_p$ be the number of generated bars and $T_p$ its active duration. Its observed production rate is:

$$
R_p
=
\frac{N_p}{T_p}.
$$

A robust central production rate is then calculated across the calibration periods. The recommended default is the median:

$$
\widetilde{R}
=
\operatorname{median}_p(R_p).
$$

A candidate satisfies the frequency contract when:

$$
\frac{R^*}{\rho}
\le
\widetilde{R}
\le
R^*\rho.
$$

When all active periods have equal length, the same requirement can be expressed directly in bar counts:

$$
\frac{N^*}{\rho}
\le
\operatorname{median}_p(N_p)
\le
N^*\rho.
$$

For illustration, if $N^*=288$ and $\rho=1.15$, the admissible median production is approximately 250–331 bars per day. The value of $\rho$ must be fixed before the study; its contract-specific default remains **TBD**.

The constraint applies to typical production rather than every individual period. Event-driven sampling is expected to generate more bars during active markets and fewer during quiet markets. Variation across periods is permitted unless it violates separate requirements concerning production coverage, duration tails, or temporal stability.

!!! warning "Frequency is not an optimization objective"
    Once a candidate satisfies the admissible frequency range, greater proximity to exactly $R^*$ or $N^*$ does not make it a better candidate. Frequency matching establishes comparability; predictive performance and temporal stability determine the subsequent ranking.

### Candidate definition

A bar proposal is identified by a bar type $m$, a vector of optimizer-controlled structural parameters $\theta$, and the shared contract $\mathcal{C}$. Within temporal fold $f$, a training-only calibration operator derives the rate-setting threshold and initial adaptive state $\phi_{m,f}$:

$$
\phi_{m,f} = \operatorname{Calibrate}_m\!\left(\theta,\mathcal{D}^{\text{train}}_f,\mathcal{C}\right).
$$

The trial identity is $(m,\theta,\mathcal{C})$; $\phi_{m,f}$ is re-estimated inside each fold and is not an independently optimized global value. For simple tick, volume, and notional bars, $\theta$ may be empty because the rate-setting threshold belongs entirely to $\phi_{m,f}$. For adaptive types, $\theta$ controls structural behavior such as half-life, bounds, tolerance, clipping, or overshoot, while $\phi_{m,f}$ contains the activity scale and initial expectations calibrated from training. This distinction prevents future activity levels from influencing historical candidate construction.

A proposal becomes a valid trial only if it satisfies every mandatory eligibility rule in every required fold. Failed proposals remain recorded as rejected attempts but do not enter predictive evaluation or consume the target budget of valid trials.

### Frequency-matched calibration

For simple activity bars, initial fold-local thresholds can be estimated from median activity per active period:

$$
q^{\text{tick}}_f
\approx
\frac{\operatorname{median}_{d\in\mathcal{D}^{\text{train}}_f}(n_d)}{N^*},
$$

$$
q^{\text{volume}}_f
\approx
\frac{\operatorname{median}_{d\in\mathcal{D}^{\text{train}}_f}(v_d)}{N^*},
\qquad
q^{\text{notional}}_f
\approx
\frac{\operatorname{median}_{d\in\mathcal{D}^{\text{train}}_f}(a_d)}{N^*}.
$$

In these expressions, $n_d$, $v_d$, and $a_d$ are respectively the trade count, traded volume, and traded notional during active period $d$. If the training data contain a median of 144,000 trades per day under a five-minute continuous-market contract, the initial tick threshold is approximately $144{,}000/288=500$ trades per bar.

Range, directional-change, CUSUM, imbalance, and run-bar settings generally require numerical calibration because their production rates depend on path dynamics and adaptive state. Exact frequency equality is neither expected nor desirable: event-driven bars should close more often during active conditions and less often during quiet conditions. Their aggregate production rate and duration distribution must nevertheless remain within the contract tolerances.

Frequency matching is required because unequal observation counts can change apparent rankings between sampling methods. The role of this control in information-bar comparison is examined by [Fayyaz et al. (2026)](https://arxiv.org/abs/2608.26158).

### Optimization objective

For a valid trial, let $\mathcal{C}_f$ be the common, predeclared set of required calendar blocks in temporal fold $f$, and let $L_{f,c}$ be the mean observation loss within block $c$. The fold score gives each required calendar block equal weight:

$$
L_f = \frac{1}{|\mathcal{C}_f|}\sum_{c\in\mathcal{C}_f} L_{f,c},
$$

where every valid candidate must supply enough scored observations in every block in $\mathcal{C}_f$. The trial objective then gives each completed fold equal weight:

$$
L_{\text{trial}} = \frac{1}{F}\sum_{f=1}^{F} L_f,
$$

where $F$ is the required number of completed folds. For the binary direction profile, $L_{f,c}$ is mean log loss within block $c$, and the optimizer minimizes $L_{\text{trial}}$. Supporting metrics remain outside this scalar objective.

Equal block and fold weighting prevents high-activity periods from dominating solely because they contain more candidate observations. It is not valid to average each candidate over a different set of whichever blocks happen to be usable, because a candidate could then avoid difficult periods. The block set, minimum observations per block, and any missing-block policy are part of the fixed study contract and are currently `TBD`; until defined, the scalar objective is incomplete.

## Inputs and Assumptions

The study requires enough event-level history to reconstruct every candidate causally and enough future reference data to calculate the declared targets. All time conventions must be explicit before optimization begins.

| Input or convention | Required role | Current status |
| --- | --- | --- |
| Market-event stream | Source for causal bar construction | Required |
| Common reference stream | Defines target prices or volatility returns independently of candidate bars | Required |
| Market calendar and timezone | Defines active periods, sessions, folds, and calendar blocks | `TBD` |
| Deployment contract | Fixes frequency, duration limits, coverage, target horizon, and prediction policy | Partially specified |
| Candidate builders | Generate time-, activity-, flow-, and movement-based bars | Required; ownership `TBD` |
| Probe feature definitions | Provide the fixed candidate-comparison inputs | Required before study |
| Probe target definition | Provides one common wall-clock prediction task | Required before study |
| Baseline representation | Anchors paired performance comparisons | Exact baseline `TBD` |
| Temporal design | Defines inner, outer, and final data roles | Outer and final details `TBD` |
| Eligibility thresholds | Determine whether a proposal can become a valid trial | Numerical values `TBD` |
| Effective-sample-size rule | Quantifies usable information under overlapping labels and temporal dependence | Estimator and threshold `TBD` |

The data are assumed to be temporally ordered, dependent, and potentially nonstationary. Labels may overlap, adaptive bars may require warm-up, and different bar families may close at different event times. These properties make random train-validation mixing unsuitable for the intended deployment simulation.

!!! question "Prediction-time alignment must be fixed"

    The source specification states both that predictions occur when each candidate bar closes and that candidates use common prediction moments. These policies are not equivalent because event-driven candidates close at different times. Before implementation, choose either a common scheduled anchor policy—using the most recent completed candidate bar at every anchor—or a candidate-close policy with a formally defined cross-candidate matching and weighting rule. A common scheduled anchor policy is the cleaner basis for paired comparison, but it remains a design decision. Cross-candidate ranking and paired baseline metrics must not run until this contract is resolved.

## Candidate Space

A bar transforms the continuous event stream into a sequence of observations by defining a market clock and a closing condition. Families are compared only after calibration to the same operational frequency.

| Sampling family | Bar types | Closing condition |
| --- | --- | --- |
| Calendar time | Time bars | A fixed amount of wall-clock time elapses |
| Activity | Tick, volume, and notional bars | A fixed amount of market activity accumulates |
| Signed flow | Tick-, volume-, and notional-imbalance or run bars | Directional flow exceeds an adaptive expectation |
| Price movement | Range, CUSUM, and directional-change bars | A price-movement statistic reaches its threshold |

The sampling family is a descriptive grouping; the bar type is the optimization unit. Each parameterized bar type has a separate search space because its controls describe a different mechanism.

| Bar type | Optimizer-controlled $\theta$ | Training-only rate calibration $\phi_{m,f}$ |
| --- | --- | --- |
| Time | None | Interval fixed directly by the contract |
| Tick | None | Trades per bar |
| Volume | None | Traded volume per bar |
| Notional | None | Traded notional per bar |
| Imbalance | Expectation half-life, minimum and maximum ticks, tolerance, and clipping | Initial expected size and activity scale |
| Run | Expectation half-life, minimum and maximum ticks, and tolerance | Initial expected run size and activity scale |
| Range | Maximum duration where applicable | Price-range threshold |
| CUSUM | Maximum duration where applicable | Filter threshold |
| Directional change | Overshoot rule and maximum duration | Directional threshold |

Simple time, tick, volume, and notional bars normally require only frequency calibration and direct evaluation. Imbalance, run, range, CUSUM, and directional-change bar types may require their own searches over structural or adaptation parameters. This division is the current methodology; if a future implementation treats a rate-setting threshold as an optimizer-controlled variable, it must still enforce the frequency contract as a hard constraint and document the changed trial identity.

## Method

The optimization proceeds from a fixed operational question to progressively stronger forms of evidence. A candidate reaches outer comparison only after surviving fold-local eligibility checks and the complete inner temporal evaluation.

```mermaid
flowchart TD
    A["Fix deployment contract"] --> B["Calibrate candidate in training data"]
    B --> C["Apply pre-fit gates"]
    C -->|Pass| D["Profile and evaluate fixed probe"]
    C -->|Fail| R["Record rejected attempt"]
    D --> E["Apply post-inference fold gates"]
    E -->|Fail| R
    E -->|Pass| F["Aggregate blocks and folds"]
    F --> G["Retain stable type finalists"]
    G --> H["Compare bar types on outer data"]
    H --> I["Confirm on untouched final data"]
```

### Optimize each bar type independently

Bar type is not a categorical parameter inside one shared optimizer. Each parameterized bar type receives its own study, so early luck in one method cannot divert most of the search budget away from the others. The inner study answers which parameter regions are credible within a bar type; the later outer evaluation answers which locked type representatives generalize best.

Each study begins with broad exploration and then places more trials in promising regions. Known default, conservative, and fast-adaptation configurations should be evaluated explicitly. The search must not select a configuration from a single isolated result: a neighborhood of similarly strong configurations is stronger evidence than a sharp optimum surrounded by poor trials.

Aggressive early pruning is avoided initially. Partial temporal results may be weak even when the complete historical profile is acceptable, and invalid candidates are already removed through explicit eligibility gates.

### Apply pre-fit and post-inference gates

Validity gates determine whether a proposal can support the declared deployment and evaluation process. They are hard pass-or-reject conditions, not optimization objectives. Pre-fit gates are evaluated as soon as their inputs exist; post-inference gates validate the coverage of the scored fold. Every threshold must be declared before inspecting candidate performance, and a proposal becomes a valid trial only after all required folds pass both stages.

| Stage | Gate group | Required checks | Failure implication |
| --- | --- | --- | --- |
| Pre-fit | Historical coverage | Required time span is complete; no unexplained periods without bars | Candidate cannot represent the required history |
| Pre-fit | Training availability | Enough eligible and usable training rows remain after warm-up, missing-data rules, and label purging | Probe fitting would be unreliable |
| Pre-fit | Target availability | Enough validation labels, target variance, and required class counts exist before inference | Target-specific scores cannot be trusted |
| Pre-fit | Frequency contract | Production rate lies within the allowed deviation from $N^*$ | Candidate violates the deployment cadence |
| Pre-fit | Duration distribution | Median, upper quantiles, maximum duration, and extreme-duration rates satisfy the contract | Candidate may become stale or excessively noisy |
| Post-inference | Prediction coverage | Enough eligible observations receive valid predictions | Scored population is incomplete or unrepresentative |
| Post-inference | Block sufficiency | Every required block has the predeclared minimum scored observations | Candidate cannot be compared on the common block set |
| Both, when defined | Effective sample size | The dependence-adjusted sample exceeds its threshold | Apparent sample volume is not statistically adequate |

A candidate can match the mean frequency yet fail because of an unacceptable duration tail. For example, a five-minute mean with a two-hour 99th-percentile duration may be too stale for an intraday deployment. At the opposite extreme, very short bars may create near-duplicate observations, microstructure noise, strong dependence, or computational bursts.

For classification, class counts and proportions are assessed after feature warm-up, label construction, boundary purging, and mandatory exclusions. For regression, the corresponding checks cover non-missing targets, variance, quantiles, near-zero concentration, and extreme-value concentration. Genuine imbalance or heavy tails are not automatic failures; they become failures only when a predeclared threshold says the resulting evaluation is unreliable.

The effective-sample-size estimator and acceptance threshold are `TBD`. Until both are specified, raw and overlap-related counts are stored as diagnostics, but effective sample size cannot operate as an enforceable gate.

### Describe valid candidates

Valid candidates receive a statistical profile that explains how their representation behaves. These measurements are diagnostic rather than an indirect beauty contest over distributional properties.

| Diagnostic group | Measurements | Typical interpretation |
| --- | --- | --- |
| Return dependence | Autocorrelation and variance ratios | Negative short-lag dependence may indicate bid-ask bounce or oversampling |
| Distribution shape | Skewness, kurtosis, and tail behavior | Extreme tails may allow a few observations to dominate results |
| Variance behavior | Heteroskedasticity and volatility clustering | Reveals regime-dependent scale and persistence |
| Sampling behavior | Duration distribution and duration autocorrelation | Persistent long durations may indicate slow adaptation |
| Production behavior | Bar-count distribution across calendar periods | Unstable counts may expose strong regime dependence |

Low autocorrelation, approximate normality, or low kurtosis does not by itself imply a useful representation. A bar may preserve predictive information precisely because its outputs remain asymmetric, dependent, or heavy-tailed. If a diagnostic identifies a condition that is genuinely unacceptable, that condition must be promoted to a predeclared eligibility gate rather than used after the fact to reject an inconvenient result.

### Evaluate every valid trial completely

A valid trial fixes one bar type and one structural parameter vector across all inner folds. Fold-local calibration, adaptive initialization, preprocessing, and model fitting may be re-estimated using only the training information available at each historical checkpoint. The trial is valid only when every required fold completes; the handling of a candidate that fails after partial evaluation is described under [Outputs and Interpretation](#outputs-and-interpretation).

For every fold, the procedure reconstructs or loads the candidate bars causally, derives features and targets, removes boundary-overlapping training labels, fits all data-dependent transformations on training only, trains the fixed probe, and predicts the following unseen period. Results are stored at prediction, calendar-block, fold, and trial levels so later summaries never destroy the evidence from which they were calculated.

## Parameters and Invariants

The study is interpretable only when optimized quantities are separated from contractual invariants and fold-local estimates.

| Role | Quantities | Treatment |
| --- | --- | --- |
| Contractually fixed | Target frequency and tolerances, duration limits, prediction policy, target definition and horizon, minimum coverage, calendar rules | Identical for every candidate; a change creates a new study |
| Experimentally fixed | Probe features, feature parameters, model family and hyperparameters, loss, folds, purge rule, block definition, baseline, random seed | Identical throughout one study |
| Optimized within a bar type | Method-specific structural and adaptation parameters | Proposed by that bar type’s search |
| Estimated inside each fold | Frequency threshold, adaptive initialization, imputation, scaling, clipping limits, early-stopping iteration, fitted model | Learned from fold-training data only |
| Candidate-derived | Bar timestamps and contents, diagnostic measurements, coverage, predictions, and losses | Recorded as outputs; never treated as fixed inputs |

This division prevents a bar candidate from winning because it received different features, a more favorable label, a separately tuned model, or access to a different temporal population. Any intentional change to an experimentally fixed component must be treated as a new comparison or nested inside an additional selection layer.

## Causality and Temporal Semantics

### Walk-forward evaluation

Every valid trial is evaluated through historical replay. At each checkpoint, the complete evaluation system uses only information available before that checkpoint and is scored on the period that follows. When the checkpoint advances, a previously unseen period may enter the training history of a later fold.

| Fold | Available training history | Following unseen period |
| --- | --- | --- |
| 1 | January–March | April |
| 2 | February–April | May |
| 3 | March–May | June |
| 4 | April–June | July |

This example uses a rolling window. An expanding policy would retain January in every later training set. The choice must reproduce the intended production retraining policy rather than whichever policy produces the best historical score.

The inner temporal configuration fixes the following quantities for every candidate:

| Parameter | Meaning |
| --- | --- |
| `training_history_policy` | Rolling recent history or expanding available history |
| `training_window_ms` | Length of a rolling training window |
| `validation_window_ms` | Duration of the unseen period scored in one fold |
| `fold_step_ms` | Distance between consecutive historical checkpoints |
| `minimum_inner_folds` | Minimum number of completed historical evaluations |
| `minimum_predictions_per_fold` | Minimum usable validation predictions after exclusions |

The validation window is not the prediction horizon. A model can predict a 15-minute target repeatedly throughout a seven-day validation window. The current trial objective assumes consecutive, non-overlapping validation periods, normally obtained with `fold_step_ms = validation_window_ms`. A smaller step reuses outcomes across folds and is unsupported until a deduplication or reweighting rule is defined; merely acknowledging the resulting dependence is insufficient.

??? example "Illustrative inner configuration"

    ```yaml
    training_history_policy: rolling
    training_window_ms: 7_776_000_000
    validation_window_ms: 604_800_000
    fold_step_ms: 604_800_000
    minimum_inner_folds: 8
    minimum_predictions_per_fold: 500
    ```

    This configuration uses 90 days of training, evaluates the following seven days, advances by seven days, and requires at least eight valid folds with 500 predictions in each. These values are illustrative and are not established defaults.

### Common prediction targets

All candidates must predict the same outcome over the same fixed wall-clock horizon $H$. Candidate-dependent targets such as “next five bars” are prohibited because five bars can represent different amounts of elapsed time under different sampling rules.

For a common reference price $m_t$, the fixed-horizon logarithmic return is

$$
r_{t,H}=\log\!\left(\frac{m_{t+H}}{m_t}\right),
$$

and the corresponding binary direction target is

$$
y_{t,H}=
\begin{cases}
1, & r_{t,H}>0,\\
0, & \text{otherwise}.
\end{cases}
$$

For volatility prediction, future realized variance on a common reference grid is

$$
RV_{t,H}=\sum_{j=1}^{J(H)} r^{\text{ref}}_{t,j}{}^{2},
$$

where $r^{\text{ref}}_{t,j}$ is the $j$-th non-overlapping log return from the common reference grid in $(t,t+H]$, and $J(H)$ is the number of such returns within horizon $H$. The grid frequency, as-of convention, and endpoint handling are part of the target contract and are `TBD`. Target prices and volatility returns come from the shared reference stream, not from each candidate’s own future bars.

Every target contract specifies its horizon, reference variable, reference sampling rule, estimator, transformation, and classification or regression form. If several targets are used, their roles and combination rule must be declared before evaluation; the study may not select whichever target happens to favor a candidate afterward.

### Training-only estimation

Deterministic causal transformations whose definitions contain no learned quantities may be applied before splitting. Examples include predefined logarithmic returns, fixed `log1p` transforms, bounded imbalance ratios, rate calculations, and causal lags. Any quantity estimated from data is fitted within the current training fold and then applied unchanged to validation. This includes:

- frequency thresholds and adaptive-state initialization;
- imputation values, scaling parameters, and winsorization limits;
- learned feature selection or dimensionality reduction;
- probability calibration, when enabled through a training-internal split or cross-fitting scheme;
- early-stopping iteration;
- the predictive model itself.

!!! warning "Temporal leakage"

    Fitting even unsupervised preprocessing on the complete dataset can expose the training procedure to the validation distribution. Validation data must not determine transformations, stopping iterations, thresholds, or adaptive initial conditions.

Invalid and infinite feature values either become missing values or trigger a predeclared exclusion. Targets are never imputed. Backward filling is prohibited; causal forward filling is permitted only for persistent state variables under a fixed maximum-staleness rule, with age since the last observation retained when relevant. Legitimate financial extremes are not removed automatically. Any clipping limits are learned on training data and applied unchanged to validation.

### Purge labels that cross the boundary

A training feature observed at time $t_i$ can have a label that uses market information until $T_i$. If the validation interval is $[V_0,V_1]$, the training observation is purged whenever

$$
[t_i,T_i]\cap[V_0,V_1]\neq\varnothing.
$$

Under strictly forward validation, the operational rule simplifies to

$$
T_i\ge V_0
\quad\Longrightarrow\quad
\text{remove training observation }i.
$$

Purging removes supervised training rows whose target construction reaches into validation. It does not delete their underlying bars, remove validation observations, reject the entire candidate automatically, or eliminate overlap entirely within the training set. If purging leaves too few training observations, the proposal then fails fold sufficiency.

Fixed-horizon labels use their known horizon to determine $T_i$. Variable-horizon schemes such as triple-barrier labels must store the actual ending time of every label. Because candidate bars close at different times, the exact purged rows may differ, but the overlap rule itself remains identical across candidates.

Embargo is conceptually separate. It removes an additional buffer around a held-out period to address a known dependency beyond the label interval. In ordinary past-to-future folds, end-of-training purging is normally the essential operation because the fold contains no post-validation training data. An embargo is used only when its dependency model and duration are explicitly justified.

??? note "Scientific background for chronological validation and purging"

    Financial observations are ordered, dependent, and subject to temporal distribution shift. Walk-forward evaluation preserves the direction of deployment and exposes performance variation across historical regimes. Boundary exclusion for dependent observations also predates its financial-machine-learning terminology; h-block and hv-block cross-validation formalize related ideas.

    Relevant sources include [Burman, Chow, and Nolan (1994)](https://doi.org/10.1093/biomet/81.2.351), [Racine (2000)](https://doi.org/10.1016/S0304-4076%2800%2900030-0), [Bergmeir, Hyndman, and Koo (2018)](https://doi.org/10.1016/j.csda.2017.11.003), [Cerqueira, Torgo, and Mozetič (2020)](https://doi.org/10.1007/s10994-020-05910-7), and [Han, Huang, and Wang (2024)](https://proceedings.mlr.press/v235/han24b.html).

### Inner selection, outer comparison, and final confirmation

The same observations cannot both select parameters and provide an unbiased estimate of the selected configuration. The evaluation therefore has three distinct data roles.

| Level | Decision supported | Information returned to selection |
| --- | --- | --- |
| Inner temporal evaluation | Search within each parameterized bar type and retain stable type finalists | Inner scores and diagnostics may guide type-level selection |
| Outer temporal evaluation | Compare locked representatives across bar types | Outer results determine the cross-type finalist set only |
| Untouched final test | Report performance after all methodology and selection choices are frozen | None; any further change invalidates its final-test status |

For bar type $m$, inner evaluation selects a stable parameter region rather than merely the numerical minimizer:

$$
\widehat{\theta}_m
=
\operatorname{SelectStable}
\left\{
L_{\text{inner}}(m,\theta),
\mathcal{D}_{\text{inner}}(m,\theta)
\right\},
$$

where $\mathcal{D}_{\text{inner}}$ denotes the supporting structural, temporal, and probabilistic diagnostics. Outer evaluation then assesses the locked configuration without returning its data to the optimizer:

$$
L_{\text{outer}}(m)
=
L_{\text{outer}}\!\left(m,\widehat{\theta}_m\right).
$$

Simple calibrated bars without internal search enter the outer comparison directly. The calibrated baseline accompanies every comparison.

!!! question "Outer and final protocols remain incomplete"

    The exact outer-fold construction, final-test period, joint feature-model confirmation, and rule for handling decisions prompted by outer results are `TBD`. Any choice influenced by outer observations converts those observations into selection data and requires a separate untouched period for final reporting.

### Adaptive state across boundaries

Adaptive bars carry expectations or other state through the event stream. A scientifically reproducible fold must specify whether state is initialized from training data and continued causally into validation, reset at the boundary, or reconstructed through a fixed warm-up interval. This state-transition contract is currently `TBD`. It must reproduce the intended production behavior, remain identical across candidates of the same bar type, and never use validation outcomes to initialize training or validation state. Resetting at every validation boundary is invalid unless production resets on the same schedule.

## Predictive Probe

The predictive probe is a measuring instrument for comparing representations, not a search for the final production model. It should be expressive enough to expose information relevant to the intended application while remaining fixed enough that bar quality is not confounded with feature or model tuning. Optimizing a separate model inside every bar trial would enlarge the selection space and increase the risk of selecting noise, consistent with the model-selection bias described by [Cawley and Talbot (2010)](https://jmlr.org/papers/v11/cawley10a.html).

### Features

Probe features are calculated from each candidate representation, so their values change with the bars even though their definitions and parameters remain fixed.

| Intended use | Candidate-agnostic feature families |
| --- | --- |
| Price behavior | Completed-bar returns, ranges, momentum, and causal volatility |
| Market activity | Volume rate, trade rate, duration, and changes in activity |
| Order flow | Signed volume, flow imbalance, intensity, and absorption |
| Market depth | Spread, top-of-book imbalance, depth shape, and available liquidity |
| Execution | Spread, available depth, price impact, and adverse movement |

A compact price-and-activity probe may include completed-bar return, high-low range, bar duration, volume and trades per unit time, signed-volume imbalance, and one or two causal lags. Depth features may be added when the deployment task relies on the order book. The full feature bank is optimized only after the bar finalist set has been retained.

### Targets and losses

The target and primary loss are predeclared together. Scores from different target types are not averaged because their scale and interpretation differ.

| Target | Primary loss |
| --- | --- |
| Binary return direction | Log loss |
| Multiclass barrier outcome | Multiclass log loss |
| Expected return | Mean squared error |
| Conditional median return | Mean absolute error |
| Return quantile | Pinball loss |
| Future realized variance | QLIKE or a predefined transformed-variance loss |

For classification, Brier score and calibration diagnostics accompany log loss. These probability metrics are interpreted as proper scoring rules in the sense described by [Gneiting and Raftery (2007)](https://doi.org/10.1198/016214506000001437). For volatility, the proxy and loss remain fixed across candidates; [Patton (2011)](https://doi.org/10.1016/j.jeconom.2010.03.034) motivates QLIKE when realized variance is an imperfect proxy for latent volatility.

### Primary and diagnostic models

For fixed-width tabular features, the current primary probe is a moderately regularized GPU XGBoost model with shallow trees, a low learning rate, row and feature subsampling, minimum-child constraints, and L2 with optional L1 regularization. XGBoost supports nonlinear feature interactions and native missing-value routing ([Chen and Guestrin, 2016](https://doi.org/10.1145/2939672.2939785)); tree ensembles also remain strong reference models for medium-sized tabular problems ([Grinsztajn, Oyallon, and Varoquaux, 2022](https://arxiv.org/abs/2207.08815)). Exact hyperparameters are `TBD` and must be frozen before candidate comparison. The available GPU improves throughput but does not justify increasing capacity beyond what the effective temporal sample supports.

A fixed regularized linear model is retained as a separate robustness diagnostic: logistic regression for classification, or ridge or elastic-net regression for regression. Its loss is never averaged with the XGBoost objective. Agreement suggests that the information is accessible under materially different inductive biases; an XGBoost-only advantage remains potentially useful but more model-dependent.

Deep sequence models are outside the primary probe when every observation is a fixed-width row. They require a separate study if the intended input is a raw event or order-book sequence.

### Preprocessing and early stopping

XGBoost can retain `NaN` inputs and learn missing-value branches. The linear diagnostic instead uses training-fitted imputation and scaling, with optional missingness indicators. Positive heavy-tailed quantities such as volume, duration, and trade count may receive a predefined `log1p` transform; signed returns and bounded ratios normally remain signed.

Class balancing and synthetic resampling are not performed across the complete timeline. Natural target prevalence is preserved unless the deployment objective predeclares class weights or resampling. Any such quantities are derived from training only and remain consistent across candidates. More generally, even unsupervised data-dependent preprocessing is fold-local because it can bias cross-validation estimates ([Moscovich and Rosset, 2022](https://doi.org/10.1111/rssb.12537)).

Post-hoc probability calibration is disabled unless the probe contract defines a leakage-safe internal calibration procedure. When enabled, the calibrator is fitted from held-out or cross-fitted predictions produced entirely within the fold-training period. In-sample predictions from the base model and the scored validation period are not valid calibration data.

If early stopping is used, the stopping set is a later subdivision of the fold-training period. After selecting the boosting iteration, preprocessing and the model are refitted on the complete fold-training data using that fixed number of iterations. The scored validation period is never used for early stopping. One fixed random seed is used during optimization; several predefined seeds may be tested later on finalists to measure model randomness.

## Outputs and Interpretation

The evaluation hierarchy preserves raw out-of-sample evidence while exposing compact summaries to the optimizer and selection procedure. A trial summary never replaces its fold, block, or prediction records.

```yaml
AttemptRecord:
  identity: [study_id, proposal_id, bar_type, bar_parameters]
  status: rejected  # allowed: rejected | valid | incomplete
  gate_measurements: {}
  rejection_reason: null

PredictionResult:
  identity: [trial_id, fold_id, prediction_timestamp]
  calendar_block_id: null
  prediction: null
  realized_target: null
  observation_loss: null
  baseline_loss: null

BlockEvaluationResult:
  identity: [trial_id, fold_id, calendar_block_id]
  usable_predictions: null
  primary_loss: null
  baseline_loss: null

FoldEvaluationResult:
  identity: [trial_id, fold_id]
  primary_metrics: {}
  supporting_metrics: {}
  data_availability: {}
  model_diagnostics: {}
  linear_diagnostics: {}

TrialResult:
  identity: [trial_id, bar_type, bar_parameters]
  objective: {}
  temporal_stability: {}
  probability_diagnostics: {}
  data_reliability: {}
  model_robustness: {}
  baseline_comparison: {}
```

The concrete serialization format is an implementation concern, but the hierarchy is methodological: block and fold identities, timestamps, candidate parameters, exclusions, and baseline-paired outcomes must remain recoverable.

??? abstract "Proposed trial-summary fields"

    ```yaml
    identity:
      trial_id: null
      bar_type: null
      bar_parameters: {}
      completed_fold_count: null

    objective:
      mean_validation_log_loss: null

    temporal_stability:
      median_validation_log_loss: null
      std_validation_log_loss: null
      iqr_validation_log_loss: null
      best_fold_log_loss: null
      worst_fold_log_loss: null
      worst_block_log_loss: null

    probability_diagnostics:
      mean_validation_brier_score: null
      overall_calibration_slope: null
      overall_calibration_intercept: null
      mean_roc_auc: null
      mean_large_move_log_loss: null

    data_reliability:
      total_validation_predictions: null
      minimum_fold_observations: null
      mean_label_coverage: null
      minimum_label_coverage: null
      mean_prediction_coverage: null
      minimum_prediction_coverage: null
      minimum_class_count: null

    model_robustness:
      linear_mean_validation_log_loss: null
      xgboost_linear_agreement: null

    baseline_comparison:
      baseline_mean_validation_log_loss: null
      mean_log_loss_improvement: null
      baseline_beating_fold_fraction: null
      baseline_beating_block_fraction: null
    ```

    These fields define the current binary direction profile. Other targets require corresponding target-specific fields while preserving the same prediction–block–fold–trial hierarchy.

### Attempt lifecycle

A proposal rejected before predictive evaluation stores its parameters, available gate measurements, and rejection reason. It does not count toward the valid-trial budget. A proposal that passes preliminary gates but fails a mandatory fold also becomes a rejected attempt, because a valid trial must complete the full declared temporal profile.

The study should distinguish at least three states: `rejected` for a methodological gate failure, `incomplete` for an infrastructure or execution failure, and `valid` for a complete evaluation. Infrastructure failures must not be interpreted as evidence about the candidate. A maximum attempt budget or failure-rate stop is required to prevent an infeasible search from running indefinitely; its value is `TBD`.

### Data-availability measurements

Coverage measurements explain which population produced each score. Counts and rates are recorded separately for training and validation.

| Measurement | Definition or interpretation |
| --- | --- |
| `eligible_observations` | Potential supervised observations before fold-specific exclusions |
| `purged_observations` | Training observations whose label intervals reach validation |
| `purge_rate` | Purged training observations divided by eligible training observations |
| `warmup_observations_removed` | Rows unavailable because required features or adaptive state are not initialized |
| `warmup_loss_rate` | Warm-up removals divided by eligible observations |
| `training_usable_observations` | Final rows used to fit the model after all mandatory exclusions |
| `validation_usable_labeled_observations` | Validation rows with causal features and a valid future target |
| `label_coverage` | Usable labeled validation rows divided by eligible validation rows |
| `predictions_generated` | Validation rows for which inference completed successfully |
| `prediction_coverage` | Generated predictions divided by usable labeled validation rows |
| `class_counts`, `class_proportions` | Target prevalence in training and validation for classification |
| `effective_sample_size` | Dependence-adjusted amount of information; estimator currently `TBD` |
| `missing_observation_rate` | Fraction of observations containing at least one missing feature |
| `missing_rate_per_feature` | Feature-level missingness profile |
| `total_blocks`, `usable_blocks` | Calendar blocks available and blocks meeting the minimum sample rule |
| `insufficient_blocks` | Identifiers and sizes of blocks that cannot support a reliable block score |

Low label coverage indicates a target or data-availability problem; low prediction coverage indicates a preprocessing or inference problem. High mean coverage cannot compensate for a fold with critically low coverage, so both aggregate and worst-fold values are retained.

### Direction-classification fold metrics

For the current binary direction profile, log loss is the primary fold metric. Supporting metrics diagnose different failure modes and do not replace the objective.

| Metric | Role | Interpretation |
| --- | --- | --- |
| `validation_log_loss` | Primary | Proper probability score; lower is better |
| `log_loss_by_calendar_block` | Temporal detail | Exposes concentration of performance in particular periods |
| `validation_brier_score` | Supporting | Probability error with less sensitivity to extreme mistakes than log loss |
| `calibration_slope` | Supporting | Values near one indicate appropriate probability spread |
| `calibration_intercept` | Supporting | Values near zero indicate little systematic probability offset |
| `roc_auc` | Supporting | Ranking quality independent of probability calibration |
| `large_move_log_loss` | Supporting | Reliability on predeclared large absolute movements |
| `pr_auc` | Optional | Useful when the positive event is meaningfully rare |
| `validation_observations` | Reliability | Number of usable predictions underlying the metrics |
| `positive_class_rate` | Context | Prevalence required to interpret classification metrics |

The large-movement definition is fixed in advance, using either a fixed threshold or a threshold estimated from fold-training data. Calibration values are recorded as unavailable when class counts cannot support a stable estimate. The estimator used for calibration slope and intercept is `TBD`.

??? note "Metric interpretation"

    Log loss is highly sensitive to confidently incorrect predictions, whereas Brier score changes more smoothly. ROC-AUC can remain strong when probabilities are poorly calibrated because it evaluates ranking rather than their numerical values. For a rare positive class, the no-skill PR-AUC is approximately the positive-class prevalence; for balanced return direction it may add little beyond log loss and ROC-AUC.

### Model-fitting diagnostics

Each fold also retains training loss, validation loss, their gap, selected boosting iteration, training duration, prediction mean and dispersion, frequency of extreme predictions, and feature missingness. The linear diagnostic stores its candidate loss, baseline loss, fold improvement, and target-specific metrics separately from the primary model.

Observation-level out-of-sample predictions should be retained whenever storage permits. They allow metrics, calendar aggregations, paired baseline differences, and diagnostic plots to be recalculated without retraining the model.

## Validation and Finalist Selection

### Compare against a fixed baseline

After the prediction-anchor contract is resolved, every candidate is evaluated against the same predeclared baseline representation on the same folds, target, prediction population, and probe procedure. Let $L_{\text{baseline}}$ be the baseline trial loss. Mean improvement is

$$
\Delta L
=
L_{\text{baseline}}-L_{\text{trial}}.
$$

A positive $\Delta L$ favors the candidate, zero indicates approximate equality, and a negative value favors the baseline. The comparison also records the fraction of folds and calendar blocks in which the candidate beats the baseline. The exact baseline bar definition and paired-anchor rule are `TBD` and must be frozen before the study; until then, paired baseline improvement is not defined.

### Build a competitive set

The minimum inner loss identifies the numerical leader but does not establish a uniquely superior configuration. Let $L_{\text{best}}$ be the smallest valid trial loss. A trial $k$ enters the competitive set when

$$
L_k\le L_{\text{best}}+\delta,
$$

where $\delta$ is either a predeclared practical tolerance or an uncertainty-based tolerance estimated through a temporally valid block-resampling procedure. Both the tolerance rule and any resampling design must be fixed before outer results are inspected; their concrete definitions are `TBD`.

Within the competitive set, selection uses the full evidence profile:

| Evidence dimension | Preferred behavior |
| --- | --- |
| Temporal stability | Acceptable worst-fold and worst-block loss; improvement across many periods; no dependence on one exceptional interval |
| Data reliability | Adequate observations and class counts in every fold; high label and prediction coverage; few insufficient blocks |
| Probability quality | Brier improvement, reasonable calibration, acceptable large-move behavior, and no repeated extreme-confidence failures |
| Model robustness | Agreement with the linear diagnostic strengthens evidence; disagreement is retained as model-dependence information |
| Parameter robustness | Several neighboring configurations perform similarly rather than one isolated optimum |
| Operational simplicity | Lower complexity and smoother adaptation are preferred when predictive evidence is effectively tied |

Low variability is not automatically preferable. A candidate may vary because it performs exceptionally well in some regimes while still beating the baseline consistently. The relevant risk is material downside instability, not variation by itself.

### Interpret model agreement

| Primary XGBoost probe | Linear diagnostic | Interpretation |
| --- | --- | --- |
| Improves | Improves | Strongest evidence that the representation exposes accessible information |
| Improves | Does not improve | Potentially useful nonlinear information, but greater model dependence |
| Does not improve | Improves | Inspect primary-model capacity, regularization, or overfitting |
| Does not improve | Does not improve | No convincing predictive evidence under the fixed probes |

The scores are not averaged. They answer different robustness questions and may have different scales.

### Prefer plateaus and retain multiple finalists

A broad plateau of near-best configurations is generally more credible than an isolated optimum because small calibration errors or moderate regime changes are less likely to erase its advantage.

The inner study retains the numerical leader, one or more stable near-best configurations, representatives from strong parameter plateaus, and the calibrated baseline. These locked candidates enter outer temporal evaluation. Outer results are not returned to the parameter optimizer and are not repeatedly used to change the competitive-set rule.

The final selection principle is:

> Use mean out-of-sample loss to guide the search, but retain finalists using the complete temporal, probabilistic, structural, data-reliability, and parameter-stability evidence.

## Limitations and Failure Modes

The selected bar is conditional on the deployment contract, historical period, reference stream, target, probe features, model procedure, and baseline. It is evidence for suitability under that evaluation system, not proof of universal superiority.

| Risk | Consequence | Required control |
| --- | --- | --- |
| Frequency mismatch | Ranking confounds representation with update cadence | Reject candidates outside the contract; study other frequencies separately |
| Candidate-specific target or prediction population | Candidates solve different tasks | Use common wall-clock targets and a resolved anchor policy |
| Fold leakage | Validation outcomes influence calibration, preprocessing, labels, or stopping | Fit every learned component on training only and purge crossing labels |
| Selection overfitting | An isolated lucky trial appears optimal | Separate inner, outer, and final data roles; retain competitive sets and plateaus |
| Weak coverage | Strong scores arise from an unrepresentative subset | Enforce per-fold coverage, class-count, and block-sufficiency gates |
| Regime dependence | Average performance hides collapse in particular periods | Preserve block and fold results; examine downside stability |
| Probe dependence | A bar wins because it happens to suit one learner | Retain the fixed linear diagnostic and perform later finalist confirmation |
| Adaptive-state ambiguity | Historical replay differs from deployment | Freeze a causal initialization and boundary-continuation policy |
| Multiple targets or metrics | Post-hoc choice favors a candidate | Predeclare the primary target, loss, and role of every secondary metric |
| Infrastructure failures | Execution problems are misclassified as candidate failures | Separate `incomplete` runs from methodological rejections |

The method evaluates predictive information, not economic value. Transaction costs, latency, turnover, execution feasibility, and risk-adjusted trading outcomes require a later economic-validation contract. Temporal validation also cannot guarantee survival under an unseen regime; it measures historical generalization under causally faithful replay.

## Implementation Notes

The Python optimization layer should expose bar-type-specific search spaces behind a common trial interface. That interface receives the deployment contract, fold definitions, a bar-type configuration, the fixed probe specification, and the validity rules; it returns either a structured rejection or the complete evaluation hierarchy.

The source design assumes that Python operates on already-generated candidate data while also requiring training-only calibration and causal fold reconstruction. The implementation must therefore define one of two boundaries:

- Rust constructs fold-specific bars from event data using parameters and training-derived state supplied by Python; or
- Python receives an interface capable of requesting causal reconstruction from a Rust bar engine.

The chosen boundary, serialization format, cache identity, deterministic replay contract, and state handoff are `TBD`. Pre-generating one globally calibrated candidate series and slicing it into folds is not valid when calibration or adaptive initialization would use future data.

### Optuna search policy

For a study targeting roughly 100 valid trials per parameterized bar type, 30 random startup trials followed by multivariate tree-structured Parzen estimator sampling is a reasonable initial policy, not an established default. Because the objective is log loss, its direction is `minimize`.

```python
from optuna import create_study
from optuna.pruners import NopPruner
from optuna.samplers import TPESampler

sampler = TPESampler(
    n_startup_trials=30,
    multivariate=True,
    seed=42,
)

study = create_study(
    direction="minimize",
    sampler=sampler,
    pruner=NopPruner(),
)

study.enqueue_trial(default_parameters)
study.enqueue_trial(conservative_parameters)
study.enqueue_trial(fast_adaptation_parameters)
```

The orchestration layer continues proposing configurations until the valid-trial target or a separate maximum-attempt limit is reached. Rejected proposals remain visible in the study record, but they do not satisfy the valid-trial target. Exact representation of rejected and incomplete attempts in Optuna is an implementation decision.

Sequential execution gives the clearest reproducibility. If trials run concurrently, `constant_liar=True` can reduce duplicate suggestions, but worker scheduling and reseeding may still alter the exact proposal sequence. Every run records package versions, seeds, data identity, contract identity, and code revision.

### Recommended module boundary

The following conceptual separation keeps methodology decisions explicit without requiring a monolithic automated pipeline:

| Component | Responsibility |
| --- | --- |
| Contract | Frequency, timing, target, coverage, gates, folds, baseline, and scoring policy |
| Candidate factory | Bar-type-specific parameters and causal bar construction requests |
| Calibrator | Training-only frequency matching and adaptive initialization |
| Gate evaluator | Candidate- and fold-level validity decisions with structured reasons |
| Probe evaluator | Fold-local features, targets, preprocessing, models, and predictions |
| Result store | Attempt, prediction, block, fold, and trial records |
| Selector | Competitive set, stability analysis, plateaus, and finalist retention |

These are conceptual responsibilities rather than required class or package names. The public implementation API remains `TBD`.

## References

- [Bergmeir, Hyndman, and Koo (2018), *A Note on the Validity of Cross-Validation for Evaluating Autoregressive Time Series Prediction*](https://doi.org/10.1016/j.csda.2017.11.003)
- [Burman, Chow, and Nolan (1994), *A Cross-Validatory Method for Dependent Data*](https://doi.org/10.1093/biomet/81.2.351)
- [Cawley and Talbot (2010), *On Over-fitting in Model Selection and Subsequent Selection Bias in Performance Evaluation*](https://jmlr.org/papers/v11/cawley10a.html)
- [Cerqueira, Torgo, and Mozetič (2020), *Evaluating Time-Series Forecasting Models*](https://doi.org/10.1007/s10994-020-05910-7)
- [Chen and Guestrin (2016), *XGBoost: A Scalable Tree Boosting System*](https://doi.org/10.1145/2939672.2939785)
- [Fayyaz et al. (2026), *A Frequency-Controlled Comparison of Tick- and Minute-Based Information Bars for Cryptocurrency Markets*](https://arxiv.org/abs/2608.26158)
- [Gneiting and Raftery (2007), *Strictly Proper Scoring Rules, Prediction, and Estimation*](https://doi.org/10.1198/016214506000001437)
- [Grinsztajn, Oyallon, and Varoquaux (2022), *Why Do Tree-Based Models Still Outperform Deep Learning on Typical Tabular Data?*](https://arxiv.org/abs/2207.08815)
- [Gu, Kelly, and Xiu (2020), *Empirical Asset Pricing via Machine Learning*](https://doi.org/10.1093/rfs/hhaa009)
- [Han, Huang, and Wang (2024), *Model Assessment and Selection under Temporal Distribution Shift*](https://proceedings.mlr.press/v235/han24b.html)
- [Moscovich and Rosset (2022), *On the Cross-Validation Bias Due to Unsupervised Preprocessing*](https://doi.org/10.1111/rssb.12537)
- [Patton (2011), *Volatility Forecast Comparison Using Imperfect Volatility Proxies*](https://doi.org/10.1016/j.jeconom.2010.03.034)
- [Racine (2000), *Consistent Cross-Validatory Model-Selection for Dependent Data: hv-Block Cross-Validation*](https://doi.org/10.1016/S0304-4076%2800%2900030-0)
- [Optuna `TPESampler` documentation](https://optuna.readthedocs.io/en/stable/reference/samplers/generated/optuna.samplers.TPESampler.html)
- [Optuna sampler parallelization documentation](https://optuna.readthedocs.io/en/stable/reference/samplers/index.html)
