# AI-assisted development documentation and Pages recovery

Implement the contributor guide, lavender and cyan theme refresh and GitHub
Pages workflow recovery specified in the supplied `marketforge-ai-docs-handoff.md`.
Start from local `135deb4a`, including the recovery following the handoff's
`96cce48b` audit. Preserve concurrent changes and the ignored local workflow
when restoring the Actions-only source from `49f5bdf6^`.

Check the guide against CLI help, the Batch 14 preview, policy validation
and offline tests. Validate the strict site, navigation, examples, links,
responsive layout, both themes, workflow inputs and ignore boundaries.
Obtain independent review and resolve confirmed defects before local integration.

Use tasks (execute, standard artifacts), documentation (Development),
testing (standard) and Git (local). Consult the planned boundaries in
[Repository Architecture](../../design/platform/repository-structure.md)
§§1, 2, 8 and [Workspace](../../design/workspace/README.md) §§2, 6.
Use the [collector design](../../design/live/infrastructure/collector-implementation.md)
§§4–5 only for the historical assignment context.

No orchestrator, existing outcome, policy or runtime changes. No provider
inference, development runs, remote workflow execution, publication or
modification of `gh-pages`.
