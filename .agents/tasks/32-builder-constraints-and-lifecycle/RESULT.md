# Batch 32 — Builder constraints and lifecycle validation

All seven [assignments](README.md#objective-and-graph) are integrated on local main. The execution baseline was `27ea0e009cd0e79fa5a952582ee84a9308c94f7e`. The tested implementation, including usage guidance, is `19d1cdc4d41b07c51258bfb722be2ee1aecec8e8`. The evidence commit follows it. Workers started 01, 02, 03, 05, 06 and 07 in isolated worktrees. The 02 implementer took 04 when a slot opened. Combined checks consumed the local integration branch and ran again on main.

## Acceptance

| Task | Commit | Verified behavior |
|---|---|---|
| [01](01-trade-bindings.md) | `6abe2052` | Discovery and derived compatibility share the same ordered owner-local checks for requests, acknowledgment deadline, socket, classifier, projection and native instrument decoders. Swapping different-scale OKX decoders or acknowledgment contexts and substituting boolean counts, revisions or projection flags refuses import or construction. Old and new snapshots and C06 receipts matched byte for byte for OKX shared, OKX dedicated and the fixed SBE shared Bitget trio. |
| [02](02-rate-agreement.md) | `a38a3bfa` | One campaign audit produces two ordered contrasts. Each retains generated arm and trial identities, raw p99 pairs, direction and an explanation. Both must cross the existing strict threshold in the same direction. Conflicts and an inconclusive second rate retain the eligible baseline. Changing only that cell invalidates import and warm construction even with the same winner. Pinned construction still uses the ordinary plan. |
| [03](03-request-bytes.md) | `f196b49e` | The explicit UTF-8 byte limit charges each native subscribe text on its owning socket. The largest payload determines eligibility. Checked singleton/shared OKX boundaries, Bitget shared/hybrid grouping, zero, isolation, output ceilings, malformed native exports and losing evidence. The two sampled pre-batch decisions retained their exact bytes with the field omitted. |
| [04](04-placement.md) | `9311d52e` | Staged OKX vec-binary placement admits inline and reports the writer refusal. The Bybit recovery writer requires its exact concrete specification, eligible status, common inputs and typed node evidence. Direct, staged and joint calls agree. Local and executable budgets apply independently. |
| [05](05-history-applicability.md) | `10803471`, `c50f77c3` | Read-only inspection matches at most 256 distinct supplied receipts against current exact obligations, in suite and caller order. It retains failures, later passes, errors, time and valid out-of-scope receipts. Missing or corrupt rows, cancellation and input drift abort the comparison. Inspection preserves the authority of each fresh local ledger. |
| [06](06-compiler-controls.md) | `be3f052e` | A fixed SBE shared trio ran Accepted and Exhausted with both generated profiles against one oracle per comparison. Each arm pins the recipe, assessment, digest, case arguments and outcome. Controls cover wrong subjects, input drift, missing and adverse observations. The [PGO assessment](../../design/workshop/builder/profile-guided-optimization.md) records the unmet prerequisites. |
| [07](07-recovery-handoff.md) | `31798489` | Cap-three inline direct and prefix checks cover the contiguous (3,35) update after (2,34) replacement. One stream/generation publishes ordinals 1–3, the bid changes 500→700, quote totals reach 7,000/4,800 at scale two, and final revocation retires the view. Closing the WebSocket while replacement HTTP is outstanding terminates without a replacement or retry. Cap-two and weight-one controls retain separate identities. |

Workers used the skills and numbered design sections in the linked assignments, including Rust performance guidance for 06. The coordinator used tasks, testing, documentation and local Git. No Rust source or generated target changed. No public guide changed. The implementation and evidence were committed locally.

## Combined checks

| Control | Producer integration | Integrated main | Evidence |
|---|---|---|---|
| A · 01/03 | 4 passed at `5a815a8f` | 4 passed | Real OKX payload boundaries (77 dedicated, 118 shared bytes), group-local requests/acks and logical scales, one writer/four lines, ordinary dedicated receipt, refusal before build for crossed losing decoder on fresh selection, import and warm construction. OKX differential and exact indexed SBE trio passed. |
| B · 02/04 | 4 passed at `19d1cdc4` | 4 passed | Synthetic prefix agreement, concrete pinned assessment and data/lifecycle links, second-rate refusal/staleness, E08 writer boundary, recovery-writer construction and independent budget refusals. |
| C · 04/07 | 4 passed + 1 passed receipt control at `19d1cdc4` | 5 passed | Cap-two writer and inline controls, cap-three handoff and close, cap and placement in fresh receipts, identical inline recipe with distinct cap assessments, and local history fill with cancellation and retirement. |
| D · 05/06 | 2 passed at `742a1b0a` | 2 passed | Eight fresh oracle calls across two recording sessions. Six release receipts and two Thin-LTO receipts matched only their own profile; four Thin-LTO obligations had no supplied match. Fresh local sessions missed all six per profile. Inspection and comparison lookup started zero peers. An altered receipt failed. Guarded PostgreSQL round trips used outer forced rollback. |

D bound the fixed SBE shared trio at a 10,000 ms deadline and a shared limit of three. Each invocation of the ignored Rust case checked one selected test, one success summary and one matching completion marker. Release and Thin LTO both passed Accepted and the expected Exhausted refusal. The release executable was **6,174,312 bytes**, Thin LTO **6,101,240 bytes**. Both used the same target, ordinary CPU settings and dependency graph. Byte length provides no speed ranking.

The main selection was `4b27de63370f3085bfbba88a904fed6d31728cbc9e0c87dd8d10696d11cc9996`. The main C04 driver SHA-256 was `d57c8ebe4fd77f227f84bf4a0dce33e09534be3d282bcd839ff57b3d653c7a3e`.

| Profile | Recipe | Executable SHA-256 | Assessment |
|---|---|---|---|
| release | `f4fd364669360b4735567653adfd2c798b16ab8b7bd92e9df951882c92fed26a` | `5f997fa5f8219e4439dedbc4c2ad520c8ec92845e75a52eb0a7b9ecc3ea7d680` | `0cf0812633dfdd471eecf6b89c93a80733a8cd5570a970e4ff622897d7d14f8c` |
| thin-lto | `b8cdcd4e31c2901eb0e4a655896574fafe2a5a7c389507ab9973ee61e95b403b` | `13a6559d45060e3b5016d477e181f153fdf1285f94c1b67922a6dbd1498c4bc2` | `4e33835526e5442d58e50eb9b11be814a0b01b41a644a662e14c1f996fe752dd` |

## Verification

Used the locked offline Forge dev/lab environment, assertions enabled, explicit pytest selectors and bounded local peers. Worker builds and heavy tests shared a lock. Coordinator checks used a second serialized lane. Ordinary Cargo used one job and generated builds retained their existing four-job bound. Reused immutable generated artifacts went through current plan and manifest checks in each store. Main used a separate driver target. No campaign, training, timing or live venue was involved.

| Main selection (all exit 0) | Result |
|---|---|
| Builder `test_{plan,allocation,compatibility,trade_choice,trade_bindings,request_bytes,okx_pair}.py` | 146 passed, 2 deselected |
| Benchmarking `test_matched.py` and Builder `test_{analytics_choice,placement,joint,recovery_writer}.py` | 83 passed, 4 deselected |
| Builder `test_{bybit_reset,recovery_verification,completion}.py` and Conformance `test_{history,retirement}.py` | 41 passed, 1 deselected |
| Builder `test_{shared_trio_history,profile_comparison,shared_trio_verification}.py`, `test_profiles.py::{test_profile_inputs,test_profile_publication}` and `test_cpu.py::{test_compiler_requirements,test_processor_evidence,test_reject_conflicting_recipes,test_unavailable_tool}` | 13 passed, 1 deselected |
| Guarded Registry proof and veto controls in Builder `test_plan.py::test_registry_required_cases_and_vetoes` (trades and depth) | 2 passed |
| Guarded Builder `test_shared_trio_history.py::test_guarded_history_inspection` | 1 passed |
| Baseline/current single-rate decision and request byte comparisons (absent campaign, inconclusive rate, measured rate) | 1 passed |

These selections cover 287 distinct tests. A–D count overlapping checks separately. Forge-configured Ruff lint, format and strict Pyright passed on 16 changed Python files. The new examples use the same API calls and values exercised in the controls. Internal Markdown links and anchors were checked. The initial supplemental C assertion indexed the omitted default inline placement directly. It then decoded placement with the normal model and passed in both checkouts. No product change was required.

The pytest command was `python -m pytest -c forge/pyproject.toml -q` with `-m 'not database'` for ordinary regressions and `-m database` plus the guarded project root for the explicit rollback controls. Combined harnesses and command outputs are retained locally under `/tmp/mf32-coord`. The local cumulative attachment is `CHANGES.diff` (baseline through tested implementation, 24 files, 91,134 bytes, SHA-256 `550a6a35db035f097c4d7756a118826e2077fe0904aa035576ff96f2b1d3d6b8`). Reverse application checked cleanly.

## Remaining milestones and decisions

The [existing rubric](README.md#builder-estimate-and-remaining-milestones) gives C05, C06 and D13 one point each. M04 remains met. M10 remains open.

| Milestone | Credit | Remaining closure evidence |
|---|---:|---|
| H01 · Compatibility | 0.75 | Global constraints and consistent proof across more component families. |
| H02 · Parameter selection | 0.75 | Applicable measurements across further parameters and workloads. Historical E08 data was inconclusive; the two-rate winner here used synthetic evidence. |
| H03 · Connections | 0.75 | More native venue and product constraints beyond the supported partitions. |
| H04 · Execution | 0.75 | Measured justification for computational placement or additional worker layouts. |
| H05 · Conformance | 0.75 | Wider suite coverage and a decision on authoritative reuse across sessions. |
| H06 · Compiler evaluation | 0.75 | Representative workloads and an approved objective for comparative performance. |
| H07 · PGO | 0 | Representative generated-code training, provenance-disjoint holdout, a verified compatible compiler/profile pipeline, metric and budget. |
| H08 · Lifecycle | 0.5 | Approved ownership and evidence for lifecycles spanning generations. |

**Builder 8/11 (72.7%). Stage H 5/8 (62.5%).** The batch advances evidence within the existing bands. No execution task requires an outstanding architectural decision. Before expanding the contracts, the user must decide (1) trusted history discovery, adverse omission, expiry and supersession before archived passes can suppress runs, (2) supervisor-owned fresh runs or versioned native reconstructed-depth retry, with generation fencing, budgets and retirement, and (3) workloads, thresholds, hosts and resource budgets for timing, PGO or computational placement. The [reconnect note](../../design/workshop/builder/depth-integrity-composition.md#111-reconnect-ownership-decision-pending) describes both migration paths.
