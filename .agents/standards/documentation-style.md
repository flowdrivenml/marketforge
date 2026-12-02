# Documentation Style Standard

## 1. Purpose

This standard defines the writing, formatting, and presentation conventions
for MarketForge documentation.

The objective is to maintain documentation that is:

- Technically accurate.
- Clear and concise.
- Consistent across project components.
- Easy to navigate and understand.
- Useful to both users and developers.
- Maintainable as the project grows.

Documentation must explain implemented functionality without introducing
unnecessary complexity, repetition, or ambiguity.

This standard applies to public documentation maintained through Zensical.

Specialized research and mathematical feature specifications may have
additional requirements defined by their respective standards.

---

## 2. Language and Writing Style

All public documentation must be written in English.

### 2.1 Technical Writing

Use precise, direct, and professional technical language.

Requirements:

- Prefer short, informative sentences.
- Use established technical terminology.
- Explain behavior rather than merely naming functionality.
- Distinguish requirements from recommendations.
- State assumptions and limitations explicitly.
- Avoid unnecessary introductory explanations.
- Avoid promotional language.
- Avoid unsupported performance or reliability claims.
- Avoid speculative descriptions of unimplemented functionality.

Documentation should be understandable to a technically competent reader
without requiring knowledge of MarketForge's internal implementation.

### 2.2 Prefer Concrete Explanations

Prefer:

> Normalization converts source records into canonical trade and
> order-book observations.

Avoid:

> The normalization subsystem provides an advanced, extensible
> framework for sophisticated market-data transformation operations.

Describe what the functionality actually does.

### 2.3 Explain Observable Behavior

When documenting an operation, explain:

1. What the operation does.
2. What inputs it requires.
3. What behavior it performs.
4. What outputs it produces.
5. What can cause it to fail.
6. What guarantees and limitations apply.

Include only the items relevant to the documented operation.

Avoid exposing internal implementation details unless they are necessary
to understand its behavior.

### 2.4 Terminology

Use terminology consistently throughout the documentation.

Examples of established project concepts include:

- Forge
- Engine
- Live
- Historical
- Acquisition
- Normalization
- Merge
- Conversion
- Catalogue
- Publication
- Registry
- Provenance
- Prepared jobs
- Canonical observations

Preserve distinctions between related concepts.

For example, a source archive, normalized file, and merged publication
are different objects and must not be described interchangeably.

When introducing a new technical term:

1. Define it clearly.
2. Use the same name throughout related documentation.
3. Prefer referencing an existing definition.
4. Update the glossary when the term becomes part of the shared vocabulary.

Do not introduce multiple names for the same concept without a reason.

---

## 3. Document Structure

### 3.1 General Structure

Each document should have:

1. A descriptive title.
2. A short introductory explanation.
3. Sections organized around the document's purpose.
4. Examples or references where relevant.
5. Limitations or related documentation where necessary.

Use the existing page structure when modifying documentation.

Do not force unrelated pages into an identical template.

### 3.2 Headings

Use standard Markdown headings.

```markdown
# Document Title

Short introduction explaining the documented functionality.

## Configuration

Configuration requirements and available options.

## Usage

Instructions and examples.

## Limitations

Important constraints and unsupported behavior.
```

Rules:

- Exactly one level-one heading per document.
- Use level-two headings for primary sections.
- Use level-three headings for subsections.
- Avoid unnecessarily deep heading hierarchies.
- Keep headings descriptive and concise.
- Preserve established headings when practical to avoid breaking links.
- Avoid repeated headings that create ambiguous navigation.

Headings should describe the actual content.

Prefer:

```markdown
## Configure reference selection
```

Avoid:

```markdown
## Additional Information
```

### 3.3 Section Length

Keep sections focused on a single subject.

When a section becomes difficult to navigate:

- Introduce meaningful subsections.
- Move substantial independent topics into dedicated pages.
- Reference shared concepts instead of repeating them.
- Use tables when they improve readability.

Do not split short, closely related explanations into unnecessary pages.

### 3.4 Introductions

Begin documents with a short explanation of their purpose.

The introduction should establish:

- What the subject is.
- What the reader can accomplish or understand.
- Important context or prerequisites when necessary.

Avoid repeating the title or introducing generic background information
that is already documented elsewhere.

---

## 4. Markdown Formatting

### 4.1 General Rules

Use standard Markdown supported by the configured Zensical renderer.

Requirements:

