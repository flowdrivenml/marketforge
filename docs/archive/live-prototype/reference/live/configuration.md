# Live configuration

## General configuration

The tracked `data/.config/live/general.example.toml` provides the installation
defaults. The installer copies it to the local, Git-ignored
`data/.config/live/general.toml` when that file is absent. For manual setup,
copy the template only if the local file is missing.

The `live_config` integration target uses the tracked fixture at
`engine/tests/live/support/data/config/general.toml` for value assertions and
checks the installation template separately through the Live loader. Operator
settings and production credentials are unnecessary for these tests.

See [Live deployment configuration](deployment-configuration.md) for workspace
credential provisioning, REST quota bindings and egress identity. See
[Live runtime configuration wiring](../../development/live/runtime-configuration.md)
for startup settings and the two supported live configuration mutations.

Offline exchange tests read native captures from the Git-ignored
`data/tests/live/` directory. Prepare each worktree with the explicit fixture
workflow before running those tests.

```bash
python3 scripts/engine/live/fixtures.py import --from /path/to/existing/captures
python3 scripts/engine/live/fixtures.py check
```

Use `python3 scripts/engine/live/fixtures.py collect --help` to capture missing
data from public endpoints. Normal test runs never collect from exchanges.
The fixture inventory, verified quota inputs, and offline test commands are
documented in the [Live fixture workflow](https://github.com/flowdrivenml/marketforge/blob/main/scripts/engine/live/README.md).

## Application

Existing general configuration remains the loader and authority. Optional `[runtime.application]` defaults:

| Setting | Default | Validation |
|---|---:|---|
| command_capacity | 64 | 1–1024 |
| max_definitions | 256 | 1–1024 |
| max_lifecycle_operations | 260 | at least definitions + Source concurrency, at most 2048 |
| source_start_concurrency | 4 | 1–64 |
| reconcile_interval_ms | 25 | 1–60000 |
| source_readiness_timeout_ms | 30000 | 1–3600000 |

## Management

Default bounds in `[control.management]`: command queue 32, active operations 16, completed history 256, plans 128, leases 128, event history 256, HTTP connections 128, concurrent requests 64, SSE clients 16, request body 64 KiB, response 4 MiB, request/socket-progress deadline 10 s, plan TTL 60 s, maximum lease 300 s, observation interval 1 s.

See the [management API](management-api.md) for request and observation behavior.

## Public exchange quota ownership

Live builds one shared limiter per runtime. The production factory binds each
profile's policy to an exchange, service, rule, and configured egress identity.
Equivalent endpoints share a budget even when callers specify different native
market products. Endpoint windows use the HTTP method and configured path
template, without query parameters. Shared windows can use a named policy.
A connection's outbound and subscription budgets use its physical connection ID.

| Exchange | REST ownership | Public WebSocket ownership |
| --- | --- | --- |
| Binance | `binance_spot_rest` is independent of the shared `binance_futures_rest` FAPI/DAPI IP weight pool. The existing deployment settings or CLI overrides supply capacities and windows. The two futures declarations must agree when both profiles are enabled. | Spot stream attempts share `binance_spot_websocket` by egress. The configured message-rate and 1,024-stream limits are per physical connection. |
| Bybit | All configured V5 market profiles share `bybit_v5_rest` for the HTTP IP window. | `bybit_public_websocket` shares attempt accounting by egress. Spot, linear, and inverse each have a separate market-data active cap under `bybit_<market>_websocket`. |
| OKX | `okx_v5_rest` shares the applicable IP budget for each native endpoint across markets. Books, recent trades, and historical trades each have their own endpoint window. | The IP attempt rate is shared under `okx_v5_websocket`. The hourly subscription operation limit and encoded payload size apply per physical connection. The published private-channel connection-count cap is outside this public integration. |
| Bitget | `bitget_uta_v3_rest` shares the configured global IP window across products. Order book and public fills each have an independent endpoint window shared across products. The configured 6,000/min aggregate remains a conservative local ceiling relative to the current 8,000/min common-domain documentation. | `bitget_uta_v3_websocket` shares the IP attempt and concurrent connection limits across configured products. The 1,000-subscription hard limit and configured outbound and subscription rates apply per connection. Fewer than 50 subscriptions is a recommendation. |
| Gate.io | `gateio_spot_rest` keeps the 900/s aggregate and applies 200/10s per native public endpoint. `gateio_futures_rest` uses 200/10s per native futures endpoint template. USDT, USD1, and BTC share the template budget because the published rule does not establish independent settlement allowances. | `gateio_public_websocket` enforces one 300-connection IP cap across Spot and both futures profiles. The global API reference gives one cap after describing both Spot and Futures. |

References for the above ownership decisions are the [Binance API family index](https://developers.binance.com/en/docs/catalog),
[Spot streams](https://developers.binance.com/docs/binance-spot-api-docs/web-socket-streams),
[Binance FAPI/DAPI migration notice](https://developers.binance.com/en/docs/products/derivatives-trading-coin-futures/Important-CM-UM-Integration-Notice#a3-um-and-cm-share-the-same-rate-limit-pools),
[Bybit IP limits](https://bybit-exchange.github.io/docs/v5/rate-limit),
[Bybit subscription limits](https://bybit-exchange.github.io/docs/v5/ws/connect),
[OKX V5 API](https://www.okx.com/docs-v5/en/),
[Bitget UTA limits](https://www.bitget.com/docs/uta/quick-start),
[Bitget native endpoints](https://www.bitget.com/docs/catalog/market/market-data),
[Gate API v4](https://www.gate.com/docs/developers/apiv4/en/), and
[Gate endpoint frequency limits](https://www.gate.com/help/guide/api/17521).

Concurrent connection permits are process-local. The physical connector reserves
capacity before attempting an upgrade and retains it until the socket owner
exits. Cancellation and failed upgrades release capacity. Other processes or
hosts using the same egress can consume capacity independently.

The command compiler checks native argument count, the encoded argument-array
character limit, and the complete encoded payload byte limit before sending.
Bybit's character check applies to the `args` array on each command. An
aggregate character ceiling across separately issued subscriptions has not
been established by the cited wording. Bitget documents shared REST/WebSocket
quota use in general terms. The documentation does not identify the public
market-data WebSocket actions charged against the REST common-domain pool or
their costs. Live enforces the separately documented public WebSocket limits.

Rule names for feedback bindings are `shared_weight`, `rest_ip_requests`,
`rest_global_requests`, `rest_endpoint:<METHOD>:<path template>`, and
`rest_policy:<name>` for a shared named policy. Connection attempts use
`ws_connection_attempts` and `ws_connection_attempts_per_second`. Active
connection capacity uses `ws_active_connections` and
`ws_active_market_data_connections`; these counts are separate from windows and
their usage headers.

Public REST verification uses the production quota bindings. If a selected
profile requires a weighted pool, pass verified values as newline-separated
`profile=capacity/window_seconds` entries in `MF_LIVE_FIXTURE_WEIGHTS`, the same
input used by the fixture workflow.

### REST exchange feedback

The REST bootstrap derives feedback from the same compiled quota IDs used for
dispatch. Binance's case-insensitive `X-MBX-USED-WEIGHT-1M` maps to
`shared_weight` for Spot or to the shared Linear and Inverse futures pool, scoped
to the configured egress. The mapping requires a 60-second local window. Other
operator-supplied windows keep their configured quota and disable that
observation with a startup warning. Other weight header suffixes remain unmapped.
[Binance Spot limits](https://developers.binance.me/en/docs/products/spot/rest-api) and [Binance futures migration notice](https://developers.binance.com/en/docs/products/derivatives-trading-coin-futures/Important-CM-UM-Integration-Notice#a3-um-and-cm-share-the-same-rate-limit-pools)

| Exchange | External usage diagnostics | Restriction protection |
| --- | --- | --- |
| Binance | Latest received one-minute used weight for the compiled Spot or futures pool | HTTP 429 and native `-1003` protect the charged pool. HTTP 418 and a native `-1003` IP-ban message protect this runtime's Binance REST budgets on the same egress. Applying the ban across Spot and futures is a conservative local policy. |
| Bybit | Retain the native endpoint/UID limit, remaining and reset headers on successful responses. A verified public IP counter is unavailable. | HTTP 429 and native `10006` protect the charged quota. A configured HTTP 403 with the documented access-frequency message confirms an IP restriction and protects the V5 REST IP budget for at least ten minutes. An ambiguous 403 gets interim protection and remains a forbidden error. |
| OKX | A verified public quota observation mapping is unavailable. | HTTP 429 and native `50011` protect the charged endpoint budget. |
| Bitget | A verified public quota observation mapping is unavailable. | HTTP 429 protects the applicable global and endpoint budgets. The configured local global ceiling remains authoritative. |
| Gate.io | Retain native endpoint limit, remaining and reset headers on successful responses. Converting them to usage requires matching native scope and window, including the handling of futures settlements. | HTTP 429 and a native `TOO_MANY_REQUESTS` error label protect the charged endpoint and any applicable global budget. |

Restriction semantics follow the [Binance Spot errors](https://developers.binance.com/en/docs/products/spot/errors),
[Bybit V5 rate limits](https://bybit-exchange.github.io/docs/v5/rate-limit),
[Bybit V5 errors](https://bybit-exchange.github.io/docs/v5/error),
[OKX V5 rate limits](https://www.okx.com/docs-v5/en/#overview-rate-limits),
[Bitget UTA REST API](https://www.bitget.com/docs/uta/rest-api), and
[Gate API v4](https://www.gate.com/docs/developers/apiv4/en/).

External usage is diagnostic. Snapshots report the value, native window and
local receipt age separately from locally admitted usage and local availability.
Concurrent responses can arrive out of exchange order. Lower, unknown or
malformed readings leave local accounting unchanged.

Live honors positive Retry-After delta seconds and HTTP dates when enabled.
It computes date delays from wall-clock receipt time and enforces cooldowns with
monotonic time. For missing, invalid, zero or past durations, ordinary
throttling uses the longest compiled REST quota window for the profile as a
local fallback. Ambiguous Bybit 403 responses receive 60 seconds of interim
protection when no valid duration is supplied. Confirmed Bybit restrictions
receive at least ten minutes. For a confirmed Binance ban with no usable
duration, Live applies a 72-hour protective interval based on the documented
ban range. That interval is a local safeguard, and the exchange determines
when it lifts the restriction. The logical request does not probe a temporary
restriction again automatically.

The limiter commits quotas and reserves HTTP capacity at the same dispatch
boundary. It applies restriction feedback from headers immediately, retains it
if body reading fails, and accepts stronger evidence from native error bodies.
Existing longer cooldowns and stronger active restrictions remain in force.
Pending operations recheck cooldowns through the shared limiter. The client
suppresses new admissions for a restricted scope. An already admitted request
may still complete because scoped in-flight cancellation is unavailable.

The recovery policy retains at most two attempts within ten seconds. An
eligible retry waits through the normal admission path with fresh quota and
HTTP ownership. Backoff and admission waiting release HTTP capacity. A
cooldown can outlive the operation deadline. Public REST verification is a
separate acceptance stage.
