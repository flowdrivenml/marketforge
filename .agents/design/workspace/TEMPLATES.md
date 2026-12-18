# Workspace Template System

Research supports [single notebooks](#16-single-notebook-preview-and-publication),
[reviewed data selections](#17-data-bound-notebooks) and [multi-file
project templates](../../../docs/content/research/studies.md#start-from-a-reviewed-project).
Project imports require an explicit list of supported files. Project and
notebook generation both require preview and confirmation when a template
is selected. Other categories describe intended integration points.

## 1. Objective

Provide reusable, customizable foundations for creating MarketForge development artifacts.

Users must be able to create, modify, maintain and reuse their own templates through ordinary filesystem operations and Forge interfaces.

Templates should reduce repeated configuration and development work while preserving complete ownership of generated artifacts.

## 2. Template Categories

| Category | Intended usage |
|---|---|
| Research project | Complete research project scaffolding |
| Research notebook | Reusable Jupyter notebook |
| Component | Workshop-compatible implementation scaffolding |
| Pipeline | Processing configuration |
| Model | Model development structure |
| Instance | Live or collector composition |
| Deployment | Target and deployment configuration |
| Benchmark | Performance workload definition |

Implement categories incrementally.

Begin with research projects and research notebooks.

## 3. Template Scopes

Support three scopes.

| Scope | Ownership |
|---|---|
| Built-in | Distributed with MarketForge |
| Workspace | User-defined templates available across projects |
| Project-local | Templates available within an individual project |

Workspace templates reside under:

```text
workspace/templates/
├── research/
│   ├── projects/
│   └── notebooks/
├── components/
├── pipelines/
├── models/
├── instances/
├── deployments/
└── benchmarks/
```

Project-local research templates reside under:

```text
workspace/research/<project>/templates/
```

Built-in templates belong to the relevant packaged subsystem.

User-defined templates must survive MarketForge upgrades.

## 4. Template Resolution

Identify templates using scope, category, name and version.

Illustrative references:

```text
builtin:research/notebooks/exploration
workspace:research/notebooks/order-flow
project:research/notebooks/validation
```

Allow unqualified names when resolution is unambiguous.

Require explicit scope when multiple compatible templates share a name.

Support explicit version selection where multiple versions exist.

Report resolution conflicts before modifying destination files.

## 5. Template Representation

A managed multi-file template contains a descriptor and source files.

Illustrative structure:

```text
order-flow/
├── template.toml
└── files/
    ├── analysis.ipynb
    └── src/
        └── helpers.py
```

Illustrative descriptor:

```toml
schema_version = 1

[template]
name = "order-flow"
version = "1.0.0"
category = "research/notebooks"
description = "Order-flow research foundation"

[parameters.symbol]
type = "string"
required = true

[parameters.window]
type = "integer"
default = 100
```

Support simple notebook templates without requiring manually authored descriptors.

The CLI may generate descriptors automatically when importing existing files.

## 6. Parameters

Support explicitly declared template parameters.

Initial parameter types:

- String.
- Integer.
- Floating-point.
- Boolean.
- Enumeration.

Support:

- Required values.
- Defaults.
- Allowed values.
- Applicable numerical bounds.
- Parameter descriptions.

Validate all required parameters before generating files.

Use deterministic substitution.

Preserve the syntax and data types of generated TOML, JSON, Python and notebook content.

Avoid unrestricted expression evaluation and arbitrary executable template hooks.

Do not introduce a custom programming language for templates.

## 7. Research Notebook Templates

Allow users to create templates from existing `.ipynb` files.

Preserve applicable:

- Markdown cells.
- Python source.
- Mathematical expressions.
- Cell ordering.
- Scientific comments.
- Required kernel metadata.
- Selected reusable notebook metadata.

Remove by default from generated template copies:

- Execution counters.
- Cell outputs.
- Transient execution metadata.
- Widget execution state.
- Project-specific execution identities.

Preserve source notebooks without modification.

Allow explicit retention of selected output content where required.

Do not silently remove scientific source code or Markdown content.

Generate valid notebooks compatible with ordinary Jupyter environments.

## 8. Project Templates

Allow complete multi-file research projects to be saved as reusable templates.

Include applicable:

- Notebook structures.
- Reusable Python modules.
- Configuration examples.
- Documentation.
- Project-specific template definitions.

Exclude generated artifacts by default:

- Optimizer databases.
- Historical datasets.
- Experimental results.
- Model checkpoints.
- Temporary files.
- Credentials.
- Existing managed project identities.

Generate fresh project identities during instantiation.

Preserve explicit external references where required by the template contract.

## 9. CLI

Expose template management through Forge.

```text
mf template list
mf template show <template>
mf template create <name> --from <path>
mf template validate <template>
```

Support template selection through owning subsystem commands.

```text
mf research init <project> --template <template>
mf research notebook <project> <name> --template <template>
```

Future integrations may include:

```text
mf component init <name> --template <template>
mf instance init <name> --template <template>
mf pipeline init <name> --template <template>
```

Permit users to supply supported template parameters through explicit command arguments.

Follow existing global CLI output conventions.

Do not introduce separate template management commands within every subsystem.

## 10. Template Generation

Generation procedure:

1. Resolve the requested template.
2. Validate descriptor compatibility.
3. Resolve required parameters.
4. Validate the destination.
5. Render files into private staging.
6. Validate generated content.
7. Generate fresh managed identities where applicable.
8. Publish the completed artifact.
9. Report generated paths and template provenance.

Reject conflicting destination files by default.

Prevent template paths and symbolic links from escaping the destination boundary.

Clean incomplete generation attempts without removing unrelated files.

Template creation and rendering must not execute imported notebook cells or project code.

## 11. Template Independence

Generated artifacts must remain independently editable.

Subsequent modification or removal of the originating template must not modify previously generated projects, notebooks or components.

Preserve applicable generation provenance:

- Template identity.
- Template version.
- Template source fingerprint.
- Resolved non-secret parameters.
- Generation timestamp.

Do not require the originating template for ordinary execution of generated artifacts.

Template version upgrades and synchronization remain explicit future capabilities.

## 12. Dependencies

Allow templates to declare applicable:

- Python dependencies.
- Rust dependencies.
- Required MarketForge capabilities.
- Compatible project types.
- Minimum supported template schema.

Expose dependency requirements before generation. The [research descriptor](../../../forge/shared/templates/__init__.py)
uses the optional `[dependencies]` table documented in [template requirements](../../../docs/content/research/studies.md#review-template-requirements).
Project, notebook and Data handoff previews show the resolved parameters
and requirements. The template schema check is local. Dependency strings
are informative and never run as environment checks.

Do not automatically install dependencies during ordinary template expansion.

Reuse existing dependency management mechanisms.

## 13. Implementation Ownership

Forge owns:

- Template discovery.
- Scope resolution.
- Descriptor validation.
- Parameter resolution.
- Generic filesystem generation.
- CLI integration.

Individual subsystems own:

- Domain-specific template validation.
- Configuration semantics.
- Generated artifact contracts.
- Domain-specific identity generation.

Reuse standard notebook processing libraries where applicable.

Keep template management independent of continuous Live execution.

## 14. Acceptance Criteria

Verify:

- Built-in template discovery.
- User-defined template discovery.
- Project-local template resolution.
- Ambiguous name handling.
- Descriptor validation.
- Typed parameter substitution.
- Multi-file generation.
- Existing notebook import.
- Notebook output removal.
- Source preservation.
- Fresh identity generation.
- Destination conflict handling.
- Interrupted generation cleanup.
- Independent operation of generated artifacts.
- No execution of imported code during generation.

## 15. Deferred Features

- Remote template registries.
- Template marketplaces.
- Template inheritance.
- Automated template upgrades.
- Cross-repository synchronization.
- Executable generation hooks.
- Dependency installation orchestration.
- Template rating and recommendation systems.

## 16. Single-notebook preview and publication

**Implemented W01.1.** Resolve one notebook by category, scope, name and
version. Support a plain notebook and a versioned descriptor with one
notebook source. Define a stable identity for descriptor-free files.
Require qualification on ambiguity across scopes or versions. A
project-local source belongs to the selected [project UUID](../lab/PROJECTS.md#81-identity-and-safe-publication).
Keep the original R01 no-template operation usable without Lab extras.

### 16.1 Preview contract

Use one rendering path for preview and publication. Bind preview to the
destination project UUID and path, selected template identity, descriptor
and source content, validated non-secret inputs and exact rendered content.
Keep volatile provenance outside the deterministic comparison or freeze
it once. Preview makes no persistent writes. A later commit of a preview
must detect changed sources, changed resolution, a moved project or
changed parameters. An existing or newly occupied destination is always
a conflict. Recheck identity and publish exclusively as in R01.

### 16.2 Notebook boundaries

Treat imported notebooks as untrusted documents. Preserve source cells,
ordering, kernel requirements and Markdown including formulas. Apply §7
to a copy. Use explicit typed parameter locations with safe encoding,
for example one designated Python parameter cell with validated identifiers
and literal assignments. Never splice arbitrary strings into existing
scientific expressions. Reject invalid or nonfinite values. Display only
bounded metadata and generation effects during preview. Discovery,
import and rendering never execute code, evaluate hooks, fetch resources
or install packages. Record provenance without absolute host paths or
credentials. Editing or removing a template leaves prior outputs intact.

## 17. Data-bound notebooks

**Implemented T03.** Use §16 for a reviewed [Data selection](../lab/PROJECTS.md#10-reviewed-data-selections).
Keep the ordered typed inputs separate from scalar template parameters.
Extend the same render and exclusive publication path. Bind the input
schema version, complete canonical selection and project UUID to the
rendered notebook and preview. Include enough data to reopen the
selection without a TUI session, working-directory guess or transient
sidecar. Preserve integer precision in serialized data across notebook
editors. Never embed connection strings, credentials or workstation paths.

Use a dedicated deterministic Python setup cell before any template
code that consumes the handles. Call the shared Lab reader only on
explicit cell execution. Keep generated Python structure fixed and
encode values as data. Reject incompatible kernels, conflicting generated
cell identities and reserved parameter names. Preserve existing source
order, template provenance and §7 cleanup. Validate the final document.
Changing one input, its order, the target, template resolution or
parameters invalidates confirmation. A template with no Data handoff
retains its existing CLI and preview semantics.
