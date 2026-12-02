## Purpose

Every hardcoded feature and bar has one Markdown document describing:

- What it measures or does.
- Which parameters it accepts.
- Where the method comes from.
- The exact mathematics.
- Any important behavior specific to that method.
- How to interpret the result.
- How to configure it.

Documentation should be **short, mathematical, and practical**.

A typical document should fit within roughly **3–5 A4 pages**.

The mathematical specification may be longer when the method genuinely requires it.

---

## General Rule: Do Not Repeat Information

If information is true for many features or bars, it does **not** belong in every individual document.

Examples of shared information that should be documented once elsewhere:

- Input and output locations are provided outside the feature configuration.
- Input files are already preprocessed.
- CSV and JSON are accepted input formats.
- Output is Parquet.
- General file ordering rules.
- General missing-data policy.
- General configuration parsing behavior.
- General parameter sweep behavior.
- General naming rules.
- General output-file behavior.

Individual feature and bar documents should contain only behavior that is **specific to that method**.

For example, do not repeat:

```text
Input must already be preprocessed.
```

in twenty bar documents.

Instead, document that once in the common system documentation.

---

## Writing Style

Use simple technical language.

Write as if explaining the method to a student who already understands:

- Programming.
- Basic statistics.
- Mathematical notation.
- Time series.
- Market data.

Do not explain obvious implementation details.

Avoid unnecessary software terminology such as:

```text
registry
loader
hydration
runtime object
Rust struct
execution engine
```

unless the implementation detail is necessary to understand the mathematical behavior.

Prefer:

```text
The parameter must be positive.
```

over:

```text
The configuration loader validates that the parameter can be
deserialized into the corresponding strongly typed runtime structure.
```

---

## Markdown and Mathematics

Documentation must render correctly in:

- GitHub.
- Obsidian.
- Jupyter Markdown cells.

### Inline Mathematics

Use:

```markdown
The half-life $h>0$ controls adaptation speed.
```

### Display Mathematics

Use:

```markdown
$$
\alpha
=
1-2^{-1/h}.
$$
```

### Multiline Mathematics

Use:

```markdown
$$
\begin{aligned}
m_t &= (1-\alpha)m_{t-1}+\alpha x_t, \\
q_t &= (1-\alpha)q_{t-1}+\alpha x_t^2.
\end{aligned}
$$
```

Do not use:

```markdown
[ x_t = ... ]
```

or:

```markdown
( x_t = ... )
```

as mathematical delimiters.

Do not depend on Obsidian-specific plugins or syntax.

---

## Heading Links

Every document should contain a small table of contents.

Use normal Markdown heading links because they work in both GitHub and Obsidian.

Example:

```markdown
## Contents

- [1. Purpose](#1-purpose)
- [2. Parameters](#2-parameters)
- [3. Research Basis and Design Decision](#3-research-basis-and-design-decision)
- [4. Mathematical Specification](#4-mathematical-specification)
- [5. Input](#5-input)
- [6. Initialization and Warmup](#6-initialization-and-warmup)
- [7. Interpretation and Limitations](#7-interpretation-and-limitations)
- [8. Configuration](#8-configuration)
- [9. References](#9-references)
```

Subsections may also be included when the mathematical section is large.

Example:

```markdown
- [4. Mathematical Specification](#4-mathematical-specification)
  - [4.1 Tick Rule](#41-tick-rule)
  - [4.2 Expected Tick Direction](#42-expected-tick-direction)
  - [4.3 Stopping Rule](#43-stopping-rule)
```

Keep heading names simple and unique.

Do not add manual HTML anchors unless normal Markdown anchors are insufficient.

---

# Feature Documentation

Each hardcoded feature gets one document.

Example:

```text
trade_entropy
    ↓
docs/features/trade_entropy.md
```

The feature name, configuration name, and filename should match whenever practical.

---

## Feature Document Structure

```text
# feature_name

Contents

1. Purpose
2. Parameters
3. Research Basis and Design Decision
4. Mathematical Specification
5. Input
6. Initialization and Runtime Behavior
7. Interpretation and Limitations
8. Configuration
9. References
```

Additional sections should be added only when the feature genuinely needs them.

