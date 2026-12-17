---
name: documentation
description: >
  Create, rewrite, review, maintain, validate, and publish MarketForge
  technical and scientific documentation using selectively loaded
  references and documentation profiles.
---

# Documentation

## 1. Scope

Execute the requested documentation operation using the applicable
references and profiles.

Follow mandatory repository standards.

## 2. Reference Selection

By default, infer required references from the requested operation.

When the user explicitly selects references, load only those references.
If an excluded reference is necessary, report the limitation.

| Reference | Load when |
|---|---|
| `references/authoring.md` | Creating, rewriting, or reviewing technical content |
| `references/mathematics.md` | Documenting mathematical, statistical, financial, or numerical methods |
| `references/diagrams.md` | Creating, rewriting or reviewing technical diagrams embedded in documentation |
| `references/zensical.md` | Maintaining or validating public Zensical documentation |
| `references/publishing.md` | Explicitly requested publication or deployment maintenance |

Multiple references may apply. Load the diagram reference only for work
on diagrams. Scientific plotting, interactive visualizations and
application-level graph generation remain outside its scope.

Do not load references unrelated to the requested operation.

## 3. Documentation Profiles

Select one primary profile according to the document's purpose.

| Profile | Reference |
|---|---|
| Getting Started | `references/profiles/getting-started.md` |
| Workflows | `references/profiles/workflows.md` |
| Concepts | `references/profiles/concepts.md` |
| Reference | `references/profiles/reference.md` |
| Examples | `references/profiles/examples.md` |
| Maintenance | `references/profiles/maintenance.md` |
| Research tutorials | `references/profiles/research-tutorials.md` |
| Scientific methods | `references/profiles/scientific-methods.md` |
| Development | `references/profiles/development.md` |

Profiles apply to both public documentation and internal technical notes.

The document's purpose determines its profile, not solely its location.

Select a profile only when creating, substantially rewriting, or
stylistically reviewing documentation.

Explicit profile selection overrides automatic selection.

Do not load additional profiles unless necessary and authorized
by the reference-selection policy.

## 4. Authoring Parameters

Resolve parameters using the following precedence:

1. Explicit user parameters.
2. Selected documentation profile.
3. Mathematical defaults, where applicable.
4. Zensical defaults, where applicable.
5. General authoring defaults.

Infer unspecified parameters from the task.

Parameters control presentation, not mathematical correctness,
factual accuracy, or authorization.

## 5. Invocation

All invocation parameters are optional.

~~~yaml
references: auto
profile: auto
mode: create
~~~

Supported selection:

- `references: auto` — infer applicable workflow references.
- `references: [...]` — load only explicitly selected references.
- `profile: auto` — select the appropriate documentation profile.
- `profile: <name>` — use the specified profile.
- `profile: none` — do not load a documentation profile.

Explicit reference selection also restricts automatic profile loading.
An explicitly selected profile is additionally authorized.

Additional authoring parameters are defined in `references/authoring.md`.

These parameters are instruction conventions, not executable configuration.

## 6. Execution

1. Establish the requested scope, operation, and document purpose.
2. Select applicable references and profile.
3. Resolve authoring parameters.
4. Inspect authoritative source material.
5. Execute the requested documentation operation.
6. Perform applicable verification.
7. Report results, decisions, and limitations.

Preserve existing technical meaning and distinguish implemented,
experimental, proposed, and unsupported functionality.

Do not invent missing information or independently read unrelated
architectural materials.

Apply improved conventions to new pages and substantially rewritten
sections. Do not refactor unrelated documentation.

Review-only assignments must not modify documentation.

## 7. Authorization

Skill activation does not independently authorize:

- Additional implementation work.
- Unrelated documentation changes.
- Other skills or architectural references.
- Remote Git operations.
- Workflow execution or publication.

Keep changes local unless remote publication is explicitly authorized.

Individual references and profiles may be assigned directly without
activating this skill. Direct assignment does not authorize loading
sibling references or executing the complete workflow.

## 8. Completion

Report the selected references and profile, completed work,
applicable verification results, significant decisions, and limitations.

Keep reporting concise.
