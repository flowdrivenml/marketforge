# Batch 05 independent review

**Accepted after corrections.** Reviewers inspected implementations, regression cases and integration boundaries independently of their authors. Baseline `a2d608e9561cd4d4be09fb2f15ed72c9dcb510d7`. Integrated implementation `563b7d593f0aa58a7b795a9dc32b247d83a88e2e`.

| Scope | Initial revision | Required corrections and verification | Accepted at |
|---|---|---|---|
| C02 and C01 extension | `29452ab1` | REV-T1 in `trades/src/json.rs`. Conflicting Bitget row symbols and Binance aggregate REST market identifiers could pass under the wrong route. Validate each supplied identity before delivery. Reviewer confirmed seven trade cases, 770 captured observations and the expected REST rejection. | `be687c8c` |
| D02 and Live composition | `acbbb1d4` | REV-D1 in `parsing/depth/src/json.rs`. Reject explicit null control fields and mismatched market tags in Binance images. REV-D2 in `parsing/depth/src/lib.rs`. Check per-side image limits for both encodings, preserving larger update batches. Reviewer confirmed ten depth cases, the authentic Live test and the five-policy snapshot example. | `563b7d59` |
| D03–D05, D06 and bindings | `687d2e09` | REV-B1 in `conformance/src/books.rs` and `tests/books.rs`. The shared cases omitted count-only changes. Exercise changes, zero deltas and late rejection, including exact, best, range and top reads across all five policies. All eight integration tests passed on repeat. No storage correction required. | `ff53cb68` |
| D07 | `60f9ec28` | REV-M1 in `benchmarking/verify_books.py`. Inconsistent serialized allocation, throughput and percentile claims could qualify as repeats. Require valid phase traffic, retained byte balance, ordered percentiles and recomputed throughput. Reject duplicate run IDs. Reviewer confirmed both Python tests, independent serialized probes and benchmark compilation. | `d4a306e3` |

No unresolved required corrections. Review addresses observed variants only. The coordinator performed the final combined replay, guarded history test and timing runs. See [results](RESULT.md) for precise evidence boundaries and limitations.
