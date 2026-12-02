# Documentation Structure Standard

## 1. Purpose

This standard defines how MarketForge documentation is organized,
extended, and maintained.

The objectives are:

- Maintain a consistent documentation hierarchy.
- Make information easy to discover.
- Separate conceptual explanations from operational instructions.
- Separate user-facing documentation from internal architecture.
- Prevent duplication of technical information.
- Preserve navigation and cross-references.
- Support future subsystems without restructuring existing documentation.
- Keep documentation synchronized across related components.

Documentation organization must reflect the reader's needs rather than
the internal directory structure of the implementation.

This standard applies to all public Zensical documentation.

---

## 2. Documentation Architecture

MarketForge documentation uses Zensical.

Authoritative locations:

- `docs/content/` — Markdown documentation sources.
- `docs/zensical.toml` — Navigation and site configuration.
- `docs/content/index.md` — Documentation homepage.
- `docs/README.md` — Documentation development instructions.

The existing documentation is organized into the following categories:

| Category | Purpose |
| --- | --- |
| Getting Started | Installation and first successful execution |
| Workflows | Task-oriented operational instructions |
| Concepts | Shared concepts, semantics, and system behavior |
| Reference | Exact interfaces, parameters, and contracts |
| Examples | Reproducible examples and configurations |
| Maintenance | Troubleshooting, recovery, and system maintenance |
| Research & Analysis | Dataset access, analysis, and research workflows |
| Development | Internal architecture and contributor documentation |

These categories have distinct responsibilities.

Avoid placing the same information in multiple categories.

---

## 3. Getting Started

Location:

`docs/content/getting-started/`

### Purpose

Help new users install MarketForge, configure the necessary environment,
and complete their first successful operation.

### Content

This section may include:

- Installation requirements.
- Supported platforms.
- Initial configuration.
- Dependencies.
- Quick Start instructions.
- First successful execution.
- Initial verification.
- Links to more advanced documentation.

### Requirements

Getting Started documentation must:

1. Prioritize a successful first experience.
2. Use minimal, verified configurations.
3. Explain prerequisites.
4. Provide executable commands.
5. Explain expected results.
6. Link to detailed references when necessary.

Avoid introducing advanced configuration options unless required.

Detailed internal architecture does not belong here.

---

## 4. Workflows

Location:

`docs/content/workflows/`

### Purpose

Explain how users accomplish specific operations using MarketForge.

Workflows describe procedures rather than exhaustive interface contracts.

### Existing Areas

The current documentation includes workflows for:

- Acquisition.
- Live.
- Storage.
- Catalogue.
- Markets and rankings.
- Normalization.
- Merge.
- Conversion.
- Historical pipelines.
- Dataset and run inspection.
- Interactive Forge workspace.

### Content

Workflow documentation should explain:

1. What the operation accomplishes.
2. Prerequisites.
3. Required configuration.
4. How to execute it.
5. Expected results.
6. How to inspect the results.
7. Common errors or limitations.
8. Related workflows and references.

### Requirements

Prefer practical, sequential explanations.

Use verified commands and configuration examples.

Avoid duplicating complete configuration schemas.

Instead, link to the corresponding Reference documentation.

For example:

A normalization workflow may explain how to prepare and execute
normalization.

The complete normalization configuration schema belongs in Reference.

### New Workflows

When implementing a new operational capability:

1. Identify the existing workflow category.
2. Extend an existing guide if the operation belongs there.
3. Create a dedicated page only when the operation represents
   a sufficiently independent subject.
4. Update the category index.
5. Update Zensical navigation.
6. Add links to relevant concepts and references.

Do not create a new top-level documentation category for every feature.

---

## 5. Concepts

Location:

`docs/content/concepts/`

### Purpose

Explain the concepts, semantics, and guarantees underlying MarketForge.

Conceptual documentation answers:

- What does this concept mean?
- Why does it exist?
- How does it behave?
- What guarantees does it provide?
- How does it relate to other concepts?

