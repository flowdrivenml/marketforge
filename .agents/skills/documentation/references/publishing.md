# Documentation Publishing

## 1. Purpose

Publish locally verified MarketForge documentation through the established
GitHub Actions and GitHub Pages infrastructure.

Publication is a separate, explicitly authorized operation. Documentation
creation, modification, and local validation do not authorize deployment.

## 2. Authorization

Publication requires explicit user authorization.

Do not automatically:

- Push documentation or implementation changes.
- Merge changes into remote branches.
- Trigger publishing workflows.
- Redeploy existing documentation.
- Modify publishing infrastructure or permissions.

Loading this reference does not independently authorize remote operations.

Follow `.agents/standards/git.md`.

## 3. Infrastructure

| Resource | Responsibility |
|---|---|
| `docs/content/` | Authoritative documentation sources |
| `docs/zensical.toml` | Website configuration and navigation |
| `docs/requirements.txt` | Pinned documentation dependencies |
| `docs/check_links.py` | Documentation validation |
| `docs/site/` | Generated website output |
| `.github/workflows/docs.yml` | Expected publishing workflow |
| `main` | Authoritative source branch |
| GitHub Pages | Published documentation website |

Inspect the actual repository configuration before publication.

Do not assume that historical publishing mechanisms remain active.

Never manually modify `gh-pages` or use generated website files as
documentation sources.

## 4. Publication Preconditions

Before publication, establish:

- The exact source revision intended for deployment.
- Explicit authorization for the required remote operations.
- Successful local documentation validation.
- Consistency between documentation and supported implementation.
- Absence of unintended changes or sensitive information.
- Availability of the designated publishing workflow.

Use the local validation procedures in `zensical.md` when assigned or
selected by the parent skill.

Do not publish documentation with known validation failures.

## 5. Publishing Procedure

1. Inspect the repository state and intended publication scope.
2. Confirm that documentation validation applies to the intended revision.
3. Inspect the configured publishing workflow and its triggers.
4. Perform authorized Git integration where necessary.
5. Allow the designated workflow to publish automatically.
6. Trigger the workflow manually only when explicitly authorized and necessary.
7. Verify the resulting deployment.

Use the existing publishing infrastructure.

Do not introduce alternative deployment mechanisms merely because the
established workflow is unavailable.

If pushing to `main` automatically triggers publication, ensure that
the user has authorized the associated operation.

## 6. Workflow Requirements

The designated publishing workflow should:

- Build from an identifiable source revision.
- Install pinned documentation dependencies.
- Execute strict Zensical validation.
- Validate links, anchors, assets, and maintained examples.
- Prevent deployment when required validation fails.
- Publish only the intended generated website.
- Expose useful execution and deployment diagnostics.
- Prevent conflicting deployments from overwriting newer valid releases.

Do not change workflow implementation unless infrastructure maintenance
is explicitly included in the task.

## 7. Deployment Verification

Verify applicable:

| Check | Expected Evidence |
|---|---|
| Source revision | Intended commit selected by the workflow |
| Workflow execution | Actual workflow run and final status |
| Build | Successful documentation generation |
| Validation | Successful required documentation checks |
| Deployment | Successful GitHub Pages deployment |
| Website | Published content corresponds to the intended revision |

A successful Git push does not establish successful publication.

A successful website build does not independently establish deployment.

When accessible, inspect affected published pages, navigation, and
important assets.

## 8. Failure & Recovery

| Failure | Response |
|---|---|
| Local validation | Correct the relevant documentation and repeat validation |
| Remote integration | Investigate divergence, permissions, or protection rules |
| Workflow build | Inspect logs and identify the actual failure |
| Deployment | Inspect deployment configuration and workflow diagnostics |
| Outdated website | Verify source revision, deployment status, and caching |
| Missing infrastructure | Report the blocker and request authorization for repair |

Preserve validated source changes when publication fails.

Do not repeatedly trigger failing workflows without investigating their cause.

Do not bypass required validation or manually replace the published website.

If rollback is necessary, identify a previously verified source revision
and use the authorized repository and deployment mechanisms.

Rollback and infrastructure changes require explicit authorization.

## 9. Security & Efficiency

- Use established GitHub credentials and permissions.
- Never expose tokens, credentials, or sensitive configuration.
- Preserve repository protection rules.
- Avoid unnecessary application builds and unrelated integration tests.
- Reuse supported dependency caches where appropriate.
- Keep documentation builds independent of production databases and
  authenticated market-data services.
- Avoid unnecessary workflow executions and deployments.
- Never weaken verification to reduce publication costs.

Do not commit generated website output, virtual environments, caches,
or unnecessary deployment artifacts to the source branch.

## 10. Completion Report

Report concisely:

- Published source revision.
- Local validation results.
- Remote integration status.
- Publishing workflow status.
- Deployment verification.
- Published website location, when confirmed.
- Outstanding failures or verification limitations.

Distinguish local documentation completion, remote integration,
successful deployment, and verified published content.

If publication was not authorized, report that documentation remains local.

Never claim publication succeeded without supporting evidence.

## Core Principle

Publication is a controlled operation performed only upon explicit
authorization, using validated source revisions and established
deployment infrastructure.

Documentation quality and local completion do not depend on immediate
remote publication.
