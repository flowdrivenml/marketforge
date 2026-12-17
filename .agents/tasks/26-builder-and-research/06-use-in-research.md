# 06 — T03 Add Use in Research to Data

## Objective and dependencies

Let a user review selected Data rows and create a notebook for one
Lab project. Start headless interaction work against the
[service contract](README.md#integration-contracts). Integrate the real
[05 service](05-research-inputs.md) before acceptance.

## References

- [TUI](../../design/workspace/TUI.md#18-data-to-research) §§2–7, 13–18.
- [Project inputs](../../design/lab/PROJECTS.md#10-reviewed-data-selections)
  §§8–10.2 and [templates](../../design/workspace/TEMPLATES.md) §§6–7, 16–17.

## Skills

Use the [batch skills](README.md#skills-and-boundaries) with headless
Textual, asynchronous lifecycle and integration checks.

## Requirements

Own [Data actions](../../../forge/tui/data_actions.py), a dedicated
handoff dialog, necessary [shell](../../../forge/tui/app.py) hooks, TUI
tests and the [workflow guide](../../../docs/content/workflows/forge-tui.md).
Reuse selection, project discovery and the existing [Lab view](../../../forge/tui/lab.py).
Provide keyboard and mouse review, member and interval selection, typed
template inputs, write-free preview and explicit confirmation. Let users
find the new notebook under its UUID and request a separate launch.
Exclude CLI invocation, SQL in widgets, automatic execution and changes
to existing recipe behavior.

## Acceptance criteria

- [ ] At 80×24 and wide sizes exercise F2, mouse, marked and unmarked
  focus, search, multi-page marks, scrolling, cancel, retry and focus
  restoration. Preserve menu actions, existing areas, dirty editor guards,
  registry monitoring, emergency stop and [recipe tests](../../../forge/tests/unit/tui/test_data_recipe_workflows.py).
- [ ] Cover Raw refusal, missing extras, invalid or moved projects,
  incomplete membership, ambiguous templates, mixed availability and
  duplicate destinations. Switch registry, project or selection during
  loads and replace a row under the same key. No stale dialog or write.
- [ ] Confirm once under workspace ownership. Simulate duplicate clicks,
  competing publication and interrupted refresh. Verify lock release and
  stable rediscovery. Run the combined workflow with 05, stub terminal
  launch and run the complete offline TUI suite.
