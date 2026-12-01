# Depth feed resolution and microstructure statistics

Date: 2026-11-27  
Project: MarketForge  
Status: Research and architecture note

## Core observation

Market participants can place, modify, and cancel orders between published depth updates.

Three different things must be distinguished:

1. **Market activity:** what happens inside the exchange.
2. **Feed publication:** what the exchange exposes through a particular data channel.
3. **Local sampling:** what our software retains or calculates from that channel.

Processing every received message prevents additional information loss from our own sampling. It cannot recover intermediate changes that the exchange has already combined or omitted.

**A complete recording of a feed is not necessarily a complete recording of market activity.**

## Why this matters

Suppose a feed publishes resulting depth every 200 ms. This is an illustrative interval, not a universal Binance specification.

At one price level:

| Time | What happens | Displayed quantity |
| --- | --- | ---: |
| 0 ms | Published observation | 10 |
| 40 ms | Another 20 units appear | 30 |
| 90 ms | Those 20 units disappear | 10 |
| 200 ms | Next published observation | 10 |

Our observed quantities can be `10 → 10`, while the underlying path was `10 → 30 → 10`.

The feed might still report that the price level was updated, but its final quantity does not reveal the entire sequence.

A previously empty level could also become occupied and empty again entirely between publications.

**No observed change does not mean no underlying activity.**

## Consequences for statistics

- **Liquidity additions and removals:** offsetting changes inside a publication interval can disappear from the recorded quantity changes.
- **Level lifetimes:** these describe observed occupancy episodes at a price, not the lifetimes of individual orders.
- **Missed episodes:** short-lived levels may never appear in the feed.
- **Merged episodes:** a level can empty and refill between updates while appearing continuously occupied.
- **Cancellation estimates:** a depth reduction can include executions, cancellations, and other changes combined within the interval. Trade data helps, but does not generally identify every hidden addition and cancellation.
- **Cross-exchange comparisons:** a faster feed may show more churn simply because it exposes more intermediate changes.
- **Timestamps:** microsecond timestamp precision does not guarantee microsecond event coverage.
- **Time-weighted depth:** missing intermediate states can distort estimated average depth and occupancy in either direction.

The reported 1.4-second median also concerned levels that both appeared and disappeared within the same minute. That selection excludes longer or unfinished episodes. Feed resolution introduces a separate measurement limitation.

## Binance reference

These are documented **Spot** feed options as checked on 2026-11-27. Verify the exact product, channel, and historical period before applying them to a dataset.

| Feed | Documented publication interval |
| --- | --- |
| JSON diff-depth | 100 ms or 1,000 ms |
| SBE diff-depth | 20 ms |
| SBE top-20 depth snapshots | 50 ms |

The SBE market-data documentation requires an Ed25519 API key and states that no additional API-key permissions are necessary for public market data.

Order-entry interfaces have separate limits. Participants do not need to wait for a public depth update before changing their orders.

Binance also advertises higher trading limits for institutional clients. That does not establish access to every internal order-book event.

**A faster feed or a different protocol does not automatically provide individual-order data.**

Sources:

- [Binance Spot JSON streams](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md)
- [Binance Spot SBE streams](https://developers.binance.com/docs/binance-spot-api-docs/sbe-market-data-streams)
- [Binance FIX interfaces](https://github.com/binance/binance-spot-api-docs/blob/master/fix-api.md)
- [Binance API and institutional services](https://www.binance.com/en/binance-api)

## Implications for MarketForge

- [ ] **Record feed semantics.** Preserve exchange, instrument, channel, depth coverage, advertised cadence, timestamp meanings, and whether messages contain snapshots, resulting quantities, or individual events.
- [ ] **Retain raw messages.** Preserve exchange timestamps, local receipt timestamps, update IDs, and native message boundaries.
- [ ] **Process native batches atomically.** Apply all price-level changes in a message before calculating book-state features. Do not treat intermediate states created by iterating through message rows as observed market states.
- [ ] **Separate processing from output frequency.** Update statistics from every available message, then emit features at the desired interval.
- [ ] **Use accurate feature names.** Distinguish observed depth increases, observed reductions, executed volume, estimated cancellations, and observed level episodes.
- [ ] **Track continuity and visibility.** Flag gaps, reconnects, resets, unknown startup ages, and levels entering or leaving the feed’s depth coverage. These must not silently become births, deaths, or cancellations.
- [ ] **Preserve venue identity.** Normalize units while keeping each venue’s feed characteristics and timing available for comparison.
- [ ] **Keep timing assumptions explicit.** Trade/depth alignment and cross-exchange ordering must not imply precision or information availability that the feeds cannot support.

## First research experiment

Using the finest available feed, compare:

1. Statistics updated from every delivered message and emitted once per second.
2. Statistics calculated only from one-second depth snapshots.
3. The same statistics after deliberately reducing the observation frequency.

Measure changes in observed churn, level lifetimes, replenishment, and depth estimates.

This quantifies the additional information lost through our sampling choices. It cannot reveal events already missing from the finest source.

Where possible, record different feed options simultaneously for the same instrument and compare them.

## Question to resolve before interpreting results

For each dataset:

**Which market events could occur without becoming distinguishable in this feed?**

That answer determines what our microstructure statistics can legitimately describe.
