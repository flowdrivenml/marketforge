# Batch 34 execution result

**Verified on local main.** The execution baseline was `4e04cdb9b049147531cba0735257c1e7f09cf0f9`. The [P1/P2 approval](APPROVALS.md) was committed at `17f7beec` before implementation. P3 and task 05 were deferred. The tested implementation was `927a8ccc8db80bde3211a519e7ca9743407f50ec`. No timing study, PGO, external capture, live venue, deployment or remote publication took place.

## Assignment evidence

| Task | Status | Outcome |
|---|---|---|
| [01](01-proof-coherence.md) | Verified | Reused Registry scope validation at Builder's admission boundary. Verified findings require nonempty current candidate cases, consistent verification build/environment, and passing references covering exactly the declared case digests. Fresh Registry discovery retains authority over completeness and adverse history. A malformed losing finding refuses import and warm construction. |
| [02](02-local-verdicts.md) | Verified | Typed current-obligation inspection covers paired depth, recovery, hybrid trades, dedicated trio, shared trio and native-v2 reconnect. The shared-trio API remains available. Each adapter rechecks current inputs around read-only, bounded receipt matching. Fresh sessions miss despite historical matches, execute their missing cases, and then reuse local observations. |
| [03](03-reconnect-contract.md) | Verified | Opt-in v2 is restricted to reconstructed OKX ordinary/RPI WebSocket depth. D13 declares the version, per-owner retry counts, backoff, native causes and cumulative cap. Generation starts at one, only ordinary can retry, and the executable enforces the selected cap. A refused invalidation permanently stops that owner's output. V1 retains its original source projection and serialization. |
| [04](04-instance-oracle.md) | Verified | Three exact generated scenarios exercise healthy RPI progress during ordinary retry, exhausted retry and a nonretryable cause. A fourth, deterministic four-line queue fault checks refused retirement using the emitted report macro. The oracle checks financial output, generation, ordinal, cap, terminal cause, peer retirement and process exit. Separate exact case identities and B09 decoding preserve v1 history. |
| [05](05-portable-evaluation.md) | Deferred | P3 was deferred by the user. |

01–03 started in independent worktrees. The 04 owner prepared the oracle against the approved contract, then used the frozen producer interface. The final v2 inspection entry and mixed-version control integrated after both producers were available. Workers used tasks, testing, local Git and documentation with the design sections in the assignments. No independent review cycle was requested.

Implementation commits include 01 `b90cf653`, 02 `53621a5c` and `48dbf7bc`, 03 `ba94b69c`, `224ac0db` and `e020e5b2`, and 04 `e2c4b436` and `348d06d5`. The checked v2 recipe was `c9a7dfa74b8b2c72fa23a292effad5f75b684c0d549ff3402573f74b204f1fb3`, executable SHA-256 `976c279ede5243ae43c898fe7d90ab5da9a4c5480601c5f68550629544b7bb6c`. The generated pair retained one writer and four queue lines and reused the native retry loop.

## Integrated controls

| Control | Integration checkout at start | Integration | Main repeat |
|---|---|---|---|
| A | `927a8ccc` | 5 passed | 5 passed |
| A-db | `927a8ccc` | 2 passed | 2 passed |
| B | `927a8ccc` | 5 passed | 5 passed |
| B-db | `927a8ccc` | 1 passed | 1 passed |
| C | `927a8ccc` | 6 passed | 6 passed |

A checked a foreign pass on a losing owner, ordinary receipt parity, both structural cost winners, proof veto and the no-campaign baseline. A-db exercised guarded registered/unregistered evidence and failure precedence. B inspected failed, passed and errored attempts, retried an uncertain archive delivery, derived all existing suite shapes and crossed a real depth-family boundary. B-db used the pre-migrated testing database under forced rollback.

C reused the same v2 generated executable after fresh assessment. The healthy RPI owner published generation-one ordinal two while ordinary awaited a new authoritative image; ordinary then published generation-two ordinal one. The cap covered both attempts. Exhaustion and nonretryable failure were verified separately. V1/v2 receipt matching used actual v2 observations and an explicitly synthetic v1 error on a real v1 obligation. Lookup and inspection started zero peers. The v1 pair, cap-three handoff and cap-two writer remained controls. The native independent-RPI test selected one real Rust test per integration round.

| Additional affected main regression group | Result |
|---|---|
| Finding coherence, compatibility, plan admission and trade/depth veto controls | 53 passed, 2 deselected |
| Depth resolution, paired store selection, proof pruning, conflicting findings and joint freshness | 32 passed, 2 deselected |
| Archive history, retirement, shared-trio inspection boundaries and v2 cancellation | 15 passed, 1 deselected |
| Guarded Registry promotion, typed build assessment and ambiguous historical projection | 3 passed |

Each pytest run used the locked offline Forge dev/lab environment, explicit node/file selections and assertions enabled. Ordinary runs excluded database markers. The two DB controls explicitly selected guarded storage. Group counts overlap with combined controls. Exact selectors, command logs, revisions and temporary combined harnesses remain under `/tmp/mf34`.

One heavy Cargo/link lane served the workers and coordinator. Ordinary Cargo used one job. Each v2 integration pass used one shared release for three bounded loopback scripts and a separate local queue fault with no extra generated release. The v2 build initially refused publication because the declaration changed during compilation; the retry used the settled declaration and matching generated intermediate. A separate generated-project locked check and targeted Clippy inspected that same recipe. Rustfmt, the declaration example's locked check and targeted Clippy, Forge Ruff lint/format and strict Pyright passed. Internal Markdown links were checked. No public guide changed.

Independent baseline/current processes on identical current inputs matched two concrete plan snapshots and two receipts. Five v1 input serializations and their 310 generated source-file projections also matched the pre-implementation checkout. Updating the Rust declaration source legitimately invalidates earlier source pins. The local attachment `CHANGES.diff` contains 82,057 bytes, SHA-256 `2a15127ceee327e936eaffdf9cd48717afd0689b6497ca3bbfc80f3ad67f3359`. Reverse application checked cleanly against the tested implementation.

## Milestone assessment

Under the [existing rubric](README.md#minimum-evidence-for-each-score-change), C05, C06 and D13 remain at one each. **Builder advances to 8.5/11 (77.3%) and Stage H to 5.5/8 (68.75%).** M04 remains met and M10 remains open.

| Milestone | Credit | Evidence or remaining blocker |
|---|---:|---|
| H01 | 0.75 | Verified-finding coherence now spans trade and depth. Full coverage of supported families and outstanding global constraints still needs evidence. |
| H02 | 0.75 | Additional applicable measured implementation or parameter choices remain. |
| H03 | 0.75 | A representative native eligibility boundary across the intended venue/product scope remains. |
| H04 | 0.75 | Computational placement still requires demonstrated bottleneck and matched evidence. |
| H05 | **1 (+0.25)** | P1 sets session-local authority as the closure target. All six admitted exact suites have inspection paths, with cross-family evidence, adverse/drift/retirement controls and v1/v2 separation. |
| H06 | 0.75 | P3 and its bounded representative compiler evaluation remain deferred. |
| H07 | 0 | PGO remains deferred, including representative training/holdout and toolchain validation. |
| H08 | **0.75 (+0.25)** | Real multi-owner continuity, fencing, exhaustion and retirement now have generated evidence. Complete-instance coverage beyond the bounded v2 WebSocket pair remains open, including HTTP allowance and stale-response fencing if a future version admits REST retry. |
