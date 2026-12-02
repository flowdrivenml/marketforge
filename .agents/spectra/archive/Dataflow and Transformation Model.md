## Purpose

This document defines the core dataflow categories used by `mlfindgen` and how transformations interact with them.

The model separates:

1. Source streams.
2. Derived structural streams.
3. Continuous statistical transforms.
4. Bar-window reducers.
5. Completed bar streams.
6. Post-bar transforms.

---

## Core Model

```text
                    SOURCE STREAMS

                Trades        Depth
                   │            │
                   └─────┬──────┘
                         ▼

              DERIVED STRUCTURAL STREAMS

              Withdrawal
              Provision
              Absorption
              Visible Depth
              Spread
              ...

                         │
             ┌───────────┴────────────┐
             │                        │
             ▼                        ▼

   CONTINUOUS STATISTICAL       BAR-WINDOW REDUCERS
       TRANSFORMS

   EWMA                         footprint
   rolling mean                 bar volume
   entropy                      withdrawal sum
   intensity                    provision map
   burstiness                   absorption map
   ...

             │                        │
             │                        │
             └───────────┬────────────┘
                         ▼
                      BAR CLOSE
                         │
             ┌───────────┴────────────┐
             │                        │
             ▼                        ▼
        snapshot states          finalize reducers
             │                        │
             └───────────┬────────────┘
                         ▼

                  COMPLETED BAR STREAM
                         │
                         ▼

              POST-BAR TRANSFORMS

              bar returns
              bar volatility
              bar-duration stats
              bar autocorrelation
              ...
```

---

## 1. Source Streams

Source streams are ordered external market observations.

Examples:

```text
Trades
Depth
Liquidations
Open Interest
Funding
```

They contain raw or preprocessed market data and should not contain feature-specific logic.

---

## 2. Derived Structural Streams

Derived structural streams are deterministic transformations of one or more upstream streams.

Examples:

```text
Depth
  ↓
Visible Depth
Spread
Midprice
```

```text
Trades + Depth
      ↓
Withdrawal
Provision
Absorption
```

Derived streams represent reusable market structure.

They should be calculated once and shared by downstream consumers.

Example:

```text
                         ┌── burstiness
                         ├── intensity
Withdrawal stream ───────┼── entropy
                         └── bar reducer
```

---

## 3. Continuous Statistical Transforms

Continuous transforms maintain persistent statistical state over a stream.

Examples:

```text
EWMA
rolling mean
rolling variance
entropy
burstiness
intensity
asymmetry
```

Example:

```text
Withdrawal
    ↓
Rolling Mean
    ↓
persistent state
```

These states continue across bar boundaries.

At bar close, their current value may be sampled:

```text
continuous state
       ↓
    bar close
       ↓
    snapshot
```

The same statistical transform should be reusable across compatible streams.

Example:

```text
Trades      ──► RollingMean
Withdrawal  ──► RollingMean
Provision   ──► RollingMean
Absorption  ──► RollingMean
```

---

## 4. Bar-Window Reducers

Bar-window reducers summarize observations belonging only to the current bar.

Examples:

```text
Trade stream       ──► spatial footprint
Trade stream       ──► bar volume
Withdrawal stream  ──► withdrawal sum
Provision stream   ──► provision map
Absorption stream  ──► absorption map
```

Their lifecycle is:

```text
bar opens
    ↓
accumulate
    ↓
bar closes
    ↓
finalize
    ↓
reset
```

Their state does not persist across bars.

---

## 5. Bar Close

Bar close has two different effects.

For continuous transforms:

```text
snapshot current state
```

For bar-window reducers:

```text
finalize current state
reset state
```

Therefore:

```text
continuous state → persists
window state     → resets
```

---

## 6. Completed Bar Stream

Completed bars form another ordered stream:

```text
Bar 1
Bar 2
Bar 3
Bar 4
...
```

A completed bar may contain:

```text
bar statistics
window reductions
snapshots of continuous states
```

The completed bar stream can itself become input to further transformations.

---

## 7. Post-Bar Transforms

Post-bar transforms consume completed bars.

Examples:

```text
bar returns
bar volatility
bar-duration statistics
bar autocorrelation
bar-to-bar imbalance
regime statistics
```

Example:

```text
Completed Bar Stream
        ↓
Rolling Volatility
        ↓
persistent state
```

The same stream-transform model therefore applies again at the bar level.

---

## Reuse Principle

The implementation should separate:

```text
WHAT stream is being consumed
```

from:

```text
WHAT transformation is being applied
```

Avoid duplicating equivalent implementations such as:

```text
trade_rolling_mean
withdrawal_rolling_mean
provision_rolling_mean
absorption_rolling_mean
```

when the reusable primitive is:

```text
RollingMean
```

Likewise, reusable spatial aggregation, EWMA, rolling statistics, entropy, and similar operators should not be reimplemented separately for every compatible stream.

---

## Processing Contract

Every computation must define:

```text
1. Input stream
2. Output stream or state
3. Update trigger
4. Persistent or bar-local state
5. Behavior at bar close
```

Example:

```text
Withdrawal Intensity

input:
    withdrawal stream

type:
    continuous statistical transform

update:
    every withdrawal observation

state:
    persistent

bar close:
    snapshot
```

Example:

```text
Trade Footprint

input:
    trade stream

type:
    bar-window reducer

update:
    every trade belonging to the current bar

state:
    bar-local

bar close:
    finalize + reset
```

---

## Core Rule

```text
Source streams provide market observations.

Derived streams provide reusable structural information.

Continuous transforms maintain persistent statistical state.

Bar-window reducers summarize only the current bar.

Bar close snapshots persistent state and finalizes bar-local state.

Completed bars form another stream that can be transformed again.
```