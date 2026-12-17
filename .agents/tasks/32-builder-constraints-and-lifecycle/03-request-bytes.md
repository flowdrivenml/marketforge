# 03 — H03 · Bound the native subscribe message for each owner

**Status: verified on local main.** See the [execution result](RESULT.md).

## Scope and ownership

B04, C06 and the existing Bitget/OKX finite trade choices are on main.
Own [trade_choice.py](../../../workshop/builder/trade_choice.py), its
decision records and focused allocation tests. Read the selected
`subscription.requests` binding for each physical owner. 01 owns its
underlying validation. See [Builder](../../design/workshop/builder/DESIGN.md)
§§6.2–6.2.2, 6.8, [compatibility](../../design/workshop/builder/COMPATIBILITY.md)
§§1.2, 2.2, 3, 9 and [dispatch](../../design/workshop/builder/dispatch-specialization.md)
§§1, 4–5. Use [batch skills](README.md#execution-contract) with Python,
native protocol fixtures and a differential control.

## Acceptance

- [x] Add an optional strict nonnegative caller ceiling on bytes in a
  single outbound subscribe payload. On supported fixed routes use
  each actual UTF-8 string in the owner's exported `requests_at_epoch`
  list. Check the largest individual payload against the ceiling.
  Reject missing or ill-typed request data when evaluating this limit.
  Preserve local positions and record actual size, ceiling and owner
  on refusal. Frame overhead, acknowledgments, total connection traffic
  and venue quotas are outside this unit.
- [x] Use BTC-USDT/ETH-USDT from `test_okx_pair.py`. Derive the
  singleton maximum and shared size from actual exports and compare
  to the independent native request envelopes. Below the singleton
  maximum neither fits. At that maximum only dedicated fits. At the
  shared size both fit absent other restrictions. Combine with one
  socket, isolation, three queue lines, preference and zero budget.
  Reject booleans and negative ceilings.
- [x] Cover multi-position Bitget shared and hybrid groups so the charge
  follows the physical request. Detect changed losing-owner evidence
  before warm construction. Preserve old decision snapshots with the
  field omitted. An explicit loose ceiling binds the decision while
  the winning concrete plan keeps its normal C06 identity and release.
- [x] Run targeted `workshop/builder/test_{trade_choice,okx_pair}.py`
  cases, including `test_releases`, and new request-boundary tests.
  No exporter, wire format, generator, receipt schema or Forge changes.
  Supply A.
