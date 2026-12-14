# B01 — WebSocket transport

## Objective

Provide ordered bidirectional message transport over one physical connection through a narrow SDK contract and a Tokio, rustls and Tungstenite implementation.

## Context and references

- [WebSocket transport](../../design/live/networking/websocket-transport.md) §§1–11 and Configuration Ownership, [SDK](../../design/workshop/sdk/DESIGN.md) §§3–5, 7–8.
- [Batch ownership](README.md) supersedes the obsolete test path and reuse suggestion in §§8–11. Develop independently. The linked runtime architecture document is absent. Use §§4–7 for the initial runtime boundary.

## Skills

`tasks` for planning only.

## Dependencies

A02 for SDK work and A03 for the Live case. A controlled local TLS peer supplies deterministic traffic. No dependency on HTTP or exchange profiles.

## Requirements

- Implement connection, handshake, receive, send, control and bounded shutdown. Specify payload lifetimes, simultaneous read/write progress, backpressure, typed failures and cancellation effects without imposing executor types, boxed futures, channels or thread bounds.
- Separate validated TCP/TLS, framing and deadline settings from runtime configuration. Support multiple connections on a compatible runtime chosen by composition. Enforce certificate and endpoint identity checks. Reject unsupported settings before connecting.

## Verification and acceptance criteria

- [ ] Reusable local cases verify ordered text and binary delivery across fragmentation and partial I/O, Ping/Pong during stalled writes, Close, failed upgrades, invalid certificates and wrong hostnames.
- [ ] Exercise frame, message and pending-write bounds, deadlines, cancellation and peer loss. Assert explicit outcomes and resource release without silent loss or hangs.
- [ ] Live exchanges known messages on two connections sharing a runtime, verifies independent ordering and closes cleanly. Omit HTTP from this build.
- [ ] Run single and multiple connection workloads with small messages, large fragmented snapshots and bursts. Separate handshake from steady-state throughput and latency distributions.

## Out of scope

Exchange subscriptions, application heartbeats, reconnect policy, financial decoding, Compio and transport optimization.
