# Research & Analysis

Use Python to discover historical outputs, inspect their provenance, and read the events needed for your research. The public entry point is `forge.datasets.MarketData`. It provides read-only access to normalized, merged, and converted Parquet data.

1. [Set up Python](getting-started.md) and preview the output of the historical Quick Start.
2. [Explore the Jupyter notebooks](notebooks.md) or [discover and open datasets](discovery.md).
3. [Inspect metadata and schemas](inspection.md), [select logical streams](streams.md), and [inspect physical partitions](partitions.md).
4. [Build a bounded query](querying.md) and choose [Arrow or Polars](arrow-polars.md) for the values you need.
5. [Replay exact trades or a simulated order](replay.md) through a managed Rust engine.
6. [Reopen a reviewed selection](reviewed-selection.md) in a second kernel and compare registered trials.

Use the [Python API reference](python-api.md) for supported arguments and return types. For operational dataset management and verification, see the [Forge dataset workflow](../workflows/inspection/datasets.md).
