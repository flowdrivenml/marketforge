# Batch 10.2 · Proposed corrective revision

**Awaiting independent approval.** Planning and reproduction only. Skill
`tasks` in plan mode with automatic architectural references. Local main
`b3bd69eab4ddf9684c7f83ede53aff50d5375c86` contains the tested 10.1
implementation `57ba6dd9` plus reports. Line references use this baseline
with the supplied tests appended. Preserve both uncommitted files verbatim.
The SHA-256 of their combined `git diff` is
`f9f4d65624c3c4ec1cff0c795189aab5eac2847dbf2e09e543663831777a065b`.

## Objective and contracts

Prevent a buffered frame from satisfying a later request, separate private
controls from conflicting frame types in both directions, and finish a
bounded Close without inventing a missed probe. These are corrections under
[Batch 10](README.md), [amendments](AMENDMENTS.md), [G03](03-order-operations.md)
and [10.1](PLAN-10.1.md) §§01–03 and 05. Preserve the [results](RESULT.md)
and [review](REVIEW.md). The earlier tests established public probe marking,
operation expiry, push-side exclusions and crossing probe **due** time.
They did not establish authenticated receipt order, reverse exclusions or
Close across the scheduled send window's end.

Apply [transport](../../design/live/networking/websocket-transport.md) §§5–6, 9,
[heartbeat](../../design/live/networking/heartbeat.md) §§4–5 and
[execution connectivity](../../design/live/networking/execution-connectivity.md)
§§3–4. Keep B01 venue-neutral, protocol state in its existing owners and
market data independent of auth. Preserve the SDK and static composition.

## Reproduction record

Executed each command on the supplied working tree, then each with
`--release`. Synthetic loopback only. Every invocation exited 101.
Per profile auth selected five failures (36 filtered), Live one failure
(20 filtered), zero passed or ignored. No disputed assertion.

~~~sh
cargo test --offline --locked -p marketforge-auth --lib --features websocket,orders audit_ -- --test-threads=1
cargo test --offline --locked -p marketforge-live --test live_trades --features live-trades audit_ -- --test-threads=1
~~~

| Supplied test | Observed in both profiles | Required |
|---|---|---|
| audit_stale_order | Order with Acknowledged item | Error, no completion |
| audit_stale_subscribe | Ready(Orders) | Error, no readiness |
| audit_stale_heartbeat | Heartbeat | Error, no liveness credit |
| audit_okx_null_data | Ready(Orders) | Protocol error |
| audit_bybit_conflicting_selector | Ready(Orders) | Protocol error |
| audit_delayed_close | Heartbeat(Missed), peer ResetWithoutClosingHandshake, zero attempted probes | Success, peer receives Close, zero attempts |

