# 05 — H05 · Compare supplied history with current shared-trio obligations

**Status: verified on local main.** See the [execution result](RESULT.md).

## Scope and ownership

Batch 31 supplies both [six exact cases](../../../workshop/conformance/shared_trio_cases.py)
and [checked history](../../../workshop/conformance/history.py). A receipt
can identify a valid observation from another session while its artifact,
fixture or invocation no longer applies. Deliver a read-only comparison
for one concrete shared Bitget trio and an explicit, bounded receipt set.
Own a narrow historical inspection entry, its tests and usage note.
Reuse the existing verifier and history reader. 06 calls the same public
verifier independently. Neither needs a new Ledger protocol.

Use [batch skills](README.md#execution-contract) with Python, transaction,
freshness and cancellation checks. See [Conformance](../../design/workshop/conformance/DESIGN.md)
§§9.1–9.2, 11.1–11.2, 12–14, [Builder](../../design/workshop/builder/DESIGN.md)
§§10.2–10.8, 11.3, 11.10–11.12 and
[shared scenarios](../../design/workshop/builder/dispatch-specialization.md) §4.1.

## Acceptance

- [x] Derive all six current obligations through normal peer-free lookup
  on a fresh session. Preserve the adapter/helper identity used by the
  original verifier. Read each supplied UUID plus checksum, match the
  full exact typed case and recheck current inputs after archive I/O.
  Compare profile, subjects, groups, effective arguments, expected
  result, driver, harness and environment. Observation time and detail
  belong to the attempt. Bound receipt intake before I/O, reject
  duplicates, and specify deterministic ordering for repeated attempts.
- [x] Report matching attempts and their individual outcomes/times,
  obligations without a supplied match, and valid receipts outside
  the current scope. Preserve a forced pass after an earlier failure
  and an execution error as separate attempts. Distinguish invalid,
  missing or rolled-back records from valid mismatches. Abort on
  cancellation or input drift without returning partial findings.
- [x] Archive one `Exhausted`, then the other five on the Batch 31
  fixture. Inspect from a new session. Test a subset, full set, foreign
  layout, changed release/profile, driver and invocation. Count zero
  peer starts and zero writes during inspection. Fresh local lookup
  still gives six misses. The result cannot seed completion, certify
  archive completeness, suppress peers or change Registry eligibility.
- [x] Use the transaction double, `test_history.py`,
  `test_shared_trio_verification.py`, and targeted completion/retirement
  tests. Repeat one round trip if a pre-migrated guarded testing DB is
  available, with outer forced rollback as in Batch 31. No schema,
  implicit archive scans or new authority over verdicts. Supply D.
