# MarketForge — Agent Instructions

## 1. Purpose

This file defines the mandatory development contract for agents working on MarketForge.

Detailed engineering requirements are maintained under:

`.agents/standards/`

These standards apply throughout the repository and must be followed regardless of the component, subsystem, or implementation task.

Keep this file general, stable, and independent of specific architectural initiatives.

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
8. Simplicity.

Agents must:

- Inspect existing implementations before modifying them.
- Preserve established architecture and conventions unless explicitly instructed otherwise.
- Reuse existing functionality where appropriate.
- Avoid unnecessary abstractions and duplicated functionality.
- Preserve existing contracts unless changes are explicitly required.
- Consider downstream effects of implementation changes.
- Introduce complexity only when justified by actual requirements.
- Avoid speculative functionality and premature optimization.
- Avoid unrelated modifications.
- Respect the explicitly requested task scope.

Performance improvements must be supported by appropriate measurements.

Do not sacrifice correctness or maintainability for unverified performance assumptions.

## 3. Mandatory Standards

The standards under `.agents/standards/` are mandatory.

Agents must read the applicable standards before implementation, refactoring, testing, documentation, or repository modifications.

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

Commit completed and verified implementation changes locally according to the Git standard.

Use local `main` for development and integration by default on authorized implementation assignments. Temporary worker branches and isolated worktrees are allowed. Integrate verified task commits, repeat affected checks on main and clean up safely disposable task-owned branches and worktrees. Respect explicit branch and retention instructions. Other integration targets and remote publication require explicit authorization.

Never:

- Force-push.
- Discard unrelated work.
- Overwrite changes made by other agents.
- Bypass branch protection.
- Commit credentials or secrets.
- Push known regressions.

### Documentation

Follow §§4 and 7, applicable repository standards and established documentation conventions.

Documentation is part of implementation.

Every code or configuration change requires a documentation impact review.

Required documentation changes must be completed alongside implementation.

Do not postpone required documentation updates to a separate task.

## 4. Skill selection

Select repository skills automatically from the authorized work, including
when continuing an existing task. Honor explicit user choices and exclusions.
Recheck applicability when the scope or task mode changes.

| Skill under `.agents/skills/` | Use when |
| --- | --- |
| `tasks` | Planning, executing, reviewing or revising development work. Match the mode to the request. |
| `testing` | Changing behavior, designing tests, verifying an implementation or assessing test evidence. |
| `git` | Managing authorized repository changes, commits, worktrees or integration. Default to the local profile with no push. |
| `documentation` | Writing, restructuring, reviewing or validating technical documentation. Routine task reports alone do not trigger it. |
| `rust-performance` | Investigating or optimizing a concrete Rust performance issue, benchmarking Rust or inspecting generated code. |

Read each selected `SKILL.md` in full. Load only relevant references,
respecting explicit reference limits. If automatic discovery misses a
matching skill, read it directly from the repository. Report missing
instructions or conflicts and their impact. Mandatory standards still apply.

For every task mode, use `.agents/skills/tasks/references/architecture.md`.
Start with relevant subsystem indexes under `.agents/design/`, then follow
contract and dependency links to the sections needed for the change.
Check the design against current code and tests. Preserve the distinction
between decisions, proposals and deferred work.

The coordinator assigns each worker its scope, applicable skills and
design sections. Record the skills used and design paths with section
numbers in the existing assignment, result or review as appropriate.
For read-only planning and reviews, return results inline. Only the
assigned owner writes authorized files or reports.

Skill selection grants no additional authority. Planning and review alone
do not authorize implementation. Keep publication, deployment, external
tests, expensive workloads and destructive operations subject to their
existing authorization rules.

## 5. Task Scope & Authorization

The user's current request defines the authorized scope of work.

Agents must distinguish between:

- Architecture discussion.
- Investigation.
- Research.
- Planning.
- Review.
- Implementation.
- Verification.
- Repository maintenance.

A request to investigate, discuss, review, or prepare a plan does not automatically authorize implementation.

Architectural proposals, implementation plans, and research notes do not independently authorize changes.

When implementing a task:

- Complete the requested scope.
- Make supporting changes genuinely required for correctness.
- Avoid implementing unrelated roadmap items.
- Avoid introducing deferred functionality.
- Do not silently expand the implementation scope.
- Report significant architectural decisions made during implementation.

If additional work is necessary beyond the authorized scope, identify and report it.

## 6. Research & Architectural Materials

Internal architectural and development materials are maintained under:

`.agents/`

These materials may contain:

- Architectural proposals.
- Implementation plans.
- Research specifications.
- Experimental designs.
- Feature definitions.
- Historical decisions.
- Reference implementations.
- Migration strategies.
- Performance investigations.

