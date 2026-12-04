# Git Publication

## 1. Purpose

Publish verified implementation changes to authorized remote branches
according to the selected Git workflow.

Keep commit creation, local integration, and remote publication
independent.

## 2. Publication Policies

| Policy | Behavior |
|---|---|
| `none` | Keep all changes local |
| `on-success` | Publish after complete implementation verification |
| `checkpoint` | Publish independently verified and authorized milestones |

Use `none` by default.

An explicitly selected publication-enabled profile or push policy
authorizes publication within the assigned scope.

Do not infer publication authorization from implementation completion,
local commits, or successful integration.

## 3. Publication Destination

Default to the corresponding branch on `origin`.

| Development Branch | Default Destination |
|---|---|
| `main` | `origin/main` |
| `codex/workshop-registry` | `origin/codex/workshop-registry` |
| Other named branch | Corresponding remote branch |

When explicit integration into another branch is requested, publish
the resulting integration branch only when authorized.

Publishing a feature branch does not authorize merging it into `main`.

Do not automatically open pull requests, merge pull requests,
create releases, or trigger manual deployment workflows.

## 4. Publication Preconditions

Before pushing, establish:

- Authorized remote and destination branch.
- Exact implementation revision.
- Required verification status.
- Latest remote repository state.
- Complete outgoing commit range.
- Compatibility with repository protection rules.
- Expected automatic workflow or deployment triggers.

Inspect all commits that would be published.

Existing unpublished commits may contain work outside the current
assignment. Do not assume authorization to publish them.

If the intended changes cannot be published without including
unauthorized commits, report the limitation or use an authorized
isolated branch.

## 5. On-Success Publication

When `push: on-success` is selected:

1. Complete the authorized implementation.
2. Execute required verification.
3. Create implementation commits.
4. Perform authorized local integration.
5. Inspect the latest remote state.
6. Reconcile relevant remote changes safely.
7. Repeat affected verification.
8. Push the verified implementation.
9. Confirm the resulting remote revision.

Prefer one final push even when implementation contains several
local commits.

## 6. Checkpoint Publication

When `push: checkpoint` is selected, publish coherent milestones
that satisfy their applicable verification and compatibility requirements.

A checkpoint must be independently suitable for publication.

Do not publish:

- Known-invalid implementations.
- Incomplete shared-interface changes.
- Work-in-progress commits presented as verified.
- Changes depending on unavailable functionality.
- Partial coordinated batches unless explicitly authorized.

Checkpoint commits and checkpoint publication are separate policies.

Avoid unnecessary remote workflow executions.

## 7. Remote Synchronization

Retrieve the relevant remote state before publication.

Illustrative commands:

~~~bash
git fetch origin
git log --oneline "$REMOTE_REF..$LOCAL_REF"
git diff --stat "$REMOTE_REF" "$LOCAL_REF"
~~~

Resolve actual references before execution.

For a new remote branch, inspect the intended outgoing history
against the approved publication baseline.

If the remote branch has advanced:

- Inspect incoming commits.
- Preserve existing remote changes.
- Reconcile histories using an appropriate safe integration method.
- Repeat affected verification.

Do not automatically pull, merge, or rebase unrelated changes.

## 8. Push Operations

Use explicit remote and branch destinations.

Illustrative command:

~~~bash
git push origin "$LOCAL_BRANCH:refs/heads/$REMOTE_BRANCH"
~~~

When establishing an upstream for an authorized new branch:

~~~bash
git push --set-upstream origin "$LOCAL_BRANCH"
~~~

Verify the destination before executing either command.

Do not push all branches or tags unless explicitly requested.

Never force-push shared branches or bypass repository protection.

## 9. Coordinated Development

During multi-agent execution, the coordinator owns publication.

Workers must not independently publish their implementations.

Before publishing a coordinated batch:

- Integrate the required verified tasks.
- Resolve authorized integration issues.
- Complete combined verification.
- Evaluate batch acceptance criteria.
- Inspect the final outgoing commit range.

Independent worker success does not establish that the combined
implementation is suitable for publication.

## 10. Publication Verification

After pushing, verify the actual remote state.

Illustrative command:

~~~bash
git ls-remote --heads origin "refs/heads/$REMOTE_BRANCH"
~~~

Confirm that the intended implementation revision is present at the
authorized destination.

When the remote advances concurrently, establish whether the published
implementation remains included.

Record:

- Remote and destination branch.
- Intended published revision.
- Observed remote revision.
- Push result.
- Relevant verification limitations.

A successful local commit does not establish publication.

Do not claim remote integration merely because a push was attempted.

## 11. Automated Workflows

Inspect relevant automatic workflow triggers before publication.

Publishing to a branch may trigger:

- Continuous integration.
- Documentation builds.
- GitHub Pages deployment.
- Packaging or release automation.
- Other repository-specific operations.

Authorized publication permits its disclosed automatic consequences.

If automatic consequences exceed the requested scope, report the
conflict before pushing.

Do not independently trigger additional workflows.

Documentation deployment and its verification remain governed by
the explicitly assigned documentation publishing reference.

## 12. Failure Handling

When publication fails:

1. Inspect the actual error.
2. Determine whether it concerns divergence, permissions,
   authentication, branch protection, or infrastructure.
3. Resolve ordinary problems within the authorized scope.
4. Repeat affected verification where necessary.
5. Retry only after addressing the cause.

Preserve local commits when publication remains blocked.

Do not weaken security, overwrite remote history, or bypass required
reviews to complete publication.

Distinguish successful local implementation from failed remote
publication.

## 13. Completion

Report concisely:

- Selected publication policy.
- Published branch and remote.
- Published implementation revision.
- Remote verification result.
- Automatic workflow consequences, where relevant.
- Outstanding failures or limitations.

If publication was not authorized, state that changes remain local.

Follow mandatory Git safety requirements.

## Core Principle

Publish only authorized, verified implementation changes to explicit
remote destinations.

Prefer meaningful local commits and efficient publication frequency.
Preserve existing remote history and verify actual publication.
