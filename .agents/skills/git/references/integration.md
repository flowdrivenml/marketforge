# Git Integration

## 1. Purpose

Combine verified implementations while preserving existing work,
dependency relationships, meaningful commit history, and task traceability.

Local integration and remote publication are separate operations.

## 2. Integration Policy

| Policy | Behavior |
|---|---|
| `none` | Do not perform additional cross-branch integration |
| `<branch>` | Integrate verified implementation into the named local branch |

Internal worker integration remains part of coordinated task execution.

For authorized implementation the local profile defaults to integrating verified task commits into `main`. Synchronize with `origin/main`, inspect the complete incoming range and preserve unrelated work. Respect explicit overrides. Confirm reachability and repeat affected verification on main before cleanup.

## 3. Integration Preparation

Before integration, establish:

- Source and target branches.
- Exact implementation revisions.
- Required dependencies.
- Commit range entering the target branch.
- Existing staged and unstaged changes.
- Verification status.
- Task-specific modification boundaries.

Inspect incoming changes before applying them.

Do not include unrelated commits or overwrite unpublished user work.

## 4. Integration Methods

Select the simplest appropriate method.

| Method | Appropriate Use |
|---|---|
| Fast-forward | Target history is an ancestor of the source |
| Merge | Preserve independent development histories |
| Cherry-pick | Integrate selected, independently identifiable commits |
| Squash merge | Produce one consolidated implementation commit |
| Rebase | Reposition owned, unpublished commits onto an updated baseline |

No integration method is universally preferable.

### Fast-Forward

Prefer fast-forward integration when it preserves the intended
commit structure.

~~~bash
git merge --ff-only "$SOURCE_BRANCH"
~~~

Do not force a fast-forward when histories have diverged.

### Merge

Use a merge when independent development histories should remain
visible and their original commit identities matter.

~~~bash
git merge "$SOURCE_BRANCH"
~~~

Avoid unnecessary merge commits for simple sequential development.

### Cherry-Pick

Use cherry-picking when only selected implementation commits belong
to the integration scope.

~~~bash
git cherry-pick "$IMPLEMENTATION_COMMIT"
~~~

Verify required dependencies and commit order.

Cherry-picking creates new commit identities. Preserve the mapping
between original and integrated revisions where traceability matters.

### Squash Merge

Use squash integration when the selected final commit policy requires
one coherent implementation commit on the target branch.

~~~bash
git merge --squash "$SOURCE_BRANCH"
~~~

Review the resulting changes, verify the integrated source, and create
the final implementation commit.

Retain original worker revisions when required for task history,
review references, or artifact regeneration.

Do not squash unrelated changes into one implementation commit.

### Rebase

Rebase only owned, unpublished commits when safe and compatible
with the selected workflow.

~~~bash
git rebase "$TARGET_BRANCH"
~~~

Do not rebase shared history or invalidate active dependency and
review references.

Record replacement commit identities when required.

## 5. Coordinated Task Integration

During parallel development, the coordinator owns integration.

~~~text
Worker A commits ----+
                     |
Worker B commits ----+--> Local integration branch
                     |
Worker C commits ----+
                              |
                              v
                     Combined verification
~~~

The coordinator must:

1. Inspect worker implementation revisions and verification results.
2. Establish the required dependency order.
3. Integrate verified changes.
4. Coordinate shared-file modifications.
5. Resolve integration conflicts.
6. Review the combined implementation.
7. Execute affected verification.

Progressive local integration may establish dependencies for
subsequent workers.

Workers must not independently integrate into the coordinator's
target branch.

## 6. Commit Policy Compatibility

| Commit Policy | Integration Behavior |
|---|---|
| `task` | Preserve coherent task-level commits |
| `checkpoint` | Preserve meaningful implementation milestones |
| `final` | Consolidate authorized changes into one final implementation commit |

The selected policy governs the resulting integration history.

Internal worker commits may remain necessary regardless of the
final target-branch commit policy.

Do not rewrite existing shared history merely to obtain a
preferred commit structure.

## 7. Conflict Resolution

When conflicts occur:

- Inspect both implementations and the common baseline.
- Determine the intended behavior of the affected contract.
- Preserve valid changes from each side.
- Coordinate shared interfaces, manifests, schemas, and lockfiles.
- Resolve conflicts within the authorized scope.
- Review the resulting implementation.
- Repeat affected verification.

Do not blindly select `ours` or `theirs`.

Do not resolve conflicts by silently removing functionality or
weakening requirements.

If resolution requires an unauthorized architectural decision,
preserve existing work and report the blocker.

## 8. Verification After Integration

Individual branch verification does not establish combined correctness.

Verify applicable:

- Compilation and dependency resolution.
- Shared interface compatibility.
- Relevant regression tests.
- Cross-component behavior.
- Required feature configurations.
- Financial and execution contracts.
- Combined acceptance criteria.

Repeat checks affected by conflict resolution, rebasing,
cherry-picking, or other integration changes.

Previous verification remains applicable only when the evaluated
source and relevant assumptions remain unchanged.

## 9. Revision Traceability

When combined with the Tasks skill, retain identifiable:

- Original implementation baseline.
- Source implementation commits.
- Integration method.
- Resulting integration revisions.
- Integration corrections.
- Final tested implementation revision.

Generate task attachments from the actual task-specific integrated
changes.

Preserve source revisions required for existing reviews and
subsequent revisions.

## 10. Incomplete Integration

Do not present partially integrated work as a completed assignment.

When integration fails:

- Preserve source branches and existing commits.
- Identify the conflicting changes or unavailable dependencies.
- Retain useful verification evidence.
- Resolve ordinary integration defects within scope.
- Report unresolved blockers.

Do not discard valid worker implementations because another
task failed.

## 11. Publication Boundary

Successful local integration does not authorize remote publication.

Do not push the integration branch or target branch unless the
selected publication policy explicitly permits it.

Integration into local `main` does not independently authorize
pushing `origin/main`.

## 12. Completion

Report concisely:

- Source and target branches.
- Integration method.
- Integrated implementation revisions.
- Significant conflicts and corrections.
- Combined verification results.
- Outstanding integration requirements.
- Final local repository state.

Follow mandatory Git safety requirements.

## Core Principle

Integrate coherent, verified changes using the simplest safe method.

Preserve implementation history and reviewability while ensuring
that the combined implementation satisfies its required contracts.
