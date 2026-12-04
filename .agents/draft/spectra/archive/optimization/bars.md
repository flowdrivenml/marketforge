## Overview

```mermaid
flowchart TD
    A["Define deployment task"] --> B["Create candidate bar configurations"]
    B --> C["Training-only threshold calibration"]
    C --> D["Structural validity gates"]
    D --> E["Statistical diagnostics"]
    E --> F["Fixed predictive probes"]
    F --> G["Nested temporal selection"]
    G --> H["OOS candidate comparison"]
    H --> I["Stable finalist set"]
    I --> J["Joint feature-model confirmation"]
    J --> K["Untouched final test"]
    K --> L["Approved bar configuration"]
```

The objective is not to find a universally best bar. No such bar is established by current research.

The objective is:

> Find the bar type and parameter region that produces a structurally valid, predictively useful and temporally stable market representation for a specified deployment task.

The optimization and validation procedure described here operates in Python on already-generated candidate bar data.

## Optimization Philosophy

Bar optimization contains two distinct problems:

```text
Bar calibration
    ↓
Make different bar families operationally comparable

Bar selection
    ↓
Determine which comparable representation is most useful
```

### Frequency-Matched Parameter Calibration

Calibration sets the threshold parameter for each bar family so that candidates produce approximately the same number of bars. This separates the effect of **bar type** from the effect of **sampling frequency**. For a desired average bar duration \(\Delta_{\text{bar}}\), the target number of bars per active market period is: $$ N^* = \frac{T_{\text{active}}}{\Delta_{\text{bar}}} $$ For a five-minute target resolution: $$ N^* = \frac{24 \times 60}{5} = 288 $$ bars per day in a continuous market, or: $$ N^* = \frac{6.5 \times 60}{5} = 78 $$ bars per 6.5-hour session. Python then estimates comparable threshold parameters from the training period: $$ \text{Tick threshold} \approx \frac{\operatorname{median}(\text{trades per period})}{N^*} $$ $$ \text{Volume threshold} \approx \frac{\operatorname{median}(\text{volume per period})}{N^*} $$ $$ \text{Notional threshold} \approx \frac{\operatorname{median}(\text{notional per period})}{N^*} $$ For example, if the training period contains a median of 144,000 trades per day: $$ \frac{144{,}000}{288}=500 $$ The frequency-matched tick-bar parameter is therefore approximately 500 trades per bar. Range, CUSUM, imbalance and run-bar parameters are calibrated numerically to reach a similar bar-production range. Exact equality is unnecessary because event-driven bars should still produce more bars during active periods and fewer during quiet periods. Calibration therefore defines threshold parameters for fair comparison; it does not determine predictive optimality. Bar families can first be compared at a matched frequency, after which sampling frequency and internal parameters such as half-life, `min_ticks` and `tolerance` can be optimized separately.

### Bar Selection

Selection asks:

> Among candidates operating at a comparable sampling frequency, which bar representation produces the strongest and most stable out-of-sample prediction?

This requires:

- a declared deployment task;
- common prediction moments;
- common wall-clock targets;
- fixed probe features;
- fixed probe models;
- chronological out-of-sample evaluation.


## Define the Operational Sampling Frequency

Bar optimization assumes that a prediction is made whenever a completed bar becomes available.

The deployment contract therefore defines one required average interval between completed bars:

```text
target_average_bar_duration_ms
```

For example:

```text
target_average_bar_duration_ms: 300_000
```

Time bars close exactly at this interval. Activity, flow and price-movement bars close at irregular times but must be calibrated to approximately the same average frequency.

The target frequency is fixed before optimization and is not itself optimized. Otherwise, differences in predictive performance could come from sampling more or less frequently rather than from the bar construction.

## Define Bar Sampling Methods

A bar is a sampling and aggregation method that converts the continuous market-event stream into a sequence of observations. Each method defines a different market clock and a rule for closing the current bar.

| Sampling family | Bar types | Bar closes when |
|---|---|---|
| Calendar-time sampling | Time bars | A fixed amount of clock time passes |
| Activity sampling | Tick, volume and notional bars | A fixed amount of market activity accumulates |
| Signed-flow sampling | Tick, volume and notional imbalance/run bars | Directional flow exceeds an adaptive expectation |
| Price-movement sampling | Range and directional-change bars | Price movement reaches a defined threshold |

Each bar type has its own parameter space:

| Bar type | Main parameters |
|---|---|
| Time bars | Time interval |
| Tick bars | Number of trades |
| Volume bars | Traded-volume threshold |
| Notional bars | Traded-value threshold |
| Imbalance bars | Expected bar size, expectation half-life, minimum/maximum ticks, tolerance and clipping |
| Run bars | Expected run size, expectation half-life, minimum/maximum ticks and tolerance |
| Range bars | Price-range threshold and maximum duration |
| Directional-change bars | Directional threshold, overshoot rule and maximum duration |

A candidate is one complete bar configuration:

```text
bar type:          volume
target frequency:  approximately one bar per 5 minutes
threshold:         100,000 units
```

or:

```text
bar type:              tick imbalance
target frequency:      approximately one bar per 5 minutes
expectation half-life: 100
minimum ticks:         50
maximum ticks:         2,000
tolerance:             0.20
```

The optimizer compares many such configurations:

```text
sampling method
×
target frequency
×
method-specific parameters
```

Frequency calibration first makes the configurations approximately comparable. Structural gates remove unsuitable candidates. Fixed predictive probes and temporal validation then determine which sampling methods and parameter regions preserve the most useful information for the declared deployment task.

## Bar Frequency Is an Operational Contract

Target bar frequency is a mandatory deployment requirement, not an optimization parameter. It defines the market resolution, information-update rate and trading cadence the bars must support.

For example:

```text
Operational contract:
target average duration: approximately 5 minutes
allowed deviation: predefined tolerance
required prediction coverage: predefined minimum
maximum duration: predefined limit
```

Every sampling method must be calibrated to satisfy this contract:

```text
Time bars:      5-minute interval
Tick bars:      threshold calibrated to the required frequency
Volume bars:    threshold calibrated to the required frequency
Notional bars:  threshold calibrated to the required frequency
Imbalance bars: parameters calibrated to the required frequency
```

Event-driven bars are not required to last exactly five minutes. They may close faster during active markets and slower during quiet markets, but their overall production rate and duration distribution must remain within the contractual limits.

Frequency must remain fixed because changing it changes the problem itself. Longer bars may obtain better statistical or predictive scores by removing noise and creating smoother data, while failing the required update speed. Shorter bars may create more observations while introducing noise and higher operational costs. Comparing such candidates would mix bar quality with a different trading cadence.

Therefore:

```text
Contractually fixed:
target bar frequency
allowed frequency deviation
duration limits
prediction coverage

Optimized:
sampling method
method-specific parameters
```

A candidate that cannot satisfy the frequency contract is invalid and is rejected before predictive evaluation. Different target frequencies represent different deployment contracts and must be evaluated in separate optimization runs.

Frequency matching is also necessary because unequal bar counts can change apparent rankings between sampling methods:

[Fayyaz et al. — A Frequency-Controlled Comparison of Information Bars (2026)](https://arxiv.org/abs/2608.26158)


## Choose Probe Features and Targets

Predictions are made whenever a completed candidate bar becomes available.

This section defines:

```text
What information does the probe model receive?
What future outcome does the probe model predict?
```

The selections should reflect the intended use of the bars. The following feature families and targets are recommendations, not hardcoded requirements. Users may define any compatible causal features and future targets.

### Choose Probe Features

Probe features should represent the information expected to matter in the eventual application.

| Intended use | Possible probe features |
|---|---|
| Price behaviour | Returns, ranges, momentum and causal volatility |
| Market activity | Volume rate, trade rate, duration and activity changes |
| Order flow | Signed volume, flow imbalance, intensity and absorption |
| Market depth | Spread, book imbalance, depth shape and available liquidity |
| Execution | Spread, available depth, price impact and adverse movement |

A price-and-activity probe may include:

```text
last completed-bar return
high-low range
bar duration
volume per unit of time
trades per unit of time
signed-volume imbalance
one or two causal lags
```

A depth-oriented application may additionally include:

```text
spread
top-of-book imbalance
depth at selected levels
depth concentration
liquidity withdrawal and provision
```

The probe does not need to remain universally minimal. It should be sufficiently representative of the intended application without becoming a complete search over all available feature variants.

Within one bar study, the selected feature definitions and parameters remain fixed for every candidate. Their calculated values will differ because the underlying bars differ.

The user remains free to choose:

```text
included feature families
specific feature definitions
fixed feature parameters
number of causal lags
allowed transformations
```

These probe features are temporary measuring instruments. The complete feature bank is optimized separately after retaining the strongest bar candidates.

### Choose Probe Targets

Probe targets should represent the future outcome relevant to the intended application.

| Intended use | Possible probe target |
|---|---|
| Directional prediction | Future fixed-horizon return direction |
| Return prediction | Future fixed-horizon return |
| Risk prediction | Future fixed-horizon realized volatility |
| Liquidity prediction | Future spread, depth or price-impact change |
| Trading classification | Common fixed-time barrier outcome |

For a fixed future horizon $H$, the logarithmic return target is:

$$
r_{t,H} = \log\left(\frac{m_{t+H}}{m_t}\right)
$$

The corresponding direction target is:

$$
y_{t,H} =
\begin{cases}
1, & \text{if } r_{t,H} > 0 \\
0, & \text{otherwise}
\end{cases}
$$

Future realized variance calculated from a common reference grid is:

$$
RV_{t,H} = \sum_{j=1}^{J(H)} r_{t,j}^{2}
$$

Here, $J(H)$ is the number of reference-grid returns contained within horizon $H$.

The framework may support other target definitions, but every target must specify:

```text
future horizon
reference price or market variable
sampling method
estimator
transformation
classification or regression form
```

All candidates must predict the same target definition over the same fixed wall-clock horizon.

Do not use candidate-dependent targets such as:

```text
next 5 bars
next 10 bars
volatility calculated from each candidate’s own future bars
candidate-specific barrier horizons
```

Different bar candidates may represent different amounts of real time. Candidate-dependent targets would therefore change the prediction problem together with the bar representation.

Target prices and future-volatility returns should come from one common reference stream, such as the mid-price or another predefined market series, rather than from each candidate’s native future bars.

The user may select one or several probe targets. When several are used, their role should be declared in advance rather than selecting whichever target favours a candidate afterward.

These are temporary labels used to compare bar representations. Final CUSUM, triple-barrier, volatility-scaling and other production-label parameters are optimized separately later.


## Optimize Each Bar Type Separately

Each parameterized bar type should have its own optimization study because different sampling methods have different parameter spaces.

```text
Imbalance bars → expectation and adaptation parameters
Run bars       → run and adaptation parameters
Range bars     → movement and duration parameters
```

Do not mix bar type with its internal parameters in one search. An early strong result from one family could concentrate the search there before other families are explored sufficiently.

Simple bars such as time, tick, volume and notional bars usually require only calibration to the predefined frequency contract and direct evaluation.

The process is therefore:

```text
Optimize parameters within each bar type separately
        ↓
Retain several strong and stable configurations per type
        ↓
Compare all finalists using the same deployment contract
```

This separates two questions:

> Which parameters work best within each bar type?

> Which optimized bar type provides the best representation?


## Separate Parameter Selection From Bar-Type Comparison

The same data should not be used both to optimize each bar type and to decide which optimized bar type is best.

Use two evaluation levels:

```text
Inner evaluation
    → optimize parameters within each bar type
    → select a stable configuration for each type

Outer evaluation
    → lock the selected configurations
    → compare bar types on unseen data
```

For bar type $b$ with parameter configuration $\theta$, the inner score is:

$$
S_{\mathrm{inner}}(b,\theta)
$$

It is used to search the parameter space and select a stable configuration:

$$
\hat{\theta}_b
=
\operatorname{SelectStable}
\left(
S_{\mathrm{inner}}(b,\theta)
\right)
$$

The outer score then evaluates the locked configuration on data that did not influence its selection:

$$
S_{\mathrm{outer}}(b)
=
S_{\mathrm{outer}}
\left(
b,\hat{\theta}_b
\right)
$$

The probe features, targets, model and scoring metric remain the same at both levels. What changes is the data:

```text
Inner data → parameter selection
Outer data → bar-type comparison
```

Simple bars without internal parameters do not require an inner search. After frequency calibration, they enter the outer comparison directly.

The complete process is:

```text
Imbalance-bar parameter search ──→ locked imbalance candidate
Run-bar parameter search       ──→ locked run candidate
Range-bar parameter search     ──→ locked range candidate
Calibrated simple bars         ──→ locked simple candidates
                                         ↓
                              Common outer evaluation
                                         ↓
                              Compare bar representations
```

Any decision influenced by the outer results turns the outer data into selection data. An additional untouched period is then required for the final reported performance.

Detailed construction of the chronological inner and outer periods, including purging and embargo, is defined later under temporal validation.




## Balance Exploration and Exploitation

Each bar-type study must first explore its parameter space broadly and only then concentrate on promising regions.

```text
Exploration  → test substantially different configurations
Exploitation → investigate promising parameter regions more densely
```

Beginning exploitation too early can make a lucky configuration attract most later trials. Therefore, use a relatively large random startup phase and never select a bar from one isolated winning trial.

### Optuna Implementation

For approximately 100 trials per bar type, a reasonable starting configuration is:

```python
from optuna.samplers import TPESampler
from optuna.pruners import NopPruner

sampler = TPESampler(
    n_startup_trials=30,
    multivariate=True,
    seed=42,
)

study = optuna.create_study(
    direction="maximize",
    sampler=sampler,
    pruner=NopPruner(),
)

study.optimize(objective, n_trials=100)
```

This gives approximately:

```text
First 30 trials  → broad random exploration
Next 70 trials   → TPE-guided exploration and exploitation
```

`multivariate=True` allows TPE to model interacting parameters jointly, which is useful when parameters such as expectation half-life, minimum ticks and maximum duration depend on one another.

Known reference configurations should also be evaluated explicitly:

```python
study.enqueue_trial(default_parameters)
study.enqueue_trial(conservative_parameters)
study.enqueue_trial(fast_adaptation_parameters)
```

Avoid aggressive pruning initially. Early temporal results may be weak even when the complete candidate is useful, so every structurally valid trial should normally complete its evaluation.

After optimization, do not automatically select `study.best_trial`. Prefer a parameter region containing several nearby configurations that show:

```text
strong scores
small sensitivity to parameter changes
consistent temporal performance
acceptable structural diagnostics
```

An isolated winning trial should be treated as suspicious until confirmed on untouched data.

For parallel execution, `constant_liar=True` can reduce duplication between simultaneously running trials. Exact reproducibility is easier with sequential execution because Optuna reseeds parallel workers. See the official documentation for [TPESampler](https://optuna.readthedocs.io/en/stable/reference/samplers/generated/optuna.samplers.TPESampler.html) and [sampler parallelization](https://optuna.readthedocs.io/en/stable/reference/samplers/index.html).

Structurally rejected configurations remain part of the study record and consume an attempted trial, but they do not consume the target budget of fully evaluated valid candidates.

## Reject Unusable Bar Candidates

Before predictive evaluation, remove candidates that cannot satisfy the deployment contract or provide enough usable data. These are hard pass/fail requirements, not optimization scores.

A candidate that passes every requirement continues to predictive evaluation. A candidate that fails any mandatory requirement is rejected with the recorded reason.

### Data Availability Requirements

Check:

```text
sufficient total bars
complete required historical coverage
no unexpected periods without bars
acceptable missing-value rate
acceptable warm-up loss

sufficient prediction observations 
acceptable labeled-observation coverage 
sufficient observations for every target class 
sufficient observations in every temporal fold 
adequate effective sample size after label overlap
```

Producing more bars is not automatically better. The candidate only needs to provide enough usable observations for the intended training and evaluation process.

Adaptive bars may require a warm-up period before their expectations become stable. Reject candidates whose warm-up removes an unacceptable portion of the available history.


Record the label-coverage ratio: $$ \text{Label coverage} = \frac{\text{usable labeled observations}} {\text{eligible prediction observations}} $$ For example: ```text 10,000 candidate bars 50 usable labeled observations label coverage = 0.5% ``` Such a candidate is normally unsuitable even though it produces many bars, because the probe model cannot be trained or evaluated reliably. For classification targets, also record: ```text class counts class proportions minority-class count class proportions within each temporal fold ``` The labels do not need to be perfectly balanced. Real market events may genuinely be rare. However, every required class must contain enough observations to train the model and calculate a meaningful out-of-sample score. For continuous targets, examine: ```text number of non-missing targets target variance target quantiles frequency of near-zero values extreme-value concentration target distribution within each temporal fold ``` A continuous target does not have classes to balance, but it can still be nearly constant or dominated by a few extreme observations. These requirements are applied after feature warm-up, target construction, missing-value removal and boundary purging. A candidate is rejected if too few usable observations remain for reliable temporal evaluation.

### Duration Requirements

Check:

```text
median duration
p75 duration
p95 duration
p99 duration
maximum duration
frequency of extremely short bars
frequency of extremely long bars
```

A candidate may satisfy the required average frequency while still producing unacceptable duration tails.

For example:

```text
Target average duration:  approximately 5 minutes
Median duration:           4.8 minutes
p95 duration:             18 minutes
p99 duration:              2 hours
```

Although the typical duration is acceptable, the p99 duration may make the candidate too stale for the intended deployment.

Extremely short bars can also be unsuitable because they may create:

```text
nearly duplicated observations
strong temporal dependence
excessive microstructure noise
unacceptable update frequency
computational bursts
```

All duration limits come from the deployment contract. Different deployment tasks therefore use different acceptance limits.

The result of this stage is:

```text
Candidate
    ↓
Data and duration requirements
    ↓
Pass → continue to predictive evaluation
Fail → reject and record the reason
```

Checks requiring temporal folds, common prediction anchors or effective sample-size estimates are applied later, after those validation concepts have been introduced.

## Describe Surviving Candidates

After removing unusable candidates, calculate a statistical profile for every remaining bar configuration.

| Diagnostic group | Measurements |
|---|---|
| Return dependence | Return autocorrelation and variance ratios |
| Distribution shape | Skewness, kurtosis and tail behaviour |
| Variance behaviour | Heteroskedasticity and volatility clustering |
| Sampling behaviour | Duration autocorrelation and duration distribution |
| Production behaviour | Bar-count distribution across calendar periods |

These diagnostics identify warning signs and help explain later predictive results. For example:

```text
strong negative return autocorrelation
→ possible bid–ask bounce or oversampling

persistent long durations
→ possibly slow adaptation to falling activity

extreme kurtosis
→ a small number of observations may dominate results

unstable bar counts
→ representation may depend strongly on market regime
```

Diagnostics do not normally determine which candidate is best:

```text
lowest autocorrelation
most normal returns
smallest kurtosis
highest entropy
```

does not necessarily mean:

```text
most useful market representation
```

A candidate may preserve valuable predictive information precisely because its returns are dependent, asymmetric or heavy-tailed. Diagnostic measurements therefore remain outside the primary optimization score and are used to interpret the predictive and temporal-validation results.

If a diagnostic represents a predefined unacceptable condition, it must be expressed as a hard requirement in **Reject Unusable Bar Candidates** rather than introduced afterward as an informal reason to reject a result.




## How One Valid Trial Is Evaluated


Before predictive evaluation, the study proposes one complete parameter configuration for the current bar type.

A proposal is not yet considered a valid trial:

```text
Candidate proposal
        ↓
Generate or load candidate bars causally
        ↓
Apply all mandatory gates
        ├── Fail → rejected attempt
        └── Pass → valid trial
                         ↓
                 Full diagnostics
                         ↓
                 Predictive evaluation
                         ↓
                    Trial score
```

Mandatory gates include both general structural requirements and any fold-level sufficiency requirements needed for temporal evaluation.

A rejected attempt does not enter predictive evaluation and does not count toward the required valid-trial budget. Store only its parameters, rejection reason and available gate measurements.

A valid trial represents one complete parameter configuration within one fixed bar type. For example:

```text
Study: tick imbalance bars

Trial parameters:
    expectation_half_life
    minimum_ticks
    maximum_ticks
    initial_expected_size
    tolerance
```

Full statistical diagnostics and predictive results are calculated only for valid trials.

All gates, diagnostics and predictive evaluations must use only the historical information allowed by the current temporal-validation layer. Future outer data cannot influence whether a proposal is accepted or how its trial score is calculated.

The valid trial asks:

> When this exact bar configuration is evaluated repeatedly through historical time, does it improve the fixed probe task relative to the baseline?

## What Changes and What Remains Fixed

Only the parameters belonging to the studied bar type change between trials.

| Candidate-specific                               | Fixed for the complete study              |
| ------------------------------------------------ | ----------------------------------------- |
| Method-specific bar parameters                   | Target average bar duration               |
| Calibrated threshold implied by those parameters | Structural requirements                   |
| Resulting bar timestamps and contents            | Probe features and feature parameters     |
| Resulting diagnostic measurements                | Probe target and fixed wall-clock horizon |
|                                                  | Primary probe model and model parameters  |
|                                                  | Loss function                             |
|                                                  | Temporal-fold construction                |
|                                                  | Purging rule                              |
|                                                  | Calendar aggregation block                |
|                                                  | Baseline bar representation               |

If features, labels, models or validation periods change between trials, the study no longer measures only the effect of the bar configuration.

## Evaluate the Trial Through Walk Forward temporal validation

Every valid trial is evaluated with **temporal validation**.

Temporal validation means repeatedly returning to an earlier historical moment and asking:

> Using only the information available at this moment, how would this bar configuration perform during the period that follows?

```mermaid
flowchart TD
    A["Choose a historical checkpoint"] --> B["Use only data before that checkpoint"]
    B --> C["Calibrate, preprocess and fit"]
    C --> D["Predict the following unseen period"]
    D --> E["Store out-of-sample performance"]
    E --> F["Advance the checkpoint and repeat"]
    F --> A
```

For example:

| Historical evaluation | Available training data | Following unseen period |
|---|---|---|
| 1 | January–March | April |
| 2 | February–April | May |
| 3 | March–May | June |
| 4 | April–June | July |

Each row is one historical simulation:

```text
Past information
        ↓
Fit the evaluation system
        ↓
Predict the immediate future
        ↓
Record the result
```

When the historical clock advances, a previously unseen period may become available for later training. This imitates how the system would actually operate through time.

The bar parameters belonging to the trial remain the same across these evaluations. Calibration, preprocessing and the probe model may be refitted using the information available at each historical checkpoint.

The procedure produces several genuinely out-of-sample results:

```text
April result
May result
June result
July result
      ↓
Temporal performance profile
```

This profile reveals:

```text
average predictive performance
variation through time
worst historical period
fraction of successful periods
improvement relative to the baseline
```

Randomly mixing past and future observations would not reproduce historical deployment and could allow future market conditions to influence training.

Later, each individual past-to-future simulation will be called a **temporal fold**. The complete framework applies temporal evaluation at two levels:

```text
Inner temporal folds
    → help select bar parameters

Outer temporal folds
    → test whether the complete selection process generalizes
```

#### Why Temporal Validation Was Chosen

Financial data are ordered, dependent and often nonstationary. Volatility, liquidity, activity and general market behaviour change through time, so the conditions observed during model training may differ from those encountered later.

Random cross-validation mixes observations from different historical periods. This may allow training data from later market conditions to influence predictions evaluated on earlier conditions. Even when direct label leakage is absent, such evaluation does not accurately reproduce how the system will operate in production.

Temporal validation preserves the actual direction of deployment. The system is fitted using only information available at a particular historical moment and is then evaluated on the period that follows.

This method tests three important properties:

- **Causality:** training always occurs before evaluation.
- **Out-of-sample prediction:** scores come from observations unavailable during fitting.
- **Temporal stability:** the same trial is evaluated through several historical market conditions.

Temporal validation does not prove that a candidate will survive every possible future regime. It provides evidence that the candidate repeatedly survived historical changes without using future information.

Research supporting this choice includes:

- [Cerqueira, Torgo and Mozetič — Evaluating Time-Series Forecasting Models (2020)](https://doi.org/10.1007/s10994-020-05910-7) compare several performance-estimation methods. Their experiments indicate that out-of-sample methods preserving temporal order provide more reliable estimates in realistic nonstationary settings.

- [Han, Huang and Wang — Model Assessment and Selection under Temporal Distribution Shift (2024)](https://proceedings.mlr.press/v235/han24b.html) study model evaluation when data distributions change through time and develop rolling-window methods for estimating future generalization performance.

- [Bergmeir, Hyndman and Koo — A Note on the Validity of Cross-Validation for Evaluating Autoregressive Time-Series Prediction (2018)](https://doi.org/10.1016/j.csda.2017.11.003) show that ordinary cross-validation may be valid under restricted autoregressive conditions with uncorrelated errors. Those conditions should not be assumed automatically for adaptive market bars, overlapping financial targets and changing market conditions.

Temporal validation is therefore used because it most closely reproduces the real question:

> If the complete system had been fitted using only information available at a historical moment, how would it have performed immediately afterward?

Purging, inner folds and outer folds do not replace temporal validation. They are additional controls applied inside this chronological evaluation framework.

## Configure the Inner Historical Replay

The inner temporal configuration defines how historical data is divided into repeated training and validation periods.

It answers:

> How much past information may each trial use, how much future data must it predict, and how does the evaluation move forward through history?

These settings are fixed for the complete bar study and remain identical for every valid trial.

| Parameter | Meaning |
|---|---|
| `training_history_policy` | Whether training uses a fixed recent window or all available history |
| `training_window_ms` | Length of the training period when using a rolling policy |
| `validation_window_ms` | Length of the unseen future period evaluated in each fold |
| `fold_step_ms` | How far the historical checkpoint advances between folds |
| `minimum_inner_folds` | Minimum number of historical evaluations required for a valid trial |
| `minimum_predictions_per_fold` | Minimum usable validation predictions required after warm-up and missing-value removal |

A configuration may look like:

```text
training_history_policy:      rolling
training_window_ms:           7_776_000_000
validation_window_ms:           604_800_000
fold_step_ms:                   604_800_000
minimum_inner_folds:                      8
minimum_predictions_per_fold:           500
```

This means:

```text
Use the previous 90 days for training.
Evaluate the following 7 days.
Advance forward by 7 days.
Require at least 8 completed folds.
Require at least 500 usable predictions in every fold.
```

### Rolling Training History

A rolling policy always uses a fixed amount of recent history:

```text
Fold 1: January–March  → validate April
Fold 2: February–April → validate May
Fold 3: March–May      → validate June
```

Old observations eventually leave the training set. This is appropriate when production will train using only recent market history.

For a rolling policy, `training_window_ms` is required.

### Expanding Training History

An expanding policy retains all previously available history:

```text
Fold 1: January–March → validate April
Fold 2: January–April → validate May
Fold 3: January–May   → validate June
```

This is appropriate when production will continuously accumulate training data.

For an expanding policy, `training_window_ms` is unnecessary because the training period begins at the earliest permitted timestamp and grows after every fold.

### Validation Window and Fold Step

`validation_window_ms` defines how much unseen future data is evaluated in one fold.

It is different from the probe target horizon:

```text
target_horizon_ms:
how far into the future one prediction looks

validation_window_ms:
how long the complete evaluation period lasts
```

For example:

```text
target_horizon_ms:      900_000
validation_window_ms:   604_800_000
```

Each prediction looks 15 minutes ahead, while the trial is evaluated over an entire 7-day validation period.

`fold_step_ms` defines how far the evaluation moves before creating the next fold.

The usual default is:

```text
fold_step_ms = validation_window_ms
```

This creates consecutive, non-overlapping validation periods. A smaller step creates overlapping validation periods and may cause the same future observations to be evaluated repeatedly.

### Validity Requirements

A trial must complete at least `minimum_inner_folds` so its score represents several historical conditions rather than one favourable period.

Every fold must also retain at least `minimum_predictions_per_fold` usable validation predictions. If any mandatory fold requirement fails, the candidate is rejected and does not count toward the valid-trial budget.

Purging rules, calendar-block aggregation and baseline comparison are configured in their corresponding sections because they control leakage and scoring rather than the historical replay itself.

## Purge Training Labels That Reach Into Validation

A feature row is observed at time $t_i$, but its label may require future prices until a later time $T_i$.

For example:

```text
Feature time:             10:00
Label uses prices until:  10:30
Validation begins:        10:15
```

Although the feature belongs to the training period, its label contains market information from the validation period. Training the model on this row would therefore expose it indirectly to part of the period that is supposed to remain unseen.

The solution is **purging**: remove training observations whose label intervals overlap the validation interval.

If the validation interval is $[V_0,V_1]$, purge training observation $i$ whenever:

$$
[t_i,T_i]\cap[V_0,V_1]\neq\varnothing
$$

For strictly forward validation, training is entirely before validation. The practical rule is therefore:

$$
T_i \geq V_0
\quad\Longrightarrow\quad
\text{remove training observation } i
$$

```text
Training observations
───────────────────────────────────────
                         ├── safe label ──┤

                              ├──── overlapping label ────┤
                                                         ↑
                                                  validation begins

Safe observation        → keep
Overlapping observation → purge
```

#### Why Purging Is Necessary

Without purging, the model can learn from labels calculated using prices that occur inside validation. The validation features may still be unseen, but the validation market outcomes are no longer completely unseen.

This can produce:

```text
artificially low validation loss
inflated predictive scores
incorrect bar rankings
selection of parameters that will not survive deployment
```

The problem becomes more important when:

```text
prediction horizons are long
observations are created frequently
labels overlap heavily
triple-barrier labels have variable ending times
```

For a fixed 30-minute target, observations near the end of training may simply be removed according to that horizon. For triple-barrier labels, every observation can end at a different time, so purging must use the actual label-ending time recorded for each row.

#### What Purging Does Not Mean

Purging does not:

```text
remove the underlying bars
remove validation observations
reject the complete bar candidate
eliminate every overlap inside the training set
```

It only removes training rows whose target calculation crosses the train–validation boundary.

Labels that overlap one another entirely inside training create dependence and reduce effective sample size, but they do not directly reveal validation outcomes. That is a related statistical issue, not the specific leakage addressed by boundary purging.

If too few training observations remain after purging, the candidate may then fail the fold-sufficiency requirement.

#### Apply the Same Rule to Every Candidate

Different bar candidates close at different times, so their label intervals will also differ.

For every candidate and temporal fold:

1. Construct the candidate’s prediction observations.
2. Record each observation’s feature time and label-ending time.
3. Identify the beginning of validation.
4. Remove training observations whose labels reach validation.
5. Fit preprocessing and the probe model using the remaining training rows.
6. Evaluate on validation.

The purging rule remains fixed across the study, even though the exact rows removed may differ between candidates.

#### Purging Versus Embargo

These are related but distinct operations:

| Method | What it removes | Purpose |
|---|---|---|
| Purging | Training observations whose label intervals overlap validation | Removes direct leakage through label construction |
| Embargo | An additional buffer of observations adjacent to a held-out period | Reduces a separately identified dependency near the boundary |

In ordinary forward validation:

```text
past training → future validation
```

there are no training observations after validation within the same fold. Consequently, purging the end of training is normally the essential operation.

Embargo becomes more relevant when a cross-validation design allows training observations after the held-out period, as in purged K-fold or combinatorial purged cross-validation. It may also be justified when a known dependency persists beyond the label interval.

An embargo should therefore have an explicit reason and duration. It should not be added automatically as an arbitrary safety margin.

#### Scientific Background

The terms **purging** and **embargo** were popularized for financial machine learning by Marcos López de Prado. The broader idea—excluding observations near validation boundaries when data are temporally dependent—appeared earlier in the statistical literature on block cross-validation.

- [Burman, Chow & Nolan (1994) — A Cross-Validatory Method for Dependent Data](https://doi.org/10.1093/biomet/81.2.351) introduces h-block cross-validation, which removes observations surrounding held-out data to reduce dependence between training and validation.

- [Racine (2000) — Consistent Cross-Validatory Model-Selection for Dependent Data: hv-Block Cross-Validation](https://doi.org/10.1016/S0304-4076(00)00030-0) develops a related validation procedure for dependent observations.

- [Bergmeir, Hyndman & Koo (2018) — A Note on the Validity of Cross-Validation for Evaluating Autoregressive Time Series Prediction](https://doi.org/10.1016/j.csda.2017.11.003) explains when ordinary cross-validation can or cannot remain valid for time-dependent prediction problems.

- [Cerqueira, Torgo & Mozetič (2020) — Evaluating Time Series Forecasting Models](https://doi.org/10.1007/s10994-020-05910-7) compares temporal evaluation methods and finds that order-preserving out-of-sample methods are particularly important under non-stationarity.

The precise rule needed here is simpler than a complete purged cross-validation framework:

> Before fitting a probe model, remove every training observation whose label uses any market information belonging to the validation period.

## Preprocess Data and Fit the Predictive Probe

After fold construction and label purging, each candidate is evaluated using the same preprocessing and model-fitting procedure.

```text
Purged fold data
      ↓
Clean and transform training inputs
      ↓
Apply the fitted transformations to validation
      ↓
Train the fixed probe model
      ↓
Predict the unseen validation period
      ↓
Calculate validation loss
```

Any deterministic causal transformation may be performed before splitting:

```text
logarithmic returns
volume or trades per unit of time
predefined log1p transformations
bounded imbalance ratios
causal feature lags
```

Any transformation estimated from the data must be fitted inside the current training fold:

```text
imputation values
winsorization limits
scaling parameters
feature selection or PCA
probability calibration
early-stopping iteration
model fitting
```

The fitted transformation is then applied unchanged to validation. Even unsupervised preprocessing performed on the complete dataset can bias validation results: [Moscovich and Rosset (2022)](https://doi.org/10.1111/rssb.12537).

### Missing Values and Outliers

Invalid or infinite values are converted to missing values or cause the observation to be rejected. Targets are never imputed.

```text
backward filling                        → prohibited
causal forward filling                  → allowed only for persistent state variables
maximum staleness                       → predefined
age since last observation              → retained as a feature
missingness indicator                   → optional when absence is informative
```

XGBoost can retain `NaN` inputs and learn how missing observations should traverse each tree. This is usually preferable to unconditional imputation: [Chen and Guestrin (2016)](https://doi.org/10.1145/2939672.2939785).

Legitimate financial extremes should not be removed automatically. If clipping is required for erroneous or explosive values, estimate the limits from training data and apply the same limits to validation. Do not silently clip the target because this changes the prediction task.

### Model-Specific Preprocessing

| Operation | XGBoost probe | Linear diagnostic |
|---|---|---|
| Missing inputs | Preserve `NaN`; optional missing flags | Training-median imputation and missing flags |
| Scaling | Normally unnecessary | Fit scaling on training data |
| Winsorization | Optional | Often useful for unstable extremes |
| Nonlinear transformations | Only when economically meaningful | Often useful for heavy-tailed variables |
| Feature interactions | Learned by trees | Must be explicitly defined |

Positive heavy-tailed variables such as volume, duration and trade count may use a predefined `log1p` transformation. Returns and bounded imbalance ratios can normally remain signed and unscaled.

Do not balance classes or apply SMOTE across the complete timeline. Preserve the natural target distribution unless the deployment objective explicitly requires class weights. Any weights or resampling must be derived from training data only and remain consistent across candidates.

## Primary Probe Model

For fixed-width tabular bar features, use a moderately regularized GPU XGBoost model as the primary probe:

```text
shallow trees
low learning rate
row and feature subsampling
minimum-child constraints
L2 and optional L1 regularization
fixed model procedure across candidates
CUDA histogram training
```

XGBoost is suitable because bar, flow, volatility and depth features may interact nonlinearly. Tree ensembles also remain strong on medium-sized tabular datasets: [Grinsztajn, Oyallon and Varoquaux (2022)](https://arxiv.org/abs/2207.08815). Financial evidence likewise shows that nonlinear interactions can improve return prediction, although the study concerns monthly equities rather than intraday bars: [Gu, Kelly and Xiu (2020)](https://doi.org/10.1093/rfs/hhaa009).

The available GPU increases evaluation throughput but does not justify greater model complexity. Effective sample size remains limited by temporal dependence and overlapping labels.

### Linear Diagnostic

Also store the score from a fixed regularized model:

```text
classification → regularized logistic regression
regression     → ridge or elastic-net regression
```

The linear model is a diagnostic rather than the optimization objective:

```text
XGBoost score → tests nonlinear predictive usefulness
Linear score  → tests whether the information is simply and robustly accessible
```

Agreement between both models strengthens the evidence. An XGBoost-only winner may still be valid, but the conclusion is conditional on a nonlinear learning pipeline.

Deep neural networks are unnecessary for the primary probe when every observation is a fixed-width feature row. Sequence models should be studied separately if the eventual input consists of raw order-book or event sequences.

## Hyperparameters and Early Stopping

Probe-model settings should remain fixed across bar trials. A separate model search inside every trial would increase selection noise and could make a candidate win because of favorable model tuning rather than better bars. This form of selection overfitting is examined by [Cawley and Talbot (2010)](https://jmlr.org/papers/v11/cawley10a.html).

If early stopping is used, its monitoring data must come from inside the training period:

```text
Fold training period
    ├── earlier fitting portion
    └── later early-stopping portion

Fold validation period
    └── used only for the final trial score
```

After selecting the boosting iteration, refit the preprocessing and model on the complete fold-training data using that number of iterations. Never early-stop on the validation period whose score is used to rank bar candidates.

Use one fixed random seed during optimization. Repeat training with several predefined seeds only for the strongest finalists to measure sensitivity to model randomness.

## Target-Aligned Loss

The loss function must match the probe target:

| Target                     | Primary loss                                    |
| -------------------------- | ----------------------------------------------- |
| Return direction           | Log loss                                        |
| Multiclass barrier outcome | Multiclass log loss                             |
| Expected return            | Mean squared error                              |
| Conditional median return  | Mean absolute error                             |
| Return quantile            | Pinball loss                                    |
| Future realized variance   | QLIKE or a predefined transformed-variance loss |

For classification, record Brier score and calibration diagnostics alongside log loss. Proper scoring rules evaluate the quality of predicted probabilities rather than only hard classifications: [Gneiting and Raftery (2007)](https://doi.org/10.1198/016214506000001437).

For volatility prediction, the volatility proxy and loss must be fixed across candidates. QLIKE is particularly relevant when realized variance is an imperfect proxy for latent volatility: [Patton (2011)](https://doi.org/10.1016/j.jeconom.2010.03.034).

The resulting score measures:

> Under one fixed preprocessing and learning procedure, how well does this bar configuration support prediction of the declared future target on unseen data?

You should **not average their scores**, because their losses may have different scales and meanings. Keep them separately:

| XGBoost result | Linear result | Interpretation                                                      |
| -------------- | ------------- | ------------------------------------------------------------------- |
| Strong         | Strong        | Strongest evidence; signal survives model choice                    |
| Strong         | Weak          | Useful nonlinear structure, but model-dependent                     |
| Weak           | Strong        | Simple signal that XGBoost may be overfitting or failing to exploit |
| Weak           | Weak          | No convincing predictive value                                      |
| Unstable       | Stable        | Prefer caution; complex-model result may be noise                   |
|                |               |                                                                     |


## Fold Evaluation Result for Direction Classification

A fold evaluation stores the out-of-sample evidence produced by one trained model on one unseen validation period.

The bar type and parameters belong to the parent trial, so the fold only needs `trial_id` to identify them.

```text
FoldEvaluationResult:
    trial_id
    fold_id

    Data:
        validation_observations
        positive_class_rate

    Primary:
        validation_log_loss
        log_loss_by_calendar_block

    Supporting:
        validation_brier_score
        calibration_slope
        calibration_intercept
        roc_auc
        large_move_log_loss

    Optional for imbalanced targets:
        pr_auc
```

### `validation_observations`

The number of usable predictions in the validation period.

```text
More observations:
    metric estimates are generally more reliable

Too few observations:
    log loss, calibration and AUC may be unstable
```

### `positive_class_rate`

The proportion of validation labels belonging to class `1`.

```text
positive_class_rate = 0.50 → approximately balanced
positive_class_rate = 0.05 → positive event is rare
```

This is not a model-performance metric. It provides the context needed to interpret the other metrics.

### `validation_log_loss`

The primary fold metric. It measures how much probability the model assigned to the outcomes that actually occurred.

```text
lower is better
zero is perfect
confidently incorrect predictions receive large penalties
```

For a true positive label:

```text
prediction 0.90 → small penalty
prediction 0.50 → moderate penalty
prediction 0.01 → very large penalty
```

This is the value later used when calculating the complete trial score.

### `log_loss_by_calendar_block`

The same log loss calculated separately for each predefined calendar block:

```text
Monday    → 0.64
Tuesday   → 0.67
Wednesday → 0.91
```

This shows whether the average fold result was stable or whether one period performed exceptionally well or badly. The block series is later used for temporal-stability analysis and uncertainty estimation.

### `validation_brier_score`

The average squared difference between the predicted probability and the actual label.

```text
lower is better
zero is perfect
```

It measures probability quality like log loss, but it punishes extreme mistakes less aggressively.

```text
Log loss:
    highly sensitive to confidently incorrect predictions

Brier score:
    smoother measurement of general probability error
```

If both improve over the baseline, the result is less likely to depend only on a few extreme predictions.

### `calibration_slope`

Measures whether the probabilities are too aggressive or too cautious.

```text
slope ≈ 1 → appropriate confidence
slope < 1 → probabilities are generally too extreme
slope > 1 → probabilities are generally too cautious
```

For example, a model producing many predictions near `0.05` and `0.95` when reality behaves closer to `0.30` and `0.70` will usually have a slope below `1`.

### `calibration_intercept`

Measures whether the model systematically predicts the positive outcome too often or too rarely.

```text
intercept ≈ 0 → no systematic probability offset
intercept > 0 → positive outcomes occur more often than predicted
intercept < 0 → positive outcomes occur less often than predicted
```

The ideal calibration values are:

```text
calibration_slope     ≈ 1
calibration_intercept ≈ 0
```

Calibration estimates may be unreliable when a fold contains very few observations from either class. In that case, record them as unavailable rather than forcing a value.

### `roc_auc`

Measures whether the model ranks positive observations above negative observations.

```text
1.0 → perfect ranking
0.5 → approximately random ranking
0.0 → completely reversed ranking
```

ROC-AUC ignores the exact probability values. A model can therefore have good ROC-AUC but poor log loss if it ranks observations correctly while being badly calibrated or overconfident.

It answers:

> Does the model order the opportunities correctly, even if its probabilities are imperfect?

### `large_move_log_loss`

Log loss calculated only for observations followed by large absolute returns.

```text
All observations → validation_log_loss
Large movements  → large_move_log_loss
```

The definition of a large movement must be fixed before evaluation, for example using a return threshold or a quantile estimated from training data only.

This diagnostic answers:

> Does the model remain reliable during the market movements that matter most economically?

It does not affect the primary trial score unless explicitly declared in advance.

### `pr_auc`

Keep PR-AUC only when the positive class is meaningfully rare, such as:

```text
large upward movement
downside event
volatility spike
liquidity collapse
barrier hit
```

Higher values are better. Its no-skill baseline is approximately the positive-class rate:

```text
positive-class rate = 5%
no-skill PR-AUC     ≈ 0.05
```

For approximately balanced return-direction labels, PR-AUC usually adds limited information beyond log loss and ROC-AUC, so it can be omitted.

### Fold Data-Availability Diagnostics

These measurements do not evaluate prediction quality. They determine whether the fold contains enough usable and representative data for its predictive metrics to be trusted.

Record counts and rates separately for training and validation.

```text
DataAvailability:
    Training:
        eligible_observations
        purged_observations
        purge_rate
        warmup_observations_removed
        warmup_loss_rate
        usable_observations
        class_counts
        class_proportions

    Validation:
        eligible_observations
        warmup_observations_removed
        usable_labeled_observations
        label_coverage
        predictions_generated
        prediction_coverage
        class_counts
        class_proportions

    Missingness:
        observations_with_missing_features
        missing_observation_rate
        missing_rate_per_feature

    Calendar blocks:
        total_blocks
        usable_blocks
        insufficient_blocks
```

#### `eligible_observations`

The number of potential supervised observations before fold-specific exclusions.

```text
Training:
    candidate bar closes inside the training period

Validation:
    candidate bar closes inside the validation period
```

This is the starting population from which usable observations are created.

#### `purged_observations`

The number of training observations removed because their future label intervals overlap the validation period.

```text
Training observation:   10:00
Label ends:              10:30
Validation begins:       10:15

Result:
    purge the training observation
```

Purging applies to training observations, not validation observations.

Also record:

$$
\text{Purge rate}
=
\frac{\text{Purged training observations}}
{\text{Eligible training observations}}
$$

An unusually high purge rate may indicate that the target horizon is too long relative to the training window or that observations are excessively dense and overlapping.

#### `warmup_observations_removed`

The number of observations that cannot be used because the required features are not initialized yet.

For example:

```text
feature requires 100 historical observations
first 99 observations cannot produce that feature
```

Also record:

$$
\text{Warm-up loss rate}
=
\frac{\text{Warm-up observations removed}}
{\text{Eligible observations}}
$$

Large warm-up loss may leave insufficient effective history inside short rolling-training windows.

#### `usable_observations`

The final number of training observations available after:

```text
feature warm-up
label construction
boundary purging
mandatory missing-data rules
other predefined exclusions
```

This is the number of observations actually used to fit the model.

Use an explicit name:

```text
training_usable_observations
```

#### `usable_labeled_observations`

The number of validation observations containing:

```text
available causal features
a valid future label
a valid prediction target
```

These are the observations on which validation metrics can be calculated.

Use:

```text
validation_usable_labeled_observations
```

#### `label_coverage`

The proportion of eligible validation observations that receive a usable label:

$$
\text{Label coverage}
=
\frac{\text{Usable labeled validation observations}}
{\text{Eligible validation observations}}
$$

Example:

```text
Eligible validation observations:       10,000
Usable labeled observations:              9,200
Label coverage:                             92%
```

Low label coverage can make a candidate appear successful because it is evaluated only during a small or unusually easy subset of the validation period.

#### `predictions_generated`

The number of validation observations for which the trained model successfully produces a prediction.

Normally:

```text
predictions_generated
=
validation_usable_labeled_observations
```

A difference indicates a problem in preprocessing, feature handling or model inference.

#### `prediction_coverage`

The proportion of usable labeled observations that receive a model prediction:

$$
\text{Prediction coverage}
=
\frac{\text{Predictions generated}}
{\text{Usable labeled validation observations}}
$$

Prediction coverage should normally be close to `100%`.

```text
Low label coverage:
    target or data availability problem

Low prediction coverage:
    feature-processing or model-inference problem
```

#### `class_counts`

For directional classification, record the number of observations belonging to each class separately for training and validation.

```text
Training:
    negative labels
    positive labels

Validation:
    negative labels
    positive labels
```

Example:

```text
Training:
    negative: 8,100
    positive: 7,900

Validation:
    negative: 2,300
    positive:   100
```

The model may have enough total observations while the validation metrics remain unreliable because one class is nearly absent.

#### `class_proportions`

Record the corresponding proportions:

$$
\text{Positive-class proportion}
=
\frac{\text{Positive observations}}
{\text{All labeled observations}}
$$

Class proportions help interpret:

```text
log loss
ROC-AUC
PR-AUC
calibration
```

Large changes between training and validation may indicate a genuine market-regime change, not necessarily a data error. They should therefore be recorded rather than automatically corrected.

`target_quantiles` are unnecessary for the current directional-classification probe. They belong to continuous regression targets.

#### `observations_with_missing_features`

The number of observations containing at least one missing feature value.

Also record:

```text
missing_observation_rate
missing_rate_per_feature
```

Example:

```text
observations with any missing feature:  12%
depth_imbalance missing:                 8%
spread missing:                          6%
bar_return missing:                      0%
```

Missing observations are not necessarily removed. XGBoost can handle `NaN` values, while the linear diagnostic can use training-fitted imputation.

The purpose of this measurement is to detect candidates whose predictive performance depends heavily on missingness patterns.

#### `total_blocks`

The number of predefined calendar blocks contained in the validation period.

```text
Validation period: one month
Calendar block:    one day
Total blocks:      approximately 30
```

#### `usable_blocks`

The number of calendar blocks containing enough usable labeled predictions to calculate a reliable block loss.

#### `insufficient_blocks`

Calendar blocks that contain fewer observations than the predefined minimum.

Record:

```text
insufficient_block_count
insufficient_block_identifiers
observations_per_block
```

A fold with many insufficient blocks may produce an apparently valid average score while failing to represent the complete validation period.

### Fold-Sufficiency Decision

Before fitting the model, require:

```text
enough usable training observations
enough usable validation labels
minimum observations in each required class
acceptable label coverage
acceptable prediction coverage
enough usable calendar blocks
acceptable warm-up and purge loss
```

If these requirements fail, the fold cannot produce a reliable predictive result. The proposed bar configuration is recorded as a rejected attempt rather than a completed trial.

### Model-Fitting Diagnostics

```text
training loss
validation loss
training–validation gap
selected boosting iteration
training duration
prediction mean
prediction standard deviation
frequency of extreme predictions
feature missingness
```

### Linear-Model Diagnostic

```text
linear_candidate_loss
linear_baseline_loss
linear_fold_improvement
linear target-specific metrics
```

The linear result remains separate from the primary XGBoost result.

### Out-of-Sample Predictions

```text
trial identifier
fold identifier
prediction timestamp
calendar-block identifier
predicted value or probability
realized target
observation loss
baseline loss
```

These predictions should be retained because later metrics can be recalculated from them.

### Fold Evaluation Result

```text
FoldEvaluationResult:
    primary XGBoost result
    target-specific metrics
    calendar-block results
    data-availability measurements
    model-fitting diagnostics
    linear-model diagnostics
    out-of-sample predictions
```

Several fold-evaluation results are later combined into one trial result:

```text
FoldEvaluationResult 1
FoldEvaluationResult 2
FoldEvaluationResult 3
        ↓
TrialResult
```


## Aggregate Fold Results and Select Trial Finalists

One trial represents one complete bar-parameter configuration evaluated across every chronological fold.

```text
One bar configuration
        ↓
FoldEvaluationResult 1
FoldEvaluationResult 2
FoldEvaluationResult 3
        ↓
TrialResult
```

The individual fold and calendar-block results must be preserved. The trial summary does not replace them; it provides the scalar objective and convenient diagnostics used to compare trials.

### Calculate the Trial Objective

Within every fold, first average validation log loss inside the predefined calendar blocks:

$$
L_f
=
\frac{1}{B_f}
\sum_{b=1}^{B_f}L_{f,b}
$$

Then give every fold equal weight:

$$
L_{\text{trial}}
=
\frac{1}{F}
\sum_{f=1}^{F}L_f
$$

Where:

```text
L_f,b     = validation log loss in calendar block b of fold f
L_f       = average validation log loss for fold f
L_trial   = mean validation log loss for the complete trial
```

The optimizer receives only:

```text
trial_objective = mean_validation_log_loss
direction       = minimize
```

Supporting metrics remain outside the optimization objective.

### Preserve the Evaluation Hierarchy

Store results at several levels:

```text
TrialResult
    → one summary per valid bar configuration

FoldEvaluationResult
    → one record per trial and temporal fold

BlockEvaluationResult
    → one record per trial, fold and calendar block

PredictionResult
    → optional observation-level out-of-sample predictions
```

A compact trial summary should contain:

```text
TrialResult:
    Identity:
        trial_id
        bar_type
        bar_parameters
        completed_fold_count

    Objective:
        mean_validation_log_loss

    Temporal stability:
        median_validation_log_loss
        std_validation_log_loss
        iqr_validation_log_loss
        best_fold_log_loss
        worst_fold_log_loss
        worst_block_log_loss

    Probability diagnostics:
        mean_validation_brier_score
        overall_calibration_slope
        overall_calibration_intercept
        mean_roc_auc
        mean_large_move_log_loss

    Data reliability:
        total_validation_predictions
        minimum_fold_observations
        mean_label_coverage
        minimum_label_coverage
        mean_prediction_coverage
        minimum_prediction_coverage
        minimum_class_count

    Model robustness:
        linear_mean_validation_log_loss
        xgboost_linear_agreement

    Baseline comparison:
        baseline_mean_validation_log_loss
        mean_log_loss_improvement
        baseline_beating_fold_fraction
        baseline_beating_block_fraction
```

The baseline improvement is:

$$
\text{Mean log-loss improvement}
=
L_{\text{baseline}}
-
L_{\text{trial}}
$$

```text
positive → candidate beats baseline bars
zero     → approximately equal
negative → baseline bars perform better
```

### Do Not Select the Minimum Score Automatically

The trial with the smallest mean log loss is the numerical leader, but it is not automatically the most trustworthy candidate.

For example:

| Trial | Mean log loss | Worst fold | Baseline-beating folds |
|---|---:|---:|---:|
| A | `0.640` | `0.890` | `60%` |
| B | `0.645` | `0.690` | `90%` |

Trial A has the better average score, but Trial B is much more stable. The small average advantage of Trial A may come from one fortunate period or an isolated parameter configuration.

The correct procedure is therefore:

```text
Find the lowest mean validation log loss
        ↓
Create a competitive set near the best result
        ↓
Examine temporal stability and data reliability
        ↓
Examine parameter-neighbourhood stability
        ↓
Retain several credible finalists
        ↓
Apply the predefined outer evaluation
```

### Create a Competitive Set

Let $L_{\text{best}}$ be the lowest trial log loss. Retain trials satisfying:

$$
L_k
\leq
L_{\text{best}}+\delta
$$

Where $\delta$ is a predefined practical tolerance or an uncertainty-based tolerance estimated from temporally valid block resampling.

This avoids treating economically negligible score differences as proof that one configuration is superior.

```text
Best trial loss:       0.640
Tolerance:             0.010
Competitive set:       all valid trials with loss ≤ 0.650
```

The tolerance rule must be defined before inspecting the final outer results.

### Examine Temporal Stability

Within the competitive set, prefer candidates showing:

```text
small difference between mean and median loss
acceptable worst-fold and worst-block loss
low downside instability
improvement in most folds
improvement in many calendar blocks
no collapse during large movements
no dependence on one unusually successful period
```

Stability remains a diagnostic and selection criterion rather than part of the optimizer’s scalar objective.

Do not automatically prefer the smallest standard deviation. A candidate may vary because some periods are unusually profitable while still beating the baseline consistently. The critical question is whether variation includes material underperformance.

### Examine Data Reliability

A strong score is not convincing when based on weak coverage.

Prefer candidates with:

```text
enough observations in every fold
adequate observations in both classes
high label coverage
high prediction coverage
few insufficient calendar blocks
acceptable warm-up and purge losses
```

Reject or deprioritize candidates whose apparent advantage comes from avoiding difficult periods or producing predictions only on a narrow subset of the timeline.

### Examine Probability Quality

A low log loss should be supported by:

```text
Brier-score improvement
calibration slope reasonably close to 1
calibration intercept reasonably close to 0
acceptable large-move log loss
absence of repeated extreme-confidence failures
```

ROC-AUC may confirm useful ranking, but it cannot replace log loss because it ignores probability calibration.

### Examine Model Dependence

XGBoost produces the primary optimization score. The linear model provides a separate robustness diagnostic.

```text
XGBoost improves and linear improves:
    strong evidence that the bars expose accessible information

XGBoost improves and linear does not:
    potentially useful nonlinear information
    result is more model-dependent

Linear improves and XGBoost does not:
    inspect XGBoost capacity, regularization or overfitting

Neither improves:
    insufficient predictive evidence
```

Do not average the XGBoost and linear scores.

### Prefer Parameter Plateaus

Inspect whether strong performance occurs across a neighborhood of similar parameters.

```text
Robust plateau:
    many nearby configurations perform similarly well

Isolated optimum:
    one configuration performs extremely well
    nearby configurations perform poorly
```

A broad plateau is usually more credible because small estimation errors or market changes are less likely to destroy its advantage.

When several trials are effectively tied, prefer:

```text
more stable temporal performance
higher data and label coverage
simpler parameterization
slower and smoother adaptation
lower operational complexity
a broad region of strong neighboring parameters
```

### Retain Multiple Finalists

Do not force the inner study to declare one unquestionable winner.

Retain:

```text
the numerical leader
one or more stable near-best configurations
representatives from strong parameter plateaus
the calibrated baseline
```

These finalists enter the predefined outer temporal evaluation. Outer results must not be returned to the optimizer or repeatedly used to modify the selection rule.

The final principle is:

> Use mean out-of-sample log loss to guide the search, but select finalists using the complete temporal, probabilistic, structural and parameter-stability evidence.












