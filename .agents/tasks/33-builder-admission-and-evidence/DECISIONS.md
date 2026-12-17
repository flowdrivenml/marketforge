# Decisions awaiting user approval

Each recommendation is a proposal. Approval to execute the four ready tasks leaves all three decisions open.

## 1. Can a historical pass suppress a new check?

**Recommend retaining session-local verdicts and using receipts for inspection.** Six release matches and two Thin-LTO matches demonstrated exact applicability in Batch 32. Supplied receipts cannot establish whether somebody omitted an earlier failure. This option costs no migration and requires fresh checks in a new session. Task 04 makes delivery reliable under either policy. [Conformance §§11.1–12](../../design/workshop/conformance/DESIGN.md)

**Alternative:** authorize named producers and a trusted store to supply complete exact-scope history at a defined snapshot. Specify which failures veto, how errors and supersession work, expiry, environment drift and concurrent adverse arrivals. This moves authority across a process and storage boundary. Discovery, provenance and invalidation would need implementation and potentially schema/index changes. Retain inspection-only status for legacy rows whose provenance or completeness cannot be proved.

**Acceptance before reuse:** demonstrate an omitted adverse receipt still vetoes a later pass, a concurrent failure follows an explicit snapshot rule, and a wrong host, profile, producer, expired or incomplete history triggers local verification. Preserve distinct execution errors and forced observations. Under the recommended option, a new ledger still misses after successful inspection and schedules missing cases normally.

## 2. Who owns reconnect for generated depth?

**Recommend keeping v1 single-generation and selecting versioned native retry if continuity of a running multi-owner instance is required.** Native reconstructed depth already supports retry and an independently live RPI owner. A new opt-in D13 contract would bind each owner's generation, causes, backoff and cumulative allowances to its assessment. Migration requires a versioned declaration, plans and conformance scopes. Older receipts retain their v1 meaning. [Depth integrity §11.1](../../design/workshop/builder/depth-integrity-composition.md#111-reconnect-ownership-decision-pending)

**Alternative:** let a supervisor launch fresh v1 runs. Isolated processes need less Builder migration, but the supervisor must provide an outer attempt identity when inner generation and ordinal restart at one. Restarting a paired executable affects both owners. Preserving its healthy owner would require a separately agreed process boundary. Keeping current one-shot behavior carries no migration cost.

**Acceptance before enabling either path:** approve retryable causes, per-owner retry limits, backoff and HTTP/publication budget lifetime. Demonstrate revocation, cancellation of pending HTTP, drain/fence of old output, fresh authoritative image and ordinal reset, unaffected-owner continuity when promised, and bounded exhaustion. Bind evidence to the actual policy and generation sequence. Keep external generation watch and internal retry mutually exclusive. No change to Runner follows from this brief.

## 3. What evidence and budget authorize optimization?

**Recommend a staged decision.** First approve or decline one paired release/Thin-LTO timing study on a named representative generated workload and host. Before scheduling, approve provenance, mix and invocation, primary metric and units, threshold including an inconclusive band, paired ordering/repetitions, correctness oracle and hard time/build/storage limits. Keep release as the comparator and preserve adverse runs. Current correctness/size controls cost no migration and remain a viable stopping point. [Portable controls §3](../../design/workshop/builder/compiler-tuning.md) · [PGO readiness §10](../../design/workshop/builder/profile-guided-optimization.md)

**Alternatives and migration:** approving a CPU/PGO trial would add host eligibility, instrumented builds, a compatible rustc/LLVM merge tool, independently identified training/holdout data and versioned recipe/profile provenance. Approving a worker study would add a measured bottleneck, one placement variable, queue/thread budgets and backpressure/drain checks. Preserve ordinary construction, old recipes and evidence scopes in both cases. Each study needs separate scope and resource approval.

**Acceptance before changing defaults or placement:** the named releases must agree on financial and lifecycle outputs and meet the approved metric under its stopping rule. PGO must demonstrate nonoverlap of training and held-out event identities, bind raw/merged profile digests and flags to the consuming compiler, and beat the ordinary comparator on holdout. A worker change must meet its objective while respecting revocation, bounded queues and shutdown. An inconclusive result leaves defaults intact. E08's instrumented sink, synthetic rankings and executable sizes supply no speed estimate.
