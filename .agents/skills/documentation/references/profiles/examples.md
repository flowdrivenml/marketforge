# Examples — Documentation Profile

## Purpose

Demonstrate MarketForge functionality through concrete, reproducible
scenarios with explicit inputs, configuration, execution, and results.

Examples complement workflows, concepts, and references by showing how
their documented behavior applies to a particular case.

## Default Authoring Parameters

~~~yaml
document_kind: workflow
audience: technical

density: compact
mathematical_depth: standard
implementation_detail: moderate

prose_style: procedural
section_policy: adaptive

visual_density: low
collapsible_depth: low

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Infer operation mode, document kind, and status from the requested
example. Use `empirical-study` for completed experimental investigations.

## Example Categories

| Category | Purpose |
|---|---|
| Minimal example | Demonstrate one interface or capability |
| End-to-end example | Demonstrate a complete processing workflow |
| Configuration example | Illustrate a supported recipe or configuration |
| Data integration | Demonstrate processing of a particular data source |
| Component example | Demonstrate component development, composition, or execution |
| Research example | Demonstrate analytical or mathematical functionality |
| Failure example | Illustrate invalid inputs, rejection, or recovery behavior |

## Recommended Structure

1. Scenario and objective.
2. Required inputs and prerequisites.
3. Configuration.
4. Execution.
5. Expected or observed results.
6. Interpretation and verification.
7. Related documentation.

Adapt the structure to the complexity of the example.

A minimal API example may require only a short explanation, executable
code, and its expected result.

## Composition

- Establish a concrete scenario rather than explaining functionality abstractly.
- Prefer the smallest complete example that demonstrates the intended behavior.
- Keep input definitions, configuration, execution, and results consistent.
- Explain significant decisions and transformations alongside the example.
- Use realistic values without introducing irrelevant complexity.
- Identify prerequisites and environment-specific assumptions.
- Explain how readers can reproduce and inspect the result.
- Reference general workflows and technical contracts instead of duplicating them.

An example should remain understandable without requiring the reader to
reconstruct missing execution steps.

## Data & Provenance

For market-data and research examples, identify applicable:

- Provider and execution venue.
- Instrument, market category, and content type.
- Dataset or fixture identity.
- Requested interval and observed coverage.
- Timestamp semantics and quantity units.
- Relevant schema and configuration versions.
- Source limitations and required transformations.

Distinguish synthetic, historical, captured, and externally supplied data.

Use synthetic data when it demonstrates the behavior without requiring
large datasets or external services.

Do not present synthetic observations as actual market activity.

## Code & Configuration

- Use supported public interfaces and valid configuration structures.
- Include required imports, dependencies, and initialization.
- State the working directory when relevant.
- Use meaningful identifiers consistent with the scenario.
- Keep configuration files synchronized with their documented examples.
- Link reusable example files rather than duplicating large configurations.
- Avoid private implementation details unless demonstrating development functionality.
- Never include real credentials, sensitive paths, or private runtime configuration.

Distinguish executable examples from pseudocode and illustrative fragments.

## Results & Interpretation

Distinguish three result categories:

| Category | Meaning |
|---|---|
| Expected | Outcome established by the documented contract |
| Illustrative | Hypothetical output demonstrating structure or interpretation |
| Observed | Result obtained through actual execution |

For observed results, retain sufficient context to identify the relevant
inputs, configuration, environment, and implementation revision.

Document meaningful output values, identifiers, artifacts, and validation
results without reproducing unnecessary terminal output.

Do not invent execution results, observation counts, performance
measurements, statistical significance, or financial conclusions.

## Presentation

| Element | Usage |
|---|---|
| Prose | Scenario, decisions, interpretation |
| Numbered steps | Sequential execution |
| Code blocks | Executable commands, code, configuration, output |
| Tables | Input summaries, expected values, result comparisons |
| Equations | Relevant mathematical transformations |
| Diagrams | Complex example relationships when necessary |
| Admonitions | Important prerequisites, restrictions, and safety conditions |

Keep the primary example and required assumptions visible.

Use collapsible sections for optional extensions or substantial
supplementary output.

## Verification

Select verification appropriate to the example.

Relevant checks include:

- Command and configuration validity.
- API compatibility.
- Fixture and input availability.
- Expected output structure and values.
- Mathematical consistency.
- Reproducibility.
- Correct interpretation of results.
- Failure and recovery behavior.

Prefer deterministic, isolated examples that can be verified without
production databases, live exchange connections, or unnecessary resources.

Report unexecuted examples and unavailable dependencies explicitly.

## Organization

Store reusable example assets in established documentation or repository
example directories.

Group related files by scenario and preserve their relationships.

Avoid creating a separate example page for every trivial variation.
Use existing pages for closely related examples where appropriate.

Do not rewrite existing examples merely to satisfy this profile.

## Anti-Patterns

Avoid:

- Incomplete code fragments presented as runnable examples.
- Unspecified inputs or hidden prerequisites.
- Invented successful execution output.
- Examples that silently modify production state.
- Unnecessary dependence on external services.
- Large configurations duplicated across several pages.
- Excessive terminal output without interpretation.
- Treating one successful example as proof of general correctness.
- Treating illustrative financial behavior as empirical evidence.

## Core Principle

An example should demonstrate a concrete capability through a coherent,
reproducible scenario whose inputs, execution, results, and interpretation
are explicitly established.
