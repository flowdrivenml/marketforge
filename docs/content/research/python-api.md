# Python dataset API

The public classes are exported from `forge.datasets`. Open a known filesystem artifact or discover a catalog of primary files. Select a logical member before reading a single stream from a combined file. Start with [Python setup](getting-started.md) and the [notebooks](notebooks.md) for complete workflows. The partition and query handles below are returned by these interfaces.

## Open a research project

`Research.discover(root=...)` lists local projects and discovery issues.
Use a full project UUID or a unique name with `Research.open`. Pass a checkout
directory as `root` or work inside the checkout, including a project's
`notebooks` directory. Add `notebook="draft.ipynb"` to read that project's
notebook metadata explicitly. Opening reads the validated configuration
without executing cells, creating directories or connecting to a registry.
It works without the scientific packages.

To try the [project notebook](../examples/notebooks/research_project.ipynb),
use a disposable checkout with the [Lab environment](getting-started.md).
Run `mf research init liquidity` at its root. With a fresh, unused
`example` directory name, prepare the synthetic publication from that root.

```python
from pathlib import Path
from docs.content.examples.notebooks.dataset_fixtures import build

build(Path("example"))
```

Open the notebook and run its cells. The project keeps its UUID if moved
within the research workspace. Inspect `project.directory`, `project.configuration`
and `project.experiments` for the project path, settings and proposed
experiment destination. The optional `data_root` configures `project.market`
discovery. Relative input paths always start at the checkout root.

`project.select(path, request)` requires a committed local publication or
primary file with one matching member. Supply a `StreamRequest` with
`stream_id` and `kind` (`trades` or `depth`). An optional `instrument_id`
requires its `instrument_namespace`. A supplied `fingerprint` must match.
Ambiguous streams, staging files and missing membership evidence fail.
Use integer nanoseconds for inclusive `start` and exclusive `end`.
The default clock is `event_timestamp_ns`. Choose `time_field="system_timestamp_ns"`
for system time. In the example only the first trade falls inside the
interval, even though the file also contains depth and a later trade.

Dataset reads require the scientific packages. Inspect `rows.membership`,
use `rows.head(10, columns=["instrument_id"])` for a bounded Polars preview,
or iterate `rows.batches(columns=["trade"], batch_size=1024)` for Arrow
batches with exact decimals. Both enforce the request after projection
columns are chosen. An empty interval result is valid.

For configured registry access, explicitly await
`project.select_registered(source, request)`. Import `RegisteredSource`
from `forge.lab` and specify the expected registry UUID as `registry`,
`environment` as `testing` or `production`, and exactly one `publication_id`,
`file_id` or complete indexed `output_ref`. An unavailable or mismatched
reference fails without substituting another source.

## Preserve a local experiment result

Use `forge.lab.tracking` when you decide to save an experiment. A snapshot
is **unregistered**. It makes no database calls, executes no notebook and
does not establish that the experiment can be reproduced.

