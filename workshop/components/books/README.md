# L2 order books

Select a concrete storage type at composition time. All three implement the
[D01 SDK capabilities](../../sdk/src/depth.rs) over borrowed or owned
[depth messages](../depth/README.md). Their production dependencies are the
SDK and the D01 message component.

| Type and parameters after context C | Construction | Lookup and traversal |
|---|---|---|
| `BTreeBook<C, P, Q, M, EMIT>` | `new(context)` | Separate dynamic standard maps. Logarithmic lookup and native price ranges |
| `DenseBook<C, P, Q, M, BITMAP, EMIT>` | `new(context, min, max, tick)` | Fixed inclusive tick grid per side. Direct addressing and linear or bitmap-assisted scans |
| `SortedVecBook<C, P, Q, M, BINARY, EMIT>` | `new(context, capacity_per_side)` | Fixed sorted vectors. Linear or binary search, direct extremities and ascending slices |

Use `BTreeBook::bounded(context, capacity_per_side)` to enforce final
occupancy with the same guard as the vector store. This leaves node
allocation dynamic. Inspect `context()` before opening a bound stream.
After a successful apply, `exchange_changes` can move the changes into
a private journal and recycle a cleared spare buffer. Supply an equally
sized spare to preserve preallocation on DenseBook.

The dense and sorted vector constructors are fallible. Prices and amounts default to `i64`,
metadata to `()`, and all static policy flags to `false`. A concrete consumer
can request just one SDK capability. See [focused examples](tests/stores.rs).

## Exact units and coverage

Bind a validated D01 context with the instrument, market, stream, specification
revision, price and quantity quanta and denomination. The book compares the
entire context on every message, including replacements. Keep the original
field settings when passing C01 integer units. Sparse keys must represent
positive whole ticks, with exact ordering, equality and hashing. Supply
instrument-aligned keys from the tick decoder. Dense keys may instead use
integer subunits with an explicit positive tick. Both grid endpoints and all
input prices must be aligned to the zero-origin grid. Dense supports signed
16, 32, 64 and 128-bit and unsigned 16, 32 and 64-bit prices.

Choose signed or unsigned 16, 32, 64 or 128-bit quantities independently.
Relative deltas are signed with matching width and quantum. A zero delta
leaves metadata untouched. Nonzero changes supply resulting metadata such
as order count. Metadata must implement Copy and Eq, plus Default for dense
storage. The last committed header preserves coverage, sequence and times.
Extra wire fields, integrity checks and recovery stay with the caller.

Snapshots establish financial coverage independently of capacity. Updates
require the same coverage and initialized state. Missing levels are unknown
outside coverage even when an allocated slot is zero. A full snapshot
asserts absence for every omitted price, including outside dense storage.
Out-of-span writes always fail. Use bounded coverage for partial images.
The physical `quantities(side)` slice cannot establish coverage by itself.
Use SDK queries for present, absent and unknown results and window completeness.

## Atomicity and memory

Validation visits each input once and stages only touched rows. The book
checks duplicate keys, arithmetic, units and final occupancy before commit.
Deletions free space before insertions even when inputs arrive in reverse
order. Ordinary updates never copy the full book. Snapshot replacement
discards the previous image after successful validation.

With `EMIT=true`, apply returns a borrowed slice of effective changes in
source order. Snapshots append removed old rows in bid then ask best-first
order. Removal means the row left retained state. Consult the new coverage
before interpreting it as known absence. Disabled emission returns unit and
skips snapshot differencing.

Dense preallocates quantities, metadata, optional occupancy words, duplicate
flags and a staging journal sized for both sides. Optional differences also
fit that bound. The sparse stores retain reusable validation scratch sized
by input batches. Vector capacity limits occupied levels per side, not input
row count. BTree nodes grow dynamically subject to available memory.

## Verification

Run the following from the repository root.

```sh
cargo test --locked -p marketforge-books
cargo tree --locked -p marketforge-books -e normal,build
```

[Shared contract verification](../../conformance/README.md) and
[benchmark workloads](../../benchmarking/README.md) are separate development
consumers. No comparative ranking is implied.
