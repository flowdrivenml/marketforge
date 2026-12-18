# Workshop Registry

Use this development-only Python API from the repository root in the Forge
environment. The Registry indexes explicit candidates and links evidence.
Live, SDK Core and component execution have no dependency on it.

## Discover and register

`Inventory()` runs the [Rust exporter](../components/declarations/examples/registry.rs)
offline against the locked workspace. It exercises the B07 constructors for
fixed scales 0–28 in both domains, Decimal, representative 0.01 ticks,
default transports and every experimental catalog variant. These examples
cover a subset of all valid settings. Transport defaults include resolved
durations and bounds. Private trust stores stay outside the export.

A user implementation can supply an additional, explicitly trusted local
callable to `Inventory(provider)`. Return a JSON array with the same
[Binding structure](catalog.py) from a freshly validated typed constructor.
The provider owns parameter validation, construction details and exclusion
of sensitive fields. Never use an imported snapshot as a trusted provider.
The inventory checks known SDK contract revisions, exact requirement lists
and identity collisions. Each implementation name belongs to one provider
across all versions. Before registration it compares every supplied
field to the fresh export, preserving JSON scalar types.

Run the following inside an async function. Use the **testing database**
with Forge core migration 0027 applied. The example rolls back.

```python
from forge.shared.database.testing import testing_connection, testing_dsn
from workshop.registry.catalog import Inventory, Provenance
from workshop.registry.store import Query, discover, register

inventory = Inventory()
binding = next(
    row
    for row in inventory
    if row.declaration.constructor == "fixed"
    and row.configuration == {"domain": "signed", "scale": 2}
)
provenance = Provenance(source=commit, dependencies=lock_sha256, features=feature_identity)
async with testing_connection(testing_dsn()) as db, db.transaction(force_rollback=True):
    candidate = await register(db, inventory, provenance, binding)
    matches = await discover(
        db,
        Query(
            family="numerical",
            contract="numerical.decode",
            revision="1",
            representation="fixed_i64",
            execution="stateless",
            parameters={"scale": 2},
            capabilities={"negative_inputs": True},
            os=binding.compiler.os,
        ),
    )
    assert candidate in matches
```

Supply the exact immutable source, dependency and feature identities used
for the candidate. A revision digest binds those inputs to one implementation
and contract declaration. A separate binding digest includes the resolved
configuration and the export's compiler target OS and architecture. These
compiler facts establish only the target used to compile the declaration
consumer. They imply no operational or cross-platform guarantees.
Capabilities apply only to their exact binding. Unknown conditions cannot
match. Registration is transactional and idempotent. Conflicting metadata
at the same identity fails. A new source or dependency or feature selection
retains a separate revision. Export records with `model_dump_json()`.

## Evidence

Use [associate](evidence.py) with the binding identity, immutable B09 result
UUID and independently expected `Scope`. It accepts adverse outcomes too.
Association reads the immutable result before checking binding uniqueness.
This prevents a concurrent commit from pairing a new result with an earlier
view of the candidate set.
The [migration](../../forge/shared/database/sql/core/0027_workshop_registry.sql)
keeps original results intact and joins samples by the existing B10 foreign
key. Historical associations remain available when a suite or fixture changes.
B09 scopes omit the implementation version, declaration digest and compiler
target. If several bindings match the same historical scope, Registry refuses
new associations and eligibility decisions for those bindings. Existing
links remain intact.

Pass `assess` the **complete current case list** for the selected contract,
configuration, build and environment from the trusted suite. Registry cannot
infer the required cases from observed passes. Each declared requirement
needs coverage. All its requested cases must have linked passes. Any
non-passing result for one of those exact cases blocks that requirement,
including an unlinked failure. Uncovered requirements remain incomplete.
Assessment reads competing binding projections, links and applicable results
in one PostgreSQL statement snapshot, including at READ COMMITTED.
The returned eligibility is a point-in-time decision for this scope only.
Rerun assessment after changes. No stored promotion flag can outlive a failure.

`measured` validates the linked case, B10 builds and scope digest, expected
workload, complete external manifest and artifact hashes. Its metric covers
that measured case alone. A partial passing case can have a measurement.
Neither a benchmark nor a declaration grants promotion.

## Verification

Run offline discovery and guarded database tests separately. The concurrency
cases use two testing connections and disposable schemas for committed
writes. All other database cases roll back.

```sh
python -m pytest -c forge/pyproject.toml workshop/registry -m 'not database'
python -m pytest -c forge/pyproject.toml workshop/registry -m database
```

Reuse the manifest and both UUIDs printed by a persisted
[fixed cents run](../benchmarking/README.md#scoped-development-evidence).
The following command verifies the historical source digests in local Git,
checks the original declaration sources, registers the binding, validates
its linked sample, reports only C01.1 as verified and rolls the operation back.

```sh
python -m workshop.registry.verify_cents "$manifest" "$verification_id" "$sample_id"
```

The [initial Builder](../builder/README.md) selects additional typed
trade bindings through `Inventory(trades=...)`. Its read-only assessment
uses `Assessment.references` to expose exact case digests, UUIDs and
outcomes, including unlinked adverse results. The existing `results`
field continues to include linked results only.

When an assessment encounters a malformed historical scope in the selected
implementation, contract, revision and requirement set, `Assessment.malformed`
reports its result UUID. The candidate cannot qualify. Assessment still
examines all rows in the statement snapshot for exact adverse evidence.

## Inspect financial bindings

Call `Inventory(financial=True)` from the project root to add the
[financial development candidates](../components/declarations/README.md#financial-development-candidates).
Select rows with `row.declaration.family in {"spectra", "paper"}`.
The default, trade and depth inventories remain independent. Choose one
adapter per inventory. The export validates its typed settings and
provides no measurement, selection or deployment authority.

Run the [bound Conformance suite](../conformance/financial.py) from a
checkout with the locked Cargo dependencies cached. Use the same
controlled Rust and Forge environment for discovery and verification.

```python
from workshop.conformance.financial import verify

inventory, provenance, observations = verify()
for scope, outcome in observations:
    print(scope.implementation, scope.requirement, scope.case, outcome.value)
```

This runs six Rust cases with the test profile and no database access.
Keep the returned provenance with its inventory. The source identity
covers the local Cargo graph's Rust files and manifests, including the
shared workload decoder and the Live trade and session modules embedded
in the declaration example. The result
includes the build settings, dependency lock, component library and
test executable identities. Run only on a trusted local toolchain.
A missing or ignored case, ambiguous output or a change to the checked
inputs aborts the operation. An assertion failure is an adverse
observation for its exact case.

For a guarded database rehearsal, follow
[`test_checked_history`](test_financial.py). The test registers those
exact bindings, appends the checked outcomes, verifies the links via the
Forge Workshop history service and rolls back. The candidate requires
both case results for its declared scope. This establishes no coverage
for other sampler settings, instrument units, trading policies, market
access or latency distributions.
