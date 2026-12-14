# B02 — HTTP transport

## Objective

Deliver a reusable SDK request/response contract and a concrete client usable independently of WebSocket processing.

## Context and references

- [HTTP transport](../../design/live/networking/http-transport.md) §§1–4, [REST boundary](../../design/live/networking/rest-acquisition.md) §§1–4 and [SDK](../../design/workshop/sdk/DESIGN.md) §§3–5, 7–8.
- Follow [batch ownership](README.md). Select the initial client during implementation using verified protocol, TLS, runtime and resource requirements. Record trade-offs.

## Skills

`tasks` for planning only.

## Dependencies

A02 and a controlled local HTTP/TLS peer. A03 for Live. Only the combined progress check needs B01.

## Requirements

- Preserve method, URI, headers, body and response status through statically selected types. Separate HTTP responses from transport errors. Keep exchange interpretation external. No implicit retries.
- Validate supported versions, deadlines, endpoint identity, connection reuse and optional pooling limits. Bound buffering throughout reception, including unknown-length bodies. Specify cancellation, cleanup and safe reuse after failure.

## Verification and acceptance criteria

- [ ] A reusable peer suite verifies exact request/response bytes at the body boundary, headers, non-success statuses, persistent reuse and configured limits. Count requests to detect replay.
- [ ] Reject untrusted or mismatched TLS, truncated bodies and oversized declared or streamed responses. Verify timeout and cancellation release resources and subsequent requests receive only their own data.
- [ ] Live fetches and checks a synthetic response without WebSocket dependencies. In combination, hold an HTTP response open while a WebSocket message makes observable progress before releasing it.
- [ ] Run small and snapshot-sized body workloads over fresh and reused connections. Separate setup, time to first byte and completion. Report throughput and failures.

## Out of scope

REST acquisition policies, pagination, rate limiting, signing, recovery and custom networking runtimes.
