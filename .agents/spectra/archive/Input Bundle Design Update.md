The input design has changed.

Previously, Rust was expected to consume one fully merged trade/depth event stream.

This is no longer the preferred physical layout.

`mlfindgen` will instead use a deterministic preprocessed bundle containing three stream views:

```text
Prepared Bundle
│
├── trades/
│   ├── part_0001
│   ├── part_0002
│   └── ...
│
├── depth/
│   ├── part_0001
│   ├── part_0002
│   └── ...
│
└── merged/
    ├── part_0001
    ├── part_0002
    └── ...
```

Each view is already preprocessed and ordered before Rust consumes it.

The purpose is to avoid forcing every calculation to scan irrelevant events.

```text
Trade-only calculations
    ↓
Trades stream

Depth-only calculations
    ↓
Depth stream

Trade + depth calculations
    ↓
Merged stream
```

For example, if a dataset contains:

```text
1 million trade events
100 million depth events
```

a trade-only feature should not need to scan and ignore the 100 million depth records.

The three views represent the same deterministic market history but are optimized for different calculation requirements.

Bar boundaries remain shared across the calculation system.

Feature planning determines automatically which input view each calculation requires.

Core rule:

```text
Use the narrowest stream that contains all information required by the calculation.

Do not make trade-only or depth-only features consume the full merged stream unnecessarily.
```