- Separate headings and paragraphs with blank lines.
- Use fenced code blocks with language identifiers.
- Use standard Markdown links.
- Use tables for structured reference information.
- Use lists when they improve readability.
- Avoid unnecessary HTML.
- Avoid syntax requiring unconfigured Markdown extensions.

Do not introduce new Markdown extensions without verifying compatibility
with the project's Zensical configuration.

### 4.2 Emphasis

Use emphasis sparingly.

Use bold text for:

- Important terminology.
- Critical distinctions.
- Important warnings.
- Interface elements when useful.

Use inline code for:

- Commands.
- Flags.
- Configuration keys.
- Field names.
- Types.
- Functions.
- Identifiers.
- File paths.
- Environment variables.

Example:

```markdown
The `--testing` flag selects the testing registry.

The `reference_stream_ids` field accepts an optional list
of explicitly selected reference streams.
```

Do not use bold formatting as a substitute for meaningful headings.

### 4.3 Lists

Use numbered lists for sequential procedures.

Use unordered lists for collections where order does not matter.

Avoid deeply nested lists.

Each item should describe one clear action or concept.

For long procedures, introduce descriptive subsections rather than
creating excessively large nested lists.

### 4.4 Tables

Use tables for:

- Configuration parameters.
- Input and output fields.
- Supported options.
- Data types.
- Compatibility matrices.
- Component responsibilities.
- Important comparisons.

Example:

```markdown
| Field | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `version` | Integer | Yes | — | Configuration schema version. |
| `target_quote` | String | Yes | — | Requested valuation currency. |
| `max_hops` | Integer | No | Implementation-defined | Maximum conversion route length. |
```

Rules:

- Use concise column names.
- Keep descriptions precise.
- Use inline code for identifiers and types where appropriate.
- Use consistent terminology.
- Distinguish required fields from optional fields.
- Verify defaults against the implementation.
- Do not invent defaults or constraints.
- Split very large tables when they represent independent subjects.

Do not use tables for ordinary paragraphs when prose is clearer.

---

## 5. Code Examples

Code examples must describe actual supported behavior.

### 5.1 General Requirements

Every code example must:

- Use the appropriate syntax highlighting language.
- Reflect the current implementation.
- Use valid commands, parameters, and configuration fields.
- Avoid unnecessary complexity.
- Be reproducible under its stated prerequisites.
- Identify important assumptions.
- Avoid exposing credentials or sensitive information.

Never invent APIs, CLI commands, or configuration fields.

### 5.2 Code Fences

Use language-specific Markdown fences.

Common languages:

- `bash`
- `sh`
- `python`
- `rust`
- `toml`
- `json`
- `mermaid`

Example:

```bash
mf pipeline validate bybit_quickstart
mf pipeline run bybit_quickstart
```

Use established conventions from neighboring documentation.

### 5.3 Terminal Commands

Commands must be copyable.

Requirements:

- State the working directory when it is not obvious.
- Include required arguments.
- Preserve correct argument ordering.
- Use valid configuration paths.
- Distinguish optional arguments from required arguments.
- Avoid combining unrelated operations into a single example.

Do not include machine-specific shell helpers unless they are actual
project dependencies.

Do not include terminal prompts such as `$` unless their presence
serves a specific explanatory purpose.

For potentially destructive commands:

- Explain the consequences.
- Identify the affected data or resources.
- Include appropriate safeguards.
- Avoid presenting destructive operations as routine examples.

### 5.4 Configuration Examples

Use minimal valid configuration examples before introducing complex ones.

Example:

```toml
version = 2

[interval]
start = 2026-10-27T00:00:00Z
end = 2026-10-28T00:00:00Z
```

Requirements:

- Use real supported keys.
- Preserve the exact expected configuration structure.
- Document required values.
- Explain important defaults.
- Identify version requirements.
- Explain important interactions between options.

When a complete configuration example already exists in the repository,
prefer referencing the maintained example rather than duplicating it.

### 5.5 Python and Rust Examples

Examples must follow established project conventions.

Requirements:

- Use existing public interfaces.
- Include necessary imports.
- Avoid undocumented private APIs in user-facing examples.
- Handle errors when relevant to the example.
- Keep examples focused on the documented functionality.
- Identify environment prerequisites.
- Verify examples against the current implementation.

Developer documentation may include internal interfaces when those
interfaces are the subject of the document.

### 5.6 Example Output

When including sample output:

- Distinguish illustrative output from verified output.
- Preserve important field names and types.
- Avoid fabricated success results.
- Avoid including credentials, personal paths, or sensitive identifiers.
- Explain nondeterministic values where relevant.