Read relevant materials when they are explicitly referenced by the task or directly necessary to understand the affected implementation.

Do not indiscriminately load unrelated architectural or research documents.

### Interpretation

- Proposed functionality must not be treated as implemented functionality.
- Historical decisions may have been superseded.
- Architectural notes must be evaluated against the current repository.
- Implementation plans are references, not standing authorization.
- Experimental proposals are not mandatory engineering requirements.
- Conflicting architectural decisions must be identified rather than silently reconciled.

Verify architectural assumptions against existing source code, contracts, configurations, and tests.

The presence of a design document does not establish that its contents are current, complete, approved, or implemented.

## 7. Documentation System

Public documentation uses Zensical.

Locations:

- `docs/content/` — Documentation sources.
- `docs/zensical.toml` — Navigation and configuration.
- `docs/requirements.txt` — Documentation dependencies.
- `docs/check_links.py` — Documentation validation.

All public documentation must be written in English.

Preserve established documentation structure, style, and terminology.

Documentation must accurately distinguish between:

- Implemented functionality.
- Supported functionality.
- Experimental functionality.
- Planned functionality.
- Known limitations.

Documentation publishing is managed through GitHub Actions.

Agents must not manually modify `gh-pages`.

## 8. Implementation Workflow

For implementation tasks, follow this sequence:

1. Understand the requested change and authorized scope.
2. Read applicable mandatory standards.
3. Inspect the current repository and relevant source code.
4. Read relevant architectural materials where necessary.
5. Identify existing functionality that can be reused.
6. Identify affected contracts, dependencies, and consumers.
7. Determine the smallest appropriate implementation.
8. Implement the requested changes.
9. Add or update relevant tests.
10. Update affected documentation.
11. Execute appropriate verification.
12. Review the final implementation and diff.
13. Commit task-related changes.
14. Integrate verified task changes into local `main` unless directed otherwise. Repeat affected verification before cleanup.
15. Publish remotely only when authorized and verify remote integration if performed.
16. Verify documentation publishing when applicable to authorized publication.

Do not skip mandatory verification.

If verification fails, investigate and resolve the underlying issue.

Do not conceal failures, weaken assertions, or disable relevant tests merely to obtain passing verification results.

Do not push known regressions to `main`.

## 9. Concurrent Development

Multiple agents may work on MarketForge simultaneously.

Requirements:

- Preserve changes created by other agents.
- Inspect existing working-tree changes before editing.
- Prefer isolated worktrees when working concurrently.
- Avoid modifying unrelated files.
- Keep commits limited to the authorized task.
- Synchronize with the latest `origin/main` before integration.
- Resolve conflicts without discarding valid changes.
- Never force-push `main`.

Follow the Git standard for detailed integration requirements.

Do not assume that existing uncommitted changes belong to the current task.

## 10. Verification

Verification must be appropriate to the affected functionality and its dependencies.

Agents must:

- Execute relevant tests.
- Execute applicable formatting and static checks.
- Verify affected build configurations.
- Verify relevant integration boundaries.
- Inspect actual test results and selected test counts.
- Distinguish executed tests from skipped or unavailable tests.
- Verify required documentation changes.
- Investigate unexpected failures.

A successful command that executes no relevant tests does not establish correctness.

Do not claim verification succeeded when required tests, environments, fixtures, or dependencies were unavailable.

Report incomplete verification explicitly.

## 11. Completion Requirements

An implementation task is complete only when:

- The authorized implementation scope is finished.
- Relevant tests pass.
- Applicable static checks pass.
- Required build configurations are verified.
- Required documentation is synchronized.
- Applicable documentation validation succeeds.
- Task-related changes are committed.
- Required authorized integration and remote publication are complete and verified.
- Documentation publishing is verified when applicable to authorized publication.

If any requirement cannot be satisfied, explicitly report the blocker.

Never claim that verification, integration, publishing, or deployment succeeded without confirming the result.

Planning, investigation, and review tasks have their own completion criteria and do not require repository modifications unless explicitly requested.

## 12. Completion Report

Provide a concise final report covering applicable items:

- Implementation changes.
- Significant architectural decisions.
- Tests and verification results.
- Documentation updates.
- Git commit and push status.
- Documentation publishing status.
- Blockers and limitations.
- Outstanding issues.
- Deferred work.

Distinguish verified results from assumptions, recommendations, and untested behavior.

Avoid lengthy summaries of routine implementation details.

---

## Fundamental Rule

Follow mandatory repository standards, respect the authorized task scope, reuse existing functionality, and introduce complexity only when concrete requirements justify it.

Select applicable skills under §4 without expanding the assignment.

Architectural materials provide context; they do not independently authorize implementation.