With the [project example](#open-a-research-project) above, prepare the
result before changing any inputs. Save the UUID and retain the prepared
request for retries.

```python
from uuid import uuid4
from forge.lab.tracking import Metric, inspect, prepare, publish

run_id = uuid4()
request = prepare(
    project,
    run_id,
    parameters={"preview_limit": 10},
    metrics={
        "rows": Metric(value=preview.height, meaning="Rows in the preview", unit="rows"),
    },
    inputs=[rows],
)
saved = publish(project, request)
print(saved.directory, saved.status)
print(inspect(project, run_id).changes)
```

- `prepare` reads evidence without writing files. Supply named scalar
  parameters and numeric metrics with meaning and unit. Use integers or
  `Decimal` for exact values. Values retain a type tag and text
  representation. Nonfinite numbers are rejected.
- If your calculation uses project helpers, add
  `source_files=["src/model.py", "src/signals/filter.py"]` to `prepare`
  with your actual filenames. Use distinct project-relative paths under
  `src/` with forward slashes and no links or traversal. Forge fingerprints
  only the files you select. It neither imports nor copies them. Keep the
  source in version control. After publication, `inspect` reports changed,
  missing or unavailable helpers separately from damage to the saved run.
- Pass `artifacts={"summary.csv": Path("summary.csv")}` to copy a regular
  file on publication. Relative artifact sources start at the current
  working directory. Use simple filenames starting with a letter or digit.
  Links, traversal and case-insensitive collisions are refused. Include
  only non-secret data that you have chosen to preserve.
- The manifest binds project configuration by digest and fingerprints the
  notebook if you opened it explicitly. It records input requests and
  observed membership. For local inputs inside the checkout or configured
  data root, preparation hashes the current manifest and selected stream
  files. This can read substantial data. These hashes describe preparation
  time. They cannot prove which bytes an earlier calculation used.
  Registered references are recorded without reconnecting.
- `publish` stages copies and commits the whole directory exclusively at
  `workspace/experiments/<project UUID>/runs/<run UUID>/`. This requires
  a Linux filesystem and libc supporting `renameat2` with no replacement.
  Retry with the same prepared request if the response is interrupted.
  An identical result returns the original creation metadata. A conflict
  or damaged destination fails without overwriting it.
- `inspect` verifies the manifest and artifacts. Read the recorded result
  from `saved.manifest["result"]`. The `changes` tuple reports altered,
  missing or unavailable external files and unchecked registry references
  separately from snapshot corruption. The integrity checks detect damage
  but do not authenticate the author.

Preparation, publication, listing and inspection validate the same
version 1 declarations. A matching digest alone cannot establish that
a metric is numeric or a recorded stream matches the request. Each input
must retain exactly one source, the complete request and its membership
evidence. Observed file timestamps and counts can cover more than the
requested window. Unknown counts stay unknown. Keep tagged scalar text
unchanged, including Decimal trailing zeros and signed zeros.

### Discover local snapshots

`forge.lab.tracking.discover(project, *, offset=0, limit=25)` returns
a page of summaries and individual issues. Use the same `Research`
handle as for publication. The summary includes the run UUID, creation
time in Unix nanoseconds, manifest digest, metric and artifact counts
and unregistered status.

```python
from forge.lab.tracking import discover

page = discover(project)
for summary in page.summaries:
    print(summary.run_id, summary.metrics, summary.artifacts)
print(page.issues, page.next_offset, page.truncated)
```

The reader considers at most 4096 directory entries per scan, ignores
private staging names and sorts the remaining candidates by name.
Offsets count candidates including issues. Pass `next_offset` as
`offset` until it is `None`. Choose a limit from 1 to 100. If `truncated`
is true, the pages cover only the scanned subset. Concurrent changes
can shift entries between pages.

Listing reads bounded manifests without hashing artifacts or source
data. Use `inspect(project, summary.run_id)` to verify a run again from
disk, including all saved artifacts. The [CLI](getting-started.md#find-a-saved-result)
offers the same operations with version 1 JSON via `mf --json`.

## MarketData

```python
MarketData(*, root: str | Path | None = None, data_root: str | Path | None = None)
open(path: str | Path, *, allow_staging: bool = False,
     metadata_only: bool = False, strict: bool = False) -> Dataset
discover(*, scope: str = "committed", include_staging: bool = False,
         registry_records: Iterable[Mapping[str, Any]] = (),
         registry_context: str | None = None, metadata_only: bool = False) -> DatasetCatalog
datasets(*, include_tests: bool = False, include_staging: bool = False) -> pl.DataFrame
```

`root` and `data_root` use Forge path resolution. A relative `open` path resolves against the project root. Opening a publication directory groups its manifest-backed files under one handle. Open a primary Parquet path, or select a catalog entry, for file-scoped inspection. A missing path raises `FileNotFoundError`. A non-primary or unreadable manifest member raises `ValueError` when Forge can classify the failure. Staging paths require explicit opt-in.

`discover` supports `committed`, `tests`, and `all` and orders entries by path. Manifest validation, Parquet footers, and, where required, projected provenance columns establish file and stream metadata. Unreadable artifacts and unsupported versions appear in `catalog.diagnostics`. Bare Parquet can be discovered with missing-identity diagnostics. To include registry IDs, supply file summaries with distinct absolute `storage_path` values and a nonempty `registry_context`. Discovery does not connect to PostgreSQL. Invalid scope or registry arguments raise `ValueError`. `datasets` returns the corresponding discovery summary table.

```python
from forge.datasets import MarketData

catalog = MarketData().discover()
print(catalog.overview())
```

### Registry access

```python
await market.find_registered(*, testing=False, **filters) -> dict[str, Any]
await market.open_registered(*, publication_id: int | None = None,
                             file_id: int | None = None, output_ref: str | None = None,
                             testing: bool = False) -> Dataset
```

These asynchronous methods require a configured PostgreSQL registry. The default selects production. Browse returns a metadata page containing `publications`, `offset`, `limit`, and `has_more`. Available filters include `operation`, `exchange`, `instrument` (native symbol), `instrument_type`, `market_category`, `data_type`, `start`, `end`, `status`, `target_quote`, and `search`. Registry time bounds are integer Unix nanoseconds. Use `sort` and `order` as described in the [CLI reference](../reference/cli/datasets.md). The page defaults to 50 entries with offset zero.

Opening requires exactly one identity. A publication or indexed conversion can resolve several physical files. A primary-file ID selects one file. An invalid identity combination, unavailable record, missing file, or inconsistent evidence can raise a Forge error. A connection or credential failure also prevents browsing or opening. Use the environment that produced the reference. For a complete example, see [registry discovery](discovery.md#browse-a-registry).

## DatasetCatalog

A catalog supports iteration, length, integer indexing, and slicing. An integer index yields a `Dataset`. Slicing retains catalog context. `first() -> Dataset` returns the first entry or raises `ValueError` on an empty catalog. `get(reference: int | str | Path) -> Dataset` matches a registry primary-file ID, exact file path, or supplied output reference and requires a unique match. `one() -> Dataset` raises `ValueError` unless exactly one file matches. `records() -> list[dict[str, object]]` returns file metadata records. `summary() -> pl.DataFrame` returns a display table, and `overview() -> dict[str, Any]` includes aggregate metadata and diagnostics.

```python
Text = str | Sequence[str]
IDs = int | Sequence[int]
Moment = int | str | datetime
Paths = str | Path | Sequence[str | Path]

find(
    *,
    exchange: Text | None = None, symbol: Text | None = None,
    symbol_match: Literal["exact", "contains"] = "exact",
    instrument_id: IDs | None = None, instrument_namespace: Text | None = None,
    instrument_type: Text | None = None, market_category: Text | None = None,
    data_type: Text | None = None, stream_id: Text | None = None,
    fingerprint: Text | None = None, operation: Text | None = None,
    publication_id: IDs | None = None, publication_path: Paths | None = None,
    engine_publication_id: int | Text | None = None, dataset_id: IDs | None = None,
    path: Paths | None = None, min_rows: int | None = None, max_rows: int | None = None,
    min_bytes: int | None = None, max_bytes: int | None = None,
    start: Moment | None = None, end: Moment | None = None,
    interval: Literal["overlap", "envelope_contained"] = "overlap",
    status: Text | None = None, integrity: Text | None = None,
    output_ref: Text | None = None, target_quote: Text | None = None,
    sort: Literal["time", "path"] | None = None,
    order: Literal["asc", "desc"] | None = None,
) -> DatasetCatalog
```

Filters compose with AND. Alternatives within one filter compose with OR. Market selectors must match the same membership inside a candidate file. File-size and row-count filters apply to complete primary files. Time filters use observed metadata envelopes with a half-open query interval. Unknown endpoints cannot establish a match. Neither interval mode establishes continuous coverage. A file can match several logical streams. Finding a file does not change which rows a `Dataset` reads. Registry publication, Engine publication and file dataset IDs have separate namespaces.

```python
files = catalog.find(exchange="bybit", symbol="BTCUSDT",
                     instrument_type="perpetual", data_type="trades")
```

## Dataset and Stream

```python
Dataset.files -> tuple[Path, ...]
Dataset.info() -> dict[str, Any]
Dataset.discovery_fields() -> dict[str, Any]
Dataset.lineage() -> dict[str, Any]
Dataset.streams() -> pl.DataFrame
Dataset.select(*, stream_id: str | None = None, exchange: str | None = None,
               symbol: str | None = None, kind: str | None = None,
               fingerprint: str | None = None, instrument_id: int | None = None,
               instrument_type: str | None = None,
               market_category: str | None = None) -> Stream
Dataset.trades(**filters: Any) -> Stream
Dataset.depth(**filters: Any) -> Stream
Stream.info() -> dict[str, Any]
Stream.membership() -> dict[str, object]
```

`info` reports metadata, including observed extents and their evidence. `streams` lists verified memberships. `select` requires exactly one logical stream and raises `ValueError` for zero or competing matches. `trades` calls the trade-kind selector. `depth` calls the depth-kind selector. `files` lists paths in physical order. `discovery_fields` provides the compact identity-first representation used in the catalog. `lineage` reads recorded manifest provenance and raises `ValueError` if an expected manifest hash changed. It reports unavailable lineage for a standalone file. `Stream.membership()` exposes identity and selection evidence. Logical stream counters may be unavailable when evidence does not establish them. An observed envelope or row count does not imply source continuity.

```python
trade_stream = publication.select(stream_id=stream_id)
print(trade_stream.info())
```

## Record readers

The following methods are shared by `Dataset`, `Stream`, physical partitions, and query selections.

```python
schema() -> pa.Schema
head(n: int = 10, *, columns: Sequence[str] | None = None,
     start: Moment | None = None, end: Moment | None = None,
     time_field: str = "event_timestamp_ns",
     input_rows: int | None = None) -> pl.DataFrame
batches(*, columns: Sequence[str] | None = None, batch_size: int = 65_536,
        start: Moment | None = None, end: Moment | None = None,
        time_field: str = "event_timestamp_ns",
        input_rows: int | None = None, bounded: bool = False) -> Iterator[pa.RecordBatch]
scan(*, columns: Sequence[str] | None = None, start: Moment | None = None,
     end: Moment | None = None,
     time_field: str = "event_timestamp_ns") -> pl.LazyFrame
```

Use Arrow batches when preserving typed Decimal256 and nanosecond values. `head` represents Decimal256 as exact strings, including in nested data. `scan` requires an explicitly compatible projection when the schema includes unsupported Decimal256 columns. Time bounds are inclusive start and exclusive end, and accept Unix nanosecond integers, ISO strings and aware datetimes. Use integer or ISO nanosecond bounds for sub-microsecond precision. Projected columns must exist. Timestamp and column constraints raise `ValueError` when rejected by Forge. Parquet readers can also raise I/O or backend errors.

`n` limits matching preview rows delivered to the caller. `input_rows` limits the physical prefix inspected before row predicates. `batch_size` is an Arrow batch row limit. These limits do not cap byte I/O. Readers traverse physical order, including causal order where applicable. `bounded=True` selects sequential batch iteration for filtered Arrow reads. To cap the pre-filter row prefix, also set `input_rows`. Explicit row-group selections support `head` and `batches`. Calling `scan` on them raises `ValueError`. Lazy collection uses Polars and follows the requested query plan. A selected stream applies its membership predicate. A plain file handle reads all member streams.

```python
for batch in trade_stream.batches(columns=["event_timestamp_ns"], batch_size=512, input_rows=10_000):
    print(batch.schema)
    break
```

## Inspection helpers

```python
from forge.lab.inspection import compare, inspect
# inspect(target: Dataset | Stream | str | Path) -> Inspection
# compare(*targets: Dataset | Stream) -> dict[str, object]
```

`Inspection.schema()` returns the Arrow schema. `columns()`, `row_groups()`, and `timestamps()` return lists of metadata records. `summary() -> dict[str, object]` combines inspection evidence. `profile(columns: Sequence[str], *, input_rows: int = 1000) -> dict[str, object]` reads a physical prefix and reports sampled values. Sampling limits do not establish properties of unread rows. `compare` compares artifact metadata, including schema and time evidence, without a row-by-row diff.

```python
view = inspect(trade_stream)
print(view.timestamps())
```

## PhysicalPartition

```python
Dataset.partitions() -> tuple[PhysicalPartition, ...]
Dataset.partition(reference: str) -> PhysicalPartition
PhysicalPartition.reference: str
PhysicalPartition.info() -> dict[str, object]
PhysicalPartition.extent() -> tuple[int | None, int | None]
PhysicalPartition.row_groups() -> list[dict[str, object]]
PhysicalPartition.row_group(index: int, *, file: int = 1) -> Selection
PhysicalPartition.select_row_groups(indices: Sequence[int], *, file: int = 1) -> Selection
```

Use a locator returned by the current handle. File positions start at one within a partition. Row-group indices start at zero. An unknown partition, invalid file or group, or empty group selection raises `ValueError`. Counts, sizes, and any observed timestamp bounds are footer metadata. `extent()` can return unknown bounds.

```python
part = publication.partition(partition_reference)
display(part.row_group(0).head(5, columns=["event_timestamp_ns"]))
```

See [partitions and row groups](partitions.md) for locator and scope examples.

## Query selections

```python
Dataset.query(*, data_type: str | None = None, instrument_id: int | None = None,
              stream_id: str | None = None,
              partition: str | Sequence[str] | None = None) -> Selection
Selection.explain(*, start: Moment | None = None, end: Moment | None = None,
                  columns: Sequence[str] | None = None) -> dict[str, object]
```

A query retains physical order and can filter multiple streams. Use `trades` or `depth` for an event-kind predicate. Use a positive signed-64-bit historical instrument ID or exact stream ID from the stream table. A partition list retains manifest file order. Invalid locators, unsupported event-kind selection, or missing predicate columns raise `ValueError`.

A kind-specific Arrow read omits the other kind's nested payload by default. A lazy query defaults to compatible columns. `explain()` shows predicates, projection, and candidate row groups using event time for its bounds. It does not execute a read or measure I/O. See [querying market data](querying.md) and [precision and projections](arrow-polars.md).

```python
query = publication.query(data_type="depth", partition=partition_reference)
display(query.explain(columns=["event_timestamp_ns"]))
```
