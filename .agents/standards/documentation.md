# Documentation Standard

## 1. Purpose

Documentation is a mandatory part of software development.

Every implementation task must include documentation review and, where
necessary, documentation updates.

Documentation must be developed alongside implementation, not postponed
until a separate task.

The objective is to ensure that the implementation, technical
documentation, and published documentation remain synchronized.

## 2. Scope

This standard applies to changes involving:

- New features and functionality.
- Existing feature modifications.
- Bug fixes affecting documented behavior.
- Refactoring that changes architecture or component responsibilities.
- APIs, interfaces, and public contracts.
- CLI and TUI functionality.
- Configuration files, parameters, and defaults.
- Data structures, schemas, and formats.
- Processing pipelines and execution workflows.
- Architectural decisions and system behavior.
- Testing, troubleshooting, and operational procedures.

Every change requires a documentation impact assessment.

If no documentation changes are necessary, the agent must explicitly
state why.

Do not introduce unnecessary documentation changes merely to satisfy
this requirement.

## 3. Documentation System

MarketForge uses Zensical for its public documentation.

Authoritative locations:

- `docs/content/` — Public documentation sources.
- `docs/zensical.toml` — Documentation configuration and navigation.
- `docs/requirements.txt` — Documentation dependencies.
- `docs/check_links.py` — Documentation link and example verification.
- `docs/README.md` — Documentation development instructions.

Requirements:

1. Maintain documentation in the existing Zensical structure.
2. Preserve established styling, terminology, and navigation conventions.
3. Prefer updating existing documentation over creating redundant pages.
4. Ensure new documentation is discoverable through navigation and links.
5. Keep examples consistent with the implemented behavior.
6. Never manually modify generated website files.
7. Never commit generated website output to the source branch.

All public documentation must be written in English.

## 4. Documentation Standards

The following standards define additional requirements.

### Writing and Formatting

`.agents/standards/documentation-style.md`

Defines:

- Technical writing conventions.
- Markdown formatting.
- Heading structure.
- Tables and examples.
- Code blocks.
- Mathematical notation where applicable.
- Mermaid diagrams.
- Terminology and consistency.
- Cross-references and links.

### Documentation Organization

`.agents/standards/documentation-structure.md`

Defines:

- Documentation categories.
- Placement of new documentation.
- Existing page reuse.
- Navigation requirements.
- Cross-references between documentation sections.
- Separation of user-facing and developer-facing material.
- Avoidance of duplicated information.

### Documentation Validation and Publishing

`.agents/standards/documentation-publishing.md`

Defines:

- Zensical build requirements.
- Link verification.
- Documentation testing.
- Git integration.
- GitHub Pages publishing.
- Deployment verification.
- Failure handling.

Agents must read the standards relevant to the task before modifying
documentation.

## 5. Mandatory Implementation Workflow

### Before Implementation

1. Identify the components and interfaces affected by the task.
2. Locate their existing documentation.
3. Review the documented behavior and applicable standards.
4. Determine which documentation sections may require updates.

### During Implementation

1. Implement the requested functionality.
2. Update the relevant documentation as implementation progresses.
3. Document newly introduced behavior, configuration, interfaces,
   constraints, and limitations.
4. Ensure documentation reflects the actual implementation.
5. Update examples and references affected by the changes.

Documentation updates belong to the same implementation task.

Do not defer documentation to a later task unless explicitly requested.

### After Implementation

1. Review the final implementation.
2. Verify that documentation matches the implemented behavior.
3. Ensure affected documentation sections are complete and consistent.
4. Validate code examples and configuration references.
5. Run the required documentation validation.
6. Review code and documentation changes together.
7. Commit and push according to the project's Git requirements.
8. Verify documentation publication.

A task must not be reported as fully completed while required
documentation work remains unfinished.

## 6. Documentation Coverage

Documentation must cover the relevant aspects of implemented functionality.

Depending on the change, this may include:

### Functionality

- Purpose and supported behavior.
- Available operations.
- Inputs and outputs.
- Configuration options and defaults.
- Usage examples.
- Limitations and error handling.

### Architecture

- Component responsibilities.
- Interfaces and dependencies.
- Data flow and processing stages.
- Important architectural decisions.
- Invariants and constraints.

### Data Contracts

- Data formats and schemas.
- Field definitions and types.
- Version compatibility.
- Validation requirements.
- Ordering and consistency guarantees.
- Provenance and lifecycle behavior.

### Operations

- Commands and arguments.
- Setup and execution procedures.
- Troubleshooting.
- Recovery procedures.
- Operational requirements.

Documentation should explain what users and developers need to
understand without duplicating unrelated implementation details.

## 7. Source of Truth

The implementation defines currently supported behavior.

Documentation must be verified against:

- Actual source code.
- Configuration schemas.
- Existing interfaces and contracts.
- Relevant tests and fixtures.
- Verified runtime behavior.

Research notes, development plans, and proposed architectures must not
be presented as implemented functionality.

If documentation and implementation disagree:

1. Identify the discrepancy.
2. Determine the intended supported behavior.
3. Correct the appropriate source.
4. Update the documentation accordingly.

Never invent functionality or configuration behavior to complete a
documentation page.

## 8. Documentation Consistency

Documentation must remain consistent across affected sections.

For example, changing a configuration parameter may affect:

- Configuration reference.
- Relevant workflow guide.
- Usage examples.
- Developer documentation.
- Troubleshooting instructions.

Agents must identify and review these dependencies.

However, shared information should have one authoritative location.

Other pages should reference that location rather than duplicate
large sections of the same information.

## 9. Validation and Publishing

Documentation validation is mandatory before publishing.

Agents must follow:

`.agents/standards/documentation-publishing.md`

The required outcome is:

1. Source documentation is updated.
2. Zensical validation succeeds.
3. Documentation links and examples are verified.
4. Code and documentation are committed together.
5. Changes are pushed to the designated source branch.
6. Documentation publishing is triggered automatically.
7. The generated website is synchronized with `gh-pages`.
8. Publishing results are verified.

The deployment workflow owns generated website publication.

Agents must not manually modify or force-push the `gh-pages` branch.

If publishing infrastructure is missing or unavailable, agents must
report the blocker rather than claim successful publication.

## 10. Completion Requirements

An implementation task is fully completed only when:

- [ ] Implementation is complete.
- [ ] Relevant tests pass.
- [ ] Documentation impact has been reviewed.
- [ ] Required documentation updates are complete.
- [ ] Documentation matches implemented behavior.
- [ ] Documentation validation passes.
- [ ] Changes are committed and pushed.
- [ ] Documentation publishing has been verified.

If a requirement cannot be satisfied, explicitly report the reason.

When documentation changes are unnecessary, explain why.

Never claim that documentation was validated, pushed, or published
without confirming the corresponding result.
