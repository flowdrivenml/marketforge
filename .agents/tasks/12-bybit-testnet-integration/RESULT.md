# Batch 12 result — G05 §A and public verification

## Timing repeat — 2026-12-17 UTC

**Both clock assessments failed.** At clean source `4d0e5a2ea216bff7bba23a8a5c1448bfe099166d`
one [public capture](PUBLIC-SPOT.md) completed with exit 0. Same designated
5G-named Wi-Fi and default route, PT access point, same regional basis as
below. No independent proof of cellular backhaul. The three current
documentation snapshots retained minutes earlier matched the pinned
files byte for byte. Two unsigned Testnet GETs, fresh connections,
1,001,156,974 ns gap, no retries. Both HTTP 200 and retCode 0.

| Route | Envelope UTC | Setup ns | Headers ns | Body ns | Request ns | Cold ns |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Time | 00:27:24.696 | 109139287 | 736712775 | 34711 | 736747486 | 845886773 |
| Spot | 00:27:26.284 | 32424404 | 519930272 | 32592 | 519962864 | 552387268 |

Server timeNano `1797467244696136096` agreed with seconds, microseconds
and envelope milliseconds. Both deltas were zero. Both durations exceeded
500 ms and both uncertainties were null. Setup alone cannot explain this
failure. Time to headers includes local scheduling and transport.
One sample cannot identify the cause.

BTCUSDT spot Trading, BTC base precision 0.000001, USDT quote precision
0.0000001, tick 0.1 USDT, minimum 5 USDT, limit and market maxima each
10 BTC. All checked terms matched the earlier sample. Review expired at
capture completion, 00:27:26 UTC. No private capability follows.

### Timing evidence

Retained under `~/.local/share/marketforge/evidence/g05-timing-20261217-crBQadat`.
Run `sha256sum -c SHA256SUMS`, `./bybit_public --replay observation` and
`python3 independent.py .` there. All passed.

~~~text
fed7c6ce17d98c2b014ff280647f56d4f8eacac16aefbbb4db33699683282293  bybit_public
fde916b437b1f5873455bd415d2f569e4c2234810b5046f46b3b13a38aa787fe  observation/report.json
7cd4e3114229e0672ce314a14f58621b63a3568fce9ca176ebe4db83fd672258  observation/spot.json
1a508618a962cf58318855bd1b0621214fc146fbe307e774a5c3e325cf60b110  observation/time.json
~~~

## Public Testnet observation — 2026-12-17

