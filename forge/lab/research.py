"""Project-aware access to one exact MarketData stream."""

import os
import stat
from collections.abc import Iterator, Mapping, Sequence
from contextlib import ExitStack
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, Any, Literal, Self
from uuid import UUID

from pydantic import BaseModel, ConfigDict, Field, StrictInt, model_validator

from forge.datasets import Dataset, MarketData, Stream
from forge.datasets.metadata import bounds
from forge.lab import projects
from forge.shared.paths import ProjectPaths

if TYPE_CHECKING:
    from forge.lab.optimization import Selection
    from forge.lab.tracking.registry import Connection


class Request(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True, revalidate_instances="always")


class RegisteredSource(Request):
    registry: UUID
    environment: Literal["testing", "production"]
    file_id: StrictInt | None = Field(default=None, gt=0, lt=2**63)
    publication_id: StrictInt | None = Field(default=None, gt=0, lt=2**63)
    output_ref: str | None = Field(default=None, pattern=r"^[a-f0-9]{64}$")

    @model_validator(mode="after")
    def one_reference(self) -> Self:
        if sum(x is not None for x in (self.file_id, self.publication_id, self.output_ref)) != 1:
            raise ValueError("Specify exactly one registered file, publication or output.")
        return self


class StreamRequest(Request):
    stream_id: str = Field(min_length=1)
    kind: Literal["trades", "depth"]
    instrument_id: StrictInt | None = None
    instrument_namespace: str | None = Field(default=None, min_length=1)
    fingerprint: str | None = Field(default=None, min_length=1)
    start: StrictInt | None = None
    end: StrictInt | None = None
    time_field: Literal["event_timestamp_ns", "system_timestamp_ns"] = "event_timestamp_ns"

    @model_validator(mode="after")
    def check_scope(self) -> Self:
        bounds(self.start, self.end)
        if self.instrument_id is not None and self.instrument_namespace is None:
            raise ValueError("An instrument ID requires its namespace.")
        return self


@dataclass(frozen=True)
class ResearchRows:
    """Expose the selected stream only through reads with the original interval."""

    source: Path | RegisteredSource
    request: StreamRequest
    _stream: Stream

    @property
    def membership(self) -> dict[str, object]:
        return self._stream.membership()

    def head(
        self, n: int = 10, *, columns: Sequence[str] | None = None, input_rows: int | None = None
    ) -> Any:
        r = self.request
        return self._stream.head(
            n,
            columns=columns,
            input_rows=input_rows,
            start=r.start,
            end=r.end,
            time_field=r.time_field,
        )

    def batches(
        self, *, columns: Sequence[str] | None = None, batch_size: int = 65_536
    ) -> Iterator[Any]:
        r = self.request
        return self._stream.batches(
            columns=columns,
            batch_size=batch_size,
            start=r.start,
            end=r.end,
            time_field=r.time_field,
        )


def select_rows(
    dataset: Dataset, request: StreamRequest, ref: RegisteredSource | None = None
) -> ResearchRows:
    if (
        dataset.status not in ("committed", "complete")
        or dataset.publication_path is None
        or dataset.reason
        or dataset.metadata_scope
        not in {
            "registry file summary",
            "manifest / footer",
            "manifest / physical provenance",
            "publication grouping",
        }
    ):
        raise ValueError("Expected a committed publication with complete membership.")
    stream = dataset.select(
        stream_id=request.stream_id,
        kind=request.kind,
        instrument_id=request.instrument_id,
        fingerprint=request.fingerprint,
    )
    identity = stream.identity or {}
    if request.instrument_namespace is not None:
        namespace = identity.get("instrument_namespace") or dataset.instrument_namespace
        if namespace != request.instrument_namespace:
            raise ValueError("Instrument namespace unavailable or mismatched.")
    return ResearchRows(ref or dataset.path, request, stream)


class _Notebook(BaseModel):
    metadata: dict[str, Any]


def _metadata(project: projects.Project, name: str) -> dict[str, Any]:
    if name not in projects.notebooks(project):
        raise ValueError("Expected a project notebook filename.")
    with ExitStack() as stack:
        parent = projects.checked_directory(stack, project)
        folder = os.open("notebooks", os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=parent)
        stack.callback(os.close, folder)
        fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=folder)
        with os.fdopen(fd, "rb") as stream:
            if not stat.S_ISREG(os.fstat(fd).st_mode):
                raise ValueError("Expected a regular notebook.")
            return _Notebook.model_validate_json(stream.read()).metadata


@dataclass(frozen=True)
class Research:
    project: projects.Project
    paths: ProjectPaths
    configuration: Mapping[str, Any]
    notebook: Path | None
    notebook_metadata: Mapping[str, Any] | None

    @property
    def directory(self) -> Path:
        return self.project.directory

    @property
    def experiments(self) -> Path:
        return self.paths.root / "workspace/experiments" / self.project.id

    @classmethod
    def open(
        cls,
        selector: str,
        *,
        root: Path | None = None,
        data_root: Path | None = None,
        notebook: str | None = None,
    ) -> Self:
        paths = ProjectPaths.resolve(root=root, data_root=data_root)
        project = projects.resolve(paths, selector)
        metadata = _metadata(project, notebook) if notebook is not None else None
        path = project.directory / "notebooks" / notebook if notebook is not None else None
        return cls(project, paths, projects.configuration(project), path, metadata)

    @staticmethod
    def discover(*, root: Path | None = None) -> projects.Inventory:
        return projects.discover(ProjectPaths.resolve(root=root))

    @property
    def market(self) -> MarketData:
        return MarketData(root=self.paths.root, data_root=self.paths.data_root)

    def select(self, path: str | Path, request: StreamRequest) -> ResearchRows:
        scope = StreamRequest.model_validate(request)
        return select_rows(self.market.open(path, strict=True), scope)

    async def register_result(
        self,
        connection: "Connection",
        run_id: UUID,
        *,
        digest: str,
        environment: Mapping[str, str] | None = None,
        selection: "Selection | None" = None,
        reproduced_from: UUID | None = None,
    ) -> dict[str, Any]:
        """Register a previously published snapshot on an explicitly verified connection."""
        from forge.lab.tracking.registry import register

        return await register(
            connection,
            self,
            run_id,
            digest=digest,
            environment=environment,
            selection=selection,
            reproduced_from=reproduced_from,
        )

    async def select_registered(
        self, source: RegisteredSource, request: StreamRequest
    ) -> ResearchRows:
        ref = RegisteredSource.model_validate(source)
        scope = StreamRequest.model_validate(request)
        return select_rows(await open_source(self.market, ref), scope, ref)


async def open_source(market: MarketData, ref: RegisteredSource) -> Dataset:
    from forge.shared.database.connection import pinned_registry

    with pinned_registry(str(ref.registry)):
        dataset = await market.open_registered(
            testing=ref.environment == "testing",
            file_id=ref.file_id,
            publication_id=ref.publication_id,
            output_ref=ref.output_ref,
        )
    if (
        dataset.registry_context != f"{ref.environment}:{ref.registry}"
        or (ref.file_id is not None and dataset.dataset_id != ref.file_id)
        or (ref.publication_id is not None and dataset.publication_id != ref.publication_id)
        or (ref.output_ref is not None and dataset.output_ref != ref.output_ref)
    ):
        raise ValueError("Registry identity or source mismatch.")
    return dataset