---

## Feature Template

### `# feature_name`

Start with one short sentence describing the feature.

Example:

```markdown
# trade_entropy

Measures the uncertainty of recent trade direction using an exponentially
weighted probability distribution.
```

Do not add metadata such as:

```text
Path:
Type:
Layer:
Status:
```

unless it provides information that cannot be inferred from the document itself.

---

## Contents

Include jumpable links to the major sections.

Example:

```markdown
## Contents

- [1. Purpose](#1-purpose)
- [2. Parameters](#2-parameters)
- [3. Research Basis and Design Decision](#3-research-basis-and-design-decision)
- [4. Mathematical Specification](#4-mathematical-specification)
- [5. Input](#5-input)
- [6. Initialization and Runtime Behavior](#6-initialization-and-runtime-behavior)
- [7. Interpretation and Limitations](#7-interpretation-and-limitations)
- [8. Configuration](#8-configuration)
- [9. References](#9-references)
```

---

## 1. Purpose

Keep this section short.

Explain:

- What the feature measures.
- What market behavior it represents.
- Why it may be useful.

Usually a few paragraphs are enough.

Do not repeat formulas that appear later.

Do not make unsupported trading claims.

---

## 2. Parameters

Parameters appear near the beginning because this is often the section a user will return to later.

Use a small practical table:

```markdown
| Parameter | Meaning | Why it matters |
|---|---|---|
| `h` | EWMA half-life | Controls how quickly the feature adapts |
| `w` | Word length | Controls the length of patterns being measured |
| `log_base` | Entropy logarithm base | Determines whether entropy is measured in bits or nats |
```

Immediately below the table, document important constraints:

$$
h>0
$$

$$
w\ge1.
$$

Only list parameters the user can actually configure.

Do not list internally derived quantities as parameters.

For example, if:

$$
\alpha
=
1-2^{-1/h},
$$

then `alpha` should not appear in the parameter table when it is derived from `h`.

Briefly explain unusual parameter interactions when necessary.

---

## 3. Research Basis and Design Decision

This section should remain concise but scientifically clear.

### 3.1 Source Method

Explain:

- Where the method comes from.
- The key idea from the source.
- The central source equation when appropriate.

Do not summarize an entire paper or book chapter.

---

### 3.2 Why This Feature Is Included

Explain briefly why the method was selected.

Focus on the actual reason it belongs in the system.

Examples:

- Measures directional persistence.
- Measures uncertainty.
- Measures clustering.
- Measures price response.
- Provides an adaptive sampling clock.

A short example may be used if it explains the idea better than prose.

---

### 3.3 Project-Specific Decisions

Include this subsection only when the implemented feature differs materially from the source method or when an important ambiguity must be resolved.

Prefer formulas plus short comments.

Example:

$$
\tau
=
\max
\left(
1,\,
\widehat{T}
|\widehat{\mu}|
\right).
$$

> The lower bound prevents a zero expected imbalance from creating an immediate close.

Do not write a long implementation narrative.

If the method follows the source without important modifications, simply state that.

---

## 4. Mathematical Specification

This is the most important section.

It may be detailed even when the rest of the document is short.

The mathematics should be sufficient to reproduce the method.

Use subsections where useful:

```text
4.1 Input Process
4.2 Derived Parameters
4.3 State Variables
4.4 Update Equations
4.5 Output
```

The exact structure depends on the feature.

### Define Symbols Before Use

For example:

$$
s_t\in\{-1,+1\}
$$

is the trade-direction symbol.

Let the half-life be:

$$
h>0.
$$

Then define:

$$
\alpha
=
1-2^{-1/h}.
$$

### Define Exact State Updates

For example:

$$
p_t(a)
=
(1-\alpha)p_{t-1}(a)
+
\alpha\mathbf{1}[s_t=a].
$$

### Define the Final Feature

For example:

$$
H_t
=
-\sum_{a\in\mathcal A}
p_t(a)\log p_t(a).
$$

The mathematical specification should clearly distinguish:

- Input variables.
- Configurable parameters.
- Derived values.
- Persistent state.
- Final outputs.

Do not repeat the same equations later in an algorithm section.

---

## 5. Input

