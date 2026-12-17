# 03 — Compare a run with pinned Lab rows

## Objective and dependencies

Verify a completed capture against its own accepted messages. Independently
check admission against the peer. Prepare comparison cases using E04.8
before [01](01-confirmation.md) and [02](02-capture.md) are integrated.
Use both for the combined runs. Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§4–4.3, 7–8, [collector](../../design/live/infrastructure/collector-implementation.md)
  §§1.2, 2.1, 4–5.1 and [bootstrap](../../design/live/infrastructure/bootstrap-lifecycle.md) §2.
- [Trade normalization](../../design/live/normalization/trade-normalization.md)
  §§2–3, 6 and [trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§3–5, 8.

## Skills

Use the [batch skills](README.md#skills) with Rust, replay, integration
and lifecycle verification. Use Development documentation for changed
contracts and review the generated trade consumer with the integrator.

## Requirements

Own the verification-only comparison, combined collector cases and
guidance. Reuse the [archive interpretation](../../../engine/src/collector/src/loopback/variable/archive.rs)
where applicable, [v2 reader](../../../engine/src/collector/src/loopback/variable/reader.rs)
and [Lab oracle](../../../engine/src/collector/src/loopback/variable/oracle.rs).
Derive expected rows from the retained JSON and receipts without the
peer trace, production decoder, projection or stored bytes. Interpret
`T` as execution time, preserve the original receipt and compare exact
price and base quantity. Retain the existing peer oracle as a separate
check on which inputs qualified.

Apply recording §4.3. The current `check_source` checks the rows supplied
by a selection and supports gaps. For a full run, first require the
complete reported interval in the correct spool, source and epoch.
Keep the pins through every Lab read. Preserve the reader's ability
to replay selected surviving rows without any capture report.

## Combined scenarios and acceptance criteria

Use the [peer trace](../../../engine/src/collector/src/loopback/variable/tests.rs)
and [v2 fixture](../../../engine/src/collector/src/evidence/tests.rs).
Use explicit progress barriers, controlled rotation and bounded waits.
Send one early trade, confirm, then drain the first six valid trades.
Repeat the first confirmed trade exactly and send a seventh distinct
trade with `T` at the excluded endpoint. The callback refuses it with
`Binding`.
Repeat with final seal failure after the first five are published.

| Final seal | Early | C04 delivered | Suppressed | Accepted | Committed | Unpublished | Lab positions |
|---|---:|---:|---:|---:|---:|---:|---|
| Success | 1 | 7 | 1 | 6 | 6 | 0 | 1–6 |
| Failure | 1 | 7 | 1 | 6 | 5 | 1 | 1–5 |

- [ ] Check confirmation, both termination outcomes and the table above.
  Compare the retained inputs with the original peer bytes. Verify all
  canonical fields, exact decimals, nulls and C04 clocks with Lab.
  The committed rows remain verifiable even after a failed seal. A
  quiet confirmed epoch produces no payload and no lag sample.
- [ ] Restart with the same source and repeated IDs. Associate receipts
  and positions with the right run. Report a wrong epoch, missing segment,
  changed receipt or plausible changed price without accepting a shorter
  or different prefix. Verify pins are released on error.
- [ ] Exhaust verification storage inside the committed prefix. Report
  incomplete comparison while ordinary replay still reads all committed
  rows. If only an unpublished admission lacks evidence, the entire
  committed prefix remains comparable. Report the missing input separately.
- [ ] Repeat the [process regressions](../18-collector-source-evidence/RESULT.md#process-observations)
  for interruption, pinning and retention. Never reconstruct a lost run
  report from the surviving segments.

## Integrated verification

On the integrated revision use cached inputs and serialize builds sharing
targets. Repeat the [Batch 18 matrix](../18-collector-source-evidence/RESULT.md#verification)
in debug and release, including portable replay and the pinned B04
archive when available. Run the new cases explicitly. Report unavailable
evidence separately.

Exercise the affected [Live targets](../../../engine/src/live/Cargo.toml)
with `live-trades` and the relevant optional consumers. Include
`live_trades`, `public_receipt`, `trade_diagnostics`, `trade_consumers`,
`collector_projection` and `trade_recovery`. Check the declaration
exporter and use the existing [Builder loopback differential](../../../workshop/builder/test_artifact.py)
for a representative generated trade binary from the changed sources.
Check the disabled graphs, offline startup, formatting, scoped lint,
Rustdoc and changed links. Keep Lab on verification targets.

Update the collector and Live guides and the status of implemented
design sections. Record the reviewed revision, actual checks and counts,
per-run evidence including limits, queue peaks and commit lag, refusal
and comparison outcomes and remaining limits. Include the cumulative
implementation diff in the execution artifacts.