### Existing Subjects

The current documentation includes:

- Data model.
- Identity.
- Configuration.
- Time and coverage.
- Trades and depth.
- Ordering.
- Normalization.
- Merge.
- Conversion.
- Evidence.
- Execution.
- Glossary.

### Requirements

Conceptual documentation should:

- Describe stable conceptual models.
- Define terminology precisely.
- Explain important relationships.
- Describe assumptions and invariants.
- Distinguish different data and execution states.
- Avoid excessive implementation-specific details.

Conceptual explanations should remain useful across multiple workflows.

### Shared Definitions

A concept should have one authoritative definition.

Other documentation should link to that definition.

For example:

If event ordering semantics are shared by normalization, merge,
conversion, and dataset readers, define them in the appropriate
Concepts page.

Do not independently redefine the same ordering guarantees in
every workflow.

Specific exceptions may be documented in the relevant component
documentation.

---

## 6. Reference

Location:

`docs/content/reference/`

### Purpose

Provide exact technical information about supported interfaces,
configuration, data formats, and contracts.

Reference documentation must be precise enough to support
implementation, integration, and troubleshooting.

### Existing Areas

The current documentation includes:

- CLI reference.
- Configuration and recipes.
- Live configuration and protocols.
- Data formats.
- Prepared jobs and evidence.
- Registration.
- Acquisition sources.
- Runtime behavior.

The Python dataset API reference currently lives under
`docs/content/research/python-api.md`.

Preserve established locations unless a deliberate documentation
reorganization is required.

### Content

Reference documentation may include:

- Commands and arguments.
- Configuration fields.
- Types and defaults.
- Validation constraints.
- API signatures.
- Data structures and schemas.
- Protocol definitions.
- Supported versions.
- Compatibility requirements.
- Error conditions.
- Exact input and output contracts.

### Requirements

Reference documentation must:

1. Describe actual supported interfaces.
2. Use exact field and parameter names.
3. Explain accepted values and constraints.
4. Distinguish required and optional fields.
5. Document defaults where applicable.
6. Explain compatibility and version requirements.
7. Include relevant examples.
8. Avoid undocumented assumptions.

Do not infer supported configuration values from examples alone.

Verify definitions against the relevant implementation and tests.

### Relationship to Workflows

Workflow documentation explains how to perform an operation.

Reference documentation defines the exact technical interface.

Do not duplicate exhaustive reference tables inside workflow guides.

---

## 7. Examples

Location:

`docs/content/examples/`

### Purpose

Provide reproducible examples demonstrating supported MarketForge
functionality.

### Content

Examples may include:

- Configuration files.
- Pipeline recipes.
- Data-format examples.
- Synthetic inputs.
- Provider-specific workflows.
- Python examples.
- Integration walkthroughs.

### Requirements

Every maintained example must:

- Represent supported functionality.
- Use valid configuration structures.
- Match the current implementation.
- Identify necessary prerequisites.
- Avoid credentials and sensitive data.
- Explain expected outcomes when relevant.

Prefer maintaining reusable example files rather than duplicating
large configurations across multiple documentation pages.

### Example Synchronization

Some examples correspond to configuration files maintained elsewhere
in the repository.

When these configurations change:

1. Identify all corresponding documentation examples.
2. Update the necessary files.
3. Preserve required synchronization.
4. Run the existing documentation verification.

The current documentation checker validates synchronization of the
managed Bybit Quick Start recipe.

Do not bypass this validation.

---

## 8. Maintenance

Location:

`docs/content/maintenance/`

### Purpose

Document operational maintenance, diagnostics, recovery, and
troubleshooting procedures.

### Content

Maintenance documentation may include:

- Database maintenance.
- Publication management.
- Data integrity verification.
- Recovery procedures.
- Cleanup operations.
- Operational troubleshooting.
- Failure diagnosis.
- Safe handling of persistent data.

### Requirements

Procedures must explain:

