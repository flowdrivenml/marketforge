# 04 — H04.4 Isolate output during Bybit full recovery

**Verified on local main.** See the [execution evidence](RESULT.md#acceptance).

## Objective and dependencies

Offer the existing nonwaiting writer to the Bybit prefix reset fixture.
E07, D09–10, H02.3, H04.3 and H08.3 are available. Start independently.
The [queued generator](../../../workshop/builder/generate_depth.py)
currently assumes OKX, WebSocket initialization and three arguments.

## References

- [Topology](../../design/workshop/builder/execution-topology.md#115-output-during-bybit-reset-recovery)
  §§2–4, 10–11.5 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§6.4–6.9, 7.8–7.11, 8.8–8.9, 11.6–11.7.
- [Depth integrity](../../design/workshop/builder/depth-integrity-composition.md)
  §§6.3, 8–10 and [compatibility](../../design/workshop/builder/COMPATIBILITY.md)
  §§1.2, 2, 4, 6.

## Skills and ownership

Use [batch skills](README.md#skills) with Python, generated Rust,
differential, lifecycle and backpressure checks. Own `depth.py` writer
eligibility, `generate_depth.py`, [placement.py](../../../workshop/builder/placement.py),
[joint.py](../../../workshop/builder/joint.py) and writer tests. Reuse
the existing [peer](../../../workshop/conformance/recovery_peer.py)
without broadening the exact inline suite.

## Requirements

Apply §11.5 to direct construction of a prefix plan, staged placement
and explicit joint choices. Replace the OKX-only 400-slot fixture
assumption in joint validation without opening other writer combinations.
Keep unsupported options explainable. Apply both request and aggregate
limits before ranking. No implicit inline fallback.

Reuse the existing owned-line [writer](../../../workshop/builder/diagnostics.rs)
and D09 setup. Preserve the HTTP argument, native `BybitFull` policy,
per-request weight, limits, deadlines, terminal refusal and drain.
Retain existing inline and OKX source projections. Exclude new
computational workers, queues, runtime routing and performance claims.

## Acceptance criteria

- [x] Match explicit, staged and joint writer plans, assessments and warm
  builds. Placement changes the recipe and leaves native nodes intact.
  Fit one thread, four lines and 20,000 slots. Refuse zero threads,
  three lines or 19,999 slots independently. Test nonwaiting conflict,
  permitted inline, stale refusal and unsupported store or fixture.
- [x] Drive both releases with the [existing scripts](../../../workshop/conformance/bybit_reset.py).
  Match exact quantities, reset revocation and replacement at ordinal
  two. Check stale and mismatched failures and no second HTTP request
  at weight one. Verify loopback and argument refusal before dialing.
- [x] Break output while recovery is pending. Bound peer retirement and
  preserve the initiating error on drain failure. Exercise controlled
  terminal refusal with revocation before reporting. Keep inline-only
  verification from accepting a changed layout.
- [x] Run new recovery cases, relevant `test_placement.py`, `test_joint.py`,
  `test_depth_terminal.py`, `test_bybit_reset.py` and an OKX pair control.
  Verify generated recovery dependencies remain absent on WebSocket-only
  controls. Supply B with both placements.
