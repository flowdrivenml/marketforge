# Archived prototype fixtures

These tools describe the historical Live prototype only. Its Rust test and
collection targets have been retired. The new Live executable does not use
these fixtures. Do not use them to derive exchange requirements.

The offline helper can inspect or import existing captures under the ignored
`data/tests/live/` directory.

```bash
python3 engine/src/live_legacy/scripts/fixtures.py import --from data/.cache/live
python3 engine/src/live_legacy/scripts/fixtures.py check
```

Pass an absolute source path to import from another worktree. Relative source
paths resolve from the script's workspace, even when invoked from elsewhere.
Legacy captures are only consulted by explicit import. Use `import --from engine/target`
for captures produced under the old `live-rest-fixtures` and
`live-rest-service-fixtures` directories. Import preserves source files and copies native JSON bytes unchanged. Existing valid destination files
are kept unless `--replace` is supplied. Missing and invalid fixtures make
`check` exit nonzero. Import also exits nonzero for requested files that could
not be prepared.

## Required inventory

All 15 BTC profiles are covered: spot, linear and inverse for Binance, Bitget,
Bybit, Gate.io and OKX.

| Directory relative to `data/tests/live/` | Files | Native representation |
|---|---:|---|
| `websocket-fixtures/trades/` | 15 | `<profile>.json`, an array containing one or more complete native trade frames |
| `websocket-fixtures/depth/` | 15 | `<profile>.json`, an array of exactly 12 native depth frames |
| `rest-fixtures/` | 30 | `<profile>__<endpoint>.json`, standalone response bodies for 15 depth snapshots and 15 trade responses |
| `rest-service-fixtures/` | 35 | The same filename convention, with native response bodies observed through the production REST service |

Both REST families require `depth_snapshot` for every profile and
`recent_trades` for every profile except Gate.io, which uses `historical_trades`
for all three markets. The production service family additionally requires
Binance Inverse `aggregate_trades`, Binance Spot `historical_trades`, and
`historical_trades` for all three OKX markets. Root arrays and exchange-specific
envelopes retain their native shapes. Standalone trade tests assert the full
population returned by the configured endpoint defaults, namely 60 for Bybit
Spot, 500 for Binance and Bybit derivatives, and 100 for the other profiles.
Capture reports and surplus endpoints are outside the required inventory.

Tracked synthetic inputs, configuration fixtures, and instrument specifications
remain under `engine/src/live_legacy/tests/support/data/` and their existing test modules.
Capture preparation makes no changes to financial normalization or to documented
provisional instrument assumptions.
