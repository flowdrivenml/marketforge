# Git and Version Control Standard

## 1. Purpose

This standard defines mandatory Git requirements for development
in MarketForge.

The objectives are:

- Maintain a consistent Git workflow.
- Automatically commit and push completed work.
- Integrate verified changes into `main`.
- Support concurrent Codex agents.
- Prevent accidental loss of work.
- Preserve meaningful commit history.
- Keep implementation, tests, and documentation synchronized.
- Avoid unnecessary user intervention during routine Git operations.

Git operations are part of task completion.

Agents must not leave completed, verified implementation changes
uncommitted or unpushed without a concrete reason.

---

## 2. Repository Configuration

The authoritative repository is:

`flowdrivenml/marketforge`

The primary development branch is:

`main`

The remote is:

`origin`

### Branch Responsibilities

| Branch | Responsibility |
| --- | --- |
| `main` | Authoritative development branch |
| `gh-pages` | Automatically generated documentation website |
| `codex/*` | Optional isolated development branches |

The `main` branch contains:

- Application source code.
- Configuration and schemas.
- Tests.
- Documentation sources.
- Agent instructions.
- Development standards.

The `gh-pages` branch is managed exclusively by the documentation
publishing workflow.

Agents must never manually modify `gh-pages`.

---

## 3. General Requirements

Agents must:

1. Inspect the repository state before making changes.
2. Preserve existing work.
3. Keep changes scoped to the requested task.
4. Follow established project conventions.
5. Verify changes before committing.
6. Include required tests and documentation.
7. Create meaningful commits.
8. Push verified changes to `main`.
9. Verify the resulting remote state.

Do not perform destructive Git operations merely to simplify
the development process.

### Prohibited Operations

Unless explicitly authorized, agents must not:

- Force-push `main`.
- Force-push shared development branches.
- Reset branches to discard existing commits.
- Discard another agent's uncommitted changes.
- Delete unrelated files.
- Rewrite commits created by other agents.
- Bypass branch protection.
- Commit credentials or secrets.
- Commit generated datasets or build artifacts.
- Modify `gh-pages` manually.

Never assume that uncommitted changes belong to the current agent.

---

## 4. Repository Inspection

Before beginning implementation, inspect:

- Current branch.
- Working tree status.
- Uncommitted changes.
- Relevant recent commits.
- Remote configuration.
- Relationship to `origin/main`.

Use Git to establish the actual state.

Do not assume the checkout is clean.

### Existing Changes

If unrelated modifications exist:

1. Identify the affected files.
2. Preserve their current contents.
3. Avoid including them in the task's commits.
4. Avoid overwriting them.
5. Continue using isolated files or a separate worktree when possible.

Do not use destructive cleanup commands.

### Detached HEAD

If the agent starts from a detached HEAD:

1. Identify the source commit.
2. Preserve any existing changes.
3. Create an appropriate development branch when needed.
4. Continue without discarding work.

Do not assume detached HEAD is an error.

---

## 5. Branch Strategy

The final destination for completed development is `main`.

Agents may implement changes:

- Directly on `main`, when safe.
- On an isolated development branch.
- In a dedicated Git worktree.

### Direct Development

Direct development on `main` is acceptable when:

- The working tree is under the agent's control.
- There are no conflicting modifications.
- Repository permissions allow direct pushes.
- Required verification can be completed.
- The resulting push is a normal fast-forward update.

### Isolated Development

Prefer isolated branches or worktrees when:

- Multiple agents operate concurrently.
- Changes affect many files.
- Work may overlap with another agent.
- The current working tree contains unrelated modifications.
- A task requires substantial experimentation.

Suggested branch naming:

`codex/<short-task-description>`

Examples:

- `codex/live-stream-management`
- `codex/historical-pipeline-validation`
- `codex/documentation-standards`

Branch names must be descriptive and concise.

### Isolation

Each concurrent agent should have an independent working tree.

Agents must not assume exclusive ownership of a shared checkout.

Do not modify another agent's branch or worktree without authorization.

---