1. The condition requiring intervention.
2. How to identify the problem.
3. What evidence should be inspected.
4. Which operations are safe.
5. Possible consequences.
6. How to verify recovery.

Clearly identify destructive or irreversible operations.

Avoid recommending direct modifications to persistent state when
supported management commands exist.

Maintenance documentation must reflect actual supported recovery
procedures.

---

## 9. Research & Analysis

Location:

`docs/content/research/`

### Purpose

Document how users access and analyze datasets produced by MarketForge.

### Existing Subjects

The current documentation includes:

- Research environment setup.
- Jupyter notebooks.
- Dataset discovery.
- Dataset inspection.
- Logical streams.
- Physical partitions.
- Query construction.
- Arrow and Polars integration.
- Python dataset API.

### Content

Research documentation may include:

- Dataset access.
- Data exploration.
- Python interfaces.
- Analysis examples.
- Research workflows.
- Data interpretation.
- Relevant limitations.

### Requirements

Research documentation must distinguish between:

- Existing supported APIs.
- Demonstration notebooks.
- Experimental research methods.
- Proposed analytical capabilities.

Do not present experimental research as implemented product functionality.

New research-related functionality should extend this section
when it concerns the use or analysis of MarketForge datasets.

Internal implementation architecture belongs in Development.

---

## 10. Development

Location:

`docs/content/development/`

### Purpose

Explain how MarketForge is implemented, maintained, tested, and extended.

This section is intended primarily for contributors and developers.

### Existing Subjects

The current documentation includes:

- Development environment setup.
- System architecture.
- Forge architecture.
- Historical Engine architecture.
- Live Engine architecture.
- Component extension.
- Orchestration.
- Testing.
- Debugging.
- Performance.
- Compatibility.
- Release procedures.

### Content

Development documentation may describe:

- Component responsibilities.
- Internal interfaces.
- Architectural boundaries.
- Execution models.
- Concurrency and lifecycle behavior.
- Data ownership.
- Resource management.
- Testing methodology.
- Extension points.
- Compatibility decisions.
- Important implementation constraints.

### Requirements

Development documentation must explain architecture in terms of
responsibilities, dependencies, and contracts.

Avoid creating documentation that simply repeats source code.

Prefer explaining:

- Why a component exists.
- What responsibilities it owns.
- Which interfaces it exposes.
- What invariants it maintains.
- How it interacts with other components.
- What limitations apply.

Include source-code references where they help readers locate the
implementation.

### Architectural Changes

When modifying architecture:

1. Identify affected components.
2. Locate their development documentation.
3. Update ownership and dependency descriptions.
4. Update diagrams when relationships change.
5. Review affected public contracts.
6. Update other documentation sections when necessary.

Architectural changes must not leave obsolete diagrams or
contradictory explanations.

---

## 11. New Components and Subsystems

MarketForge may introduce additional subsystems over time.

Examples include:

- Financial feature engineering.
- Streaming processing.
- Research pipelines.
- Model training.
- Model validation.
- Execution systems.
- Reusable components.

These examples do not imply that the capabilities are implemented.

### Organization Rules

When introducing a new subsystem:

1. Identify its intended audience.
2. Determine which existing documentation categories apply.
3. Create documentation within those categories.
4. Introduce subsection directories when the subject becomes substantial.
5. Maintain consistent naming and navigation.
6. Link the subsystem's guides, concepts, references, and architecture.

A subsystem may require documentation in several categories.

For example, a future feature-engineering subsystem might eventually
require:

- Workflows describing feature configuration and execution.
- Concepts explaining shared feature semantics.
- Reference pages defining configurations and output contracts.
- Development pages describing internal processing architecture.
- Research pages explaining analysis of generated features.

Do not automatically create all these pages.

Create documentation only for implemented and relevant functionality.

### Avoid Parallel Documentation Hierarchies

Do not create an independent documentation system for every subsystem
when the existing Zensical hierarchy can accommodate it.

Prefer consistent categories across MarketForge.

---

