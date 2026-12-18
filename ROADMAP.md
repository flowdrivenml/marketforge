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

## Verified local workflows

| Area | Available today | Remaining acceptance |
| --- | --- | --- |
| Live and recording | Typed trade processing, book synchronization and bounded recovery, collector persistence, health reports and [offline startup](docs/content/workflows/offline-live.md) | Native coverage and complete generated lifecycle validation |
| Spectra | Exact trade bars, imbalances, candle geometry, price grids, liquidity changes, cross-market prices and causal arrival estimates | Broader research hypotheses and their independent evaluation |
| Research | [Jupyter projects](docs/content/research/getting-started.md), reusable templates, exact Data selections, [persistent Optuna studies and explicit registration](docs/content/research/studies.md) | Independent reproduction requires the original inputs, source and environment |
| Simulation | [Local replay and paper execution](docs/content/research/replay.md) with one spot goal, reservations, fees, latency and uncertainty | Strategy-specific risk policies and venue acceptance |
| Static composition | [Builder](workshop/builder/README.md) plans, generated diagnostics, versioned artifacts, Conformance and optional compiler controls | Wider selection, topology and lifecycle review, representative training and measurements |
| Optimization | Offline trial ownership, controlled evidence checks and isolated host configuration rehearsal | Independent measured validation on designated hardware before promotion |
| Forge | [Interactive workspace](docs/content/workflows/forge-tui.md) for projects, datasets, studies, results, components, verification history, plans, builds and releases | Remote monitoring requires a verified service |
| Linux deployment | [Release rehearsal](docs/content/workflows/rehearsal.md), compatibility checks, inert generated packages, interruption recovery and rollback | Real VM enrollment, systemd readiness and generated service acceptance |

## Development priorities

1. Preserve financial identity, continuity, reproducibility and ownership across the historical, research and Live workflows.
2. Review Builder selection, execution topology and complete-instance acceptance after Spectra integration. Evaluate native bindings only for a demonstrated workload need.
3. Validate representative compiler, runtime and host candidates under separately approved measurement protocols. Synthetic checks make no performance claim.
4. Keep remote service acceptance, native acquisition and each trading environment behind their separate operational approvals.

Open technical feedback and feature proposals in [GitHub Issues](https://github.com/flowdrivenml/marketforge/issues).