## 6. Concurrent Agent Development

MarketForge may have multiple Codex agents implementing separate
tasks simultaneously.

Concurrency must not compromise repository integrity.

### Requirements

Each agent must:

1. Work within its assigned scope.
2. Avoid modifying unrelated files.
3. Identify overlapping changes.
4. Preserve work created by other agents.
5. Synchronize with the latest `origin/main` before integration.
6. Resolve conflicts without discarding valid changes.
7. Verify the final integrated result.

### Shared Files

Some files may be modified by multiple agents.

Examples include:

- `AGENTS.md`
- Shared configuration files.
- Architecture documentation.
- Zensical navigation.
- Common interfaces and schemas.
- Cargo and Python dependency manifests.

When modifying shared files:

- Inspect the latest contents.
- Make the smallest necessary change.
- Preserve unrelated modifications.
- Avoid replacing entire files unnecessarily.
- Review the integrated diff carefully.

### Concurrent Commits

Other agents may push to `main` while a task is running.

A rejected push is not permission to overwrite remote changes.

Instead:

1. Fetch the latest remote state.
2. Inspect incoming commits.
3. Reconcile the task's changes.
4. Resolve conflicts if necessary.
5. Repeat affected verification.
6. Attempt a normal push again.

Never use force-push to resolve concurrent development conflicts.

---

## 7. Commit Requirements

Commits must represent coherent, verified changes.

### Commit Scope

Include only files related to the current task.

Depending on the implementation, this may include:

- Source code.
- Tests.
- Configuration.
- Schemas.
- Documentation.
- Examples.
- Relevant tooling.

Do not stage unrelated changes.

Avoid indiscriminate staging commands such as:

`git add .`

when the working tree contains unrelated modifications.

Prefer staging explicit files or reviewing selected changes
before committing.

### Commit Completeness

A completed implementation commit should include:

1. The implementation.
2. Relevant tests.
3. Required documentation.
4. Supporting configuration changes.

Do not intentionally leave mandatory documentation updates
for a future commit or task.

### Commit Size

Prefer coherent commits that are easy to understand and review.

A task may require multiple commits when it contains distinct
logical changes.

Do not create unnecessary commits for trivial intermediate steps.

Do not combine unrelated tasks into one commit.

---

## 8. Commit Messages

Use clear and descriptive commit messages.

Prefer the following structure:

`<type>(<scope>): <description>`

### Supported Types

| Type | Purpose |
| --- | --- |
| `feat` | New functionality |
| `fix` | Bug correction |
| `refactor` | Internal restructuring |
| `perf` | Performance improvement |
| `test` | Test additions or modifications |
| `docs` | Documentation-only changes |
| `build` | Build system or dependency changes |
| `ci` | Continuous integration changes |
| `chore` | Repository maintenance |

### Examples

`feat(live): add dynamic subscription management`

`fix(merge): correct event ordering validation`

`refactor(engine): simplify processing lifecycle`

`perf(live): reduce allocation overhead`

`docs: standardize agent documentation requirements`

`test(normalize): cover depth boundary conditions`

### Requirements

Commit messages must:

- Describe the actual change.
- Use an appropriate type.
- Include a scope when useful.
- Avoid vague descriptions.
- Avoid claims unsupported by verification.

Do not use messages such as:

- `fix stuff`
- `updates`
- `changes`
- `codex work`
- `final`

For significant changes, include a commit body explaining
important design decisions or compatibility implications.

---

## 9. Pre-Commit Verification

Before committing, agents must complete the verification
required by the affected components.

### Implementation

Follow:

`.agents/standards/testing.md`

Relevant checks may include:

- Unit tests.
- Integration tests.
- Formatting.
- Linting.
- Type checking.
- Rust compilation and Clippy.
- Python validation.
- Focused behavioral verification.

Choose verification appropriate to the change.

Do not run destructive production operations as routine tests.

### Documentation

Follow:

`.agents/standards/documentation.md`

Required documentation updates must be complete before committing.

Where applicable, run:

- Strict Zensical build.
- Documentation link validation.
- Example verification.
- Rendered documentation inspection.

### Final Diff

Before committing:

1. Review the changed files.
2. Verify the changes match the requested task.
3. Remove accidental debugging modifications.
4. Check for whitespace errors.
5. Verify no secrets are included.
6. Confirm required documentation is included.
7. Confirm no unrelated files are staged.

Do not commit changes known to be invalid.

---

## 10. Synchronization with Main

Before integrating completed work, retrieve the latest remote state.

The final integrated history must include the current `origin/main`
without discarding any existing commits.

### Fast-Forward Integration

Prefer fast-forward integration when possible.

A normal fast-forward push must preserve all existing remote commits.

### Diverged Branches

When the local implementation and `origin/main` have diverged:

1. Inspect the divergent commits.
2. Determine whether the implementation branch can safely be rebased.
3. Rebase only commits owned by the current agent on an unshared branch.
4. Otherwise, use an appropriate non-destructive integration strategy.
5. Resolve conflicts carefully.
6. Rerun affected verification.
7. Integrate the verified result into `main`.

Do not rewrite shared history.

### Conflict Resolution

When conflicts occur:

- Inspect both versions.
- Preserve valid changes from each side.
- Understand the affected contract.
- Resolve conflicts based on intended behavior.
- Verify the result.
- Update documentation if integration changes behavior.

Never automatically prefer one side of a conflict without inspecting
the consequences.

If a conflict cannot be resolved safely, report the blocker.

---

## 11. Automatic Push Requirements

Completed, verified changes must be integrated into `origin/main`.

Agents should perform the required Git operations without
requesting routine confirmation.

### Conditions

Before pushing:

- Implementation must be complete.
- Relevant tests must pass.
- Required documentation must be updated.
- Documentation validation must pass.
- The commit must contain only intended changes.
- The integrated history must include current remote changes.
- The push must respect repository protection rules.

### Push Behavior

Use normal Git pushes.

Never force-push `main`.

If the remote rejects the push because `main` advanced:

1. Fetch the latest state.
2. Inspect incoming changes.
3. Integrate safely.
4. Repeat relevant verification.
5. Retry the normal push.

Do not retry blindly without inspecting the cause of rejection.

### Integration from Development Branches

When implementation occurs on a development branch:

1. Verify the branch's changes.
2. Synchronize with the latest `origin/main`.
3. Review all commits that would enter `main`.
4. Ensure unrelated branch commits are excluded.
5. Integrate using a normal fast-forward push or the repository's
   required review process.
6. Verify that `origin/main` contains the resulting commit.

Do not bypass required pull-request reviews or branch protection.

The final destination remains `main`, even when development
takes place on another branch.

---

## 12. Remote Verification

A successful local commit does not establish that work
was pushed successfully.

After pushing, verify:

- The remote accepted the update.
- The expected commit is reachable from `origin/main`.
- No unrelated changes were included.
- The integration did not discard existing commits.

Do not report a task as pushed without confirming the remote result.

### Push Failures

If pushing fails:

1. Inspect the error.
2. Determine whether it is caused by divergence, permissions,
   branch protection, authentication, or another issue.
3. Resolve the issue when safe.
4. Retry only after addressing the cause.
5. Report unresolved failures.

Do not weaken repository security or overwrite remote history
to bypass a failed push.

---

## 13. Documentation Publishing Integration

MarketForge documentation is published automatically.

Follow:

`.agents/standards/documentation-publishing.md`

When implementation changes documentation:

1. Commit documentation with implementation.
2. Push verified changes to `main`.
3. Allow GitHub Actions to build and publish documentation.
4. Verify the publishing workflow when accessible.
5. Report deployment failures or incomplete verification.

Agents must not publish the website manually.

The `gh-pages` branch is managed by the designated workflow.

Do not modify it directly.

---

## 14. Generated Files and Sensitive Information

Agents must not commit unnecessary generated artifacts.

Examples include:

- Build directories.
- Rust target outputs.
- Python virtual environments.
- Runtime caches.
- Generated market datasets.
- Local logs.
- Temporary files.
- Credentials.
- Environment secrets.
- Generated Zensical website files.

Preserve repository-specific exceptions for maintained fixtures,
configuration examples, and source-controlled test assets.

Do not assume all generated-looking files are disposable.

Check existing repository conventions before removing or excluding files.

### Secrets

Never commit:

- API keys.
- Access tokens.
- Database passwords.
- Private credentials.
- Local secret environment files.
- Sensitive runtime configuration.

If sensitive information is discovered in staged changes,
remove it before committing.

If a secret may already have been exposed, report the issue
rather than attempting to conceal it through history rewriting.

---

## 15. Git Safety

### Working Tree Protection

Agents must not use destructive operations on a shared working tree
without explicit authorization.

Examples of potentially destructive operations include:

- Hard resets.
- Forced checkouts.
- Unreviewed cleanup.
- Deleting worktrees.
- Deleting branches with unmerged work.
- Rewriting shared commits.

Preserve existing uncommitted changes.

### Rebase Safety

Rebase is permitted only when it is safe to rewrite the selected
local commits.

Do not rebase another agent's shared branch.

Do not rebase published history without an explicitly approved
coordination process.

### Branch Cleanup

Do not delete development branches or worktrees merely because
a task has been completed.

Cleanup must preserve all commits and uncommitted work.

Remove temporary branches only when their changes are safely
integrated and no other agent depends on them.

---

## 16. Failed or Incomplete Tasks

Do not push incomplete or unverified implementations to `main`
merely to satisfy the automatic push requirement.

If implementation cannot be completed:

1. Preserve existing work.
2. Avoid destructive cleanup.
3. Record the current repository state.
4. Report completed and incomplete changes.
5. Explain verification failures.
6. Report whether any commits were created or pushed.

An incomplete task must not be presented as a completed implementation.

Agents may create local work-in-progress commits when necessary
to preserve work, but must not integrate them into `main`
unless explicitly requested.

---

## 17. Completion Reporting

After completing a task, report:

### Implementation

- Main changes introduced.
- Important architectural decisions.
- Relevant limitations.

### Verification

- Tests executed.
- Formatting and static checks.
- Validation results.
- Known failures or skipped checks.

### Documentation

- Updated documentation pages.
- New documentation pages.
- Documentation validation results.

### Git

- Final branch.
- Commit identifier.
- Whether changes reached `origin/main`.
- Any remaining conflicts or unpushed changes.

### Publishing

When applicable:

- Documentation workflow status.
- GitHub Pages deployment status.
- Any publishing limitations.

Do not claim successful integration without verifying it.

---

## 18. Completion Checklist

Before reporting an implementation task as complete:

### Repository

- [ ] Existing work was preserved.
- [ ] Changes are scoped to the requested task.
- [ ] No unrelated modifications were committed.
- [ ] No sensitive information was introduced.

### Implementation

- [ ] Implementation is complete.
- [ ] Relevant tests pass.
- [ ] Formatting and static checks pass.
- [ ] Required documentation is updated.
- [ ] Documentation validation passes.

### Git

- [ ] Final diff was reviewed.
- [ ] Commit messages are meaningful.
- [ ] Changes were committed.
- [ ] Latest remote changes were considered.
- [ ] Integration preserved existing history.
- [ ] Changes reached `origin/main`.
- [ ] Remote integration was verified.

### Documentation Publishing

- [ ] Documentation publishing was triggered where applicable.
- [ ] Publishing status was verified when accessible.
- [ ] Outstanding deployment failures were reported.

A task is fully completed only when all applicable requirements
have been satisfied.

If any requirement cannot be completed, report the reason
and the actual repository state.

---

## 19. Related Standards

This standard operates alongside:

- `.agents/standards/coding.md`
- `.agents/standards/testing.md`
- `.agents/standards/documentation.md`
- `.agents/standards/documentation-publishing.md`

Git integration must not bypass implementation verification,
documentation requirements, or repository safety constraints.