## 12. Public Documentation vs. Internal Agent Documents

MarketForge maintains additional documents under:

`.agents/`

These documents may include:

- Development instructions.
- Research notes.
- Architecture proposals.
- Feature specifications.
- Experimental ideas.
- Implementation plans.
- Archived designs.

They serve a different purpose from public Zensical documentation.

### Public Documentation

Location:

`docs/content/`

Must describe implemented functionality and supported behavior.

### Agent Documentation

Location:

`.agents/`

May contain instructions, specifications, proposals, and research
material used during development.

### Separation Requirements

- Do not automatically publish internal agent notes.
- Do not treat proposals as implemented functionality.
- Do not copy entire internal specifications into public documentation.
- Extract verified information relevant to public users or contributors.
- Preserve authoritative internal specifications where appropriate.

When a proposed design becomes implemented functionality, update
the corresponding public documentation.

---

## 13. Navigation

The Zensical navigation is defined in:

`docs/zensical.toml`

### Requirements

When creating new documentation pages:

1. Determine the appropriate category.
2. Review neighboring navigation entries.
3. Add the page to the relevant navigation group.
4. Preserve established naming conventions.
5. Place related pages together.
6. Verify navigation after building the site.

Do not create public documentation that is difficult to discover.

### Navigation Hierarchy

Prefer:

- Clear category names.
- Descriptive page titles.
- Logical ordering.
- Limited nesting.
- Consistent terminology.

Avoid introducing unnecessary navigation levels.

### Index Pages

Use index pages to introduce substantial documentation sections.

An index page should:

- Explain the purpose of the section.
- Identify important topics.
- Provide links to relevant pages.
- Help readers select the appropriate documentation.

Do not duplicate the content of every linked page.

---

## 14. Links and Cross-References

Documentation sections must remain connected.

### Internal Links

Use relative Markdown links between public documentation pages.

Prefer descriptive link text.

Example:

```markdown
See [Merge](../concepts/merge.md) for the ordering and
publication semantics.
```

### Cross-Section References

Related documentation should reference each other when useful.

Examples:

- Workflow guides link to configuration references.
- Configuration references link to relevant concepts.
- Concepts link to applicable workflows.
- Development documentation links to public contracts.
- Examples link to the operations they demonstrate.

Avoid unnecessary circular explanations.

A link may be bidirectional when both directions genuinely help readers.

### Link Maintenance

When renaming or moving pages:

1. Identify incoming references.
2. Update affected links.
3. Preserve existing URLs where practical.
4. Configure redirects when necessary.
5. Validate generated links and anchors.

Zensical redirects are configured in `docs/zensical.toml`.

Do not remove existing redirects without verifying that they are obsolete.

---

## 15. Avoiding Documentation Duplication

Documentation should have a single authoritative location for
each shared concept or contract.

### Rules

- Define common behavior once.
- Reference existing definitions.
- Keep workflow-specific instructions in workflows.
- Keep exact technical definitions in references.
- Keep shared semantics in concepts.
- Keep implementation architecture in development documentation.

### Acceptable Repetition

Brief repetition is acceptable when it improves usability.

For example, a workflow may repeat a critical limitation that is
fully described in a reference page.

However, large duplicated explanations should be avoided.

### Updating Existing Information

Before creating a new page:

1. Search for related documentation.
2. Identify existing authoritative explanations.
3. Determine whether the new information belongs there.
4. Create a separate page only when justified.

Do not accumulate multiple partially overlapping pages describing
the same functionality.

---

## 16. Documentation Impact Assessment

Every implementation task requires reviewing its documentation impact.

Use the following mapping as a starting point.

