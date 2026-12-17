# 02 — Generate and run the dedicated pair

## Objective and dependencies

Produce one standalone C06 release executable implementing the allocation
from [01](01-allocation.md). Use two static invocations of
[C04](../../../engine/src/live/live_trades.rs) and the existing
[diagnostic writer](../../../workshop/builder/diagnostics.rs). Apply the
[batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#1-trade-diagnostics)
  §§1–1.2 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§6.2–6.2.1, 6.6–6.9, 7.3, 7.9–7.10, 8.4–8.5, 8.8–8.11, 9.3,
  9.11, 10.2–10.6 and 10.8.
- [Execution topology](../../design/workshop/builder/execution-topology.md)
  §§1–2, 4–6, [transport](../../design/live/networking/websocket-transport.md)
  §§4–5 and [subscription](../../design/live/networking/subscription-protocol.md)
  §§3, 5–8.

## Skills

Use the [batch skills](README.md#skills) with Python, Rust, integration
and lifecycle verification.

## Requirements

Own [generation](../../../workshop/builder/generate.py), [artifact handling](../../../workshop/builder/artifact.py),
the [compile path](../../../workshop/builder/compile.py) and construction
tests as needed. Coordinate with 03 by leaving its peer driver and
`test_artifact.py` under that task's ownership.

Validate every generated role against the resolved implementation,
constructor and revision. Preserve literal escaping. Emit the selected
grouping deterministically, with the correct per-symbol settings and
logical indices. Keep a single current-thread runtime, direct borrowing
and one shared output writer. Use existing C04 protocol and timer logic.
Exclude runtime allocation switches, a second parser, routing queues,
detached session workers and new transport abstractions.

Apply dispatch §1.2 at both the command helper and executable boundaries.
Preserve the existing argument count. Ensure both connections can make
progress before either confirms. Attribute errors even when the native
index is zero on both. End outstanding work on failure, including when
the writer exits while one connection is idle. Release sender copies on
every terminal path so the existing drain can complete.

Keep C06's locked construction, immutable publication and fresh assessment
on build and reuse. Bind the actual allocation through generated source
and the artifact recipe. Leave operational values out of the build key
when supplied solely via arguments.

## Acceptance criteria

- [ ] The shared and paired builds of the same two settings have distinct
  generated sources, recipes and assessments. The latter uses two
  single-binding calls with no fallback. Source order and settings agree
  with the plan. Routers and development dependencies remain absent.
- [ ] Repeat and race identical builds. Validate reuse, file digests,
  lock and feature graphs, executable and assessment association. Vary
  only runtime limits to show reassessment with compatible byte reuse.
  Stale, incompatible, edited or corrupt inputs cannot return a usable
  cached artifact. Preserve interruption and cancellation handling.
- [ ] Invalid peers, zero limits and malformed arguments fail before
  connection. The real pair meets the [process cases](03-differential.md)
  for independent completion, prompt failure and bounded writer cleanup.
  Single-connection trade and depth artifacts retain their own commands.
