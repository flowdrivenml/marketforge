# Development orchestrator

Independent infrastructure assignment from the MarketForge orchestrator
handoff, baseline `fdd83847da3223175e26aad8697e3545f779ea1b`.
Keep the [coordinator](../../orchestrator/README.md) outside the trading
runtime. Preserve the Markdown inventory and local Git artifacts.

## Acceptance

- Freeze explicit assignment, batch, range, milestone and roadmap scopes.
  Preserve dependencies, partial capabilities and authorization boundaries.
- Support local Ollama through Codex, subscription Codex and subscription
  Claude. Require independent read-only review and verified corrections.
- Checkpoint local progress, reconcile interruption and limit fallback.
  Document operation, recovery and limitations.
- Use synthetic repositories and mocked providers. One bounded read-only
  local Qwen tool smoke test only. No hosted inference, downloads, live
  assignments, roadmap execution, publication or trading runtime changes.

Apply tasks, testing, git and documentation. Observe the planned boundaries
in [repository structure](../../design/platform/repository-structure.md)
§§1, 2, 8 and [Workspace](../../design/workspace/README.md) §§2, 6.
