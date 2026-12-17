# AI-assisted development documentation and Pages recovery

**VERIFIED locally on main.** The contributor guide, theme, navigation and
Pages workflow passed combined verification and [independent review](REVIEW.md).
The orchestrator, existing task outcomes and runtime are unchanged by this work.

## Revisions

| Role | Commit |
| --- | --- |
| Original implementation baseline | `135deb4a7689eae8320f00a916e0497fae3ece91` |
| Pages recovery | `935b8d33f4ec1feb2feebb0a6662e85dd2cbe775` |
| Guide and navigation | `8e438e02564dc9d7acafdbfc2bbe4b4b997afd88` |
| Theme and README, before review fixes | `31516706dfd0eb977f33edbdc2a357e8651cfcf7` |
| Guide corrections | `f19b907f886985ef9b847db7380ea3294ec0efc1` |
| Notice correction and tested implementation | `a702b350320a06c2cd36a62999fd9a541a33a798` |
| Main before integration | `be4b2185d4570e6110a79c954a09eefb9ae1ab76` |
| Integrated and retested main | `efa94c1cf2a5361d120a5af0b1de0194da65a8c7` |

The handoff audited `96cce48b`. Local `2250d4d3` added ignored-file
protection and a fallback for cancelling batch changes. The guide accounts
for both. The existing outcome updates became `135deb4a` before isolation.
Two concurrent collector commits added E04.6 on main. The incoming eight-file
documentation diff matched the isolated implementation byte for byte.

## Acceptance and verification

All final commands below exited 0 unless an expected rejection is specified.

| Check | Result |
| --- | --- |
| `sh -n mf-dev`, `./mf-dev --help` and subcommand help | PASS. Verified command names and selectors. |
| `./mf-dev run --batch 14 --dry-run --config .agents/orchestrator/example.toml` | PASS. E04.5 excerpt matched before and after integrating E04.6. Preview only. |
| `forge/.venv/bin/python -m pytest -q -c forge/pyproject.toml .agents/orchestrator` | PASS. 48 passed, 0 failed, 0 skipped on the task revision and integrated main. Disposable Git, fake clients and loopback. |
| `forge/.venv/bin/python -B <temporary>/examples.py` | PASS. Extracted TOML fences, checked local and hosted variants, task fragment alone and appended to both, Astra substitution, three invalid controls, selector projections in synthetic Markdown, Bash syntax, CLI argument parsing, JSON excerpt and Git source references. |
| `./mf-dev audit --task E04.5 --base b4701350 --candidate 3d8a14ad --dry-run --config .agents/orchestrator/example.toml` | PASS. Expected exit 2 on a different checkout. Git ancestry and manifest projection from an archive of the candidate succeeded. No real audit. |
| `(cd docs && .venv/bin/zensical build --clean --strict)` and `python3 docs/check_links.py` | PASS. 159 HTML pages, local links, assets, fragments and exact Bybit recipe match. Zensical 0.1.1 on Python 3.13 and a separate clean Python 3.12.3 build of the tracked sources. |
| `actionlint .github/workflows/docs.yml` and `python3 <temporary>/action-checks/verify.py` | PASS. actionlint 1.7.12. Checked the five official action manifests, supplied and required inputs, artifact name, deployment output, job permissions and dependency order. |
| `python3 <temporary>/browse.py <temporary>/visual.py` and the acquisition notice check | PASS. Headless Firefox 155, both themes, widths 320, 360, 390, 768, 1024 and 1440. No page overflow. Details below. |
| `git diff --check`, `git diff --cached --check`, `git ls-files .github`, `git check-ignore`, `git apply --check --reverse --index` | PASS. Only the documentation workflow is tracked under .github. Templates, other workflows, generated site, caches, virtual environments and diff attachments stay ignored. Both patches reverse-check against main. |

The browser followed the overview link, checked active navigation, keyboard
focus, mobile drawer and table of contents, search for `mf-dev`, headings,
tables, scrollable examples, copy controls, underlines, logo and favicon
references, and distinct warning and danger callouts. Body link contrast
was 11.03 to 1 in slate and 6.77 to 1 in light mode. The lowest sampled
code contrasts were 7.31 and 6.08 to 1 respectively. The browser loaded
a local MathJax bundle in place of the CDN. Other browsers and CDN delivery
were outside this verification.

Temporary probes initially assumed a border on admonitions and selected
a hidden copy of the mobile contents link. The corrected checks inspect
the actual warning backgrounds and visible link. A temporary environment
link also caused a Git path probe error and a missing pytest import.
Using the full Forge environment and checking the ignored directory's
configuration path resolved both. No production assertions were changed.

## Deployment and limitations

Recovered `.github/workflows/docs.yml` from `49f5bdf6^`, retaining the local
pip cache, job names and non-cancelling concurrency. Removed the ignored
variant's branch write. Only the validated Pages artifact can deploy.
The read-only Pages API returned `build_type=workflow` (GitHub Actions).
This assignment changed no remote settings and did not push, dispatch or publish.
A future authorized push to main touching the listed paths can publish
automatically. Verify the resulting run, environment and site against the
intended revision after publication.

The local `gh-pages` tip is `7ff93ce758c351eaaf314062232ceba961c09008`.
The later locally recorded `origin/gh-pages` tip is
`090f18ccf83d48c6550caaf16f107ab5ce6f9f84`. Neither ref was changed.

No model calls, live agent runs or development batches. The guide distinguishes
historical basic local tool use from mock tests. Hosted end-to-end execution,
account entitlements and billing remain unverified. Inconclusive review
resumption, test-count parsing and parent capability holds remain documented
limitations of the coordinator.

## Methods and attachments

Used tasks (architecture, execution, artifacts, review and revision),
documentation (Development, authoring, Zensical and publishing), testing
(standard, design, Python and integration), and local Git (branching,
commits and integration). Planned boundaries came from
[Repository Architecture](../../design/platform/repository-structure.md)
§§1, 2, 8 and [Workspace](../../design/workspace/README.md) §§2, 6.
[Collector design](../../design/live/infrastructure/collector-implementation.md)
§§4–5 supplies historical scope only. The CLI, source and tests govern
observed coordinator behavior.

- Local `CHANGES.diff` covers `135deb4a..a702b350` and equals the main
  integration diff from `be4b2185`. Local `REVISION.diff` covers the two
  corrections from `31516706`. Both omit reporting files.
- The previous ignored workflow and browser evidence are preserved outside
  Git under `~/.local/state/marketforge/ai-docs-a702b350/` in
  `docs.yml.before` and `screenshots/`.
