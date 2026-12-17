# MarketForge — Git Standard

## 1. Repository

- Repository: `flowdrivenml/marketforge`
- Remote: `origin`
- Primary branch: `main`
- Never manually modify `gh-pages`.

## 2. Default Workflow

Unless explicitly overridden:

- Use local `main` for authorized development and integration. Isolate concurrent work on temporary branches.
- Create coherent local commits for completed, verified work.
- Preserve existing implementation history.
- Synchronize with `origin/main`, inspect incoming history and prefer fast-forward integration when ancestry permits. Preserve unrelated work and repeat affected checks on the actual integrated tree.
- Finish on local `main` and remove only inactive task-owned branches and worktrees after confirming clean state, commit reachability and preservation of required artifacts. Keep uncertain resources and report them.
- No remote publication without explicit authorization.

Select `git` under `AGENTS.md` §4. Explicit workflow preferences may
override defaults. Mandatory safety requirements always apply.
Automatic selection never authorizes publication.

## 3. Repository Safety

- Inspect the branch, revision, working tree, and staging area before modification.
- Preserve existing committed, uncommitted, and staged user changes.
- Commit only authorized task-related changes.
- Never assume existing modifications belong to the current assignment.
- Never discard, stash, overwrite, or commit unrelated work without authorization.
- Never force-push shared branches or bypass branch protection.
- Do not rewrite shared history or invalidate active dependency and review revisions.
- Destructive operations require explicit authorization.

## 4. Concurrent Development

- Concurrent modifying agents require isolated working directories and branches.
- Respect assigned ownership and coordinate shared-file modifications.
- Workers commit their assigned changes locally.
- The coordinator owns integration and authorized publication.
- Remove branches and worktrees only when their required contents remain safely preserved.

## 5. Commits & Verification

- Follow `.agents/standards/testing.md`.
- Review staged changes before committing.
- Keep commits coherent, descriptive, and independently traceable.
- Prefer `<type>(<scope>): <description>` commit messages.
- Include relevant tests and supporting configuration changes.
- Preserve established dependency management and lockfiles.
- Distinguish verified implementations from work-in-progress commits.
- Repeat affected verification after integration or implementation corrections.

Never commit credentials, sensitive configuration, unnecessary generated
artifacts, caches, datasets, or binaries.

## 6. Integration & Publication

- Authorized implementation includes local integration of its verified changes into `main` by default. Other targets require explicit authorization.
- Preserve valid changes when resolving conflicts.
- Remote publication requires explicit authorization, including through an
  explicitly selected publication-enabled Git workflow.
- Inspect the complete outgoing commit range before pushing.
- Preserve existing remote history and respect repository protection.
- Never publish incomplete or known-invalid implementations as verified.
- Verify the actual remote state after publication.
- Do not independently trigger deployment or documentation workflows.

## 7. Completion

Report actual branch and commit information, verification results,
integration status, publication status, and outstanding limitations.

Never claim that changes were committed, verified, integrated, or
published without establishing the corresponding result.

## Core Principle

Preserve existing work, maintain traceable implementation history,
and perform only authorized Git operations.
