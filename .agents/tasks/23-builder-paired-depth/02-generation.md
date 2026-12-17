# 02 — Generate and construct the paired diagnostic

## Objective and dependencies

Use the [resolved selection](01-resolution.md) to build one locked Linux
release through C06. Own [generation](../../../workshop/builder/generate_depth.py),
[source projection](../../../workshop/builder/compile.py), [artifact handling](../../../workshop/builder/artifact.py)
and focused construction tests. Apply the [batch boundaries](README.md#shared-constraints-and-exclusions).

## References

- [Depth composition](../../design/workshop/builder/depth-integrity-composition.md#6-paired-ordinary-and-rpi-authority)
  §§6.1–6.3 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§6.6–6.9, 7.9–7.11, 8.3–8.11, 10.2–10.8.
- [Transport](../../design/live/networking/websocket-transport.md) §§4–5,
  [heartbeat](../../design/live/networking/heartbeat.md) §§1–4 and
  [D10](../../../engine/src/live/DEPTH.md#progress-and-limits).

## Skills

Use the [batch skills](README.md#skills) with Python, Rust, integration
and lifecycle verification.

## Requirements

Validate resolved roles, constructors and revisions before emission.
Reuse D13 specialization for each owner. Construct both bindings before
dialing. Drive two WebSocket-only `live_depth::run` futures with shared
failure monitoring and no detached session tasks. Follow §§6.2–6.3.
Keep D13 event fields including stream, generation, header, best levels,
changes and analytics. Identify session errors by stream and underlying
cause. Distinguish shared writer failure. No new summary is required.

Use the depth artifact store and executable identity throughout,
including publication, cache hits and input rechecks. Preserve the
three arguments `PEER ACK_MS FRAME_LIMIT`. Enforce one literal loopback
socket with nonzero port and positive representable numbers before
connection. Validate the helper and direct invocation independently.

## Acceptance criteria

- [ ] Inspect generated calls, per-stream contexts, distinct mutable state,
  escaping, feature graph, manifest and actual executable hash. Reject
  missing or substituted roles. Exclude trades, HTTP, recovery and development
  tooling. Analytics dependencies appear only when requested.
- [ ] Concurrent identical builds converge. Changing operational limits
  permits executable reuse after fresh assessment. Changing structural
  settings changes source and recipe. Reject stale plans, adverse evidence
  and damaged cache entries. Preserve interruption handling.
- [ ] Reject extra HTTP arguments, catalog, hostnames, malformed addresses,
  non-loopback, zero port, zero timeout or cap and numeric overflow.
  Use safe local controls and source inspection for dangerous destinations.
- [ ] Deterministically force terminal admission failure with a full or
  disconnected queue. Check synchronous index revocation and nonzero
  outcome even if D10 returns success. Exercise a pending sibling and
  preserve an earlier failure during cleanup. Pass [03](03-lifecycle.md).
