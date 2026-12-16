# MarketForge Roadmap

MarketForge is a local, configuration-driven workshop for trading robots. The goal is to assemble a robot from reusable components, test it on recorded market events, and deploy it without rewriting its decision logic.

## Completed historical milestones

| Milestone | Status |
| --- | --- |
| Market catalogue and archive acquisition | Operational across Binance, Bybit, OKX, Bitget, and Gate.io, with provider-dependent coverage |
| External data registration | Operational for supported formats and profiles |
| Historical normalization and merge | Operational for supported sources and profiles, with canonical event data, specification evidence, and ordered Parquet outputs |
| Historical pipeline orchestration | Operational from one recipe through archive discovery, managed raw registration, normalization, merge, output verification, and publication registration |
| Optional quote conversion | Operational for supported routes and reference inputs, with verified output indexing |
| Workflow and dataset inspection | CLI and interactive Forge workspace for recipe execution, retained run reports, and publication inspection |
| Research access | Dataset discovery, exact Arrow reads, and lazy Polars queries for compatible fields |

The [historical pipeline guide](https://flowdrivenml.github.io/marketforge/workflows/pipeline/) describes the operational workflow and its prerequisites.

## Current development priorities

1. **Live stream integration and reliability.** Develop reusable Workshop components for ingestion, streaming normalization, order-book integrity and recovery. Compose them in the new Live executable independently of the archived prototype. Verify lifecycle controls, monitoring, reconnects, and failure recovery.
2. **Historical-to-live bootstrap.** Bridge historical data and buffered live observations with an independent rolling Parquet collector. Verify continuity, reconstruction, computational state initialization and seamless transition into live operation.
3. **Historical coverage and usability.** Expand source and profile coverage, improve external data registration, and refine workflow diagnostics and run recovery.

## Planned development

| Phase | Direction |
| --- | --- |
| Spectra financial feature engineering | Reusable historical and live computations for order flow, liquidity, volume structure, cross-market relationships, and event-driven sampling |
| Spectra optimization | Reproducible parameter search, experiment tracking, and out-of-sample evaluation |
| Research and ML laboratory | Local Jupyter projects, reusable templates, backtesting, model evaluation and explicit experiment registration |
| Computational integration | Efficient Python and Rust interoperability, reusable computational workloads and optional native bindings |
| Robot optimization | Reproducible Optuna studies, component selection, execution topology optimization and hardware-specific performance evaluation |
| Interactive Forge workspace | Integrated management of research, components, robot configurations, builds, execution history, monitoring and diagnostics |
| Trading robot engineering | Static robot composition, simulation, paper trading, order execution, lifecycle management and risk controls |
| Remote deployment | Workstation builds, Linux target compatibility, verified release transfer, systemd supervision, health monitoring and rollback |

Open technical feedback and feature proposals in [GitHub Issues](https://github.com/flowdrivenml/marketforge/issues).
