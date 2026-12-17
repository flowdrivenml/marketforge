# 03 — Compare hybrid diagnostics with handwritten sessions

## Objective and dependencies

Verify a generated hybrid executable against explicit peer expectations
and handwritten two-binding and single-binding C04 sessions. Use the
[Bitget fixtures](../../../engine/src/live/tests/support/bitget.rs) and
[Live controls](../../../engine/src/live/tests/live_trades.rs). Prepare
the peer independently. Integrated runs need [01](01-resolution.md) and
[02](02-generation.md). Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#13-hybrid-trade-diagnostics)
  §§1.2–1.4 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§6.2.2, 7.11, 8.11, 10.8, 11.4–11.8 and 11.10–11.11.
- [Trade normalization](../../design/live/normalization/trade-normalization.md)
  §§2–3, 5–6, [subscription](../../design/live/networking/subscription-protocol.md)
  §§3, 6–6.1 and [heartbeat](../../design/live/networking/heartbeat.md)
  §§1–4.

## Skills

Use the [batch skills](README.md#skills) with Python, Rust, differential,
integration and lifecycle verification.

## Requirements

Own the [release driver](../../../workshop/builder/test_artifact.py),
[Rust harness](../../../engine/src/live/tests/combined/generated.rs)
and related peer helpers. Reuse the [dedicated cases](../../../engine/src/live/tests/combined/dedicated.rs)
for process ownership, pipe handling and fixture conventions. Derive
the expected requests, indices and outcomes independently of Builder.

Use synthetic BTCUSDT, ETHUSDT and SOLUSDT as A, B and C in that order.
Isolate B for JSON and SBE schema 1 version 5, each with Decimal and
distinct fixed scales. Also move the singleton to A with the same ordered
settings in a fixed-point case. Use the real assessed release artifacts
outside the source tree. Accept both connections on one listener and
identify them by the exact subscribe arguments before replying.

Use protocol barriers, bounded waits and cleanup on every exit. Drain
output concurrently except for deliberate writer failures. Compare the
complete ordered trace of each socket, keeping both shared symbols in
one sequence. Check generation, logical index, local SBE header, revision,
domain, scale, price, native base size, side, native ID, event time and
send time. Bound receipt and processing clocks separately per run.
Check both summaries and absence of extra frames or control output.

## Acceptance criteria

The following traces use B isolated. Adapt the mapping for the other
placement and demonstrate that the chosen symbol gets its own allowance.

- [ ] At limit two, send one early two-row frame per symbol. Confirm C
  and deliver a fresh frame while A is pending. Finish B with two distinct
  frames before confirming and delivering A. Require shared logical
  order `[2, 0]` and singleton `[1, 1]`. Both report two frames and
  four delivered rows. Shared early rows total four and B reports two.
  Check Ping/Pong on the owning sockets.
- [ ] With all confirmed, let A alone exhaust the shared cap of two.
  B can still deliver two frames. Separately exercise confirmed Close
  below the cap and successful drain when the other connection finishes
  later. Require two summaries in owner order.
- [ ] At limit one, confirm A only on the shared socket and deliver A.
  With C pending, require that complete frame followed by shared
  `Incomplete`, cancellation of the outstanding singleton and no summary.
  Also exercise pending Close without a delivery.
- [ ] Reject C and separately expire C after A and B confirm. Verify
  shared local 1 maps to logical 2 despite other traffic. Reject B to
  check owner 1 local 0 maps to logical 1. Wrong-socket replies and data
  fail locally. A malformed second row following a valid frame leaves
  only the earlier frame. Check each C04 error category and distinguish
  indexed causes from failures attributable only to a connection.
- [ ] Failure releases an idle sibling before its own long timeout.
  Close the stdout reader, trigger one diagnostic write and hold both
  sockets idle. Separately stall output and drive the shared stream
  without a frame limit to force backpressure. Require bounded child
  exit, the relevant writer or session cause, no false success and no
  surviving child.

## Integrated verification

After implementation, use locked offline Cargo, the locked Forge `dev`
environment and the existing Linux GNU release prerequisites.

1. Run focused resolution, exporter and construction cases. Then run
   `python -m pytest -c forge/pyproject.toml -q -s workshop/builder -m 'not database'`.
   Include timing, cache and depth regressions. Confirm actual execution
   of the eight previous single-connection and five dedicated selections
   plus the hybrid matrix. Explicitly select each artifact-dependent
   Rust case through pytest and inspect its count and exit status.
2. Run `cargo test --frozen -p marketforge-live --features live-trades --test live_trades`.
   Check the declaration exporter, offline Live startup, disabled Live
   build and default, trade and depth dependency graphs against the
   baseline. Inspect generated source, artifact contents and existing
   structural checks. Keep performance claims outside this verification.
3. Run Ruff format and lint, strict Pyright on affected Python, Rustfmt
   and scoped Clippy. Update the [Builder guide](../../../workshop/builder/README.md#choose-the-trade-connections)
   and design status. Include an example, accepted inputs, ordering,
   failure attribution, limits and compatibility. Check links and diff.
4. Bind C06 case evidence to the exact ordered specification and partition,
   fixture and suite sources, driver, plan, assessment, build and executable.
   Serialize the structured allocation as [canonical JSON](../../../workshop/conformance/evidence.py)
   in the case record.
   Record implementation revisions, commands, counts, skips, traces and
   limitations in the execution result with a cumulative diff. Distinguish
   the offline exporter regression from unexecuted database coverage.
