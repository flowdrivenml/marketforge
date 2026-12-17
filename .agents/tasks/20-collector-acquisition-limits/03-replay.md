# 03 — Verify the cutoff and pinned rows

## Objective and dependencies

Predict the last eligible input independently and verify the resulting
publication through Lab. Prepare peer scripts and expectations against
E04.9. Integrated runs require [01](01-input.md) and [02](02-lifecycle.md).
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Collector](../../design/live/infrastructure/collector-implementation.md)
  §§1.2, 2.1–2.3, 3.1–3.2, 4–5.1 and [transport §5.1](../../design/live/networking/websocket-transport.md#51-accounting-for-received-messages).
- [Recording](../../design/live/infrastructure/recording-bootstrap.md)
  §§4–4.3, 7–8, [trade normalization](../../design/live/normalization/trade-normalization.md)
  §§2–3, 6 and [trade integrity](../../design/live/integrity/trade-liquidation-integrity.md)
  §§3–5, 8.

## Skills

Use the [batch skills](README.md#skills) with Rust, replay, differential
and integration verification. Use Python guidance for the existing Builder
and startup checks.

## Combined scenarios

Own integrated collector cases and readback. Reuse the [peer trace](../../../engine/src/collector/src/loopback/variable/tests.rs),
[v2 binding](../../../engine/src/collector/src/evidence/tests.rs) and
[Lab oracle](../../../engine/src/collector/src/loopback/variable/oracle.rs).
Use controlled rotation, progress barriers and bounded waits. Keep
watchdog timeouts independent of the operational deadline.

Prepare one early trade, the acceptance reply, the first five distinct
trades, an exact repeat of the first confirmed trade and the sixth
distinct trade. Let `B` be the sum of the nine original inbound payload
lengths. Derive expected charges from the peer bytes before the run.
Send only eight messages in the first case. Keep the peer open in all
cases. Supply ample time and verification storage.

| Limits or fault | Charged messages | Delivered | Accepted | Committed and matched |
|---|---:|---:|---:|---:|
| Eight messages, ample bytes | 8 | 6 | 5 | 5 |
| Ample messages, `B − 1` bytes | 8 | 6 | 5 | 5 |
| Nine messages and `B` bytes | 9 | 7 | 6 | 6 |
| Same exact limits, final seal fails after five published | 9 | 7 | 6 | 5 |

## Acceptance criteria

- [ ] Each run confirms, counts one early row and suppresses one
  duplicate. Distinguish stopping immediately after message eight
  from refusing the ninth on size. For the fault case alone, move the
  duplicate to the end as in the [paced run](../../../engine/src/collector/src/loopback/variable/tests/observed.rs).
  Wait for five rows committed and the sixth staged. Inject the seal
  fault before sending the duplicate. The byte total stays `B`. Check
  both exhausted limits and the independent sink result.
- [ ] Repeat with time as the only limiting factor after six admissions.
  At expiry, a buffered further trade produces no additional admission.
  Use the original run's receipts, independently resolved source and
  epoch. Check physical order, IDs, exact decimals, side, clocks and
  nulls under pins. Confirm release on success and disagreement.
- [ ] On restart, vary only verification storage. Missing input inside
  the committed prefix makes comparison incomplete. A missing unpublished
  input leaves the committed prefix comparable. Validate all published
  rows independently against the peer in both cases.
- [ ] Reuse the [portable archive](../../../engine/src/collector/src/loopback/variable/archive.rs)
  as a second input. Under synthetic v2 terms covering its execution
  times, its early trade and acknowledgment use two messages. Three
  permit the single confirmed trade. Compare the original text, fresh
  C04 receipt and Lab row. Preserve the existing pinned B04 regression.

## Integrated verification

On local integration, follow the applicable [Batch 19 matrix](../19-collector-session-evidence/RESULT.md#verification)
with locked cached inputs. In debug and release exercise collector
default and `loopback`, the new cases explicitly, process interruption,
restart and retention, portable replay, Engine Parquet and historical
Lab suites. Select the ignored B04 spot case separately when its pinned
archive is available. Report missing evidence without acquiring fixtures.

Repeat the WebSocket library and affected Live trade, receipt, diagnostic,
consumer, projection and recovery cases. Check the declaration exporter,
[generated trade differential](../../../workshop/builder/test_artifact.py),
offline startup and normal/build feature graphs. Keep historical Lab
on verification targets. Check formatting, scoped Clippy, Rustdoc,
links and the final diff.

Update the [collector](../../../engine/src/collector/README.md) and
[Live](../../../engine/src/live/README.md) guides and the status of
implemented design sections. Record the verified revision, commands,
selected counts, skips, per-run budgets, charges, reasons, queue peaks,
commit lag, readback and unresolved limits. Include the cumulative
implementation diff with execution evidence.
