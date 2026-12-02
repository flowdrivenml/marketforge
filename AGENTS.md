# MarketForge — Agent Instructions

## 1. Purpose

This file defines the mandatory development contract for Codex agents
working on MarketForge.

Detailed requirements are maintained in `.agents/standards/`.

Agents must read and follow the applicable standards before performing
implementation work.

Do not duplicate detailed standards in this file.

## 2. General Principles

All development must prioritize:

1. Correctness.
2. Architectural consistency.
3. Maintainability.
4. Performance.
5. Reusability.
6. Testability.
7. Documentation completeness.

Agents must:

- Inspect existing implementations before modifying them.
- Preserve established architecture and conventions.
- Reuse existing components where appropriate.
- Avoid unnecessary abstractions and duplicated functionality.
- Preserve existing contracts unless changes are explicitly required.
- Consider downstream effects of implementation changes.
- Avoid unrelated modifications.

## 3. Mandatory Standards

### Coding

Read:

`.agents/standards/coding.md`

Applies to all implementation and refactoring tasks.

### Testing

Read:

`.agents/standards/testing.md`

Applies to implementation changes and verification tasks.

### Git

Read:

`.agents/standards/git.md`

Applies to all repository modifications.

Completed and verified implementation changes must be committed
and pushed to `origin/main` automatically.

Do not request routine approval before committing or pushing.

Never force-push, discard unrelated work, or bypass branch protection.

### Documentation

Read:

`.agents/standards/documentation.md`

For documentation changes, additionally follow:

- `.agents/standards/documentation-style.md`
- `.agents/standards/documentation-structure.md`
- `.agents/standards/documentation-publishing.md`

Documentation is part of implementation.

Every code or configuration change requires a documentation impact review.

Required documentation changes must be completed alongside implementation.

Do not postpone documentation to a separate task.

## 4. Documentation System

Public documentation uses Zensical.

Locations:

- `docs/content/` — Documentation sources.
- `docs/zensical.toml` — Navigation and configuration.
- `docs/requirements.txt` — Documentation dependencies.
- `docs/check_links.py` — Documentation validation.

All public documentation must be written in English.

Preserve established documentation structure, style, and terminology.

Documentation publishing is managed through GitHub Actions.

Agents must not manually modify `gh-pages`.

## 5. Research and Development

Internal research and development materials are maintained under:

`.agents/`

These materials may contain:

- Architectural proposals.
- Implementation plans.
- Research specifications.
- Experimental designs.
- Feature definitions.
- Historical decisions.

Read relevant materials when implementing related functionality.

Do not assume proposed functionality is already implemented.

Verify requirements against existing code, contracts, and tests.

### Specialized Instructions

Some components have additional documentation or development standards.

For example, Spectra feature specifications follow:

`.agents/prompts/feature_documentation_style.md`

Apply specialized instructions only to their relevant tasks.

## 6. Implementation Workflow

For implementation tasks, follow this sequence:

1. Understand the requested change.
2. Inspect relevant source code and architecture.
3. Read applicable standards.
4. Identify existing functionality that can be reused.
5. Implement the requested changes.
6. Add or update relevant tests.
7. Update affected documentation.
8. Execute appropriate verification.
9. Review the final implementation and diff.
10. Commit task-related changes.
11. Integrate and push changes to `origin/main`.
12. Verify remote integration.
13. Verify documentation publishing when applicable.

Do not skip mandatory verification.

If verification fails, investigate and resolve the underlying issue.

Do not push known regressions to `main`.

## 7. Concurrent Development

Multiple agents may work on MarketForge simultaneously.

Requirements:

- Preserve changes created by other agents.
- Prefer isolated worktrees when working concurrently.
- Avoid modifying unrelated files.
- Synchronize with the latest `origin/main` before integration.
- Resolve conflicts without discarding valid changes.
- Never force-push `main`.

Follow the Git standard for detailed integration requirements.

## 8. Completion Requirements

An implementation task is complete only when:

- Implementation is finished.
- Relevant tests pass.
- Applicable static checks pass.
- Required documentation is synchronized.
- Documentation validation succeeds.
- Changes are committed.
- Changes are pushed to `origin/main`.
- Remote integration is verified.
- Documentation publishing is verified when applicable.

If any requirement cannot be satisfied, explicitly report the blocker.

Never claim that verification, integration, or deployment succeeded
without confirming the result.

## 9. Completion Report

Provide a concise final report covering:

- Implementation changes.
- Tests and verification results.
- Documentation updates.
- Git commit and push status.
- Documentation publishing status.
- Outstanding issues, if any.

Avoid lengthy summaries of routine implementation details.