Document only input requirements specific to this feature.

Example:

```markdown
| Field | Required | Description |
|---|---|---|
| `side` | Yes | Aggressor side |
```

Do not repeat fields or input rules that are universal across the entire system unless this feature uses them in a special way.

If the feature depends on another generated state, state that clearly.

---

## 6. Initialization and Runtime Behavior

Keep this section short.

Document only behavior that is important to understanding the feature.

Examples:

- Initial state.
- Warmup.
- State reset behavior.
- Whether state continues across bars.
- When the feature updates.
- When the value becomes valid.

### Warmup

Warmup must be mentioned when it materially affects the output.

For example:

$$
N_t
\ge
5h.
$$

Then briefly state:

```text
The state updates from the beginning, but values before the warmup
condition are not considered valid.
```

If initial configured values act as the warm start, say so instead.

Do not create a separate warmup parameter unless the method actually requires one.

---

## 7. Interpretation and Limitations

Explain:

- What high values mean.
- What low values mean.
- Important limitations.
- Situations where the feature becomes misleading or uninformative.

Keep mathematical meaning separate from market interpretation.

Example:

```text
Low entropy means the probability distribution is concentrated in fewer
states.

For trade direction, this may correspond to persistent one-sided flow.
```

Do not turn the feature documentation into a trading-strategy discussion.

A feature is not automatically a predictive signal.

---

## 8. Configuration

Provide **one useful example**.

Example:

```yaml
features:
  - trade_entropy: {h: 200, w: 3, log_base: 2}
```

Do not provide multiline, compact, sweep, and cases versions of the same configuration unless one of those forms is specifically important to understanding the feature.

General configuration syntax is documented elsewhere.

---

## 9. References

Use a short numbered list.

Each reference should explain why it is present.

Example:

```markdown
1. Author A., Author B.  
   *Paper or Book Title*. Year.  
   Introduces the method used by this feature.

2. Author C., Author D.  
   “Paper Title.” Journal, Year.  
   Provides empirical evidence or an important limitation of the method.
```

Prefer original research over secondary descriptions.

Include DOI or another stable identifier when useful.

Important criticism or contrary evidence should be included when it materially affects interpretation.

---

# Bar Documentation

Every hardcoded bar type gets one document.

Example:

```text
tick_imbalance_bar
    ↓
docs/bars/tick_imbalance_bar.md
```

Bar documentation follows almost the same structure as feature documentation.

The main difference is that the mathematical specification defines a **segmentation rule** rather than a feature value.

---

## Bar Document Structure

```text
# bar_name

Contents

1. Purpose
2. Parameters
3. Research Basis and Design Decision
4. Mathematical Specification
5. Input
6. Initialization and Warmup
7. Interpretation and Limitations
8. Configuration
9. References
```

---

## 1. Purpose

Explain briefly:

- How the bar divides the input stream.
- What determines bar closure.
- Why this sampling rule is useful.

Do not explain general bar concepts shared by every bar type.

---

## 2. Parameters

Place parameters near the top.

Example:

```markdown
| Parameter | Meaning | Why it matters |
|---|---|---|
| `h_T` | Half-life of expected bar size | Controls how quickly expected bar length adapts |
| `h_b` | Half-life of expected tick direction | Controls how quickly directional expectations adapt |
| `T_init` | Initial expected bar size | Determines the initial scale of bars |
| `mu_b_init` | Initial expected tick direction | Determines the initial imbalance threshold |
| `T_min` | Minimum trades per bar | Prevents extremely short bars |
```

Follow with mathematical constraints when useful.

---

## 3. Research Basis and Design Decision

Use the same structure as feature documents:

```text
3.1 Source Method
3.2 Why This Bar Is Included
3.3 Project-Specific Decisions
```

Keep it concise.

The source equations may appear here when they help explain the origin of the method, but the complete implementation mathematics belongs in Section 4.

---

## 4. Mathematical Specification

This section defines the bar completely.

Depending on the bar type, it may contain:

```text
4.1 Event Variable
4.2 Expected State
4.3 Accumulated State
4.4 Threshold
4.5 Stopping Rule
4.6 Bar Statistics
```

The exact structure should follow the mathematics rather than a rigid template.