**BTCUSDT spot was Trading. The G01 clock sample did not qualify.**
This is an isolated point-in-time public read under [PUBLIC-SPOT](PUBLIC-SPOT.md).
The [register](CAPABILITIES.md#public-observation) does not extend it to
any account or order route. G05-B remains separately gated.

Baseline `1094d7d68d9a3630c9335eaa79ba3860bc8187e1`. Checked and applied
`marketforge-g05-bybit-public.patch` (SHA-256
`018ed54432be1181bd9871a0525c29fbbbeac6d939513a0f4c74016cfe8a0634`).
Reviewed and corrected implementation `a37702b2fdd74feb16b0433ff5207b7fab9394d4`
was the clean source at observation. The authorized default Wi-Fi route
was unchanged immediately before launch. The associated access point
advertised PT and the local timezone was Europe/Lisbon. The Bybit V5
guide assigns an EEA override for mainnet only. Used the documented global
Testnet host on the designated 5G-named connection. No egress geolocation
or cellular access technology was independently established.

### Public results

Two unsigned GETs to `https://api-testnet.bybit.com` on fresh connections,
one attempt each. No retries, redirects, proxy changes or alternate hosts.
Both returned HTTP 200, retCode 0 and retMsg OK. Exit code 0 indicates
complete structural capture. No transport error or HTTP denial occurred.

| Route | Local send UTC on 2026-12-17 | Envelope UTC | Elapsed | Bytes |
| --- | --- | --- | ---: | ---: |
| `/v5/market/time` | 00:16:19.088 | 00:16:19.795 | 826.735581 ms | 165 |
| `/v5/market/instruments-info?category=spot&symbol=BTCUSDT` | 00:16:20.916 | 00:16:21.393 | 565.143713 ms | 634 |

Server time was `1797466579` seconds, `1797466579795536` microseconds,
`1797466579795536963` nanoseconds and envelope `1797466579795` ms.
The millisecond delta was zero. RTT exceeded G01's 500 ms ceiling.
Qualification was false and uncertainty unavailable. This sample provides
no usable clock for a later request. The public listing check was permitted
because the clock body was structurally valid.

Exactly one spot row, BTCUSDT, BTC base, USDT quote, Trading, no continuation.
Reported base precision `0.000001`, quote precision `0.0000001`, tick
`0.1`, minimum order amount `5` USDT, maximum limit and market quantities
`10` BTC each. See [review](REVIEW.md#public-observation-review) for
deprecated fields, synthetic differences and expiry.

### Retained evidence and replay

Local directory outside Git
`~/.local/share/marketforge/evidence/g05-public-20261217-2QegkINi`.
From that directory run `sha256sum --check SHA256SUMS`,
`./bybit_public --replay observation` and `python3 independent.py .`.
Replay returned report_matched true. Independent Python hashing and
parsing confirmed both bodies, status fields, clock calculations,
instrument and decimals. The following independently recorded SHA-256
values anchor the local files.

| File | SHA-256 |
| --- | --- |
| bybit_public | `e3098d800f48e6785428127d14b3a1874e72d6736fc73bb775be21be04a1111e` |
| observation/report.json | `249a7392bd7856ecfe6e15dfbd82a4cccef8467f049d99250d256bf3b328e68d` |
| observation/time.json | `d57c5b43bfd07d16eff8c089d6bab69aba73dd6a7ce6e251360062cf1febbe49` |
| observation/spot.json | `0089fc9b8f3216336d5d945e38f0373c46f2f263af11c056c633ee5aec97825b` |

### Verification

Locked debug and release each passed eight HTTP-only example tests.
Auth library and integration counts in each profile were 3 without
features, 18 HTTP, 37 WebSocket, 51 HTTP plus WebSocket, 10 orders,
42 orders plus HTTP, 69 orders plus WebSocket and 89 all features.
No disabled configuration included execution or numerical in the
normal/build graph. The example requires HTTP and failed compilation
without it as expected. Built release with only HTTP. Rustfmt, scoped
warnings-denied Clippy, local links and Git whitespace checks passed.
No extended lifecycle campaign. No account, credentials, private
session, orders, funds or production resources were used.

## Source evidence proposal alongside 11.8

[Independent-source manifest v2](SOURCE-MANIFEST.md) at `2f943b54`
extends the [ownership draft](SOURCE-OWNERSHIP.md) with a versioned
schedule, immutable session references, authority checks, synthetic
trace expectations and resource budgets. Design only. No schema reader,
multisource runtime or exchange access. G05-B remains gated.

## Ownership review alongside 11.4

Reviewed the [source ownership amendment](SOURCE-OWNERSHIP.md) on local
main against `dfdc2cb6` and settled G04 `7fe9f141`. Supplied patch SHA-256
`a09905f1324cd56980d47f6e7dd23b3d3d361a3d8b08cf4e48b521870c7d97b9`.
The architect performed independent read-only review before and after
integration. The coordinator applied the checked documentation patch,
refined its contracts and verified local references. The other three
parallel reviewers examined G04 correctness and conformance. See
[Batch 11.4](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#corrective-revision-114)
for the shared verification matrix and single-owner measurements.

The [register](CAPABILITIES.md) now records spot and option Trade WS
cancellation preparation separately from wire evidence. Verified
the helper and budget test in [orders.rs](../../../workshop/components/connectivity/auth/tests/orders.rs).
Rechecked the existing synthetic manifest and its 89-byte payload.
No source table, lease, multi-lane harness, capture or new dependency was
implemented. No ownership cost or native capability has been measured.
The amendment remains a proposal and §B remains gated.

Offline review completed 2026-12-16 on local main. Input
`265f93664fa796dd40b30de32dd262556ced393b`. Reviewed the supplied
contract after git apply --check and application. Patch SHA-256
`c2f1d12c20b60006e01925d38f5bf95f4e6f9e074acfe35b7c910d0b85523089`.
The [evidence contract](G05-A.md) and [fixture and capability register](CAPABILITIES.md)
are the deliverables. [Review and entry decision](REVIEW.md).

- Reviewed the repository's synthetic, public and historical inputs and
  official V5 documentation. No admitted native private captures. No
  Testnet account, permissions, listings, latency or financial effect
  verified. No credential access or exchange operations.
- Checked the example's JSON against the exact literal in the pinned
  source. SHA-256 of the UTF-8 bytes between JSON fences excluding the
  final newline is
  `c38337e2827f2d19cbb4e9dbb38c05c2d72270ce94ba30ba9dbead277d9a8b68`.
  Verified source and lockfile hashes against the baseline and checkout,
  payload length 89 and payload digest, request, operation, success,
  venue and client IDs and separation of ACK from financial expectations.
  This was a consistency check without a native capture or new decoder.
- [Batch 11.3](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#corrective-revision-113)
  at `83b8783c4798b5b07651a721baec0bf7d590753e` supplied the settled
  source for F1–F6. Both locked profiles passed 61 execution contract cases,
  plus 10, 32 and 61 auth cases with orders alone, HTTP and WS respectively.
  The combined all-feature run also selected the documented fixtures.
  Counts overlap. Multi-lane traces 1–4 remain design checks, without a
  runnable multi-owner adapter. Trace 5 passed in the G04 suite.
- Checked local document links and headings, Git whitespace and the
  existing documentation build. No generated or private fixture added.

**§B remains closed.** No G05 implementation, native session, OKX work
or Hyperliquid adoption. No orders were submitted or require cleanup.
