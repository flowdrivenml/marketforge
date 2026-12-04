# Zensical Documentation

## 1. Purpose

Maintain MarketForge's public documentation using the existing Zensical infrastructure.

This reference governs documentation organization, profile selection, website integration, presentation compatibility, and local validation.

General writing requirements belong to `authoring.md`, mathematical requirements to `mathematics.md`, and category-specific styles to `profiles/`.

## 2. Documentation Profiles

Select the profile according to the document's primary purpose, not solely its directory.

| Profile | Reference | Typical Location |
|---|---|---|
| Getting Started | `profiles/getting-started.md` | `getting-started/` |
| Workflows | `profiles/workflows.md` | `workflows/` |
| Concepts | `profiles/concepts.md` | `concepts/` |
| Reference | `profiles/reference.md` | `reference/` |
| Examples | `profiles/examples.md` | `examples/` |
| Maintenance | `profiles/maintenance.md` | `maintenance/` |
| Research tutorials | `profiles/research-tutorials.md` | `research/` |
| Scientific methods | `profiles/scientific-methods.md` | `research/` or relevant methodological section |
| Development | `profiles/development.md` | `development/` |

A document's location does not necessarily determine its profile.

For example:

- A Python API reference under `research/` uses the Reference profile.
- A contributor installation guide may use the Workflows profile.
- A formal feature specification uses the Scientific Methods profile.
- An architectural overview uses the Development profile.

Prefer one primary profile per document.

Load additional profiles only when explicitly required or permitted by the parent skill's reference-selection rules.

Direct assignment of this reference does not independently authorize loading other references.

## 3. Parameter Resolution

Resolve authoring parameters in the following order:

1. Explicit user parameters.
2. Selected documentation profile.
3. Mathematical defaults, where applicable.
4. General Zensical defaults.
5. Inferred authoring defaults.

General Zensical defaults:

~~~yaml
audience: technical
density: compact
prose_style: continuous
section_policy: adaptive
~~~

Infer unspecified parameters from the document's purpose.

Profiles control presentation and technical depth. They must not weaken mathematical correctness, factual accuracy, reproducibility, or essential validity requirements.

## 4. Infrastructure

| Path | Responsibility |
|---|---|
| `docs/content/` | Public documentation sources |
| `docs/zensical.toml` | Website configuration and navigation |
| `docs/requirements.txt` | Pinned documentation dependencies |
| `docs/check_links.py` | Link, fragment, and example validation |
| `docs/README.md` | Documentation development instructions |
| `docs/.venv/` | Dedicated documentation environment |
| `docs/site/` | Generated website output |

Read `docs/README.md` and inspect relevant existing pages before modification.

Do not modify generated website output as the documentation source.

## 5. Organization

- Preserve the existing documentation hierarchy.
- Extend authoritative pages before creating new ones.
- Group substantial subsystems by coherent technical responsibilities.
- Define shared concepts and contracts once.
- Use cross-references instead of duplicating explanations.
- Separate operational guides, conceptual explanations, exact references, scientific methods, and implementation architecture.
- Keep internal `.agents/` materials separate from public documentation.
- Introduce new documentation categories only when justified by actual content.

Avoid both oversized monolithic documents and excessive fragmentation into trivial pages.

## 6. Incremental Improvement

Apply improved authoring conventions to newly created pages and substantially rewritten sections.

For existing documentation:

- Preserve established terminology, structure, and technical meaning.
- Modify only the affected sections.
- Preserve compatible URLs, anchors, and cross-references.
- Retain generated documentation and established generation workflows.
- Do not refactor unrelated pages merely to enforce newer writing conventions.

Repository-wide documentation restructuring requires explicit authorization.

## 7. Navigation & Links

Maintain navigation in `docs/zensical.toml`.

- Update relevant index pages when adding or moving documentation.
- Use descriptive lowercase, hyphen-separated filenames.
- Use relative Markdown links for internal documentation.
- Preserve existing heading anchors and explicit field anchors.
- Maintain redirects when moving established pages.
- Ensure new pages are discoverable through navigation and relevant links.
- Preserve anchors consumed by Forge configuration explorers and other application interfaces.

Do not restructure unrelated navigation.

## 8. Presentation

Use existing Zensical capabilities according to the selected documentation profile.

| Element | Appropriate Usage |
|---|---|
| Continuous prose | Technical reasoning and explanations |
| Tables | Parameters, schemas, contracts, comparisons |
| Mermaid | Architecture, dataflow, dependencies, lifecycle |
| Mathematics | Formal definitions and transformations |
| Footnotes | Scientific references and source-code traceability |
| Admonitions | Important warnings, invariants, and constraints |
| Collapsible sections | Supplementary derivations, examples, and details |
| Code blocks | Executable examples, configuration, and literal representations |

