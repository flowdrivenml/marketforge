# G08 venue admission decision for review

**Offline only. Existing venue routing implemented in 13.2. Further changes proposed.** The [consumer inventory](G08-A.md#consumer-inventory-at-the-reviewed-revision)
and [numerical probe](G08-A.md#offline-conformance-extension) support
a separation between routing, financial validation and source authority.
The SYN example supplies no evidence of an actual listing.

## Existing simulated venue policies

Remove implicit venue fallbacks with the current SDK. Match all three
`Environment` variants explicitly without a wildcard at each policy
boundary. Group Bybit Demo and Testnet only where behavior is shared.
Keep distinct account and origin bindings. Select a concrete policy at
binding time. Maintain static dispatch and leave B01/B02 unchanged.

| Boundary | Required decision before effects |
| --- | --- |
| G01 | Match origin, account, credential form, service and clock before preparing REST or private and Trade WS controls |
| G02 | Match account mode, product, instrument revision, unit, action, client-ID syntax and order policy before reservation |
| G03 | Bind request and result schema, quota class, operation and item before encoding, charging quota or publishing a result |
| G04 | Validate account, physical owner, generation, actual correlation, venue timing and refusal identity before mutating receipts |

Fail closed on unknown external discriminators. Do not let a valid
reply for one simulated venue complete another venue's item. Preserve
local attempts when a write returns no ID. Recover independently without
automatic replay. Require existing Bybit and OKX positive traces, crossed
environment, mode, service, ID and clock negatives with no partial effects,
SDK client build checks, feature isolation and optimized disabled-path
checks. A new SDK enum variant should force reconsideration at compile time.

### Implementation scope

The [execution component](../../../workshop/components/execution/README.md)
now matches the current environments explicitly in G02 and shares clock
validation with G04. Receipt validation preserves same-family unresolved
diagnostics and rejects a definitive decision on an explicit timeout.
[Simulated connectivity](../../../workshop/components/connectivity/auth/README.md#simulated-orders)
selects G01 origins, credential forms, time probes and services and G03
preparation, quota and response policies exhaustively. Bybit Demo has
no Trade socket. Testnet uses Trade and OKX Demo uses Private for socket
orders. The local REST and socket paths reject mismatched bindings before
order reservation against quota. Validate the response against the
prepared operation and physical request where present. An unexpected
nonempty amendment correlation cannot complete a cancellation. A mixed
clock probe cannot establish time. G03 classifies ambiguous responses
as unresolved. The tracker checks explicit item and envelope decisions
before consuming a receipt ordinal.

The [offline probe](G08-A.md#offline-conformance-extension) also tests
amended terms, partial buy fills and complete history membership for SYN.
Only the existing simulated venues have runtime policies. No environment,
native adapter or independent source authority has been added. The
remaining sections are design requirements for review.

## Precision belongs to G02

Use C01 for exact bounded decoding. G02 binds the immutable specification
including product, market, asset index, units, quote, multiplier,
settlement and revision. Require evidence for each before admission.
Validate the complete resulting terms on amendment. Missing authority
for inherited fields blocks admission. Never alter the user's limit to
fit a grid. Validate fills against their own contract and the effective
limit without applying the order minimum to partial executions.

For SYN, normalized size scale is at most three. Integer prices bypass
the significant-digit cap. Fractional prices require both scale at most
three and at most five significant digits. Fixed tick 0.001 alone admits
1234.56 incorrectly. Compare notional inclusively with exact checked
coefficients. The probe's i128 intermediate limit is conservative.
Decide the supported input range before runtime adoption. Rust decoder
syntax and Python Decimal syntax differ. Compare only the shared domain.

## SDK compatibility gate

[SDK execution types](../../../workshop/sdk/src/execution.rs) expose
closed Environment and ReplyTime enums. A third environment and explicit
native timing including absence require coordinated source compatibility
review of all exhaustive consumers. Request.id, Reply.code and acknowledged
order_id currently require values. Prove availability for each service
or design representations for missing evidence before mapping. Never
invent timestamps, codes or association IDs. Retain Account and Instrument
only if account and subaccount scope, product and revision remain unique.
Keep signer, grant and authority distinct from financial identity.
Quote currency, multiplier denomination, native client-ID rules and
policy support remain open. No SDK change is approved here.

## Independent sources

Follow the [ownership proposal](../12-bybit-testnet-integration/SOURCE-OWNERSHIP.md)
subject to separate approval. Keep one bounded writer. Submission, lookup
and private evidence require independent physical owners, generations
and capability checks. A retired owner loses its authority immediately,
including staged publication. Preserve committed identities, outstanding
attempts and unrelated evidence. Reject old-generation replies after
replacement. Use comparable order revisions for terms and cumulative
status, scoped trade IDs for fills, explicit per-asset fee adjudication
and a separate history coverage boundary. Never compare unrelated clocks.

Exercise order revision 11 with history through 2. Staging only fill 52
must leave committed 51 intact. Complete membership plus an overlap join
must publish 52 and 51 once. Missing cutover, capacity loss or expired
source authority retains the gap. These require future runtime tests.
Current G04 cannot isolate independent source loss. [G05-B gates](../12-bybit-testnet-integration/G05-A.md#entry-decision-for-b)
remain intact. Public verification and authenticated access need separate
authorization.
