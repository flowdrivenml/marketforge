# Git Branching & Isolation

## 1. Purpose

Establish an appropriate development branch and working environment
according to the selected Git workflow.

Preserve existing work, implementation baselines, and safe isolation
between concurrent agents.

## 2. Branch Selection

| Policy | Behavior |
|---|---|
| `current` | Continue on the current branch |
| `new` | Create a dedicated development branch |
| `main` | Use local main when safe |
| `<name>` | Use the explicitly specified branch |

Do not create a new branch merely because an implementation task begins.

Use the selected branch policy unless repository safety or concurrent
execution requires isolation.

## 3. Repository Inspection

Before selecting or creating a branch, establish:

- Current branch and commit.
- Working-tree and staging-area status.
- Existing user and agent modifications.
- Relevant local branches and worktrees.
- Required implementation dependencies.
- Relationship to the intended integration target.

Do not assume the checkout is clean.

Preserve unrelated changes and report conflicts that prevent safe execution.

## 4. Baseline Selection

Choose the starting revision according to the requested workflow.

- For current-branch development, use the actual current implementation state.
- For a new branch, default to the current commit unless another baseline
  is explicitly specified.
- For dependent tasks, include the required verified implementation revisions.
- For revisions, preserve the original task baseline separately from the
  revision's starting commit.

For the local profile, use `main` when safe unless explicitly overridden. Preserve existing checkout changes and never reset to `origin/main`.

Local commits may contain important unpublished functionality.

Record the exact starting commit when task traceability is required.

If required dependencies exist only as uncommitted changes, establish
a safe starting state before creating an isolated branch.

Do not silently exclude required local functionality.

## 5. Branch Creation

For dedicated development branches, prefer concise descriptive names.

~~~text
codex/<task-description>
~~~

Examples:

~~~text
codex/workshop-registry
codex/live-parser-foundation
codex/normalization-recovery
~~~

For coordinated assignments:

~~~text
codex/<batch>/integration
codex/<batch>/<task-id>-<description>
~~~

These are suggested conventions, not mandatory naming schemas.

Reuse explicitly assigned branch names.

If the requested branch already exists, inspect its state and history
before using it. Never overwrite an existing branch to resolve a
naming conflict.

## 6. Isolation Policy

| Policy | Behavior |
|---|---|
| `auto` | Use the current checkout when safe; isolate when necessary |
| `worktree` | Establish a dedicated Git worktree |

A separate branch does not independently provide filesystem isolation.

Use isolated worktrees when:

- Multiple agents modify files concurrently.
- Existing working-tree changes prevent safe implementation.
- Independent experiments require separate source states.
- The user explicitly requests worktree isolation.

For ordinary sequential development, prefer the existing checkout
when the selected branch policy permits it.

Do not introduce unnecessary worktrees.

## 7. Worktree Operations

Illustrative commands:

~~~bash
git worktree add -b "$TASK_BRANCH" "$WORKTREE_PATH" "$BASE_COMMIT"
~~~

For an existing branch:

~~~bash
git worktree add "$WORKTREE_PATH" "$TASK_BRANCH"
~~~

Inspect existing worktrees:

~~~bash
git worktree list
~~~

Resolve actual branch names, paths, and commit identifiers before execution.

Verify that the assigned branch is not already checked out in another
working directory.

Do not force a branch into multiple worktrees.

## 8. Coordinated Development

The coordinator establishes the integration branch and assigns isolated
worker branches when concurrent modifications are required.

Each worker receives:

- Assigned task.
- Starting revision.
- Required dependency revisions.
- Branch and working directory.
- Modification boundaries.

Workers must not switch or modify another worker's environment.

Dependent workers may start from verified intermediate integration
revisions rather than the original batch baseline.

Worktree isolation does not independently isolate databases, external
fixtures, build caches, or other shared runtime resources.

Coordinate those resources through the task execution workflow.

## 9. Existing Changes

When unrelated modifications exist:

- Preserve their contents and staging state.
- Exclude them from task commits.
- Avoid overwriting affected files.
- Use an isolated environment where practical.
- Report blocking overlaps.

Do not automatically stash, discard, or commit unrelated user changes.

If the task explicitly includes existing uncommitted work, establish
its authorized scope before modifying or committing it.

Do not assume that every working-tree modification belongs to the task.

## 10. Branch & Worktree Cleanup

Use the selected cleanup policy.

The local profile defaults to cleanup after verified integration into main. Retain active, unrelated or unpreserved work.

When cleanup is authorized, verify that:

- Implementation changes are safely preserved.
- No uncommitted work will be lost.
- Required task and review revisions remain accessible.
- No active worker or dependent task requires the environment.
- Generated artifacts needed for review remain available.

Remove only task-owned resources that satisfy these conditions.

Do not force-delete branches or worktrees containing unpreserved work.

Cleanup does not authorize deleting remote branches.

## 11. Completion

Report:

- Selected development branch.
- Starting revision.
- Worktree location, when applicable.
- Isolation arrangement.
- Existing changes affecting execution.
- Cleanup performed or retained environments.
- Significant limitations.

Follow mandatory Git safety requirements.

## Core Principle

Use the simplest branch and isolation arrangement satisfying the
requested workflow while preserving existing work, dependency
revisions, and concurrent development safety.
