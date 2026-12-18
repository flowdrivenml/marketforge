# Independent review and correction log

The coordinator records the reviewers' inline findings and the corresponding corrections here. Each inspection used tasks review and architecture, testing and documentation. Compiler and generated artifact inspection also used the Rust performance skill. Scopes and design sections are in [the assignment matrix](README.md). The [execution journal](RESULT.md) lists main checks. Historical reports and review alone do not confer acceptance.

## First pass

| Independent scope and inspected state | Finding | Correction and regression |
|---|---|---|
| Compiler H06–07 through `7991bf02` | Synthetic P3 accepted three copies of the same observations. Host, conditions, actual compiler arguments, retained sources and PGO audit evidence were insufficient. | `7e93dad5` checks chronology including warmup, conditions, source inventory, invocation evidence and pinned PGO output. Repeat synthetic negatives and real LLVM controls. |
| A–G, RB through `9245e6d3` | A publisher waited on storage, activation depended on message ordinal and discovery held inventory during hashing. F06 lacked analytical continuation. | `10bdcda4` decouples reader and publisher, gates on coverage and owner readiness, bounds inventory, hashes selected pins, and compares continuous Spectra state. Test both independent completion schedules. |
| Same Live and execution inspection | Reporting stopped at a callback and both paper paths started with a preloaded array. | `c1a22cef` adds an off-path reporter with atomic status, independent sinks and bounded channels. `693a7056` compiles concrete paper policies and compares a stepwise peer against recorded NDJSON. |
| Financial inspection through `56b82ad6` | Python rejected supported fractional Bybit timestamps and accepted impossible times. Rust accepted positional JSON, Forge accepted malformed financial reports, and unexpected exits could look like cancellation. | `ce94bbc2`, `b74c581a`, `1025e333` and `2e546528` cover exact scaling, calendar and range checks, escaped labels, strict named records, totals, timing and signal exits. The coordinator reproduced map-valued paper labels separately and consolidated decoding. |
| Financial and Workspace reviews through `96be948c` | Selection count could be stale at registration. A digest-valid incomplete result reached comparison. Reproduction, imported setup cells, credential-like fields, default parameters and initial registry identity had inconsistent presentation or validation. | `e2b05f7a`, `cf657a0f`, `97d71a70` and `102140a3` keep original and observed counts separate, verify nested manifests, reject stale setup, present resolved requirements, redact before projection and bind the first verified registry. |
| Same Workspace inspection | No pre-build decision route, reviewed selection and kernel tests covered disconnected halves, missing links to owning histories. | `7249cc5d` exports and inspects compatible and incompatible plans separately from builds. `0886ce6a` exercises two actual kernels. It exposed double counting of queued trials, corrected in `a5075661`. Runs links under integration. |
| Deployment and optimization through `bbb904de` | Replacement could lose the prior healthy reference before final readiness. Contradictory replies, unpinned review state and service command drift could pass. | `bd05f8be` keeps recovery pending through final acceptance, checks attempts, action and target identity and verifies effective service settings. Isolated enrollment planning only. |
| Same operations inspection | A nested compiler process escaped its parent's session on timeout. Host, source checkout and supervised receipt applicability were under-specified. | `376b2b07` keeps nested tools within a disposable leader's group. Test child and grandchild cleanup. Promotion requires effective placement, designated host and separately pinned supervised receipts. Legacy observations remain readable. |

## Second pass and independent rechecks

