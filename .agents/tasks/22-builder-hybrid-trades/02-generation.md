# 02 — Generate and construct the hybrid executable

## Objective and dependencies

Build one standalone Linux diagnostic from the [resolved partition](01-resolution.md).
Use C06 and the existing [C04](../../../engine/src/live/live_trades.rs)
and [diagnostic writer](../../../workshop/builder/diagnostics.rs).
Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Dispatch](../../design/workshop/builder/dispatch-specialization.md#12-lifetime-of-the-diagnostic-pair)
  §§1.2–1.4 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§6.2–6.2.2, 6.6–6.9, 7.9–7.10, 8.4–8.5, 8.8–8.11, 10.2–10.6 and 10.8.
- [Execution topology](../../design/workshop/builder/execution-topology.md)
  §§1–2, 4–6, [transport](../../design/live/networking/websocket-transport.md)
  §§4–5 and [subscription](../../design/live/networking/subscription-protocol.md)
  §§3, 5–8.

## Skills

Use the [batch skills](README.md#skills) with Python, Rust, integration
and lifecycle verification.

## Requirements

Own [generation](../../../workshop/builder/generate.py),
[artifact handling](../../../workshop/builder/artifact.py) and related
[construction cases](../../../workshop/builder/test_dedicated.py).
Leave `test_artifact.py` and the peer harness to [03](03-differential.md).

Validate every role against the resolved implementation, constructor
and revision. Replace the assumption that two owners imply two singleton
groups. Emit deterministic, correctly escaped settings and direct
`run::<Bitget, _, _, 2>` and `run::<Bitget, _, _, 1>` calls. Specialize
their callback and error mappings from 01. Use the existing borrowed
frame path. Exclude runtime allocation branches, secondary parsing,
routing queues and detached session workers.

Enforce the existing two-connection command contract in both
`Artifact.command` and the executable. Bind both sessions to the same
literal loopback listener. Retain the joint lifetime and bounded drain
from dispatch §1.2. Apply §§1.3–1.4 to output, errors and completion.

Reuse [C06 construction](../../../workshop/builder/compile.py), locked
inputs, immutable publication and fresh assessment on every build or
cache hit. Keep executable identity distinct from operational settings
and the assessment.

## Acceptance criteria

- [ ] For fixed instruments, moving the singleton changes the generated
  calls, selection, recipe and assessment. Source, manifest, selected
  dependencies and actual executable digest agree. Reject missing or
  mismatched roles on either owner. Preserve single-connection, dedicated
  pair and depth output and command behavior.
- [ ] Identical concurrent builds converge on one valid artifact. Changing
  only the acknowledgment timeout or frame limit permits compatible
  executable reuse with a fresh assessment. A stale plan, altered mapping,
  failed requirement or corrupted cache cannot return an eligible build.
  Preserve interruption and cancellation handling.
- [ ] Reject `catalog`, hostnames, non-loopback destinations, zero ports,
  malformed arguments, zero timeout and zero frame count before dialing.
  Check both boundaries safely with local controls and source inspection.
  Never risk external access to demonstrate a refusal.
- [ ] The actual executable passes the [process comparisons](03-differential.md),
  including partial confirmation, correct owner attribution, first failure
  cancellation and bounded writer shutdown.