Use one level-one heading per page and a consistent heading hierarchy.

Keep essential information visible. Do not hide required assumptions, principal equations, safety conditions, or material limitations.

Avoid decorative diagrams, excessive tables, fragmented paragraphs, and unnecessary formatting complexity.

## 9. Renderer Conventions

Inspect `docs/zensical.toml` before using renderer-specific features.

The established configuration supports:

- Mermaid diagrams.
- Footnotes.
- Mathematical rendering through Arithmatex and MathJax.
- Admonitions.
- Collapsible sections.
- Hierarchical navigation.
- Code copying.
- Redirects.

Use supported features without introducing unnecessary extensions or custom styling.

### Mathematics

Preserve established mathematical delimiters:

- Inline: `\(...\)`
- Display: `\[...\]`

Follow the assigned mathematical reference for mathematical content.

Verify mathematical rendering separately from Markdown compilation.

### Admonitions

Use visible admonitions for important constraints:

~~~markdown
!!! warning "Data integrity"
    Explain the relevant validity condition or operational risk.
~~~

Use collapsible sections for supplementary material:

~~~markdown
??? note "Additional details"
    Provide optional explanations, derivations, or examples.
~~~

### Source References

Use Markdown footnotes to support technical claims without interrupting the narrative.

~~~markdown
The component preserves the documented ordering contract.[^ordering]

[^ordering]: Reference to the authoritative implementation.
~~~

Use actual source locations when authoring documentation.

Published documentation must not depend on Obsidian-only syntax or unsupported plugins.

### Technical Diagrams

Use Mermaid as the preferred renderer for embedded technical diagrams.

Follow the assigned `diagrams.md` reference for diagram composition,
notation selection, abstraction, layout, and visual semantics.

Verify compatibility with the installed renderer and readability
under the existing light and dark themes.

Do not introduce additional rendering libraries or change site-wide
styling solely to accommodate an individual diagram.

## 10. Examples & Generated Content

- Keep documented examples consistent with supported interfaces and maintained example files.
- Distinguish observed results from illustrative output.
- Verify implementation-dependent examples through focused checks.
- Preserve existing documentation generators.
- Regenerate generated references through their established mechanisms.
- Do not manually rewrite generated fields or remove application-dependent anchors.
- Never expose credentials or sensitive configuration.

## 11. Local Environment

Reuse the dedicated documentation environment.

Initialize it only when unavailable:

~~~bash
python3 -m venv docs/.venv
docs/.venv/bin/python -m pip install -r docs/requirements.txt
~~~

Use pinned dependencies and keep documentation dependencies separate from Forge.

Do not introduce unrelated dependency upgrades.

## 12. Local Validation

From the repository root:

~~~bash
(cd docs && .venv/bin/zensical build --strict)
python3 docs/check_links.py
~~~

Use a clean build when diagnosing stale output, configuration changes, or caching problems:

~~~bash
(cd docs && .venv/bin/zensical build --clean --strict)
~~~

For local visual inspection:

~~~bash
(cd docs && .venv/bin/zensical serve)
~~~

- Preserve actual command exit statuses.
- Resolve build, navigation, link, fragment, and example validation failures.
- Do not bypass strict validation.
- Isolate generated output when concurrent builds or previews could interfere.
- Avoid unrelated application builds and integration tests.
- Run focused implementation checks when required to verify documented examples.

Draft-only and review-only assignments do not require a website build unless explicitly requested or necessary for the assigned review.

## 13. Visual Verification

Inspect affected rendered pages when changes involve:

- Mathematical expressions.
- Mermaid diagrams.
- Complex tables.
- Admonitions and collapsible sections.
- Navigation, styling, or layout.

Verify readability, rendering, links, and relevant narrow-screen behavior.

Report unavailable visual verification rather than claiming success.

## 14. Git & Publication

Follow the mandatory Git standard.

Keep documentation changes local by default.

Do not commit generated website output, caches, or virtual environments.

Do not push, trigger publishing workflows, deploy, or modify `gh-pages` without the applicable authorization. Never manually modify generated publication branches.

Remote publication procedures belong to `publishing.md`.

## 15. Completion

Report concisely:

- Documentation created or updated.
- Selected documentation profile.
- Relevant navigation, example, and generated-reference changes.
- Validation results.
- Visual verification where applicable.
- Significant decisions and unresolved limitations.

Do not generate extensive evidence reports unless separately required.

## Core Principle

Maintain a coherent documentation website through category-appropriate writing, precise technical content, incremental improvement, selective presentation features, and reliable local validation.

Preserve existing documentation unless changes are required or explicitly authorized.