[Auth tests](../../../workshop/components/connectivity/auth/src/ws/tests.rs#L1325)
write LOGIN plus a future matching response in one write. After login,
the diagnostic B01 mark verified pre-dispatch buffering on all three
successful event paths. A TCP write alone cannot prove this. The other
two cases send matching subscription acknowledgments after authentication.
[Live test](../../../engine/src/live/tests/live_trades.rs#L1180) confirms
LocalOkx, exchanges transport Ping/Pong, stalls the automatic Close reply
after observation, then advances paused time 2050 ms. No callback ran.

## A · B01 receipt order and G01/G03 correlation

**Cause.** Under `workshop/components/connectivity/`,
`websocket/src/lib.rs:245–248,285–325,331–340` tracks one dispatch, FIFO
prefix and underlying successful reads below TLS and codec. Public
`engine/src/live/session.rs:187–213` marks a probe. Auth
`auth/src/ws/client.rs:109–148,167–224,244–356` installs outstanding state,
writes without a corresponding receipt boundary and can issue a due ping
before reading. Matching Prepared reports clear the order before Session
dispatch. Session matches identifiers or an anonymous pong against current
state alone (`auth/src/ws/mod.rs:306–318,343–466`). Generation and expiry
checks cannot establish which request preceded receipt.

- [ ] Bind login, subscription, probe and operation responses to their own
  dispatch on the same physical connection and generation. Include refusals,
  errors, batch items and anonymous controls. Check before any event,
  deadline, readiness or report mutation. Reject impossible correlations,
  retire the affected owner, clear readiness and leave all outstanding
  items unresolved. Preserve actual transmission certainty, serial and
  quota accounting. Never synthesize refusal, retry or infer execution.
- [ ] Establish the boundary immediately before dispatch, independent of
  flush completion. A complete message already buffered in read-ahead,
  TLS or codec is stale. A response completed by a later read during
  blocked flush remains eligible. Preserve fragmentation and FIFO. No
  claim about kernel arrival or remote time. Preserve independent marks
  across overlapping operations, subscriptions and probes. A single
  overwritten mark or rejecting all queued messages fails this contract.
- [ ] Keep bounded generic receipt evidence in B01 only as needed. Auth
  owns request association and retirement. Preserve standalone Session
  and Prepared interfaces. Document caller responsibility where raw
  payloads carry no transport history. Keep valid unrelated private events
  and transport controls flowing. Preserve exact expiry precedence,
  cancellation safety, late-generation isolation and redaction.
- [ ] Add scripted one-read and split-read tests independent of TCP.
  Include upgrade leftovers where supported, multiple stale frames,
  write-side read-ahead, partial frames, fresh responses during stalled
  flush, and overlapping sends with a response fresh for the first but
  stale for the second. Exercise OKX Private, Bybit Private and supported
  Bybit Trade paths, pending orders at +4s, cancellation and reconnect.
  Check exact failure cause and owner retirement in companion tests.
  A timeout or unrelated read error alone is insufficient proof.

**Related consumers, source inspection only.** C04 sends all requests before
reading (`live_trades.rs:357–370,438–449`). D10 sends one
(`live_depth.rs:253–259,322–368`). Both pass receipt ordering to heartbeat
but call `plan.ack` without it. `subscription/src/control.rs:99ff` receives
generation, time and JSON only. Exercise a queued acknowledgment for a
later public request during an earlier send and initial buffered input
where reachable. Require proof of the read boundary and an actual
state transition before extending the correction to an equivalent
consumer. Preserve legitimate early data policy, multi-channel request
grouping, ordering and per-request acceptance. Retain 10.1 public probe
tests through intervening writes. Record unreachable cases with evidence.

## B · G01/G03 frame separation

**Cause.** `auth/src/ws/mod.rs:175–202,352–465` represents data as
`Option<IgnoredAny>`. Explicit null collapses to absence, bypassing the
OKX control guard. Bybit action checks exclude id, code and topic but
allow arg and data, so a matching successful selector reaches Ready.
The push-side guard runs only without an action. The earlier order path
in `auth/src/orders/reply.rs:108–145` already excludes arg, topic, event
and WS channel by key presence. Preserve it and test fallback to Session.

- [ ] Distinguish missing, null and supplied incompatible fields before
  state changes. Enforce service-specific disjoint selectors and statuses
  for login, subscription success/error, counts, pong, push and operation
  replies. Both supplied mixed controls must produce Error::Protocol,
  retire the owner and grant no readiness, liveness, delivery or completion.
- [ ] Test standalone Session and Client with each contradictory key alone
  and combined, nulls, duplicates, wrong types, matching and mismatched
  IDs, and outstanding orders. Check OKX login and count variants and
  Bybit auth/pong for the same unchecked fields. Separate Bybit arg-only
  and data-only controls. Establish allowed data shapes per service from
  existing contracts and fixtures before rejecting a field in isolation.
  The combined test proves ambiguity, not a universal ban on data.
- [ ] Preserve valid Private and Trade variants, status rules, borrowed
  pushes, legitimate identifiers, nested data, connection metadata and
  existing rejection semantics. Retain matching contaminated OKX order
  regressions. No broad unknown-field ban or change to REST classification.

## C · C04 Close and heartbeat expiry

**Cause.** `engine/src/live/live_trades.rs:306–326,375–405` checks Close
both during wake and after receipt via activity observation. In
`workshop/components/connectivity/heartbeat/src/lib.rs:221–250,289ff`,
advance runs first. Scheduled expiry equals due plus timeout, so at
two seconds LocalOkx fails Missed even though Close precluded dispatch.
The biased wake can drop B01's pending automatic reply before flush.

- [ ] Once Close is observed in time, suppress new dispatch and disregard
  only the unsent scheduled probe's future due and missed-send checks.
  Preserve already expired obligations, retirement, ACK and outstanding
  response expiry at equality, genuine write failures and bounded transport
  timeouts. Avoid artificial activity, deadline resets and busy wakes.
  Preserve Missed on an open connection. Confirmed Close succeeds after
  reply, pending confirmation yields Incomplete absent prior expiry.
- [ ] Test just before, at and after due and scheduled expiry, both delayed
  wake and delayed completion, pending/confirmed ACKs, outstanding response,
  transport timeout, cancellation, retirement, reconnect and disabled
  heartbeat. Count attempts and peer replies independently. Retain Send.
- [ ] D10 `live_depth.rs:279–320,518–551` suppresses wake while Closing
  and revokes authority on observation. Auth `ws/client.rs:300–336`
  disconnects Session on observation. Neither uses C04 check_close.
  Verify blocked replies, read-ahead during writes, cancellation and no
  later delivery under each owner's existing terminal contract. Include
  recovery and immediate analytics/prefix invalidation. Do not normalize
  these owners to trade success or extend transport deadlines.

## Dependencies and combined acceptance after approval

One owner coordinates B01 and public receipt interfaces with auth before
editing. A and B share Client, Session and auth tests. Serialize their
edits. C can proceed independently except for shared Live tests, session
and heartbeat contracts. One verifier owns shared configuration and final
evidence. No new dependency or architecture amendment is proposed.

- [ ] Run all six unchanged in debug and release, plus deterministic
  companion controls. Record selected counts, failures, skips and identities.
  Repeat [10.1 combined acceptance](PLAN-10.1.md#combined-acceptance-after-approval)
  on settled inputs including locked workspace conformance, SDK positive
  and negative probes, B01, heartbeat, subscription, execution, auth
  neither/HTTP/WS/both with and without orders, Live trade, WS depth,
  recovery depth and combined observability/ordering. Verify feature graphs.
- [ ] Compare handwritten and fresh/cached generated C06/D13 release peers
  through controls, Close, deadlines and publication. Run the ignored
  differential driver explicitly, available authentic replay and affected
  guarded Builder/Registry checks. Serialize shared-target builds. Refresh
  source, feature, suite, lock, toolchain, fixture, executable and receipt
  identities without replacing historical evidence.
- [ ] Compare optimized code, allocation counts, retained bytes, future
  sizes and queue bounds against 10.1 including its fixed 160-byte increase.
  No added per-frame allocation, synchronization, repeated parsing, message
  copies, unbounded history, speculative drain or dynamic routing. Bound
  metadata by existing queue and outstanding request limits. Demonstrate
  disabled-path elimination and [D13](D13.md) exclusions. Quantify and
  justify fixed costs and investigate any regression.
- [ ] Repeat [E07](E07.md) unchanged in three isolated JSON/SBE runs.
  Require every frame committed through 50k/s, scheduled p99 below 5 ms
  and at least 95% offered throughput. Report 500k stress separately,
  source lateness, consumer timing and uncertainty against 10.1. Preserve
  worker deferral.
- [ ] Repeat scoped static, documentation, link and whitespace checks.
  Require independent review, preserved regression evidence, updated
  RESULT and REVIEW and task-scoped revision attachments after correction.
  Report unavailable checks and unresolved contract questions explicitly.

## Exclusions

No implementation authority from this proposal. No real credentials,
exchange requests, production resources, funds, new acquisition, deployment,
retry or reconciliation features, topology redesign or Batch 11.
