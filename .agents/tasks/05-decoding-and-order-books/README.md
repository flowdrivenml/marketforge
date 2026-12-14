# Batch 05 — Decoding and order books

## Objective and context

Prepare independently selectable native trade decoders, depth decoders and normalizers, three interchangeable L2 stores and reusable verification workloads. Proposed for execution approval. Planning baseline `e096e6bf`. [Batch 04 results](../04-fixtures-registry-and-depth/RESULT.md) and [review](../04-fixtures-registry-and-depth/REVIEW.md) identify tested implementation `03730baa`, fixture hashes and limitations.

## References

[Roadmap](../ROADMAP.md) §§3–7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5, [SDK](../../design/workshop/sdk/IMPLEMENTATION.md) §§1–8 and [canonical representations](../../design/live/normalization/canonical-representations.md) §§1–3, 5–6. The current Shared path is `engine/src/shared/`.

## Skills

`tasks` for planning only.

## Tasks and dependencies

All seven can start concurrently in isolated worktrees. Inputs in the middle column already exist. Order-book §13 gives priorities. It imposes no dependency between stores.

| Assignment | Starting inputs | Integration as outputs arrive |
|---|---|---|
| [C02 Native trades](01-native-trades.md) | B06, C01, B04 | Supply shared signed-exponent support to D02 |
| [D02 Depth decoding and normalization](02-depth-decoding.md) | D01, B06, B04, C01 | Use shared numeric extension for affected SBE paths. Supply verified D01 examples |
| [D03 BTreeBook](03-btree-book.md) | D01 | Run D06 and D07 adapters independently |
| [D04 DenseBook](04-dense-book.md) | D01 | Exercise both traversal policies |
| [D05 SortedVecBook](05-sorted-vec-book.md) | D01 | Exercise both lookup policies |
| [D06 Book conformance](06-book-conformance.md) | D01, B09 | Start with independent cases and Shared. Bind each store as available |
| [D07 Book workloads](07-book-workloads.md) | D01, B10 | Validate traces independently. Attach each store and matching D06 evidence incrementally |

## Coordination

- Integrator owns workspace and Live manifests, shared exports, version choices, lockfile, common documentation and combined tests. Workers own separate component modules, local manifests and focused tests. Agree narrow SDK additions against concrete consumers. Keep reusable code under `workshop/components/`, canonical definitions in Shared and static composition in Live. Preserve default dependency-free Live and SDK. Keep legacy Live, Engine test adapters, Registry and verification tools outside production graphs.
- C02 owns C01 changes and coordinates shared parsing helpers with D02. Agree field input widths, errors, borrowing and fixture identities up front. D02 can start JSON, normalization and schema probes immediately. Assign one capture owner per venue across both tasks. Use one immutable inventory and independent expected results per fixture, with no network in ordinary tests.
- D03–D05 each own their constructors and capability bindings. Agree exact key, checked quantity/delta operations and context checks from D01. Share only proven common requirements. D06 owns test cases and expected traces. D07 owns measurement drivers. Both consume the same versioned logical inputs where equivalent. Keep adapters development-only and dependencies acyclic. No store waits for another store, D02 or a finished suite.
- Record selectable settings and compatibility through existing Workshop declarations where applicable. Bind evidence to exact revisions, configuration, workload, fixture hashes and distinct verification/benchmark builds. Use only guarded testing resources for any persistence. No schema expansion assumed.

## Combined acceptance criteria

- [ ] Pass standalone and combined feature checks, SDK compile probes, default startup, normal/build dependency inspection and affected C01, B04, B06, D01, Shared and historical regressions. Validate updated documentation.
- [ ] Exercise offline Live consumers of real JSON and SBE trade frames and depth batches. Apply compatible depth snapshots and controlled updates to each store independently. Compare equivalent state, reads and rejection behavior without implying synchronized exchange state.
- [ ] Report decoder coverage by venue, market, transport, feed and schema. Record D06 results and bounded D07 measurements per compatible configuration, including unsupported combinations, missing evidence and failed checks.

## Out of scope

C03 trade normalization, Builder, D08–D10 synchronization, recovery and pipelines, D11 comparative evaluation, D12 and all other subsequent assignments. No production rollout or changes to historical behavior.

## Decoding requirements

Applies to C02 and D02. Use [A04](../01-stage-a-foundation/04-exchange-research-results.md), [B06 routes and schema pins](../../../workshop/fixtures/ROUTES.md), [fixture format](../../../workshop/fixtures/FORMAT.md) and [B04 classification](../../../workshop/components/connectivity/subscription/README.md#classification). Recheck official specifications at execution.

- Cover applicable spot, linear and inverse JSON feeds for Binance, Bitget, Bybit, Gate and OKX, plus eligible Bitget 1/v5 and Gate USDT 1/v1 SBE. Keep catalog exclusions explicit. Recheck hashes under `~/.local/share/marketforge/fixtures/` including `b04-trades.json`, matrices, manifests, records and `b04-schemas/`. Acquire missing representatives via bounded public B06 selections in fresh external directories. Respect shared quotas, access restrictions and stop conditions.
- Establish exact expected fields independently from specifications and raw tokens or schema offsets before testing. Retain run, connection, ordinal, digest and oracle provenance. Distinguish documented, attempted, classified and financially verified variants. Separate authentic, modified, synthetic and unavailable cases. Report missing native coverage as incomplete.
- Preserve exact JSON tokens, envelope semantics, connection and subscription identity, frame boundaries, row order and shared borrowed metadata. Share classification work once. Separate mixed controls and REST errors from data. Validate SBE header, schema, version, template, block/group lengths, optional fields and root times/exponents before use.
- Require independently selected exact field decoders and a byte-oriented path without mandatory JSON trees, floating-point intermediates, Decimal conversion or universal records. Preserve native consumption and separated or fused composition. No mandatory topology, legacy code or duplicate parsing.
- [ ] For each decoder run reusable offline positives and negatives including malformed envelopes, wrong identities, truncated groups, ambiguous controls and precision boundaries. Define partial-delivery behavior. Cross-check equivalent encodings only for matching semantics and events. Exercise preloaded decoding workloads separately from I/O and optional normalization.

## Book requirements

Applies to D03–D07. Use [D01 SDK](../../../workshop/sdk/src/depth.rs), [representations and semantics](../../../workshop/components/depth/README.md), [order book](../../design/live/market-state/order-book.md) §§1–6, 9–12 and [numerics](../../design/live/numerical/numerical-representation.md) §§1–5.

- Each store implements independent initialized/clear, snapshot replacement, absolute and compatible signed relative application, exact, best, ordered, top-N and inclusive range capabilities. Declare valid combinations of price keys, amounts, deltas, optional level metadata, capacity and change emission. Preserve exact ordering and checked arithmetic. No mandatory changes or snapshot differencing.
- Validate instrument, stream, revision, denomination, unit scale, tick alignment and coverage. Reject duplicates, invalid values and capacity violations atomically, including derived indexes, metadata and changes. Preserve source order of effective changes. Zero absolute deletes, zero delta does nothing. Only known absence supplies a zero baseline.
- [ ] Each store passes focused tests and applicable D06 cases, then bounded D07 checks. Verify unknown versus absent, best-to-worst reads, completeness and unchanged retained coverage after queries. Compare only equivalent contracts. Keep exchange integrity and recovery external and Shared BookStore unchanged.
