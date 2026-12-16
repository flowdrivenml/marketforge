# G08-A offline result

## Revision 13.3

Offline conformance `f9e8ec6fe3cc5671e224346ae8e00e4e65b9942f`
with simulated decision changes `abc54aff`. See [combined reproduction
and measurements](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#corrective-revision-118)
and [review](REVIEW.md#revision-133).

### Locked feature checks

Both profiles used `cargo test --locked -p marketforge-auth --no-default-features`
with the indicated selections or `--all-features`. Counts overlap the
workspace and extended release runs.

| Features | Debug passed | Release passed |
| --- | ---: | ---: |
| None | 3 | 3 |
| HTTP | 18 | 18 |
| WebSocket | 37 | 37 |
| HTTP and WebSocket | 51 | 51 |
| Orders | 10 | 10 |
| Orders and HTTP | 42 | 42 |
| Orders and WebSocket | 69 | 69 |
| All | 89 | 89 |

Both profiles passed SDK trybuild probes (interrupt, best-only and
financial compiled, overlap, depth borrow, depth capability and outcome
confusion failed as expected). Disabled graphs excluded execution.
Release classify had zero lifecycle matches under nm and objdump with
68 and 2130 respectively in the lifecycle positive control.

Both all-feature conformance runs passed 18, including five isolated
`cargo test --locked -p marketforge-conformance --test g08_admission`
cases. Ruff formatting and lint with forge configuration, Pyright and
`python3 check_fixture.py` passed. The pinned fixture digest below was
unchanged. Matched ten prefixes, 14 grid checks, four minimum decisions,
five scope controls, eight fill mutations and 19 replay variations
(five accepted and fourteen rejected at their expected checks).

The [source evidence proposal](../12-bybit-testnet-integration/SOURCE-MANIFEST.md)
is separate design work. The test-local SYN policy establishes no
native venue, live source authority or deployment readiness. No SDK,
G05-B, G06 or G07 gate change.

## Revision 13.2

Existing simulated venue selection is implemented through G01–G04.
Main baseline `f20e691b`, execution `88691221` and connectivity
`a8e00080`. See [implementation scope](VENUE-ADMISSION.md#implementation-scope),
[review](REVIEW.md#revision-132) and [combined evidence](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#corrective-revision-117).
No SDK variant, native adapter or source ownership change.

### Locked verification

Counts per profile overlap with workspace runs. Both debug and release
used `cargo test --locked -p marketforge-auth --no-default-features`
with the indicated features or `--all-features` for all three.

| Features | Debug passed | Release passed |
| --- | ---: | ---: |
| None | 3 | 3 |
| HTTP | 18 | 18 |
| WebSocket | 37 | 37 |
| HTTP and WebSocket | 51 | 51 |
| Orders | 10 | 10 |
| Orders and HTTP | 37 | 37 |
| Orders and WebSocket | 64 | 64 |
| All | 84 | 84 |

- SDK all-feature tests passed all three trybuild harnesses per profile.
  Interrupt, best-only and financial clients compiled. Overlap, depth
  borrow, depth capability and outcome confusion failed as expected.
  All-feature conformance passed 16 per profile including three offline
  G08 cases. No-orders normal and build graphs excluded execution.
  Optimized classify showed zero lifecycle references in nm and objdump
  against positive controls of 68 and 2345 in lifecycle.
- Rustfmt, scoped warnings-denied all-feature all-target Clippy without
  dependencies (auth, execution, benchmarking and conformance), Rustdoc
  for auth and execution, Ruff formatting and lint, Pyright, Zensical,
  158-page site validation, local references and whitespace passed.
  Historical Engine dependency dead-code warning remains.
- Pinned Python replay passed ten prefixes, 14 grid checks, four minimum
  cases, five scope controls, eight fill mutations and four replay
  controls. The original fixture digest below is unchanged.
- No credential access, exchange operation, production resource or
  deployment. The offline checks do not establish native support.
  Independent financial source ownership and third-venue SDK compatibility
  remain separate decisions.

## Revision 13.1 — offline conformance

Baseline `8093a354`. Settled conformance and design
`f0acba5fbbd7a92e7e73653fc35b6763feae632c`.
Input patch SHA-256
`8216ad8939e28cdec65533ce311a3ceb02f0fb73d572ad3d33f6f6277df2b1b1`
passed applicability check. Fixture bytes and SHA-256 below are unchanged.

- `cargo test --locked -p marketforge-conformance --test g08_admission`
  passed three tests in each profile (add `--release`). Covered the
  positive dispatch, ten scope negatives including missing revision,
  fixture decimals, tick counterexample, extra precision, checked
  overflow, exponent and invalid syntax cases.
- `python3 check_fixture.py` from this directory passed 10 prefixes,
  14 grid checks, 4 minimum decisions, 5 scope controls, 8 fill mutations
  and 4 replay variations. Ruff lint and formatting with forge configuration,
  Pyright, local links and whitespace passed.
- [Workspace evidence](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#corrective-revision-116)
  includes existing simulated Bybit and OKX cases. Rust exercises test-local
  admission. Python models synthetic financial transitions. No third venue
  SDK, runtime adapter, native source or account was exercised.

The [admission decision](VENUE-ADMISSION.md) remains proposed.
G05-B entry conditions are unchanged.

**Offline assessment complete. Native support unverified.** Exact
synthetic accounting is feasible. Existing binary venue selection,
fixed-grid admission and single-owner recovery prevent safe direct use.
See [mapping and missing proofs](G08-A.md) and [independent review](REVIEW.md).

Reviewed main `2c312da91dea577591698d022c4a0c8720512701` and lifecycle
changes through `c38f2cc3`. Input patch SHA-256
`a6aebd6c94d96f09241a5fba31a40428e7ab25cc976344f8bf98d765e0541f13`
passed applicability check. Reproduce from this directory with
`sha256sum fixture.json` and `python3 check_fixture.py` (3.11+).
The [checker](check_fixture.py) verifies the supplied byte digest in
[G08-A](G08-A.md), including final LF, before deriving each row from
events using exact decimals. The fixture and expected rows remain unchanged.

- Passed 8 supplied and 5 boundary grid decisions, 2 minimum decisions,
  4 wrong venue, account or revision controls and 8 same-ID mutations.
  All ten prefixes matched. One uncertain send remains without a reply.
  Binding 901 alone gives no authority. Partial cumulative and identified
  size 0.4 allow residual 0.6 only after effect proof. Loss removes it.
  Filled gives zero executable while the incomplete walk preserves fill
  51. Complete synthetic history includes 52 at the same time. Size
  reaches 1 and USDC cost 0.12345 less rebate 0.02345 gives 0.10000.
- Ruff formatting and lint, Pyright, local links and whitespace passed.
  Existing simulated execution, feature and resource checks are recorded
  in [11.5](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#corrective-revision-115).
- The oracle checks normalized examples only. Correlation failure,
  ambiguous item replies, native precision and fee conventions, signing
  vectors, nonce continuity, pagination limits, selective retirement,
  disconnect races and native acceptance remain untested. External
  links and protocol limits are supplied references without fresh venue
  verification. No environment access or supported listing is implied.
  G05-B retains its [entry gates](../12-bybit-testnet-integration/G05-A.md#entry-decision-for-b).