### Segmentation Variable

Define what accumulates inside the bar.

Example:

$$
\theta_T
=
\sum_{t=1}^{T}b_t.
$$

### Expected State

Define all adaptive expectations.

Example:

$$
\widehat{\mu}_{b,t}
=
(1-\alpha_b)\widehat{\mu}_{b,t-1}
+
\alpha_b b_t.
$$

### Stopping Boundary

Define the threshold.

Example:

$$
\tau_k
=
\widehat{T}_k
\left|
\widehat{\mu}_{b,k}
\right|.
$$

### Stopping Rule

Define exactly when the bar closes.

Example:

$$
T_k
=
\inf
\left\{
T:
|\theta_{k,T}|
\ge
\tau_k
\right\}.
$$

Important boundary behavior must be stated when it is specific to the bar:

- Whether the crossing trade belongs to the closing bar.
- Whether overshoot is allowed.
- Whether the threshold changes during the bar.
- Whether an unfinished final bar is emitted.

Do not repeat general bar behavior already defined globally.

### Bar Statistics

Include formulas for bar-specific statistics only when they are not already defined in the shared bar documentation.

Common OHLC definitions do not need to be repeated in every bar document unless they are relevant to the method.

---

## 5. Input

List only fields specifically required by the bar.

Example:

```markdown
| Field | Required | Description |
|---|---|---|
| `price_i` | Yes | Used to calculate tick direction |
| `sequence` | No | May be used to order equal-timestamp trades |
```

If input order has already been prepared externally, assume it is valid.

Do not repeat the general preprocessing contract.

Optional ordering fields should remain optional when existing record order is sufficient.

---

## 6. Initialization and Warmup

Explain:

- Initial adaptive states.
- How the first valid event is obtained.
- Whether initial values act as a warm start.
- Whether an explicit warmup period exists.

Example:

$$
\widehat{T}_1=T_{\mathrm{init}}
$$

and:

$$
\widehat{\mu}_{b,0}
=
\mu_{b,\mathrm{init}}.
$$

Then state briefly:

```text
These values provide the initial state. Their influence decreases as
new observations are incorporated.
```

Do not add a separate configurable warmup period unless it is actually needed by the method.

---

## 7. Interpretation and Limitations

Explain what differences in bar length or bar state mean.

For example:

```text
Short tick imbalance bars indicate that directional tick imbalance reached
its expected boundary quickly.

Long bars indicate more offsetting tick directions or a larger expected
threshold.
```

Include only the most important limitations.

Avoid long lists of obvious edge cases.

---

## 8. Configuration

Provide one example.

```yaml
bar:
  tick_imbalance_bar:
    h_T: 20
    h_b: 10_000
    T_init: 20_000
    mu_b_init: 0.05
    T_min: 1
```

Do not provide several equivalent YAML styles in the same document.

---

## 9. References

Use the same rules as feature documentation.

Prefer:

- Original source of the method.
- Important related research.
- Important criticism when relevant.

Keep annotations short.

---

# What Should Not Be in Individual Documents

Avoid sections that mostly repeat the equations or shared system behavior.

Individual feature and bar documents normally do **not** need separate sections for:

```text
Test Invariants
Determinism Requirements
Memory Complexity
Generic Validation Rules
General Input Ordering
General Output Format
CLI Arguments
Parquet Writer Behavior
File Discovery
General Sweep Syntax
Generic Missing-Data Rules
```

If one of these is unusually important to a specific method, mention only the method-specific part in the most relevant section.

For example:

> This feature requires an $O(n)$ history buffer.

is useful when describing Lempel–Ziv complexity.

A generic explanation of memory complexity notation is not.

---

# Length Guideline

The target is approximately:

```text
Purpose                         short
Parameters                      short
Research basis                  moderate
Mathematical specification      detailed
Input                            short
Initialization / warmup         short
Interpretation / limitations    short
Configuration                   one example
References                      short
```

The document should be easy to scan.

If a section can be removed without losing:

- Mathematical reproducibility.
- Parameter understanding.
- Research justification.
- Important interpretation.

remove it.

The final rule is:

> Keep the mathematics complete and everything around it as short as possible.