# 04 · Make checked-attempt delivery retryable after an uncertain commit

**Verified on local main.** See the [execution result](RESULT.md).

H05. Own `workshop/conformance/history.py`, the pending checked-set state in `observations.py`, targeted history tests and a narrowly scoped insert helper in `evidence.py` if needed. Read [Conformance §§9.1–9.2, 11.1–11.2](../../design/workshop/conformance/DESIGN.md). See the [batch plan](README.md).

`archive_next` currently generates a new batch UUID inside each write, and the record operation allocates new row IDs. If the store commits and the caller loses acknowledgment, the pending checked set can be delivered twice as distinct observations. Give the pending set stable delivery identities for its lifetime in the recording session. Retry through existing transactional storage. Verify a conflicting key's full content before returning any receipt.

- [x] With the transaction double, simulate commit followed by a connection error, then retry. Return the original ordered UUID/checksum receipts with exactly one durable row per attempt. Rollback before commit leaves all attempts pending and retry commits them once.
- [x] Conflicting payload under the same ID aborts the set. Cancellation and concurrent archive calls preserve ordering and atomicity. A genuinely new forced execution of the same case gets distinct attempt identities. Old receipts remain readable; warm reuse adds zero rows.
- [x] Regress history, completion and retirement with bounded peers. Repeat the ordinary round trip under guarded outer rollback if available. Preserve existing caller transaction semantics. This covers retry by the same live session, with no durable outbox, migration, archive scan, or cross-session verdict change.
