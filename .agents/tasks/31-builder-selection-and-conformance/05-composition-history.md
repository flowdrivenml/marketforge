# 05 — H05.6 Archive exact composition observations in Conformance

**Verified on local main.** See the [execution evidence](RESULT.md#acceptance).

## Objective and dependencies

Preserve the actual checked attempts behind local composition coverage.
B09 already has [append-only PostgreSQL results](../../../forge/shared/database/sql/core/0025_workshop_conformance.sql).
C06, H01 and H05.4–5 supply fresh subjects, peer retirement and ordered
session publication. Start with existing suites, independently of 06.

## References

- [Conformance](../../design/workshop/conformance/DESIGN.md#111-recording-checked-composition-attempts)
  §§3, 8–14 and [Registry](../../design/workshop/registry/DESIGN.md) §§8–11.
- [Builder](../../design/workshop/builder/DESIGN.md) §§10.2–10.4,
  10.7–10.8, 11.2–11.3, 11.10–11.12 and
  [result ownership](../../design/workshop/builder/depth-integrity-composition.md#72-result-ownership)
  §§7–10.

## Skills and ownership

Use [batch skills](README.md#skills) with Python, Conformance,
transaction, failure and cancellation checks. Own [Ledger](../../../workshop/conformance/observations.py),
the Conformance history adapter, tests and usage note. Consume existing
paired, recovery and trade case records. Preserve the caller interfaces
used by 06 and keep case selection with the suite owners.

## Requirements

- Apply §11.1 at the checked publication boundary of `Ledger._check`.
  Preserve new observations before `_lookup` applies a failure veto.
  Archive only sets issued by the session. A caller-supplied coverage
  summary cannot establish an attempt. Neither ordinary verification
  nor passing a Registry connection requests storage.
- Use [Scope, record and read_result](../../../workshop/conformance/evidence.py)
  with one short transaction per set, outside peer execution. Validate
  exact typed scope and outcome on readback by UUID. Include ordered
  control and subject references sufficient to trace each assessment,
  recipe, specialization and revision. Preserve observed time, bounded
  detail and attempt order independently of the case key.
- Cover paired successes with controls and failures without controls,
  hybrid and dedicated trio cases with invocation overrides, and both
  recovery subjects. No new schema, local evidence files, automatic
  retries, [component association](../../../workshop/registry/evidence.py),
  cross-session pass reuse or mutable promotion status.

## Acceptance criteria

- [x] For a real Bybit partial fill capture two attempts, then just
  `mismatched_delta`. A warm completion, lookup, cancelled call or
  recheck drift adds nothing. Verify retirement and no late publication.
- [x] Record failure then forced pass as two different outcomes while
  the session still vetoes reuse. Preserve execution error and explicit
  retry separately. A reused failure or error cannot create a new row.
- [x] Round-trip each case shape and reject altered or ambiguous scope,
  role order, controls, types and mismatched result IDs. Inject failure
  on a later insert and cancellation before commit. Require rollback,
  no partial success acknowledgment and intact in-memory history.
- [x] Run focused offline adapter tests with a transaction double plus
  `test_completion.py`, `test_retirement.py`, relevant `test_evidence.py`
  and `test_recovery_verification.py::test_interrupt_stalled_recovery`.
  Supply B and D with actual checked observations.
- [x] Add a separately marked `database` round-trip and rollback control
  with [testing guards](../../../forge/shared/database/testing.py), an
  existing migrated `marketforge_test` and an outer forced rollback.
  Run only when authorized and available. Never run DDL or provision a
  service. Record an unavailable check as blocked. Offline tests alone
  leave PostgreSQL behavior unverified.
