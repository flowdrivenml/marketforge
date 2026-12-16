# G08-A independent review

## Revision 13.2

The G02/G04 reviewer inspected execution and implemented receipt controls.
The G01/G03 reviewer covered simulated connectivity and order policies.
The coordinator integrated both assignments, reproduced the findings
and applied the final isolation corrections. Two other reviewers examined
[financial authority](../11-order-lifecycle-and-composition-benchmarks/REVIEW.md#corrective-revision-117).

- **G02 and G04.** The candidate accepted Bybit failure envelopes with
  acknowledged items and contradictory explicit receipt codes. Both
  additional regression cases failed before correction. Shared checks
  preserve Bybit mixed item outcomes and OKX mixed envelope 2. A single
  projected receipt cannot certify the mix of an entire batch. Reject
  foreign timing before consuming ordinals. Keep malformed same-family
  diagnostics only as unresolved evidence. No guessed correlation.
- **G01.** Match current environments for origins, service eligibility,
  credential shape, headers and clock windows. Crossed local scope and
  clock checks precede order quota and transmission. Follow-up found
  that an OKX time reply carrying Bybit result metadata could still
  establish a clock. Reject foreign time fields in both directions.
- **G03.** Check transport, account, service and operation. Test separate
  account, environment and operation quota buckets. The Testnet Trade
  egress cap remains shared across its accounts. Check envelope and
  item family before acknowledgment. An additional OKX cancellation
  carrying an unexpected nonempty amendment reqId was accepted before
  correction. It now remains unresolved. Missing or empty echoes pass
  when no amendment ID was requested. Explicit expected IDs must match.

Existing simulated traces remain the compatibility boundary. Tests use
local peers or direct observations. No claim of native schema coverage,
latency at an exchange or production quota calibration. A third venue
still needs SDK compatibility and independent source decisions. G05-B,
G06 and G07 authorization and acceptance gates are unchanged.

## Revision 13.1 — independent review

Two of four concurrent read-only reviewers covered this assignment.
The coordinator integrated their recommendations and serialized builds.

- Numerical review confirmed that a positive normalized fractional
  coefficient below 100000 implements at most five significant digits.
  Apply the scale bound separately and preserve the integer exception.
  A fixed tick alone accepts 1234.56. Added shared two-scale controls
  at 12.5 × 0.8 and 12.5 × 0.799, plus exponent and trailing-zero
  coverage. Rust rejects an underscore token. Python Decimal accepts
  broader syntax. Checked i128 overflow is a conservative test boundary.
  Agreement is limited to shared representable cases.
- Source review distinguishes an incomplete page from completed membership
  and order revision 11 from history through 2. Cancellation in place of
  a partial report and a newly identified fill above the buy limit both
  fail at the intended checks. These are synthetic assertions.
- Architecture review recommends exhaustive dispatch for existing venues
  first. The [decision](VENUE-ADMISSION.md) assigns precision to G02
  and records SDK compatibility blockers, typed clock absence, owner
  retirement and independent cutover tests. The single-owner tracker
  cannot establish selective source continuity. Neither native metadata
  nor wire semantics have been verified. No expansion is authorized.

Two concurrent read-only reviewers covered this assignment alongside
the two [lifecycle reviewers](../11-order-lifecycle-and-composition-benchmarks/REVIEW.md#corrective-revision-115).
The coordinator integrated their conclusions.

- SDK review found silent Bybit fallback beyond order creation, including
  credentials, controls, quotas, reply clocks and rejection identity.
  The supplied mapping postponed enumeration. The [inventory](G08-A.md#consumer-inventory-at-the-reviewed-revision)
  now identifies these sites and regression obligations. No SDK extension
  is approved. Quote currency, mode, client ID and multiplier semantics
  require independent evidence even when quantities fit.
- Independent Decimal replay reproduced eight grid decisions, both minimum
  cases and all ten rows. Mutating price, size, fee, token, time, side,
  order or symbol for the same trade must preserve accepted amounts.
  The committed checker repeats those controls. Distinct equal-time trades
  survive deduplication. No native ordering can be inferred from this case.
- The coordinator retained the synthetic boundary and independent placement
  assumption. Explicit complete membership is an oracle input. A native
  history page or a timestamp alone cannot establish that fact. Missing
  ACK remains unresolved even after financial reconciliation.

Recommend an offline design decision for exhaustive venue admission,
precision and independent source ownership before considering adapter
work. Keep public verification and authenticated acceptance separately
authorized. No G05-B, G06 or G07 gate changed.
