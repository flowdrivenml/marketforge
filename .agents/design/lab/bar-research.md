# MarketForge Lab — Bar research, backtesting and ML

Working outline · Open for revision as the first studies develop.

Start with regular OHLCV bars. Use the same execution and accounting assumptions to compare a rule-based strategy with a model-driven strategy. Let the experiments determine which modules are worth keeping.

## Where work lives

| Location | Intended use |
|---|---|
| `workspace/research/<project>/notebooks/` | Questions, experiments, Optuna objectives, plots and conclusions |
| `workspace/research/<project>/src/` | Helpers shared by notebooks in this project |
| `forge/datasets/` | Existing dataset discovery and access |
| `forge/features/` | Candidate home for reusable feature calculations |
| `forge/lab/` | Reusable Python research and evaluation tools |
| `workspace/experiments/<project-id>/` | Study history, run outputs and reusable intermediate data |

Consider Rust in `engine/src/lab/` for measured bottlenecks and Workshop for components shared with Live.

## Areas to explore

- **Data** — Bar construction, calendars, gaps, resampling and information availability.
- **Research** — Features, targets, sampling and preprocessing.
- **ML** — Temporal validation, training and out-of-sample predictions.
- **Backtesting** — Signals, position sizing, execution costs and portfolio accounting.
- **Evaluation** — Baselines, metrics, robustness, visualization and reporting.
- **Experiments** — Parameter search, caching, comparison and explicit result registration.

## Study template

Copy this section into a notebook and adapt it to the investigation.

| Question | Notes |
|---|---|
| What hypothesis are we testing, and against which baseline? | TBD |
| Which instruments, bar intervals, dates and data versions? | TBD |
| What is known at decision time? When can the order fill? | TBD |
| Which features, targets and model or trading rules? | TBD |
| Which periods are used for fitting, selection and final evaluation? | TBD |
| Which sizing, fees, slippage and intrabar assumptions? | TBD |
| What varies across trials? Which computations can be reused? | TBD |
| Which metrics and robustness checks determine the conclusion? | TBD |
| What did we learn? Which results or helpers are worth keeping? | TBD |

## First comparison

Run a simple rule and a walk-forward model through the same simulator. Check that changing future bars leaves earlier decisions intact. Reuse out-of-sample predictions across threshold and cost experiments when those changes leave the predictions valid.

