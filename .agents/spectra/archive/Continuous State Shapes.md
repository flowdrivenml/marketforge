
Continuous spatial-memory features follow the same basic update model as ordinary continuous features.

```text
observation
    ↓
incremental state update
    ↓
state persists
    ↓
bar close
    ↓
snapshot / project
```

The main difference is the **shape of the state**.

```text
Scalar State
    one value

Vector State
    several related values

Spatial State
    price_tick → value(s)
```

Example:

```text
trade activity
    ↓
state[price_tick] += activity
```

or:

```text
depth cancellation
    ↓
state[price_tick] += canceled_quantity
```

Memory policy is separate from state shape:

```text
EW decay
rolling time window
rolling event-count window
rolling volume window
```

For exact rolling windows, historical information is retained only so expired contributions can later be removed.

At bar close, a spatial state may be projected from exact price coordinates into a fixed relative representation such as bps from the current price.

Core rule:

> Spatial history is a continuous state feature with an additional price dimension, not a separate processing system.