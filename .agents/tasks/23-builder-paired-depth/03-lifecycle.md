# 03 — Compare independent depth lifetimes

## Objective and dependencies

Exercise the actual [paired release](02-generation.md) against explicit
expected events and the corresponding single D13 releases. Own the
new process cases and peer helpers. Reuse [loopback framing](../../../workshop/builder/depth_peers.py)
and the [D10 controls](../../../engine/src/live/tests/live_depth.rs).
Prepare expected requests and traces independently of the planner.
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Depth composition](../../design/workshop/builder/depth-integrity-composition.md#6-paired-ordinary-and-rpi-authority)
  §§6.1–6.3 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§7.9–7.11, 8.11, 10.8 and 11.4–11.8.
- [Integrity](../../design/live/integrity/depth-integrity.md) §§4, 7–9
  and [subscription](../../design/live/networking/subscription-protocol.md)
  §§3, 6–6.1.

## Skills

Use the [batch skills](README.md#skills) with Python, Rust, differential,
integration and lifecycle verification.

## Requirements

Drive both connections on one listener. Identify each by its exact
native subscription before replying. Use protocol and output barriers,
bounded waits, concurrent pipe draining except for deliberate failures,
and guaranteed socket and child cleanup. Compare full per-stream order
and deterministic fields. Bound changing clocks independently. Reject
extra events, including publications after terminal invalidation.

Use synthetic X at revision 7, fixed scales 2, bounded BTree capacity
400 and generation 1. Include a plain build and matched direct and prefix
analytics builds with changes enabled and quote scale 2. Compare healthy
traces to single releases and independent values. Do not rely on two
programs sharing a decoder as the only oracle.

## Acceptance criteria

- [ ] Start both snapshots at sequence 10 with bid price 10 and ask 12.
  Use ordinary bid size 2 and RPI total 5 with organic 2. Expect stored
  bid quantities 200 and 500 and bid quote totals 2000 and 5000.
  Distinguish ask values too. Check stream, coverage, native sequence,
  best levels, change content and query versions. Images have no changes.
- [ ] At limit two, let RPI confirm first and finish before ordinary
  confirmation. Reverse the finishing order with both books active.
  Include Ping/Pong, an empty linked same-ID keepalive and a linked
  decrease from 10 to 3 on one stream while the other advances to 11.
  Check independent ordinals 1 and 2, unchanged generation and one
  terminal invalidation per established stream. Successful exit requires
  both retirements. Direct and prefix answers agree.
- [ ] On separate runs send a wrong-channel acknowledgment, wrong-channel
  payload, RPI organic greater than total, an ordinary nonzero reserved
  field, a broken predecessor and an unexpected nonzero checksum.
  Verify the relevant D10 failure and owner, no tentative publication
  and cancellation of an idle sibling. Cover failures on both streams.
- [ ] Exercise premature Close after publication, pending acknowledgment
  timeout despite activity on the other socket and a failure after the
  sibling has retired. Check revocation with a healthy output path,
  including Close followed by drop. No duplicate terminal invalidation.
- [ ] Close stdout during delivery and separately stall it while sending
  enough valid linked updates to fill the queue. Require bounded failing
  exit, correct writer or refusal cause and no surviving child. Use the
  focused check in 02 for terminal admission independent of pipe timing.

## Integrated verification

After execution authorization, use locked offline Cargo and the locked
Forge `dev` environment with the existing Linux GNU release prerequisites.

1. Run focused resolution, construction and peer cases, then
   `python -m pytest -c forge/pyproject.toml -q -s workshop/builder -m 'not database'`.
   Confirm actual paired binaries, single controls, existing trade
   comparisons, depth recovery, revocation, timing and cache coverage.
2. Run `cargo test --frozen -p marketforge-live --features live-depth --test live_depth`
   with synthetic fixtures only. Check the declaration registry example,
   offline Live startup, disabled build and `live-depth-ws` build.
   Compare default, trade, WS-only and full depth dependency graphs to
   baseline. Inspect release source and selected normal/build dependencies.
3. Run Ruff format and lint, strict Pyright on affected Python, Rustfmt
   and scoped Clippy on affected Rust targets. Update the [Builder guide](../../../workshop/builder/README.md#depth-selections)
   with a runnable example, compatibility, output and failure limits.
   Update design status and check links and diff.
4. Record revisions, commands, actual counts, skips and observed traces.
   Bind each comparison to its exact specification, fixtures, driver,
   plans, assessments, builds and executable hashes, including controls.
   Retain the cumulative diff. Establish no native acceptance, capacity
   or performance claim.