| Scope | Reproduction and correction | Evidence |
|---|---|---|
| H06–07, E08 | The compiler verifier accepted three of 93 calls and conflicting flags. Git overrides could change the subject. Startup windows could overlap. `777ab527` ties the full cold graph and effective flags to Cargo artifacts, checks checkout and output ownership, and includes startup in chronology. | Independent inspection rejected both mutated receipts. Real Bybit prefix release and Thin LTO each reported 99 verified calls. |
| H07 | A missing control pin reached comparison and could train before rejection. `a277f4fb` uses retained inputs exclusively and rechecks assessment, source, merge tool, disjoint populations, profiles and checked builds before replay. | The original invalid pin reached zero compare, replay or output calls on recheck. Both new synthetic holdout reports had complete 93-unit generation and consumption receipts. |
| O03, O06–07 | A nested deadline looked like any SIGKILL. A 64 KiB pending host trial could never fit terminal history. Relative Runner paths failed after changing directory and a failed workload lost its exit reason. | `6678dcdd` keeps a phase-bound timeout marker and distinguishes unmarked termination. `fdd6ab92`, `9c3bd239` and `21413970` cover admission, paths, old statuses and bounded structured failures. |
| Historical and Lab | Decimal normalization erased timestamp syntax and workbook probes bypassed ZIP limits. An abandoned second cancellation could outlive the caller. Managed builds asserted a target without supplying it. | `f66f1445` checks original tokens and bounded workbook members. `4256e301` joins launch, drain, thread and disk work through repeated cancellation. `ade143f9` pins the selected compiler and host. Real release smoke and replay passed. |
| Spectra and paper | Balanced totals could mask missed threshold crossings, early fills, invented withdrawals or stopped orders with open exposure. A malformed clock or overflow could still accompany a successful exit. | `11aaaeeb`, `a5188c9a`, `09d9db0a`, `e543271d` check first crossings, time bins, signed reversals, source admission and child order transitions. The independent duplicate-clock example now fails. |
| Live | Simultaneous writer and session failure lost one error. Drain timing included unrelated allocation. The diagnostic retained duplicate replay rows. Depth hints accepted positional manifests. | `6e3dcfd7`, `7c35309a`, `e291ae64` cover dual failure, provenance, resource release and named bounded records. Rechecked both reader completion schedules. |
| Lab and TUI | An obsolete Overview heartbeat replaced a verified Results registry. Template import could publish unreadable notebooks. Selecting a trial loaded the whole study. Two clicks could race the first completed layout. | `d5bc8451`, `104a65dc` and `b88ff2d9` preserve the pinned identity, preflight template bytes, bound lookup and wait for real rendered geometry. Initial 361 passes and two failures. Full repeat 370 passed. |
| L01–04 and T07 | The probe checked another mount. Stale service state could pass without a running main PID. Stop could hide a committed receipt. Contradictory recovery and oversized rejection diagnostics made status unreliable. A surrogate ELF left the C06 boundary untested. | `c21b372c`, `8661b5f2`, `3d1de43b`, `6fb03cc3` and `99eb5162` validate effective facts, joined receipt visibility, recovery and bounded diagnostics. Real generated package staged inertly. No service activation credit. |
| B07–09 | Financial implementations had no trusted export. `ef389f09` and `28280422` add explicit development declarations and six bound cases. The new history check lacked Forge's testing purpose. Three included Rust files outside package roots were missing from source provenance. | `cf3fa2c2` sets the test environment within the existing rollback guard. `4e420b81` pins the shared decoder, Live trade adapter and session module. Each changed digest invalidates the source revision. Thirteen integrated checks passed. |

## Final cross-subsystem review

- A real hot rollback journal caused an active Optuna resume to fail
  during read-only initialization. `669ad292` lets SQLite recover the
  journal only under the verified lock and pinned definition. A child
  exits abruptly after spilling uncommitted changes. The test verifies
  byte-for-byte recovery and a subsequent trial. Read-only inspection
  and wrong pins or incompatible declarations leave the files untouched.
- The two-kernel test substitutes the publication lookup. `ae201b22`
  separately binds only the connection factory to a rollback transaction.
  Actual inventory, registered lookup, exact member and interval, physical
  Parquet values, changed manifest refusal and missing publication refusal
  passed in that transaction.
- Workspace §§8–9 lacked direct operational report inspection. `3ec765f3`,
  `0e8e69ba` and `ac899f78` share a bounded reader across CLI and TUI.
  A real synthetic WebSocket peer confirmed a ready observation and a
  final retired session. An early peer prototype omitted the close reply.
  Returning the server close frame fixed the protocol failure. A collector
  completion and redirected bootstrap output were also inspected.
  At `508a518b`, a second review confirmed rejection of zero-frame
  readiness and a high price inconsistent with the exact bar scale.
  The repeat on that commit passed 112 observation and workflow cases
  and 13 financial Registry and Conformance cases.
- Replaced an unrelated historical Batch 09 prompt at the Lab tracking
  design path with the implemented registration contract. Removed obsolete
  standing credential instructions from the execution environment guide.
  Corrected the Lab search scope and linked the producer-owned evidence.

## Audit limits

Reviewers checked the admitted local contracts against the linked designs,
executable evidence and failure reproductions. They did not authorize new
measurement campaigns, market access, VM operations, credential use,
persistent migrations or general Builder lifecycle changes. See
[acceptance](ACCEPTANCE.md) for gates that local substitutes cannot close.
