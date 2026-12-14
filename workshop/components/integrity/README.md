# Depth integrity

Use a [D02 decoder](../parsing/depth/README.md) per catalog selection.
Pass complete, unmodified results and receipt nanoseconds to `Stream::receive`.
The caller binds connection, subscription, generation and instrument revision
before decoding. Keep ordinary and RPI subscriptions separate. Independent
observations use `Observer`, which retains the last accepted bounded rows
without a reconstruction store. `adjacency` checks a pair of native messages
without making any claim about preceding history.

## Selection and authority

The stream binds one [D01 context](../depth/README.md) and owns its
[store](../books/README.md). Select exact fixed units or tick grids for
price and quantity independently. The store, field types and checksum policy
are static. A closed feed policy is resolved once from the D02 route.
The observations below apply to JSON and the [pinned SBE profiles](../../fixtures/ROUTES.md).

| Feed | Admission rule |
|---|---|
| [Binance spot](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md#how-to-manage-a-local-order-book-correctly) | Buffer before REST. The snapshot must reach the first U. Discard through the image ID and require the next ID in the update range. Overlapping absolute updates are valid. All partial depth feeds give observations. |
| Binance [linear](https://developers.binance.com/docs/derivatives/usds-margined-futures/websocket-market-streams/How-to-manage-a-local-order-book-correctly) and [inverse](https://developers.binance.com/docs/derivatives/coin-margined-futures/websocket-market-streams/How-to-manage-a-local-order-book-correctly) | Bridge the inclusive REST ID, then link pu to u across increasing ranges. IDs can skip. Linear rpiDepth uses its own REST route. |
| Gate [spot](https://www.gate.com/docs/developers/apiv4/ws/en/) and [futures](https://www.gate.com/docs/developers/futures/ws/en/) | order_book_update needs ID + 1 in range and equal REST limit, or a full image. A fresh full push supersedes a pending REST image. obu and rpi_obu initialize from WebSocket full images and require U exactly one above the previous u. Spot and RPI order_book channels give observations. Ordinary futures order_book uses all images and treats monotonic-only changes as unverified. Includes linear SBE 1/v1. |
| Bitget [ordinary](https://www.bitget.com/docs/uta/websocket/public/Order-Book-Channel), [RPI](https://www.bitget.com/docs/uta/websocket/public/RPI-OrderBook-Channel) and [SBE 1/v5](https://www.bitget.com/docs/uta/websocket/sbe/sbe-depth50) | books, books50 and rpi-books link pseq to seq. Snapshot pseq is zero. Zero on a delta requires a new baseline. Only ordinary JSON permits linked maintenance decreases. Other depth channels give observations. |
| [OKX](https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-order-book-channel) | books and books-rpi require snapshot predecessor −1 and exact linkage, allowing linked decreases and unchanged empty keepalives. books5 gives observations. |
| Bybit [ordinary](https://bybit-exchange.github.io/docs/v5/websocket/public/orderbook) and [RPI](https://bybit-exchange.github.io/docs/v5/websocket/public/orderbook-rpi) | Replace on admitted images, including service restarts. Monotonic deltas alone leave completeness unverified. Level one is observation-only. |
| [Bybit full](https://bybit-exchange.github.io/docs/v5/websocket/public/full-ob) | Match both REST full_orderbook u and seq to a buffered delta. Require consecutive u and nondecreasing seq. A u=1 delta invalidates the stream and requires a fresh REST baseline. |

Read `authoritative()` only for valid bounded state. `unverified()` exposes
only the separate monotonic-only state. Snapshots define occupied edges.
An edit beyond those edges invalidates the stream. Coverage never expands
implicitly. A byte-exact repeat of the last applied message is ignored.
A stale generation or another route cannot change this stream. On a
decode, continuity, checksum or mutation failure, both read paths close.
The previous baseline remains diagnostic. Changes returned by the store
stay private. Interrupt on transport loss and use a strictly newer generation
to restart. Other streams are unaffected.

### Bybit replacement admission

Within a generation, a smaller cross-sequence means older data. For an
ordinary or RPI image, accept a lower update ID only for a restart
(`u=1`) with advancing `seq`. Sequences may skip. As a local freshness
guard, compare engine `cts` and service `ts` separately. Neither may
regress or disappear once observed. Equal timestamps are possible.
Stale images preserve the prior baseline and its authority status. A
conflicting advancing delta invalidates reconstruction.

Level one can repeat an unchanged update ID after inactivity. An identical
repeat can advance the ordering metadata. Changed levels conflict unless
an advancing restart establishes a new image. A fresh generation starts
without the old baseline. Full-depth deltas follow the separate rule above.

## Bridges and checksums

[REST recovery](../recovery/README.md) owns acquisition, backing buffers and
retry limits. `Stream::recover` opens an exclusive attempt in the current
generation. `begin_rest`, `advance` and `finish` support an image arriving
before the matching update. Each step can borrow a different frame owner.
The book and baseline stay private until all buffered updates pass.

`bridge` borrows the stream exclusively. Retain complete frames in arrival
order within the configured count and bytes, including raw payload length,
decoded row capacity and buffer slots. The caller owns the backing bytes.
Poll using monotonic time even when idle. Expiry, overflow, interrupted
attempts and failed replay invalidate the attempt. Use `confirm` for a held
WebSocket image and linked update. For `reconcile`, supply a complete,
successful REST image with the actual request limit and bound context.
Only the listed route pairs can rebind after instrument, market, units,
scales, contract, revision and limit checks. No request or retry is issued.

[OKX retired books checksums in June 2026](https://www.okx.com/docs-v5/log_en/#2026-06-23).
The zero-sized `Current` policy accepts absent or zero placeholders and
rejects unexpected nonzero values. It builds no checksum index.
`HistoricalCrc` requires a supplied CRC on archived OKX books messages.
Only this policy holds exact native price and quantity text in price order.
It merges touched rows with the best 25 untouched levels per side, then
hashes the prospective best 25 bid and ask pairs in alternating order.
Only after a match and successful atomic mutation does it commit the
text edits and advance the baseline. This path has synthetic vector coverage.

## Verification

Run from the repository root with the B06 inventory available.

```sh
cargo test --locked -p marketforge-integrity
cargo test --locked -p marketforge-live --features integrity --test integrity
cases=$(mktemp)
python3 workshop/components/parsing/depth/oracle.py "$HOME/.local/share/marketforge/fixtures" > "$cases" &&
  cargo run --locked -p marketforge-integrity --example verify_integrity < "$cases"
rm "$cases"
```

[Scripted checks](tests/policies.rs) exercise bridges, isolation, deadlines,
three stores, CRC vectors generated independently with Python zlib and
1,000 validated updates. [Offline replay](examples/verify_integrity.rs)
uses a BTreeBook with native units, both scales 8, revision 1 and Current.
The D02 oracle pins matrices, manifests, payloads and XML. Replay checks
connection paths, ordinal order, 597 adjacent links and 1,434 frames across
182 variants. It checks retained states against the independent level values.

| Frame outcome | Count |
|---|---:|
| Valid within image coverage | 287 |
| Monotonic-only unverified | 25 |
| Independent observations | 572 |
| REST images without proof of a matching update | 28 |
| Deltas lacking a synchronized image | 240 |
| First edit outside image coverage | 37 |
| Later messages blocked after coverage failure | 245 |

No authentic REST bridge was established. The eight Bitget and twelve
Gate RPI gaps in [D02](../parsing/depth/README.md) remain unverified.
