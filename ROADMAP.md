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
2. **Historical-to-live bootstrap.** Complete the handoff from historical initialization to live observations. Verify compatible state, event ordering, gap handling, and recovery at that boundary.
3. **Historical coverage and usability.** Expand source and profile coverage, improve external data registration, and refine workflow diagnostics and run recovery.

## Planned development

| Phase | Direction |
| --- | --- |
| Spectra financial feature engineering | Reusable historical and live computations for order flow, liquidity, volume structure, cross-market relationships, and event-driven sampling |
| Spectra optimization | Reproducible parameter search, experiment tracking, and out-of-sample evaluation |
| Research and ML laboratory | Feature and model evaluation, experiment workflows, and backtesting |
| Trading robot engineering and deployment | Robot assembly, simulation, monitoring, and paper trading, followed by order execution and risk controls for deployment |

Open technical feedback and feature proposals in [GitHub Issues](https://github.com/flowdrivenml/marketforge/issues).
