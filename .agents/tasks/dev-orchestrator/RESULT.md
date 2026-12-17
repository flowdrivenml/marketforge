# Development orchestrator result

Verified locally on main. The starting revision was
`fdd83847da3223175e26aad8697e3545f779ea1b`. Isolated commits
`489749d77b2344ad8f86078bee3b8ded7fbf466a` and
`c8acc755284d585dfd0a020124b05f0401c80f6b` were integrated with
`3d8a14adec00df0a6681b7f69a64ef0d3d08fe45` at
`aab5f27a57be6ffb6228c5855e94e628acab3679`. The updated inventory includes
E04.4 and E04.5. No collector implementation was run or changed by this task.

## Acceptance and evidence

- Scope and recovery passed synthetic Git and subprocess tests. They cover
  explicit selectors, dependency blocks, planning and scope changes, quota
  fallback, partial edits, interruption, ownership, failed checks,
  correction, stale verdicts, repeated defects, missing reviewers, report
  drift, evidence preservation, local integration and cleanup.
- The [guide](../../orchestrator/README.md) and example cover all three
  provider routes. Subscription gates were exercised with fake CLIs only.
  No hosted inference, existing development run, exchange connection,
  full MarketForge suite, model download or configuration change.
- One local smoke invocation through Codex CLI 0.178.0 used
  `qwen4:35b-a3b`, digest
  `2590105c1e3ff8b0af8a47323af2ad954b1d4d547ff93b56ec765f9967d397cd`.
  It had the newest local Qwen modification timestamp in the inventory,
  2026-12-10T00:33:59.304231865Z. The read-only session used a disposable
  directory with no repository data and a 180-second bound. Exit 0, one
  successful shell read, matching tool output and exact final marker.
  The random marker was absent from the prompt. This tested basic local
  tool use only, before final policy changes. It did not test a full run.

## Verification

The following exited 0 on the integration candidate and again on main.
The selected tools came from the existing Forge development environment.

| Command | Evidence |
| --- | --- |
| `uv lock --project forge --offline --check` | Lock consistent |
| `pytest -q -c forge/pyproject.toml .agents/orchestrator` | 45 passed, 0 failed or skipped |
| `ruff format --config forge/pyproject.toml --check .agents/orchestrator` | 13 files formatted |
| `ruff check --config forge/pyproject.toml .agents/orchestrator` | Clean |
| `pyright -p forge/pyproject.toml .agents/orchestrator` | Strict, zero errors or warnings |
| `sh -n mf-dev` and `./mf-dev --help` | Valid launcher and command list |
| `./mf-dev run --task E04.3 --dry-run --config .agents/orchestrator/example.toml` | One historical assignment, no dispatch |

Checked local Markdown links and both example role configurations.
An illustrative link was corrected and checked in its batch directory
context. Internal documentation only. No public site change or publication.

## Decisions and limitations

Used tasks, testing, git and documentation (Development profile).
Applied the [repository boundaries](../../design/platform/repository-structure.md)
§§1, 2, 8 and [Workspace](../../design/workspace/README.md) §§2, 6.
The coordinator serializes writes and shared checks. It requires explicit
check commands, ownership and prerequisite attestations. Account billing
and model entitlements require operator confirmation. Real hosted clients
and end-to-end live model workflows remain untested. See [review](REVIEW.md).

Local CHANGES.diff covers the isolated implementation through `c8acc755`
and exactly matches the integrated comparison from `3d8a14ad` to `aab5f27a`.
The Git reverse check against the index passed. Size 118,341 bytes, SHA-256
`f55659db750ed2838d55342accbe48e039b056c9fc0bcc809c0d631f0ca5e41e`.
No push or remote publication performed.
