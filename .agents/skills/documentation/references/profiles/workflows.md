# Workflows — Documentation Profile

## Purpose

Explain how to accomplish a specific MarketForge operation through a
reproducible procedure.

Workflow documentation connects user intent, configuration, execution,
inspection, and verification without duplicating complete technical references.

## Default Authoring Parameters

~~~yaml
document_kind: workflow
audience: technical

density: compact
mathematical_depth: minimal
implementation_detail: moderate

prose_style: procedural
section_policy: adaptive

visual_density: moderate
collapsible_depth: moderate

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Infer the operation mode and documentation status from the task.

## Document Categories

| Category | Purpose |
|---|---|
| Processing workflow | Execute acquisition, normalization, merge, conversion, or other processing operations |
| Configuration workflow | Prepare and validate recipes, profiles, or runtime settings |
| Interactive workflow | Perform operations through the Forge TUI |
| Inspection workflow | Examine datasets, publications, execution history, and retained evidence |
| Deployment workflow | Configure and operate supported execution environments |
| Development workflow | Perform component development, validation, compilation, or integration |

## Recommended Structure

1. Purpose and expected outcome.
2. Prerequisites and required inputs.
3. Configuration.
4. Execution procedure.
5. Result inspection.
6. Verification.
7. Troubleshooting and recovery.
8. Related references.

Adapt the structure to the operation. Omit irrelevant sections.

For multi-stage workflows, explain the relationship between stages before
presenting their individual procedures.

## Composition

- Begin with what the operation accomplishes.
- Explain required inputs, configuration, and execution context.
- Present the recommended procedure before optional alternatives.
- Explain the purpose and consequence of each significant operation.
- Keep commands, configuration examples, and explanations together.
- Distinguish preparation, validation, execution, publication, and registration.
- Identify which operations modify persistent state.
- Explain how to inspect intermediate and final results.
- Reference exact parameter definitions instead of duplicating them.
- Introduce implementation details only when they help readers operate,
  configure, diagnose, or understand the workflow.

Prefer one complete, coherent execution scenario over disconnected examples.

## CLI & TUI Presentation

The CLI and TUI may provide different interfaces to the same operation.

- Describe shared behavior once.
- Use exact command names, arguments, menu labels, and action names.
- Distinguish interface-specific behavior from underlying operation semantics.
- Include alternative execution methods where they provide meaningful value.
- Avoid duplicating entire procedures solely because multiple interfaces exist.

Use screenshots selectively when they communicate spatial interaction more
effectively than prose. Avoid unnecessary screenshots of unstable interfaces.

## Presentation

| Element | Usage |
|---|---|
| Prose | Operation purpose, decisions, consequences, and interpretation |
| Numbered steps | Ordered execution procedures |
| Code blocks | Commands, recipes, configurations, and representative outputs |
| Tables | Input requirements, execution options, outcomes, and troubleshooting |
| Mermaid | Multi-stage processing, dependencies, and operation lifecycles |
| Admonitions | Destructive operations, prerequisites, and integrity constraints |
| Collapsible sections | Alternative configurations, extended examples, advanced options |

Keep the primary execution procedure and mandatory constraints visible.

## Execution Semantics

Where applicable, distinguish:

- Production and testing environments.
- Read-only inspection and persistent mutations.
- Dry-run, preview, and applied operations.
- Preparation and actual execution.
- Successful computation and verified publication.
- Publication and catalogue registration.
- Complete, partial, degraded, failed, and cancelled outcomes.
- Retained execution evidence and recovery requirements.

Do not imply that successful execution establishes stronger guarantees
than the operation actually provides.

## Verification & Troubleshooting

Establish how readers can determine whether the operation succeeded.

Include relevant:

- Configuration validation.
- Expected output locations and identifiers.
- Execution status and retained reports.
- Integrity or consistency verification.
- Common failure conditions and their diagnostic evidence.
- Safe retry, resume, or recovery procedures.

Distinguish observed results from illustrative outcomes.

Do not prescribe destructive recovery operations without explaining their
scope, consequences, and prerequisites.

## Anti-Patterns

Avoid:

- Turning workflows into exhaustive configuration references.
- Presenting commands without explaining their purpose.
- Mixing unrelated operational procedures.
- Duplicating CLI and TUI business semantics.
- Hiding mandatory prerequisites in collapsible sections.
- Treating preparation as successful execution.
- Treating execution success as proof of data integrity.
- Introducing unverified commands or configuration options.
- Including deep implementation details unrelated to operation.

## Core Principle

A workflow should allow a technical reader to perform an operation,
understand its consequences, verify its outcome, and diagnose failures
without reconstructing the procedure from unrelated documentation.