| Change | Documentation to Review |
| --- | --- |
| New CLI command | CLI Reference, relevant Workflow |
| CLI argument change | CLI Reference, affected examples |
| TUI functionality | Forge Workspace, CLI Reference, Development |
| Configuration change | Configuration Reference, affected Workflows |
| New data format | Data Formats Reference, Concepts |
| Schema modification | Data Formats Reference, compatibility documentation |
| Historical processing change | Historical Workflows, Concepts, Development |
| Live subsystem change | Live Workflow, Live Reference, Live Development |
| Dataset API change | Research, Python API Reference |
| Architecture modification | Development, affected Concepts and References |
| New operational feature | Workflow, Reference, related Concepts |
| Recovery behavior change | Maintenance, affected Workflow |
| Release compatibility change | Release documentation, changelog, affected References |
| Internal refactoring | Development when documented responsibilities change |
| Test-only modification | Documentation review; update only if required |

This table identifies possible impacts.

It does not require modifying every listed section.

Agents must use judgment based on the actual implementation change.

---

## 17. Creating New Documentation

Before creating a new documentation file:

1. Identify the reader and purpose.
2. Search existing documentation.
3. Select the appropriate category.
4. Determine whether an existing page should be extended.
5. Review adjacent pages for styling and terminology.
6. Create the page only if necessary.
7. Add navigation and links.
8. Validate the documentation build.

### Naming

Use descriptive, lowercase file names.

Prefer hyphen-separated names consistent with existing documentation.

Examples:

- `runtime-configuration.md`
- `streaming-protocol.md`
- `profile-troubleshooting.md`

Avoid ambiguous names such as:

- `new-feature.md`
- `misc.md`
- `notes2.md`
- `final-documentation.md`

Do not rename existing files merely to enforce naming consistency.

### Page Size

Do not impose arbitrary page-length limits.

A page should be long enough to explain its subject accurately
and short enough to remain navigable.

Split pages when they contain substantial independent subjects.

Keep closely related contracts together when separating them would
make the documentation harder to use.

---

## 18. Documentation Maintenance

Documentation must evolve alongside the implementation.

When modifying an existing feature:

1. Locate its authoritative documentation.
2. Identify affected sections.
3. Update obsolete descriptions.
4. Verify configuration and examples.
5. Review related documentation.
6. Update navigation when necessary.
7. Validate links and references.

Do not simply append new information to the end of a page when
existing explanations must be replaced.

### Removing Functionality

When functionality is removed:

- Remove obsolete usage instructions.
- Update relevant references.
- Document migration requirements when applicable.
- Update examples.
- Preserve historical context only where useful.
- Update navigation and redirects as necessary.

### Renaming Functionality

When renaming commands, configuration keys, or interfaces:

- Update authoritative references.
- Update affected examples.
- Update related workflow instructions.
- Explain compatibility behavior when relevant.
- Preserve links where possible.

---

## 19. Validation

Documentation organization must be validated after modifications.

Follow:

`.agents/standards/documentation-publishing.md`

At minimum, verify:

- New pages are discoverable.
- Navigation remains valid.
- Internal links resolve.
- Heading anchors resolve.
- Redirects are preserved where necessary.
- Related documentation remains consistent.
- No unnecessary duplicate pages were introduced.

Do not claim successful validation without running the
required checks.

---

## 20. Completion Requirements

Before completing documentation work:

### Organization

- [ ] Content is placed in the appropriate category.
- [ ] Existing documentation was reused where appropriate.
- [ ] New pages have a clear purpose.
- [ ] Shared information is not unnecessarily duplicated.

### Navigation

- [ ] New pages are discoverable.
- [ ] Zensical navigation is updated where needed.
- [ ] Relevant index pages are updated.
- [ ] Links and redirects remain valid.

### Consistency

- [ ] Related documentation reflects current behavior.
- [ ] Terminology is consistent.
- [ ] Obsolete descriptions have been removed.
- [ ] Public documentation does not present proposals as implemented behavior.

### Verification

- [ ] The Zensical build passes.
- [ ] Documentation links are validated.
- [ ] Affected navigation and rendered pages are reviewed where necessary.

Documentation organization is part of implementation quality.

Agents must preserve the existing documentation architecture unless
a deliberate restructuring is explicitly required.
