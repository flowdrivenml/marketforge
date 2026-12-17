# 07 — H08 · Validate steady state after replacement and bound reconnect

**Status: verified on local main.** See the [execution result](RESULT.md).

## Scope and ownership

D09–D10, D13 and the H08.3 Bybit full recovery controls are on main.
The weight-two inline fixture stops at two publications. Its
[oracle](../../../workshop/conformance/recovery_peer.py) expects
recovered images with no incremental changes. Verify what the consumer
sees on the *next* delta. Own the recovery peer, Bybit script/fixture,
recovery-only selection and focused tests. Own the reconnect decision
note. 04 owns placement, 05 compares history through existing APIs.

Use [batch skills](README.md#execution-contract) with replay, differential
and retirement checks. See [depth integrity](../../design/workshop/builder/depth-integrity-composition.md)
§§6.2–6.3, 7–11, [Builder](../../design/workshop/builder/DESIGN.md)
§§7.6–7.11 and 11.7, and [Live recovery](../../design/live/recovery/recovery.md)
§§5–8. Sources include [native run](../../../engine/src/live/live_depth.rs),
[native tests](../../../engine/src/live/tests/live_depth.rs) and the
[D13 declaration](../../../workshop/components/declarations/examples/registry/depth.rs).

## Acceptance

- [x] Derive a distinct direct/prefix inline Bybit fixture with limit
  three and weight two. Keep the existing 3,000 ms acknowledgment
  deadline and local WebSocket/HTTP route. Fence the initial image
  (12,30), reset (1,34) and replacement (2,34) as in H08.3. After
  the replacement send the contiguous delta (3,35) changing bid size
  five to seven at price ten. Require one stream and generation,
  ordinals 1, 2 and 3, revocation before replacement, no incremental
  changes on the replacement, then ordinary publication with the exact
  bid change 500→700 at scale two. Compare the direct and prefix result
  to independently derived quote totals 7,000 and 4,800 at scale two,
  incomplete bounded coverage and final invalidation. Check connection
  and request counts.
- [x] On a second named case close the WebSocket while the replacement
  HTTP request is outstanding. Observe the initiating native cause and
  lifecycle trace, no replacement or later publication, no retry and
  retirement of both peers. Bound waits and clean up children on failure.
  A timeout or truncated trace cannot satisfy expected refusal.
- [x] Bind each case to its actual invocation and subjects. Show that
  cap-two passes do not cover cap-three cases. Preserve legacy case
  decoding, the existing three weight-two obligations and weight-one
  budget refusal. Limit changes require fresh assessments even when a
  recipe is reusable. Retain the cap-two writer boundary. Run the new
  cases and affected `test_{bybit_reset,recovery_verification,completion}.py`
  and history case-shape controls. Supply C.
- [x] Produce a decision note contrasting supervisor-owned fresh runs
  with a separately versioned reconstructed-depth retry contract.
  Trace current defaults (generation one, zero reconnects), the active
  generation watch, the native retry loop, observation-only restrictions
  and independent ordinary/RPI owners. Specify who would own generation
  identity, retryable causes, budget and cap lifetime, ordinal reset,
  revocation/drain and evidence identity under each option. Identify
  migration implications for older receipts. Keep generation-two
  implementation and changes to D13 or Runner behind approval.
