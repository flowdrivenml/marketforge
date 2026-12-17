# MarketForge development orchestrator

`./mf-dev` coordinates local development from the repository root. It uses
Python 3.12+, Pydantic 2 from the existing Forge environment, Git and POSIX
process groups and locks. The launcher prefers `forge/.venv/bin/python` and
otherwise uses `python3`. It adds no runtime package, Forge command or service.

## Inspect scope first

Run a preview from the checkout you intend to use. It reads Markdown and
prints JSON without creating worktrees, checkpoints or provider sessions.
Local edits can affect previews. Real runs freeze **committed** local main.

```sh
./mf-dev run --task E04.3 --dry-run
./mf-dev run --batch 14 --dry-run
./mf-dev run --from 14 --until 20 --dry-run
./mf-dev run --roadmap --pause-every 2 --dry-run
```

The range example reports an unmapped batch until all seven batches exist
or have explicit planning allocations. The [roadmap](../tasks/ROADMAP.md)
defines capabilities. Batch [14](../tasks/14-trade-collector/README.md)
defines smaller assignments. E04.3 depends on E04.2, C04 and C07. Its offline
result leaves E04 open. An assignment with prior review or result evidence is
held for reconciliation. The coordinator never applies an existing patch.

[manifest.py](manifest.py) reads numeric batch folders, local assignment
links and inline ID headings. Use a first line such as `# Z99 — Title`,
numbered design links such as `[Design](../../design/platform/repository-structure.md) §1–3`,
a `## Dependencies` section with comma-separated IDs or `None`, and
`## Acceptance criteria`. Include the assignment link in the batch README.
A single-task batch may use its README as the assignment. The manifest keeps
the assignment text, shared acceptance, source hashes and baseline. Agents
must follow the linked requirements, constraints and current AGENTS.md §4
in every mode. Only explicit Markdown structures and selected legacy forms
are machine-readable. Inspect prose, inherited constraints, section numbers,
gated stages and dependencies in the preview before granting execution.
Resolve ambiguous Markdown separately. A roadmap entry alone grants no permission.

## Configure an authorized run

Copy [example.toml](example.toml) to a private file outside the repository.
The active example defines only local routes and grants no task paths.
For each selected ID set `[tasks.Z99]` (quote dotted keys, e.g.
`[tasks."E04.3"]`). Supply relative file or directory prefixes in `paths`
and nonempty argument arrays in `checks`. Include combined acceptance checks
on the final dependent assignment. Add `design` references and `dependencies`
when the Markdown lacks explicit links or edges. Use `rust_performance = true`
for a concrete Rust performance assignment. Configuration narrows execution
and adds checks. It cannot remove a Markdown prerequisite.

Only use trusted policy files, repositories, Git hooks and provider binaries.
Check commands run directly with your user privileges in both the isolated
checkout and main. Authorize only deterministic offline commands with meaningful
exit codes. Configure any required toolchain on PATH. Never include secrets
in policy, prompts, checks or evidence. The coordinator bounds output, suppresses
transcripts and rejects recognizable credentials. It cannot guarantee that
arbitrary tools or generated text are safe. CLI sandboxes and Git path checks
do not isolate untrusted builds. Keep secrets out of the execution environment.

Use `[accepted]` for explicitly verified prerequisites, keyed by exact ID and
full ancestor SHA. Each entry is your attestation after inspecting source,
RESULT and REVIEW. Ancestry alone cannot prove acceptance. Selected historical
assignments with evidence can be skipped this way. Partial assignment IDs
never satisfy the parent. Use `[milestones]` to map a listed milestone to an
explicit list of assignment IDs. Unknown or absent mappings are rejected.
For an unassigned capability, allocate a distinct unused `plan_batch`, supply
design, paths and checks, and explicitly add `--plan`. A read-only planner
returns a new README. The coordinator commits and reprojects it, then requires
independent acceptance before implementation. New prerequisites, partial
capabilities, deferred decisions and ambiguous scope require a new authorization.

The following commands illustrate future authorized work with a synthetic
inventory. Each invocation starts a separate run. Choose one selector.

```sh
policy="$HOME/.config/mf-dev.toml"
./mf-dev run --task Z99 --config "$policy"
./mf-dev run --batch 99 --config "$policy"
./mf-dev run --from 98 --until 99 --config "$policy"
./mf-dev run --milestone M99 --config "$policy"
./mf-dev run --task Z99 --plan --config "$policy"
./mf-dev run --roadmap --pause-every 2 --config "$policy"
./mf-dev audit --task Z99 --base "$BASE" --candidate "$COMMIT" --config "$policy"
```

`audit` reads an existing assignment in the candidate checkout and generates
a fresh comparison from its ancestor. It records the verdict privately and
leaves main and tracked reports unchanged. Supply actual implementation
revisions. Preview historical audits from a matching checkout.

## Provider and billing boundaries