Do not present hypothetical results as actual test observations.

---

## 6. Technical Explanations

### 6.1 Architecture

Architecture documentation should explain:

- Component responsibilities.
- Ownership boundaries.
- Dependencies.
- Data flow.
- Important invariants.
- Relevant lifecycle behavior.
- Failure and recovery boundaries.

Prefer explaining component relationships over enumerating implementation
details without context.

When necessary, link to authoritative source code.

### 6.2 Data Contracts

Data-contract documentation must be precise.

Where applicable, include:

- Field names and types.
- Units.
- Timestamp semantics.
- Ordering guarantees.
- Required and optional fields.
- Nullability.
- Schema versions.
- Validation rules.
- Compatibility requirements.
- Important limitations.

Do not simplify contract descriptions in ways that change their meaning.

Distinguish between:

- Accepted input.
- Validated input.
- Processed input.
- Committed output.
- Registered output.

These stages may provide different guarantees.

### 6.3 Configuration

Configuration documentation must explain:

- Where configuration is defined.
- How it is loaded.
- Which parameters are available.
- Supported values and types.
- Defaults and precedence.
- Validation constraints.
- Relevant interactions between parameters.

Always verify these properties against the implementation.

Do not describe inferred configuration behavior as guaranteed behavior.

### 6.4 Performance

Performance documentation must distinguish:

- Algorithmic complexity.
- Measured performance.
- Configured resource limits.
- Environmental constraints.
- Unverified expectations.

Benchmark claims should include sufficient context to understand
the measurement.

Do not promise latency, throughput, or resource efficiency without
supporting evidence.

---

## 7. Diagrams

MarketForge uses Mermaid diagrams in its Zensical documentation.

### 7.1 When to Use Diagrams

Use diagrams when they materially improve understanding of:

- System architecture.
- Component relationships.
- Processing pipelines.
- State transitions.
- Data flow.
- Lifecycle behavior.
- Complex dependencies.

Do not create diagrams for simple explanations that are clearer in prose.

### 7.2 Mermaid

Use the Mermaid support already configured in `docs/zensical.toml`.

Example:

```mermaid
flowchart LR
    A["Acquisition"] --> B["Normalization"]
    B --> C["Merge"]
    C --> D["Conversion"]
```

Requirements:

- Use clear node names.
- Keep the diagram focused.
- Preserve correct dependency direction.
- Avoid unnecessary crossings.
- Group related components when helpful.
- Describe only implemented relationships unless explicitly labeled otherwise.
- Ensure diagrams remain understandable without relying solely on color.

### 7.3 Diagram Validation

When adding or modifying diagrams:

1. Validate the Zensical build.
2. Inspect the rendered diagram.
3. Verify labels and connections.
4. Check readability.
5. Check layout on narrow screens when applicable.

Do not assume Mermaid syntax is correct merely because the Markdown
source appears valid.

---

## 8. Mathematics and Scientific Notation

Mathematical notation must be precise and unambiguous.

This section applies when mathematics is needed in public documentation.

Specialized research specifications follow their own documentation
standards.

### 8.1 Symbols

Every important mathematical symbol must be defined.

Specify:

- Meaning.
- Units.
- Valid range.
- Relevant assumptions.

Avoid introducing unexplained notation.

### 8.2 Equations

Use consistent mathematical notation throughout related documentation.

Requirements:

- Use established symbols.
- Define constants and parameters.
- State units when relevant.
- Specify initialization conditions for recursive calculations.
- Explain numerical guards when necessary.
- Avoid implicit transformations.

The public Zensical configuration must explicitly support the selected
mathematical syntax before mathematical expressions are introduced.

Do not assume that LaTeX delimiters supported by another Markdown
renderer will work automatically in Zensical.

### 8.3 Specialized Feature Specifications

Internal Spectra feature specifications are governed by:

`.agents/prompts/feature_documentation_style.md`

That standard defines:

- Required section ordering.
- Mathematical specification requirements.
- Symbol definitions.
- State and output definitions.
- Hyperparameter documentation.
- Layer responsibilities.
- Mathematical formatting.

Do not automatically apply its numbered section structure to ordinary
public documentation.

When publishing a feature guide, adapt the explanation to the public
documentation structure while preserving the authoritative mathematics.

---

## 9. Links and References

### 9.1 Internal Documentation Links

Prefer relative Markdown links between documentation pages.

Example:

