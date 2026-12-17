# Batch 14 — E04.2 offline spool lifecycle

Baseline `a1c52d8a`. Extend [E04.1](RESULT.md) and its
[review](REVIEW.md) with the process and recovery evidence in the
[collector design](../../design/live/infrastructure/collector-implementation.md)
§§3–5 and [retention contract](../../design/live/infrastructure/recording-bootstrap.md).
Keep one private local Linux spool, one synthetic stream and the
existing canonical schema. Keep coverage unknown and durability false.

## Writer and verification prerequisites

Review the [writer](../../../engine/src/collector/src/storage.rs) and
[spool](../../../engine/src/collector/src/spool.rs). Check exclusive
ownership across processes, a fresh epoch per restart, preserved
committed segments, immutable reservations even when empty, abandoned
staging and occupied destinations. Ensure malformed or incomplete
initialization cannot trigger cleanup. Verify publication and restart
share the same inventory lock. Keep the fixture CLI offline.

Run the [component checks](../../../scripts/engine/testing/README.md#offline-component-checks)
on a host with cached dependencies. Verify both profiles, including
the collector, the independent [Lab oracle](../../../engine/src/collector/tests/readback.rs),
multi-row groups and the final partial group. A single-epoch fixture
must reject any extra epoch. A restart fixture must read both original
and new rows against explicit per-epoch expectations.

## Pinned replay and retention

1. Implement discovery and explicit selection by epoch and segment.
   Under the inventory lock revalidate membership and acquire shared
   locks on the exact existing pin files for the complete selection.
   Release the inventory lock before decoding. Release partial
   acquisitions on failure. Hold all pins until readers close.
2. Bound and strictly decode manifests from original bytes. Reject
   duplicate keys, wrong object shapes, unsupported versions, mismatched
   bindings or policies, invalid position math and stale selections.
   Require exact ordered file membership with local regular files.
   Check Parquet schema, counts and ordered contents through the existing
   Lab oracle. Cover truncation, changed rows, stale manifests and
   missing files. Keep the independent oracle separate from production
   decoding. Fail a selection without exposing a partial valid result.
3. Accept explicit retention candidates in isolated fixture spools only.
   Under the inventory lock try an exclusive nonblocking lock on each
   segment's original pin. Report blocked candidates. Move eligible
   directories into distinct trash paths while locked, then delete
   detached payloads outside the lock. Preserve epoch reservations.
   Treat I/O errors separately from contention. Surface cleanup failures.
4. Use bounded child processes and explicit synchronization to cover
   multiple readers, concurrent publication, discovery followed by
   retirement, competing pin acquisition, reader death, interrupted
   finalization, restart and interruption after the trash rename.
   Prove visible, pinned rows remain readable and stale selections fail.
   Verify queue saturation and existing terminal writer failures again.

The manifest and selection interfaces are the shared boundary. Assign
independent reader, retention and oracle reviews. Serialize shared Cargo
targets. Record tested revision, counts, failure evidence, limits and
remaining gaps in the Batch 14 reports. Verify formatting, scoped Clippy,
docs, links, disabled dependency graphs and default Live isolation.

Defer native capture, credentials, venue access, retention on user data,
power-loss claims, E05 depth and F-stage handover. Successful isolated
replay supplies no financial coverage proof.
