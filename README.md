<div align="center">

**[Documentation](https://flowdrivenml.github.io/marketforge/)** · **[Quick Start](https://flowdrivenml.github.io/marketforge/getting-started/quickstart/)** · **[Roadmap](ROADMAP.md)** · **[Releases](https://github.com/flowdrivenml/marketforge/releases)**

<img src="docs/content/assets/branding/logo.png" alt="MarketForge — Overengineering the art of losing money efficiently" width="95%">

**An open-source workshop for building, testing, and deploying trading robots.**

[![Latest release](https://img.shields.io/github/v/release/flowdrivenml/marketforge?sort=date&color=ba4319&labelColor=161411)](https://github.com/flowdrivenml/marketforge/releases)
[![Python](https://img.shields.io/badge/Python-3.12%2B-ba4319?logo=python&logoColor=white)](forge/pyproject.toml)
[![Rust](https://img.shields.io/badge/Rust-2024-ba4319?logo=rust&logoColor=white)](engine/Cargo.toml)
![Linux](https://img.shields.io/badge/Linux-975217?logo=linux&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-975217?logo=apple&logoColor=white)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-ba4319?logo=postgresql&logoColor=white)

</div>

![Forge interactive workspace showing market coverage, storage, and recent runs](docs/content/assets/images/tui.png)

The goal is to build a robot once, test it on recorded market events, and deploy the same logic on live feeds. Today, you can turn archived trades and order book updates into ordered Parquet datasets with one recipe, then inspect them in Python.

The [interactive Forge workspace](https://flowdrivenml.github.io/marketforge/workflows/forge-tui/) brings together historical pipelines, market discovery, acquisition, datasets, the instrument catalogue, run history, and configuration.

## Current capabilities

- Discover and acquire historical trades and L2 order-book data from supported exchange archives. Register external recordings in supported formats.
- Normalize and merge market events with the Rust Engine, with optional quote conversion on supported platforms.
- Run reusable historical recipes from the CLI or TUI, register verified outputs, and inspect retained execution evidence.
- Discover datasets and read selected events in Python with Jupyter, Arrow, and Polars.

## Explore your data in Python

After running the Quick Start, find the merged files in a notebook.

```python
from forge.datasets import MarketData

market = MarketData()
catalog = market.discover(metadata_only=True)
matches = catalog.find(exchange="bybit", symbol="BTCUSDT", operation="merge")
display(matches.summary())
```

Choose the publication from your run and paste its directory path. To find it, inspect the matching publication in Forge and use the directory containing its `manifest.json`.

```python
publication = market.open(input("Merged publication directory: ").strip())
display(publication.streams())
trades = publication.query(data_type="trades")
display(trades.head(10, columns=["event_timestamp_ns", "instrument_id"]))
```

[Python setup](https://flowdrivenml.github.io/marketforge/research/getting-started/) · [Dataset discovery](https://flowdrivenml.github.io/marketforge/research/discovery/) · [Jupyter notebooks](https://flowdrivenml.github.io/marketforge/research/notebooks/) · [Querying](https://flowdrivenml.github.io/marketforge/research/querying/) · [Python API](https://flowdrivenml.github.io/marketforge/research/python-api/)

## Project status

Historical workflows are operational. Current work focuses on live feeds and the handoff from historical data to live events. Spectra feature engineering and optimization, machine learning, backtesting, paper trading, and robot deployment are [planned](ROADMAP.md).

## License

[Apache License, Version 2.0](LICENSE).