```markdown
See [Normalization](../concepts/normalization.md) for the
canonical interpretation of source observations.
```

Requirements:

- Use descriptive link text.
- Link to the authoritative page.
- Avoid unnecessary duplicate explanations.
- Preserve links when moving or renaming pages.
- Verify heading anchors.

Avoid vague link text such as:

```markdown
Click here.
```

### 9.2 Source Code References

When linking to implementation details, use the relevant repository path.

Prefer stable architectural references over links to incidental
implementation details.

Use source-code links when they help the reader verify or understand
a specific contract.

Do not replace necessary documentation with an unexplained source link.

### 9.3 External References

Use external references for:

- Exchange specifications.
- Protocol documentation.
- External API contracts.
- Scientific papers.
- Relevant standards.
- Authoritative technical references.

Requirements:

- Prefer primary sources.
- Clearly distinguish external requirements from project behavior.
- Avoid relying on outdated specifications.
- Identify version-specific assumptions where relevant.
- Do not present an external specification as proof that MarketForge
  implements the described functionality.

### 9.4 Footnotes

Zensical supports footnotes through the existing Markdown configuration.

Use footnotes for supplementary details that would otherwise interrupt
the explanation.

Do not use footnotes to hide important constraints or requirements.

---

## 10. Warnings and Limitations

Important limitations must be easy to discover.

Document relevant:

- Unsupported behavior.
- Compatibility restrictions.
- Platform requirements.
- Data-quality assumptions.
- Numerical limitations.
- Resource constraints.
- Failure conditions.
- Operational risks.

Warnings should explain both the condition and its consequence.

Prefer:

> Conversion requires an eligible reference stream. If no valid route
> exists, preparation fails before processing begins.

Avoid:

> Conversion may fail under certain circumstances.

Use specialized visual admonitions only when supported by the configured
Markdown renderer.

Do not introduce unsupported admonition syntax without testing it.

---

## 11. Documentation Consistency

### 11.1 Single Source of Truth

Each important concept or contract should have one authoritative
documentation location.

Examples:

- Shared data semantics belong in Concepts.
- Exact configuration fields belong in Reference.
- Procedures belong in Workflows.
- Internal architecture belongs in Development.

Other pages should reference those explanations instead of duplicating
them unnecessarily.

### 11.2 Cross-Component Consistency

When behavior changes, check whether it affects:

- User guides.
- Configuration references.
- CLI references.
- Data-format references.
- Architecture documentation.
- Examples.
- Troubleshooting documentation.

Update affected explanations together.

### 11.3 Existing Documentation

When modifying existing pages:

1. Read the complete relevant section.
2. Preserve established terminology.
3. Preserve the document's structure when practical.
4. Remove obsolete explanations.
5. Update affected examples.
6. Verify related references.

Do not append contradictory explanations while leaving obsolete
documentation unchanged.

---

## 12. Prohibited Practices

Do not:

- Document unimplemented functionality as available.
- Invent commands, APIs, configuration keys, or defaults.
- Describe inferred behavior as a verified guarantee.
- Duplicate large documentation sections unnecessarily.
- Introduce inconsistent terminology.
- Create unnecessary pages for small changes.
- Use excessive promotional language.
- Include credentials or sensitive data.
- Publish unverified performance claims.
- Introduce unsupported Markdown syntax.
- Leave obsolete examples alongside updated behavior.
- Replace technical explanations with vague summaries.
- Modify generated website output as the documentation source.

---

## 13. Documentation Quality Review

Before completing documentation work, verify:

### Accuracy

- [ ] Descriptions reflect implemented behavior.
- [ ] Commands and examples are valid.
- [ ] Configuration fields and defaults are correct.
- [ ] Relevant limitations are documented.
- [ ] Technical terminology is consistent.

### Structure

- [ ] The page has a clear purpose.
- [ ] Headings are meaningful.
- [ ] Information is organized logically.
- [ ] Unnecessary repetition has been removed.
- [ ] Shared concepts reference authoritative pages.

### Formatting

- [ ] Markdown is valid.
- [ ] Code blocks have appropriate language identifiers.
- [ ] Tables are readable.
- [ ] Links and anchors are valid.
- [ ] Diagrams render correctly where applicable.

### Maintainability

- [ ] Existing documentation was updated where appropriate.
- [ ] Related documentation remains consistent.
- [ ] No redundant documentation was introduced.
- [ ] Examples can be maintained as the implementation evolves.

Follow `.agents/standards/documentation-publishing.md` for mandatory
build validation and publication requirements.
