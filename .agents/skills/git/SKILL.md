---
name: git
description: >
  Manage MarketForge Git workflows through configurable branch,
  isolation, commit, integration, and publication policies.
  Use local workflows by default. Publication requires explicit authorization.
---

# Git

## Scope

Execute the requested Git workflow while following mandatory
repository safety and verification standards.

This skill controls version-control operations, not implementation
scope or task orchestration.

## Workflow Profiles

| Profile | Branch | Isolation | Commit | Push |
|---|---|---|---|---|
| `local` | Main | Auto | Task | None |
| `isolated` | New | Auto | Task | None |
| `incremental` | Current | Auto | Checkpoint | None |
| `immediate` | Current | Auto | Task | On success |
| `feature` | New | Auto | Task | On success |
| `manual` | Current | Auto | None | None |

Use `local` by default.

Select publication-enabled profiles only when explicitly requested.

Explicit parameters override profile defaults.

## Invocation Parameters

~~~yaml
profile: local

branch: main
isolation: auto
commit: task
push: none

integration: main
cleanup: true

references: auto
~~~

All parameters are optional. These defaults apply to the local profile for authorized implementation. Use temporary branches for isolated work and return to main after integrating verified task changes. Other profiles retain their branch and commit policies and require explicit integration and cleanup selections. Planning and review alone do not trigger this workflow.

### Branch & Isolation

| Parameter | Meaning |
|---|---|
| `branch: current` | Continue on the current branch |
| `branch: new` | Create a dedicated development branch |
| `branch: main` | Use local main when safe |
| `branch: <name>` | Use the specified branch |
| `isolation: auto` | Establish isolation where required |
| `isolation: worktree` | Use a dedicated Git worktree |

Concurrent modifying agents require isolated working directories.

### Commit Policy

| Value | Behavior |
|---|---|
| `none` | Leave implementation changes uncommitted |
| `task` | Commit each coherent, verified task |
| `checkpoint` | Commit coherent implementation milestones |
| `final` | Produce one final implementation commit on the target branch |

Checkpoint commits must represent meaningful progress rather than
arbitrary intervals or file counts.

Internal worker commits may be necessary during coordinated execution.
The final commit policy governs the resulting integration history.

Do not rewrite existing shared history to enforce a commit policy.

### Push Policy

| Value | Behavior |
|---|---|
| `none` | Keep all changes local |
| `on-success` | Push after successful final verification |
| `checkpoint` | Push independently verified, publishable milestones |

An explicitly selected publication-enabled profile or push policy
authorizes the corresponding remote operation within the assigned scope.

Default to publishing the selected development branch to its
corresponding branch on `origin`.

Never infer authorization to publish to another branch or include
unrelated commits.

Checkpoint publication must not expose incomplete coordinated batches
unless partial publication is explicitly authorized.

### Integration & Cleanup

| Parameter | Meaning |
|---|---|
| `integration: none` | No additional cross-branch integration |
| `integration: <branch>` | Integrate verified work into the named local branch |
| `cleanup: false` | Retain development branches and worktrees |
| `cleanup: true` | Remove safely disposable task-owned branches and worktrees |

Internal worker integration remains part of coordinated task execution.

Local integration does not authorize remote publication.

Cleanup does not authorize removing unrelated work or remote branches.

## Reference Selection

| Reference | Load when |
|---|---|
| `references/branching.md` | Selecting branches, baselines, or worktree isolation |
| `references/commits.md` | Organizing, creating, or preserving commits |
| `references/integration.md` | Combining branches or worker implementations |
| `references/publication.md` | Performing explicitly authorized remote publication |

Infer applicable references from the requested operations.

When references are explicitly selected, load only those references
and report any resulting limitations.

Do not load publication instructions for local-only development.

## Parameter Resolution

Resolve workflow preferences in the following order:

1. Explicit user parameters.
2. Explicitly selected workflow profile.
3. Default workflow profile.

Preserve mandatory Git safety requirements regardless of configuration.

Resolve incompatible parameters before performing affected operations.

Never silently replace an explicitly selected local-only workflow
with remote publication.

## Integration With Tasks

When combined with the `tasks` skill:

- Tasks governs implementation scope, delegation, and verification.
- Git governs branches, commits, integration, and publication.
- Workers follow the coordinator's assigned Git policy.
- The coordinator owns final local integration and authorized publication.
- Preserve task baselines and implementation revision traceability.

The standard task artifact workflow requires identifiable local commits.

If `commit: none` conflicts with commit-backed task artifacts,
report the incompatibility. Do not silently create commits or
misrepresent uncommitted changes as a verified commit.

## Execution

1. Inspect the repository and existing working-tree changes.
2. Resolve the requested workflow profile and parameters.
3. Establish the appropriate branch and isolation.
4. Perform authorized implementation and verification.
5. Create commits according to the selected policy.
6. Perform requested local integration.
7. Publish only when authorized.
8. Verify the resulting repository state.
9. Perform safe cleanup when requested.

Execute only the operations relevant to the assignment.

## Authorization

Skill activation does not independently authorize:

- Unrelated implementation changes.
- Destructive Git operations.
- Shared-history rewriting.
- Remote publication outside the selected policy.
- Documentation publication beyond authorized operations.
- Branch protection bypass.

Individual references may be assigned directly without activating
the parent skill.

## Completion

Report concisely:

- Selected Git workflow.
- Current branch and commit identifiers.
- Verification status.
- Local integration status.
- Remote publication status.
- Outstanding changes and limitations.