Each role has one primary and at most one explicit fallback. Each invocation
starts a fresh session. The reviewer has read-only tools and its own route.
Explicit quota exhaustion can select the second route after a clean boundary.
A missing reviewer executable or unavailable local reviewer may use an
explicit substitute. Authentication failures, ordinary throttling, timeouts
and malformed responses pause without switching. Local primaries cannot fall
back. Without a reliable reset the coordinator waits for manual resume.

- **local** uses Codex CLI with `exec --oss --local-provider ollama -m TAG`.
  [ollama.py](ollama.py) checks the loopback inventory on port 11434, tool
  capability and digest. A temporary loopback proxy admits inventory reads and
  length-delimited Responses requests for that tag only. It denies pulls.
  Use an installed local tag, no effort, and a compatible Codex OSS client.
- **codex** requires saved ChatGPT sign-in in the default home. The adapter
  checks login status and the visible model and effort in
  `~/.codex/models_cache.json`, uses a forced ChatGPT route and reads JSONL
  with a final schema. An absent or stale catalog can prevent dispatch.
- **claude** requires the official CLI and a first-party Claude plan sign-in
  confirmed by `claude auth status --json`. It uses `claude -p`, native
  `--json-schema` output and optional `--effort`. Claude workers can edit
  with no shell. The coordinator mediates Git and executes checks.
  See the [CLI reference](https://code.claude.com/docs/en/cli-reference)
  and [plan billing guidance](https://support.claude.com/en/articles/15036540).

For hosted roles, explicitly list each supported provider/model/effort tuple
in `subscriptions`. Confirm access in the account first, disable paid extra
usage, credits-based overages and automatic purchases where applicable,
then set `overages_disabled = true`. If you cannot establish subscription-only
billing, use local. The CLI cannot independently prove account settings,
live entitlement, remaining quota or every model's effort support. The
allowlist is an operator attestation. Remove API-key, token and alternate
backend overrides. No credentials belong in run state. Provider versions
with different flags, auth output or result schemas may fail closed.

## Review and recovery

One coordinator holds the common Git lock. It schedules ready assignments
serially for the shared integration branch, Cargo target and reports.
`parallelism` accepts `auto`, `sequential` or a positive upper bound.
This implementation uses one writer even with a higher bound. Independent
external agents must coordinate ownership of main and shared build targets.
Each run reuses an isolated worktree. Only the coordinator fast-forwards
clean, unchanged main after checking origin when configured. It never pushes.
A conflicting ignored file stops the fast-forward. Preserve the local file
outside the conflicting path, confirm main is unchanged and resume.

Workers commit locally or hand off owned edits for a mediated commit. The
coordinator reruns required checks, checks reported test counts when visible,
and requires an independent `ACCEPTABLE` verdict on the exact candidate.
Confirmed defects go to correction. Advice adds no work. Inconclusive
reviews pause. Report-only commits preserve previous RESULT.md and REVIEW.md.
Checks repeat after integration. A failed post-integration check leaves the
commit on main and stops further scheduling. Inspect the checkpoint before
continuing. No automatic rollback or history rewriting occurs.

```sh
./mf-dev status "$RUN_ID"
./mf-dev resume "$RUN_ID" --config "$policy"
```

The CLI prints a run ID on stderr and a JSON summary on stdout. Exit 0 means
a successful preview, completed run or acceptable standalone audit. Exit 1
indicates incomplete work or a non-acceptable audit. Exit 2 indicates a
command, configuration or setup error. Status shows the recorded phase,
candidate, checks, retries, provider events and remaining blockers.

Checkpoints live under the Git common directory in `mf-dev/<run>.json`.
Candidate diffs are archived under `mf-dev/<run>/<task>/<candidate>/`.
The batch directory receives CHANGES.diff and applicable REVISION.diff.
Interleaved batches use assignment-specific comparisons. When accepted
assignments leave no net implementation change, CHANGES.diff shows the
last assignment's reviewed change. Each candidate comparison remains in
the archive. Empty individual comparisons and failed Git commands still
stop the run. Displaced local attachments are preserved in the run's
`previous/` directory.
Worktrees live in `~/.local/state/mf-dev/<run>/tree` on branch `mf-dev/<run>`.
Clean, preserved worktrees can be removed automatically. Retained worktrees
may contain evidence, caches or incomplete work.

Resume with the same configuration. After interruption check process
ownership, branch, revision and staged, unstaged and untracked files.
Wait for surviving children. Preserve partial work before reconciling to
the saved revision. Never delete locks or reset an unrelated checkout.
Resume retries the recorded phase only after reconciliation. If a candidate
or main diverged, review it separately and authorize a fresh run when needed.
A blocked queue, exhausted correction budget or repeated finding needs a new
decision. A batch checkpoint pauses after the requested number of accepted
batches when work remains. New assignments never enter a resumed run.

## Verify the tooling

From a checkout with the locked Forge development environment, run
`forge/.venv/bin/pytest -c forge/pyproject.toml .agents/orchestrator`.
The tests use disposable Git repositories, fake CLIs and a loopback fixture.
They require no provider accounts, installed models or development batches.
