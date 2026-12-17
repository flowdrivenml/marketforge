# Batch 14 — E04.6 independent variable replay

Collector baseline `3d8a14adec00df0a6681b7f69a64ef0d3d08fe45`.
Orchestrator integration `96cce48be4add3671c4c6302d7ae8387936e6a81`
left these paths unchanged. Extend the
[E04.5 collector](05-archive-replay.md) so a separate process can read
a committed variable spool after the writer and peer have exited.

## Dependencies

E04.5

## Scope

Apply [AGENTS.md](../../../AGENTS.md) §4. Use tasks for execution,
architecture, independent review and artifacts, testing for Rust,
lifecycle, integration, replay and resource checks, local git and
documentation for development records. Review the [collector design](../../design/live/infrastructure/collector-implementation.md)
§§1, 3–5, [recording contract](../../design/live/infrastructure/recording-bootstrap.md)
§§3–4, 8, [normalization](../../design/live/normalization/trade-normalization.md)
§§3, 6, [spool lifecycle](02-spool-lifecycle.md) and
[variable capture](04-variable-loopback.md). Split row validation and
process tests after agreeing on the API. Serialize shared builds.

## Acceptance

1. Resolve the synthetic catalogue and declaration before inspection.
   Require the same binding on discovery, pin and retirement. Preserve
   fixed fixture APIs, existing manifests, single variable epoch and the
   32-row limit. Use an ordered subset of current discovery snapshots.
   Expose inclusive positions and retain gaps after explicit retirement.
2. Reuse inventory coordination and manifest validation. Revalidate each
   selected snapshot and pin every exact segment before unlocking and
   decoding. Release all pins on any failure. Preserve exclusive pin
   exclusion, trash detachment and cleanup ordering. Reject foreign,
   duplicate, reordered, stale and contradictory selections as applicable.
3. Validate schema, footer and decoded counts, field presence, feed,
   identity, units, side, event and receipt clocks, canonical unsigned
   IDs, exact positive decimals and native ID endpoints. Check uniqueness
   across the selection. Accept equal event times and nonmonotone IDs.
   Prove an interior duplicate across segments fails even with valid
   endpoints. Keep exact peer-based verification for E04.5.
4. Launch a bounded fresh reader with only the spool path and its own
   trusted declaration and catalogue. Read through Lab under pins.
   Demonstrate all ten IDs in physical order across 5/3/2, retention
   exclusion while pinned, release, deletion of the middle segment and
   replay of positions 1–5 and 9–10 without inferring coverage.
   Test the portable archive and explicitly replay the existing B04 files
   when available. Run the existing fixed fixture and interruption controls.
5. Run the [offline checks](../../../scripts/engine/testing/README.md#offline-component-checks),
   default and loopback collector tests in debug and release, formatting,
   scoped Clippy with warnings denied, docs, startup and normal/build
   graph checks. Verify Arrow dependency scope and Live isolation.
   Record exact revisions, reproduced counts, limitations and independent
   review in [results](RESULT.md) and [review](REVIEW.md). Regenerate
   the local task diff and check reverse application.

Only private disposable spools, loopback and existing local fixtures.
No venue, database, external acquisition or deployment. Coverage remains
unknown and durability false. Variable restart and cross-connection
continuity remain outside this task. Public capture under §5 step 3
still needs an applicable native identity and specification revision.

## Pre-integration evidence

The candidate shares the [inventory](../../../engine/src/collector/src/replay.rs)
and [retention](../../../engine/src/collector/src/retention.rs) implementation
between explicitly bound readers. The [row checks](../../../engine/src/collector/src/loopback/variable/rows.rs)
use Shared's exact decimal conversion. Independent review identified a
cross-segment duplicate case that preserves row counts and endpoint IDs.
The [corruption controls](../../../engine/src/collector/src/loopback/variable/oracle.rs)
now exercise it after rediscovery.

A reduced Rust harness ran the actual catalogue resolver, manifest parser,
spool, pinning and retirement on disposable directories with ID lists
standing in for Parquet. Fixed and variable checks passed at optimization
levels 0 and 3. This covered a fresh reader process, pre-decode pin
ownership, release after a failed tail and a retained gap. These checks
establish filesystem behavior only.

The offline snapshot also passed 137 Cargo tests and seven standalone
spool tests per profile, 60 G08 Python controls, formatting, scoped
projection lint, Live startup and graph isolation. Full collector builds
stopped at missing cached `adler2 2.0.1`. The real Arrow, Parquet, Lab
and B04 paths require the complete workstation cache and local archive.
Record their results after integration. Do not count this candidate
as an accepted assignment.
