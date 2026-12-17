# AI-assisted development

Use `./mf-dev` to preview a task, assign work and have an independent reviewer check the exact commit before it reaches local `main`. This Python coordinator lives in [`.agents/orchestrator/`](https://github.com/flowdrivenml/marketforge/tree/main/.agents/orchestrator). It runs separately from the [Forge data pipeline](orchestration.md) and the trading runtime. It never pushes.

## Preview Batch 14 without inference

Start at the repository root on a POSIX system with Git, Python 3.12 or newer and Pydantic 2. The [launcher](https://github.com/flowdrivenml/marketforge/blob/main/mf-dev) uses `forge/.venv/bin/python` if executable, otherwise `python3` on `PATH`. If needed, use the [Forge development environment](setup.md#install-the-toolchains) to supply those dependencies. No model, account or provider CLI is needed for either command.

```bash
./mf-dev --help
./mf-dev run --batch 14 --dry-run --config .agents/orchestrator/example.toml
```

Find `remaining` in the JSON. This excerpt shows why the historical archived replay assignment cannot start with the [example policy](https://github.com/flowdrivenml/marketforge/blob/main/.agents/orchestrator/example.toml).

```json
{
  "remaining": {
    "E04.5": [
      "configure owned paths and required verification commands",
      "prior result or review: reconcile before dispatch",
      "requires C04",
      "requires C07",
      "requires E04.4"
    ]
  }
}
```

The example configures providers and run limits but grants no write paths. Each remaining ID maps to its blockers. An empty list means the scheduler sees no blocker for that ID. Review the manifest's scope, acceptance criteria, dependencies, design sections and routes against the Markdown. The parser can miss requirements expressed in prose.

**Exit 0 means the preview succeeded.** It grants no authority and proves neither provider availability nor readiness to run. Preview reads the current checkout, including local edits. Check `preview_has_local_edits` for changes under `.agents/` or to `AGENTS.md`. A real development run takes its inputs from committed local `main`. Preview creates no worktree, checkpoint or provider session.

## Decide what to authorize

[AGENTS.md](https://github.com/flowdrivenml/marketforge/blob/main/AGENTS.md) defines the development contract and selects skills. The [standards](https://github.com/flowdrivenml/marketforge/tree/main/.agents/standards) govern coding, testing and Git. The [skills](https://github.com/flowdrivenml/marketforge/tree/main/.agents/skills) describe how to plan, execute, test, document, review and revise. Follow the relevant design sections and check which decisions the code implements. Proposals and deferred work grant no permission to implement them.

The [roadmap](https://github.com/flowdrivenml/marketforge/blob/main/.agents/tasks/ROADMAP.md) names capabilities and prerequisites. A numbered batch README and its linked assignments define the deliverables and acceptance criteria. Your trusted TOML policy selects role routes, defines which paths a candidate may change, adds checks and records verified prerequisites. It cannot remove a Markdown dependency or authorize a larger task.

### Choose one selector

Use one selector per `./mf-dev run`. Add `--dry-run` while inspecting scope. Dependencies outside the selection are never scheduled automatically.

| Selector | What enters the run |
| --- | --- |
| `--task Z99.1` | One exact assignment ID. |
| `--batch 99` | Assignments in that numbered batch. |
| `--from 98 --until 99` | Both endpoints and every batch between them. Each number needs a mapping or an explicit planning allocation with `--plan`. |
| `--milestone M99` | The explicit list in `[milestones]` for a milestone listed in the roadmap. |
| `--roadmap` | The inventory plus roadmap capabilities without their own assignment. Add `--pause-every 2` to pause every two completed batches if work remains. |

The numbered selectors above are synthetic. For a real example, [Batch 14](https://github.com/flowdrivenml/marketforge/blob/3d8a14adec00df0a6681b7f69a64ef0d3d08fe45/.agents/tasks/14-trade-collector/README.md) included E04.5, an offline replay check. Accepting E04.1 through E04.5 individually does **not** close the E04 collector capability. While only partial assignments exist, the coordinator rejects an attestation for the parent and blocks planning it. A dependent capability requiring E04 can therefore remain blocked even after all selected slices pass.

For an unassigned capability, allocate a distinct unused batch number (for example, `plan_batch = 100`) under its task policy and supply paths, checks and design sections. Add `--plan` explicitly. A read-only planner returns a specification. The coordinator commits the new README, parses it again, checks scope and dependencies and requires independent review. **An accepted plan proceeds to implementation in the same run.** Stop for new prerequisites or decisions. Deferred entries, ambiguous dependencies, missing acceptance criteria and unresolved prior evidence can all stop a roadmap short.

## Configure providers

Copy the example to a private file outside the checkout and pass its path with `--config`. Define a worker and reviewer for implementation, a correction route when retries are enabled and a planner for new specifications. An audit needs only a reviewer. Use a trusted repository, hooks, clients and policy. Keep secrets out of the environment, checks and reports. Hosted routes send task context to the selected service.

### Local only

Replace every tag with the exact installed, tool-capable Ollama tag. Run Ollama locally and put a compatible Codex CLI on `PATH`. The coordinator needs both even for local inference. It calls `codex exec --oss --local-provider ollama -m TAG` with a temporary home. The [loopback adapter](https://github.com/flowdrivenml/marketforge/blob/main/.agents/orchestrator/ollama.py) checks the inventory on `127.0.0.1:11434`, rejects remote models and pins the digest. Its proxy permits requests for that tag and prevents pulls. Omit `effort`.

```toml
timeout = 900
retries = 2
parallelism = "auto"

[roles]
worker     = [{ provider = "local", model = "qwen4:35b-a3b" }]
correction = [{ provider = "local", model = "qwen4:35b-a3b" }]
planner    = [{ provider = "local", model = "qwen4:35b-a3b" }]
reviewer   = [{ provider = "local", model = "qwen4:35b-a3b" }]
```

`timeout` is in seconds per provider or check subprocess (1–14,400, default 900). Authentication has a shorter cap. `retries` allows 0–10 correction rounds, default 2. It also bounds retries of certain failed phases on manual resume. `parallelism` accepts `"auto"`, `"sequential"` or a positive upper bound. One coordinator holds the common Git lock and schedules one writer at a time even with a higher bound.

### Optional hosted routes

!!! warning "Confirm account settings first"
    Verify access to each model and effort. Disable paid overages, extra usage and automatic purchases where applicable before setting `overages_disabled = true`. The setting is your attestation. The coordinator cannot verify billing, live entitlement or remaining quota. Stay local if you cannot confirm the account limits.

The [provider adapters](https://github.com/flowdrivenml/marketforge/blob/main/.agents/orchestrator/providers.py) require the official clients on `PATH`. Remove API key, token and alternate backend overrides. Every hosted role entry, including a fallback, must match a `subscriptions` entry exactly.

- **Codex** requires saved ChatGPT sign-in in the default home. `codex login status` must report `Logged in using ChatGPT`. The model must be listed in `~/.codex/models_cache.json` and support the requested reasoning effort there.
- **Claude** requires `claude auth status --json` to identify a first-party `claude.ai` plan with no API key source. The adapter accepts `pro`, `max`, `ultra`, `team` or `enterprise` as subscription types. Verify model and effort support separately. Claude workers can edit files without shell access. The coordinator handles checks and Git.

Use this as a separate policy. Keep top-level fields before `[roles]`. For **Astra Ultra review**, replace the local `reviewer` line with the exact one below and include its matching subscription and confirmation. Other roles can remain local. The model names illustrate policy syntax and do not imply account access.

```toml
timeout = 900
retries = 2
parallelism = "sequential"
overages_disabled = true
subscriptions = [
  { provider = "codex", model = "gpt-6.2-sol", effort = "high" },
  { provider = "codex", model = "gpt-6.3-astra", effort = "ultra" },
  { provider = "claude", model = "sonnet", effort = "high" },
]

[roles]
worker = [
  { provider = "codex", model = "gpt-6.2-sol", effort = "high" },
  { provider = "local", model = "qwen4:35b-a3b" },
]
correction = [{ provider = "codex", model = "gpt-6.2-sol", effort = "high" }]
planner = [{ provider = "claude", model = "sonnet", effort = "high" }]
reviewer = [{ provider = "codex", model = "gpt-6.3-astra", effort = "ultra" }]
```

The [policy model](https://github.com/flowdrivenml/marketforge/blob/main/.agents/orchestrator/models.py) accepts hosted efforts `low`, `medium`, `high`, `xhigh` and `max`, plus `ultra` and `persistent` for Codex. Client support can be narrower. A missing binary can produce `executable unavailable`. For `unavailable Codex model or effort in saved catalog`, check sign-in and refresh the catalog through the client. A changed route requires a new run.

The first route is primary. A hosted primary may have one fallback. Explicit quota exhaustion can switch routes after the worktree reconciles cleanly. A missing reviewer executable can also trigger a configured substitute. Local primaries cannot fall back. Authentication failures, ordinary throttling, timeouts and malformed responses do not trigger fallback. Check the recorded status. A timeout, malformed response or generic provider failure can exhaust the retry budget, even on the first failure with `retries = 0`. There is no general timed quota scheduler. Resume manually only for a recoverable `paused` run. Stop for review if the status is `exhausted`.

## Define the task policy

Suppose a synthetic batch `.agents/tasks/99-example/README.md` links to `01-example.md` headed `# Z99.1 — Validate a sample`. Its roadmap contains Z99 and milestone M99. The assignment has a `## Dependencies` section with `Z98.1`, numbered design references and explicit `## Acceptance criteria`. Append this fragment to either provider policy. Quote dotted IDs so TOML keeps each ID as one key.

```toml
[milestones]
M99 = ["Z99.1"]

[accepted]
# "Z98.1" = "<full verified ancestor commit>"

[tasks."Z99.1"]
paths = ["example.py", "tests/test_example.py"]
checks = [["python", "-m", "pytest", "-q", "tests/test_example.py"]]
design = [".agents/design/platform/repository-structure.md §1–2"]
dependencies = ["Z98.1"]
```

`paths` lists repository-relative files or directory prefixes. `checks` contains argument arrays executed directly, without shell expansion, as your user. Make the tools available on `PATH` in both checkouts. Keep commands deterministic and offline. After the worker runs, the coordinator checks Git history and working tree status for out-of-scope candidate changes. The path list cannot prevent other writes during execution or sandbox builds and checks.

To attest Z98.1, first inspect the actual prerequisite commit, tests, `RESULT.md` and `REVIEW.md`. Resolve the reviewed revision with `git rev-parse --verify "${reviewed_ref}^{commit}"` and check `git merge-base --is-ancestor "$sha" HEAD` using the result as `sha`. Only then replace the commented placeholder with the verified 40-character lowercase SHA and uncomment it. Ancestry alone cannot establish acceptance. A selected assignment with prior result or review evidence is held for reconciliation. Attesting that exact ID skips it. A selected assignment without such evidence cannot be skipped this way. The coordinator never applies earlier diff files as patches.

Preview the policy against the matching inventory before dispatch. The following example assumes the synthetic files exist and the policy is saved outside the checkout.

```bash
policy="$HOME/.config/mf-dev.toml"
./mf-dev run --task Z99.1 --dry-run --config "$policy"
```

Once the full change is authorized, remove `--dry-run` to start real inference and local writes from `main`.

## Follow a run through integration

1. **Select.** The [coordinator](https://github.com/flowdrivenml/marketforge/blob/main/.agents/orchestrator/coordinator.py) freezes the baseline, assignments, input hashes and policy fingerprint. It creates branch `mf-dev/<run>` in `~/.local/state/mf-dev/<run>/tree` and selects the first ready assignment.
2. **Implement and check.** The worker commits locally or hands off owned edits for a coordinator commit. The coordinator checks the candidate paths and runs the required commands in the isolated worktree. The last selected assignment in a batch also runs the combined checks.
3. **Review and revise.** A fresh read-only reviewer inspects the assignment, source, checks and baseline-to-candidate diff. The returned commit must match the candidate exactly. `ACCEPTABLE` requires passing evidence and no confirmed defects or amendments. `CORRECTIONS REQUIRED` sends confirmed in-scope defects to correction, then repeats checks and review on a new candidate. Advice grants no extra scope.
4. **Integrate and verify.** The coordinator appends evidence to `RESULT.md` and `REVIEW.md` in a report commit for each verdict. Only those reports may differ after acceptance. With `origin` configured it fetches `main` and checks ancestry. It fast-forwards clean, unchanged local `main` and repeats the checks there. **A failed post-integration check leaves the commit on main.** Scheduling stops without automatic rollback.

!!! warning "Check the actual test result"
    Require meaningful exit codes and inspect selected test counts. A nonzero exit fails the check. On exit zero, the current [check parser](https://github.com/flowdrivenml/marketforge/blob/main/.agents/orchestrator/coordinator.py) can accept `1 passed, 1 failed` or reject `0 failed` alone. It requires a positive pass count only when it recognizes counts. Never rely on a summary string to signal failure.

## Audit an existing candidate

**This example calls a real reviewer and consumes inference.** It illustrates a standalone historical audit of E04.5. Use it only with explicit authorization and a configured reviewer. The baseline must be an ancestor of the candidate.

```bash
./mf-dev audit --task E04.5 --base b4701350 --candidate 3d8a14ad \
  --config "$HOME/.config/mf-dev.toml"
```

The audit reads the assignment in an isolated candidate checkout, regenerates the comparison and records a private verdict for that exact SHA. It skips implementation and the normal check phase. It leaves local `main` and tracked task reports unchanged. An audit **preview** requires `HEAD` to equal the candidate. Adding `--dry-run` to this historical example on a newer checkout fails with `preview from the candidate checkout`. The historical candidate itself predates the launcher. To preview the current checkout, use a task present at `HEAD` and omit `--candidate`.

## Inspect and recover a run

Save the 16-character run ID from stderr. The [CLI](https://github.com/flowdrivenml/marketforge/blob/main/.agents/orchestrator/cli.py) prints a JSON summary on stdout. Set `RUN_ID` to the saved value and inspect the phase, `next_action`, candidate, checks, events and `remaining` before deciding how to proceed.

```bash
./mf-dev status "$RUN_ID"
```

| Status | What to do |
| --- | --- |
| `running` | Check ownership and any surviving subprocess group before intervening. A checkpoint may outlive an interrupted process. |
| `paused` | Inspect the cause. A scheduled batch checkpoint or transient outage may allow same-policy resume. Reconcile partial work first. |
| `blocked` | No remaining assignment is ready. Resolve dependencies or scope and authorize a new run. |
| `exhausted` | A defect ID repeated, the correction budget ran out or certain phase failures exceeded their retry limit. Review manually before a new decision. |
| `complete` | Inspect integrated commits and check results. For an audit, read the verdict even when the status is complete. |

Exit **0** means successful preview, completed development run or acceptable audit. Exit **1** means incomplete work or a non-acceptable audit. Exit **2** indicates a command, setup or validation error. `status` uses the recorded outcome.

!!! danger "An inconclusive review needs a human decision"
    During development, `INCONCLUSIVE` or an amendment can pause the run at `reviewer`. Resume can ask again about the **same candidate** and proceed on a later acceptance without requiring new evidence. Stop here. Resolve the evidence gap or obtain explicit authorization for the change in scope before any retry. Repeated verdicts alone cannot resolve the finding.

Wait for outstanding children. Inspect the worktree branch, saved revision, index, unstaged changes and untracked files. Preserve partial work and any ignored file blocking the fast-forward before reconciling. Never delete locks or reset another checkout. If the candidate or `main` diverged, review the differences separately. For a recoverable pause, resume with the original policy. A different configuration fingerprint is rejected. New assignments cannot enter the frozen scope. This can dispatch providers and continue integration.

```bash
./mf-dev resume "$RUN_ID" --config "$HOME/.config/mf-dev.toml"
```

### Find the evidence

Checkpoints live below the Git common directory (`git rev-parse --git-common-dir`) in `mf-dev/<run>.json`. The [repository layer](https://github.com/flowdrivenml/marketforge/blob/main/.agents/orchestrator/repository.py) archives candidate diffs under `mf-dev/<run>/<task>/<candidate>/` and displaced local attachments under `mf-dev/<run>/previous/`. Inspect retained worktrees for incomplete work or caches. Clean, preserved worktrees may be removed automatically.

The batch directory receives a cumulative `CHANGES.diff` and, after correction, a `REVISION.diff` from the previous candidate. Interleaved assignments can use individual comparisons. If a batch cancels its own changes, the final attachment shows the last reviewed assignment. Use the archive for earlier comparisons.

### Understand what was verified

One worktree can reuse local build outputs across phases. Each provider invocation starts a fresh session, including independent review. Provider prompt caching is separate. The coordinator does not retain cache-hit or token usage metrics, so neither reuse nor savings can be inferred from a resumed run.

The [offline suite](https://github.com/flowdrivenml/marketforge/tree/main/.agents/orchestrator) uses disposable Git repositories, fake CLIs and a loopback fixture. A [historical smoke test](https://github.com/flowdrivenml/marketforge/blob/96cce48be4add3671c4c6302d7ae8387936e6a81/.agents/tasks/dev-orchestrator/RESULT.md) demonstrated one basic local tool read. Full local development runs and hosted end-to-end operation remain unverified by that evidence.
