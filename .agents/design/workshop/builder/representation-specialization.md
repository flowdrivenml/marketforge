# Financial Representation Specialization

## 1. Selection Dimensions

Builder must jointly resolve compatible:

| Dimension | Alternatives |
|---|---|
| Financial representation | Existing canonical, compact canonical, native. |
| Numerical representation | Independently selected field types and parameters. |
| Metadata | Required integrity, reconstruction and consumer capabilities. |
| Storage layout | Individual records, batches, alternative layouts. |
| Ownership | Borrowed, owned, reusable buffers. |
| Execution topology | Inline or multithreaded processing. |

Avoid generating unnecessary representation conversions or independently maintained structural variants.

## 2. Metadata Specialization

Resolve metadata requirements from enabled components, integrity policies and financial contracts.

Use zero-sized metadata types such as `()` when additional metadata is unnecessary.

Statically eliminate unused metadata storage, extraction and processing wherever semantics permit.

Metadata may be consumed and discarded before downstream processing.

Preserve metadata required by mandatory protocol validation, synchronization and state reconstruction independently of optional integrity settings.

Do not eliminate runtime optionality where native field availability genuinely varies.

## 3. Thread-Safety Specialization

| Composition requirement | Compiler constraint |
|---|---|
| Thread-local processing | Neither `Send` nor `Sync` required. |
| Cross-thread ownership transfer | `Send`. |
| Cross-thread shared references | `Sync`. |
| Shared mutable state | Appropriate synchronization. |

Impose bounds only at boundaries requiring them.

Resolve ownership and lifetime compatibility alongside thread-safety requirements.

Do not introduce synchronization merely to satisfy unnecessary generic bounds.

Do not require separate representation implementations solely to distinguish `Send` and `Sync` compatibility.

Use compiler validation to establish feasibility.

## 4. Optimization Constraints

- Prefer static specialization.
- Preserve required financial semantics and numerical precision.
- Eliminate unnecessary field extraction and materialization.
- Externalize invariant metadata where its association remains unambiguous.
- Introduce ownership conversions only where required.
- Reject incompatible compositions before execution.
- Evaluate performance using Workshop benchmarks.

`Send` and `Sync` themselves introduce no runtime overhead. Evaluate the actual storage, ownership, synchronization and communication mechanisms independently.

See [Parsing Pipeline Composition](parsing-composition.md).
