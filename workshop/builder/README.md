# Inspect the handwritten Live trade plan

From the repository root, use the Forge environment and the locked local
Cargo cache. Planning opens no sockets and performs no database writes.

```python
import asyncio
from workshop.builder.plan import Subscription, Trades, resolve

spec = Trades(
    feed="bitget",
    market="spot",
    encoding="sbe",
    subscriptions=(
        Subscription(
            symbol="BTCUSDT",
            revision=2,
            native="base",
            price_scale=2,
            quantity_scale=3,
            signed_size=False,
        ),
        Subscription(
            symbol="ETHUSDT",
            revision=4,
            native="base",
            price_scale=4,
            quantity_scale=5,
            signed_size=False,
        ),
    ),
)
plan = asyncio.run(resolve(spec))
print(plan.snapshot())
assert asyncio.run(resolve(spec, imported=plan.snapshot())) == plan
```

The example mirrors the fixed-point [loopback test](../../engine/src/live/tests/live_trades.rs).
Revisions here are test inputs. Provide the authoritative instrument revision
and wire unit for each real selection. Missing scales select Decimal. The
[CLI](../../engine/src/live/trade_command.rs) uses Decimal with nonnegative
price, signed size and a positive frame limit. The planner covers the
diagnostic `live_trades::run` path, catalog endpoints, WebPKI defaults,
one or two subscriptions on one feed, generation zero and synchronous
borrowed consumption. Full frame rejection retires the connection. Gate
derivatives require signed sizes. All subscriptions share concrete decoder
types, while scales, domains and instruments stay per subscription.

The [development exporter](../components/declarations/examples/registry/trades.rs)
calls the same [preflight](../../engine/src/live/live_trades.rs) as Live.
It resolves requests at epoch zero to show their structure. Gate supplies
the actual Unix time when sending. The subscription settings `max_batch`
and `max_subscriptions` are local ceilings. Venue limits can be stricter.
Use `requests_at_epoch` to see the effective request grouping. JSON shares typed inspection with
projection. Binary frames use the subscription classifier. Control frames
stay distinct from financial output. No Rust emission or executable build
is part of the plan.

## Requirements and proof

Invalid settings or conflicting typed exports raise errors. Use
`frame_bytes` to require a minimum single-frame capacity. Use
`require_verified=("B03.1",)` to require proof for every occurrence of that
requirement. Unmet or unknown mandatory requirements and failed current
cases produce `incompatible` with reasons. Plans otherwise remain
`experimental`, including those with unresolved evidence. No plan asserts
native availability, instrument eligibility or complete composition verification.

For a Registry assessment pass a guarded connection as `db` and an independent
[CatalogVerification](../conformance/catalog.py) instance as `catalog`.
Construct the latter separately to run both B03.1 cases against the local
compiled catalog. It supplies the current suite, fixture, toolchain,
environment and verification binary identities. Only the exact linked
passes can establish catalog selection. The [rollback example](test_plan.py)
registers a binding, links the two results and demonstrates a contradictory
unlinked failure. Other contracts have declarations and ordinary tests.
Their configuration-specific scopes remain open. No benchmark or test
of a different build supplies the missing coverage.

`plan.identity` identifies the selection independently of its evidence.
The snapshot includes the resolved normal and build graph for the
`live-trades` feature, the Cargo lock digest, toolchain, build settings
digest, compiler platform and a content hash of the participating local
Rust sources and manifests, including the development declarations.
A changed checkout, profile, target directory or graph can invalidate
an earlier binding. The verification executable and component library
have their own hashes. Imported snapshots must exactly match fresh
canonical output, including evidence UUIDs. The identity and snapshot
accessors reject nested edits to settings or findings after resolution.
Resolve a fresh plan to change a selection.

## Verification

```sh
python -m pytest -c forge/pyproject.toml workshop/builder -m 'not database'
python -m pytest -c forge/pyproject.toml workshop/builder workshop/registry -m database
cargo test --locked -p marketforge-live --features live-trades --test live_trades
```

The database cases require migrated, guarded `marketforge_test` storage.
They roll back every change.
