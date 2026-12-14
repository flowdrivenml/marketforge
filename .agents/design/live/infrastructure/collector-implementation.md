# Trade Collector — First Implementation

Implement one independently compiled trade collector and one filesystem replay adapter. The collector supplies Bootstrap with committed Lab-compatible Parquet and coverage evidence. The Live splice and activation remain governed by [Bootstrap Lifecycle](bootstrap-lifecycle.md).

## 1. Compose one trade source

Add an independently buildable `marketforge-collector` binary. Prefer a feature-gated binary in the existing Live package if that permits sharing the typed trade loop and keeps Engine and Parquet dependencies optional for ordinary Live builds. Confirm the dependency graph before choosing the package boundary.

Support one explicitly configured exchange, market, instrument, and individual-trade feed. Resolve the instrument identity and specification revision before connecting. Reuse typed acquisition from `engine/src/live/live_trades.rs`, Workshop normalization and admission, and the canonical schema and writer under `engine/src/shared/persistence/parquet/`. Factor only the shared acquisition code required by both entry points.

```text
Acquisition → normalized frame → financial admission → owned batch → rolling Parquet sink
```

The acquisition callback borrows the decoded frame. Validate the storage projection and reserve bounded batch capacity before committing mutable admission. Transfer accepted rows into owned storage before returning. Duplicate handling belongs to financial admission. If the callback cannot accept the frame, decline it before side effects and retire the connection explicitly.

Preserve the native trade identity, relevant sequence, event and receive timestamps, side, and exact values and units. Resolve canonical instrument and stream IDs through the existing catalogue contracts. Verify the projection through Lab readback. Reuse `ParquetTradeWriter` through an explicit conversion if it is lossless for the selected route. If its `Trade` representation cannot express a supported value exactly, reuse the canonical Arrow schema and encoding logic at the storage boundary.

## 2. Bound acquisition and persistence

Give one writer exclusive ownership of the open segment. Keep blocking encoding and filesystem operations off acquisition if they can delay protocol progress. Use one bounded handoff in that topology, with event and byte limits accounting for queued batches and the writer's in-flight batch. Keep the queue specific to the collector composition.

Rotate on elapsed monotonic time or target size, at complete accepted-batch boundaries. A timer must seal a nonempty segment even when the feed goes quiet. Treat size as a target that can be exceeded by the final batch. Existing Parquet row-group and file targets govern physical encoding inside a logical segment.

On orderly shutdown, stop admission, drain accepted batches, and commit the final nonempty segment. On source retirement, close the generation and record the reason. Seal an already accepted prefix only if it can be finalized successfully with accurate coverage evidence. On encoding, write, or commit failure, stop and leave the affected unpublished segment outside the committed inventory. Report the last accepted and last committed positions separately.

## 3. Publish one immutable segment

Use one spool per stream on a local Linux filesystem. Hold a writer lock for the spool lifetime. On restart, allocate a fresh writer epoch and clean abandoned staging while holding the writer lock. Preserve committed segments. A segment belongs to one acquisition generation.

```text
<spool>/
  writer.lock
  inventory.lock
  staging/<writer-epoch>/<segment-ordinal>/
  committed/<writer-epoch>/<segment-ordinal>/
  trash/
```

Finalize Parquet and the manifest in staging. Publish the entire segment directory by same-filesystem rename into its unique committed path. Include a segment-local pin lock file before publication. Serialize publication with inventory changes. For crash-durable commitment, sync finalized files and staging metadata before rename and sync the affected parent directories before reporting durable success.

The versioned manifest carries:

- Stream identity, feed and event granularity, schema version, instrument specification revision, and normalization and integrity policy identity.
- Writer epoch, segment ordinal, acquisition generation, and inclusive collector-local accepted positions.
- Ordered payload paths, row counts, and applicable native identity and sequence evidence.
- Verified coverage intervals or frontier where evidence exists, plus unknown coverage, known discontinuities, and generation boundaries.

Collector-local positions establish storage order within an epoch. Native feed evidence establishes financial coverage. A successful write, increasing trade IDs, subscription acknowledgment, or a quiet interval cannot prove completeness on its own. Start with unknown coverage wherever the selected feed and admission path cannot establish more. Explicitly account for observations received before subscription acceptance and for uncommitted tails after interruption.

## 4. Expose a pinned replay reader

Provide `discover → select and pin → read → release` operations. Revalidate the selected committed paths under the inventory lock and acquire shared process-held locks on their exact segment pin files before releasing the inventory lock. Keep the pins until replay readers close. Validate manifest version, stream, paths, schema, and row counts. Read in manifest order.

Retention takes the inventory lock and attempts an exclusive pin lock on each candidate. Skip pinned segments. Move eligible segments to `trash/` before releasing the inventory lock, then delete them outside it. Use a consistent inventory-to-segment lock order and preserve lock-file identity for each segment. Report blocked retention and surface disk exhaustion as an explicit collector failure.

## 5. Verify in order

1. Feed the production writer path from a deterministic normalized fixture. Force time and size rotation. Read all committed segments through the Lab-compatible reader and compare the complete ordered accepted-event trace, identities, units, and values.
2. Run collector and replay reader as separate processes. Exercise concurrent publication, pin-versus-retention races, reader death, collector restart, interruption during finalization and publication, malformed manifests, queue exhaustion, and orderly shutdown. Assert that incomplete segments remain invisible and pinned segments remain readable.
3. Run one real public trade capture through existing acquisition. Report accepted, committed, and read-back counts, queue high-water marks, and commit lag. Exercise an interrupted or retired generation and verify that the manifest reflects the resulting coverage uncertainty.

The milestone is a collector that publishes independently replayable trade segments with honest coverage evidence. Exact Bootstrap activation requires a later demonstration of continuity across independent collector and Live connections. Defer that splice, depth recording, Derived outputs, checkpoints, and remote deployment from this implementation.
