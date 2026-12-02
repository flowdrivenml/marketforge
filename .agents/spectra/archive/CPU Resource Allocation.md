Feature shards are only one part of total CPU usage.

Runtime work is divided into:

```text
CPU Resources

├── Input / decoding
├── Feature computation
│   ├── Shard 1
│   ├── Shard 2
│   └── ...
├── Output coordination
├── Arrow / Parquet writing
└── OS / spare capacity
```

A reasonable initial setup on a 10-core machine is:

```text
1 input thread
8 feature workers
1 output thread
```

but this is only a starting point.

Benchmarking decides the final allocation.

If input decoding becomes the bottleneck, allocate more resources there.

If Parquet writing becomes the bottleneck, optimize or allocate more resources to output.

If feature calculations dominate, allocate more cores to compute shards.

The main CLI control can initially be:

```bash
mlfindgen run --workers 8
```

where `--workers` controls feature-computation workers.

Input and output threads are managed separately by the runtime.

The user should also be able to intentionally leave spare CPU capacity:

```text
10 physical cores
6 feature workers
1 input worker
1 output worker
≈2 cores left for OS / other work
```

Core rule:

> Allocate CPU according to measured bottlenecks, not fixed assumptions.