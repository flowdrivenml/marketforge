# Verify a recording and restart Live

Use this walkthrough to check whether a fresh Live process can initialize
a financial computation from history, committed recordings and buffered
observations. The example uses synthetic spot trades and a separate depth
stream. Both processes run their own loopback peer and share only files.
No account, database or exchange connection is required.

## Record once and start twice

Run from the repository root with the locked Rust dependencies already
cached. Use a private local filesystem with file locking and atomic rename.
The command below builds the offline example with one Cargo job.

```bash
cargo build --frozen -j 1 -p marketforge-collector -p marketforge-live --features marketforge-live/bootstrap-fixture --bins
work=$(mktemp -d)
target/debug/marketforge-collector record-fixture "$work/example"
target/debug/marketforge-live bootstrap-fixture "$work/example"
target/debug/marketforge-live bootstrap-fixture "$work/example"
```

The collector requires an absent destination. Check that five trades were
committed and that `complete-v1` exists. The recording also contains a
three-row history and two depth segments. The collector reports unknown
native coverage and makes no power-loss durability claim.

Both Live runs must report the same financial result. Exclude only the
`timing` object when comparing their JSON.

| Observation | Expected result |
| --- | --- |
| Recorder overlap | First ID 7, one epoch, cut at ID 13 |
| Buffered observations | Three admitted, two confirmed duplicates and one applied during catch-up |
| Applied IDs in publisher order | `[11,7,100,23,60,13,71,91]` |
| Trade state | Four buys and a high price of 100.7 |
| Completed four-tick bars | Notionals 40060 and 40220, each scaled by 100000 |
| Depth | Sequence 4 and identical book fingerprints on both runs |
| Lifecycle | `activated=true` followed by a controlled close, so `connected=false` |

The publisher supplies the required ordering and membership. Consecutive
numeric IDs would be an invalid assumption here. Trade 91 arrives after
activation and closes the second bar using the partial state created at
startup. Both bars are checked against continuous computation.

## Inspect the producer records

Use the same directory to inspect the collector marker and a fresh
handover through [Forge Runs](../reference/cli/runs.md). Redirect only
the JSON stdout from Live.

```bash
mf runs observe "$work/example/complete-v1"
target/debug/marketforge-live bootstrap-fixture "$work/example" > "$work/handover.json"
mf --json runs observe "$work/handover.json"
```

Reading a report does not reopen the trade feed or revalidate the
underlying Parquet files. Rerun the offline reader to check the files.

## Recover from failure

- For an existing destination, inspect the previous run. Choose a new
  directory for another recording. Never replace a manifest or create the
  completion marker by hand.
- If the inventory is busy, allow the competing writer or retention
  operation to finish and retry the reader.
- A missing marker, changed payload, retired segment, unverified gap or
  conflicting financial value prevents activation. Start with a complete
  recording. A failed command emits no successful handover report.

The optional trade observer has a separate readiness contract. A connected
observer needs a committed trade frame to report ready. Check the process
identity and sample age in `health.json`, any dropped events and the final
`shutdown.json`. A missing shutdown record leaves finalization unconfirmed.
Observer health cannot establish depth validity or authorize execution.

Use [local financial replay](../research/replay.md) to inspect units and
simulated fills separately. The [release rehearsal](rehearsal.md) exercises
activation and rollback with a local service fixture. Neither workflow
requires a real trading environment.
