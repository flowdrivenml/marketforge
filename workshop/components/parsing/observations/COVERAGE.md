# Public observation replay

Use the [component rules and venue references](README.md), [public route inventory and XML pins](../../../fixtures/ROUTES.md) and [fixture format](../../../fixtures/FORMAT.md). The [oracle](oracle.py) pins every input matrix and both XML files. Run from the repository root with the original external capture directories.

```bash
root="$HOME/.local/share/marketforge/fixtures"
work=$(mktemp -d)
python workshop/components/parsing/observations/oracle.py "$root" > "$work/rows.jsonl" 2> "$work/inventory" &&
cargo run --locked --release -p marketforge-observations --example verify_observations < "$work/rows.jsonl"
```

The inventory lists every attempted variant and each run/connection with its count of nonempty payloads. Inspect the corresponding matrix and manifest for request, acceptance, terminal outcome and ordinal hashes. Use B06 replay first to verify control records too. The verifier checks 418 messages including an empty page, 421 ordered observations and 2,366 numerical fields. It compares tokens or mantissa/exponent pairs, exact normalized decimal values, symbols and timing against Python expectations. Preloaded native, BBO and last-price loops include decoding and consumption. Their elapsed times are smoke checks.

## Observed financial fields

Each cell lists WebSocket JSON / WebSocket SBE / REST JSON. S, L and I identify spot, linear and inverse **request profiles**. A dash means no verified financial row. A combined ticker can contribute fields to several columns. Profiles do not prove every channel, cadence, product, instrument or conversion.

| Venue | BBO | Ticker | Mark | Index | Open interest | Funding | Liquidation orders |
|---|---|---|---|---|---|---|---|
| Binance | SLI / – / S | SLI / – / SLI | LI / – / – | LI / – / – | – / – / LI | LI / – / – | – |
| Bitget | SLI / SLI / SLI | SLI / – / SLI | LI / – / LI | LI / – / LI | LI / – / LI | LI / – / LI | L / – / – |
| Bybit | SLI / – / SLI | SLI / – / SLI | LI / – / LI | LI / – / LI | LI / – / LI | LI / – / LI | – |
| Gate | SLI / L / SLI | SLI / L / SLI | LI / L / LI | LI / L / LI | LI / L / LI | LI / L / LI | – / – / L |
| OKX | SLI / – / SLI | SLI / – / SLI | LI / – / – | SLI / – / – | LI / – / – | LI / – / – | SWAP / – / – |

- Bitget books1 uses template 1002. Gate linear BBO and ticker use templates 1 and 9. Gate order_book feeds that can send mutations stay with depth decoding. A depth limit of one cannot establish replacement semantics.
- The Bitget liquidation product returned two non-BTC observations. OKX returned four SWAP observations on one shared subscription. Keep the actual symbols. The duplicate inverse request has no independent payload evidence. Gate returned five linear orders and an empty inverse page. Gate interval totals on both markets cannot verify individual liquidation orders.
- Of 106 attempted variants, 60 JSON streams, five binary streams and 18 GETs supplied observations. The 23 remaining variants comprise eight liquidation streams, one empty liquidation page, two Bitget RPI depth-one streams and twelve Gate statistics cadences. Bybit control traffic exhausted the message budget. Gate's supplemental futures streams ended with transport errors following acceptance. Keep rejected, unavailable and quiet results separate in the original matrices. Excluded channels, other REST endpoints and synthetic cases have no native claim here.
