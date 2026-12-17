"""Reviewed registry inputs for a data-bound research notebook."""

import hashlib
import json
import re
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from typing import Any, Literal, Self, cast
from uuid import UUID

from pydantic import Field, StrictInt, model_validator

from forge.datasets import Dataset, MarketData, Stream
from forge.datasets.metadata import content
from forge.historical.archives.storage.files import disk
from forge.lab.projects import templates
from forge.lab.research import (
    RegisteredSource,
    Request,
    Research,
    ResearchRows,
    StreamRequest,
    open_source,
    select_rows,
)
from forge.shared.paths import ProjectPaths


class Member(Request):
    source: RegisteredSource
    publication: StrictInt | None
    request: StreamRequest
    exchange: str = Field(min_length=1)
    target_quote: str | None
    evidence: str


class Group(Request):
    """One exact logical selection across the files represented by one Data row."""

    members: tuple[Member, ...] = Field(min_length=1)

    @property
    def label(self) -> str:
        m = self.members[0]
        r = m.request
        location = (
            f"output {m.source.output_ref} → {m.target_quote}"
            if m.source.output_ref
            else f"publication {m.publication}"
        )
        if m.source.file_id:
            location += " files " + ", ".join(str(x.source.file_id) for x in self.members)
        instrument = (
            f" {r.instrument_namespace} #{r.instrument_id}" if r.instrument_id is not None else ""
        )
        fingerprint = f" {r.fingerprint}" if r.fingerprint else ""
        return f"{location} · {m.exchange}{instrument} · {r.stream_id} ({r.kind}){fingerprint}"

    def interval(self, *, start: int | None, end: int | None, time_field: str) -> Self:
        def narrow(member: Member) -> Member:
            r = member.request
            if (
                r.start is not None
                and (start is None or start < r.start)
                or r.end is not None
                and (end is None or end > r.end)
                or (r.start is not None or r.end is not None)
                and r.time_field != time_field
            ):
                raise ValueError("Cannot broaden the requested interval or change its clock.")
            updated = StreamRequest.model_validate(
                dict(r.model_dump(), start=start, end=end, time_field=time_field)
            )
            return member.model_copy(update={"request": updated})

        return self.model_copy(update={"members": tuple(map(narrow, self.members))})


class _Selection(Request):
    schema_version: Literal[1]
    groups: tuple[Group, ...] = Field(min_length=1)

    @model_validator(mode="after")
    def consistent(self) -> Self:
        if (
            len({(m.source.registry, m.source.environment) for g in self.groups for m in g.members})
            != 1
        ):
            raise ValueError("Select inputs from one registry and environment.")
        return self


class _NotebookInputs(Request):
    project: UUID
    selection: _Selection


def _member(ds: Dataset, ref: RegisteredSource, req: StreamRequest) -> tuple[Member, ResearchRows]:
    rows = select_rows(ds, req, ref)
    expected = "convert" if ref.output_ref else "merge" if ref.publication_id else "normalize"
    if ds.operation != expected or (ref.output_ref and not ds.target_quote):
        raise ValueError("Unexpected dataset operation or missing conversion target.")
    membership = rows.membership
    evidence = json.dumps(
        [
            ds.engine_publication_id,
            ds.manifest_sha256,
            ds.primary_file,
            ds.instrument_namespace,
            membership,
        ],
        sort_keys=True,
        allow_nan=False,
    )
    return Member.model_validate(
        dict(
            source=ref,
            publication=ds.publication_id,
            request=req,
            target_quote=ds.target_quote,
            exchange=membership.get("exchange"),
            evidence=hashlib.sha256(evidence.encode()).hexdigest(),
        )
    ), rows


def _request(ds: Dataset, stream: Stream, row: Mapping[str, Any]) -> StreamRequest:
    identity = stream.identity or {}
    ns = identity.get("instrument_namespace") or ds.instrument_namespace
    # Some converted publications only have an exchange stream and rank.
    # In that case the full membership is bound by its digest and the stream
    # must be unique without using an unqualified instrument number.
    return StreamRequest.model_validate(
        dict(
            stream_id=identity.get("stream_id"),
            kind=stream.kind,
            instrument_id=identity.get("instrument_id") if ns else None,
            instrument_namespace=ns,
            fingerprint=stream.fingerprint,
            start=row.get("requested_start_ns"),
            end=row.get("requested_end_ns"),
            time_field=row.get("time_field", "event_timestamp_ns"),
        )
    )


def _options(ds: Dataset, ref: RegisteredSource, row: Mapping[str, Any]) -> tuple[Member, ...]:
    if ref.file_id and (
        ds.publication_id != row["publication"] or ds.instrument_namespace != row["namespace"]
    ):
        raise ValueError("Unexpected primary file publication or namespace.")
    if ref.output_ref and ds.target_quote != row["target_quote"]:
        raise ValueError("Unexpected conversion target.")
    if row.get("operation", ds.operation) != ds.operation:
        raise ValueError("Unexpected operation.")
    if row.get("engine_publication") is not None and str(ds.engine_publication_id) != str(
        row["engine_publication"]
    ):
        raise ValueError("Engine publication changed.")
    conditions = {
        k: row[k]
        for k in ("exchange", "symbol", "instrument_type", "market_category", "fingerprint")
        if row.get(k) is not None
    }
    if row.get("stream") is not None:
        conditions["stream_id"] = row["stream"]
    if row.get("namespace") is not None:
        conditions["instrument_namespace"] = row["namespace"]
    if row.get("instrument") is not None:
        value = row["instrument"]
        if type(value) is not int and not (
            isinstance(value, str) and re.fullmatch("[0-9]+", value)
        ):
            raise ValueError("Expected an exact instrument number.")
        conditions["instrument_id"] = int(value)
    raw_kind = row.get("data_type", "combined")
    if not isinstance(raw_kind, str):
        raise ValueError("Missing or invalid data type.")
    kind = content(raw_kind)
    if ref.file_id and kind == "combined":
        raise ValueError("Expected one normalized data kind.")
    options: list[Member] = []
    for stream in ds.streams_by_key:
        if kind != "combined" and kind != stream.kind:
            continue
        identity = stream.membership()
        if any(identity.get(k) != v for k, v in conditions.items()):
            continue
        try:
            member, _ = _member(ds, ref, _request(ds, stream, row))
        except ValueError:
            continue
        options.append(member)
    if not options or ref.file_id and len(options) != 1:
        raise ValueError("No unambiguous reproducible stream for this selection.")
    return tuple(options)


_COMMON = {
    "start",
    "finish",
    "operation",
    "file_count",
    "recorded_bytes",
    "partitions",
    "state",
    "publication",
    "engine_publication",
    "markets",
    "exchanges",
    "instruments",
    "kinds",
    "requested_start_ns",
    "requested_end_ns",
    "time_field",
    "stream",
    "exchange",
    "instrument",
    "namespace",
    "data_type",
    "symbol",
    "instrument_type",
    "market_category",
    "fingerprint",
}


async def choices(
    paths: ProjectPaths,
    view: str,
    rows: Sequence[Mapping[str, object]],
    *,
    registry: str,
    testing: bool,
) -> tuple[tuple[Group, ...], ...]:
    """Resolve the ordered basket to choices per row, retaining file scope."""
    extras = {
        "Normalized": {"primary_files", "paths", "generation", "verification"},
        "Converted": {"output_ref", "target_quote"},
        "Merged": set[str](),
    }
    if not rows or view not in extras or type(testing) is not bool:
        raise ValueError("Select registered normalized, merged or converted data.")
    market = MarketData(root=paths.root, data_root=paths.data_root)
    base = dict(registry=registry, environment="testing" if testing else "production")
    result: list[tuple[Group, ...]] = []
    for row in rows:
        item: dict[str, Any] = dict(row)
        if item.keys() - _COMMON - extras[view]:
            raise ValueError("Unsupported input filters.")
        if view == "Normalized":
            files = item.get("primary_files")
            if (
                not isinstance(files, (tuple, list))
                or not files
                or any(
                    item.get(k) in (None, "")
                    for k in (
                        "publication",
                        "namespace",
                        "instrument",
                        "stream",
                        "exchange",
                        "data_type",
                    )
                )
                or type(item["publication"]) is not int
                or not 0 < item["publication"] < 2**63
            ):
                raise ValueError("Missing normalized member or file identity.")
            refs = tuple(
                RegisteredSource.model_validate(dict(base, file_id=i))
                for i in cast(Sequence[object], files)
            )
            if (
                len(set(refs)) != len(refs)
                or type(item.get("file_count", len(refs))) is not int
                or item.get("file_count", len(refs)) != len(refs)
            ):
                raise ValueError("Inconsistent primary file list.")
            members: list[Member] = []
            for ref in refs:
                ds = await open_source(market, ref)
                members.append(_options(ds, ref, item)[0])
            result.append((Group(members=tuple(members)),))
        else:
            if view == "Converted" and (not item.get("target_quote") or "publication" in item):
                raise ValueError("Expected a conversion output and target quote.")
            ref = RegisteredSource.model_validate(
                dict(
                    base, publication_id=item.get("publication"), output_ref=item.get("output_ref")
                )
            )
            ds = await open_source(market, ref)
            result.append(tuple(Group(members=(member,)) for member in _options(ds, ref, item)))
    return tuple(result)


async def _read(paths: ProjectPaths, selection: _Selection) -> tuple[tuple[ResearchRows, ...], ...]:
    market = MarketData(root=paths.root, data_root=paths.data_root)
    results: list[tuple[ResearchRows, ...]] = []
    for group in selection.groups:
        parts: list[ResearchRows] = []
        for member in group.members:
            ds = await open_source(market, member.source)
            fresh, rows = _member(ds, member.source, member.request)
            if fresh != member:
                raise ValueError("Reviewed dataset membership changed.")
            parts.append(rows)
        results.append(tuple(parts))
    return tuple(results)


@dataclass(frozen=True)
class Checked:
    paths: ProjectPaths
    selection: _Selection


async def validate(paths: ProjectPaths, groups: tuple[Group, ...]) -> Checked:
    selection = _Selection(schema_version=1, groups=groups)
    await _read(paths, selection)
    return Checked(paths, selection)


def _render(
    paths: ProjectPaths,
    project_id: str,
    name: str,
    reference: str,
    params: dict[str, object],
    checked: Checked,
    confirm: str | None,
) -> templates.Preview:
    if paths != checked.paths:
        raise ValueError("Workspace changed.")
    payload = _NotebookInputs(project=UUID(project_id), selection=checked.selection)
    return templates.generate(
        paths, project_id, name, reference, params, confirm, selection=payload.model_dump_json()
    )


async def preview(
    paths: ProjectPaths,
    project_id: str,
    name: str,
    reference: str,
    params: dict[str, object],
    groups: tuple[Group, ...],
) -> templates.Preview:
    checked = await validate(paths, groups)
    return await disk(_render, paths, project_id, name, reference, params, checked, None)


def publish(
    paths: ProjectPaths,
    project_id: str,
    name: str,
    reference: str,
    params: dict[str, object],
    checked: Checked,
    confirm: str,
) -> templates.Preview:
    """Commit freshly checked inputs after the caller takes workspace ownership."""
    if not confirm:
        raise ValueError("Confirm the reviewed preview.")
    return _render(paths, project_id, name, reference, params, checked, confirm)


async def reopen(payload: str) -> tuple[Research, tuple[tuple[ResearchRows, ...], ...]]:
    """Run explicitly in the generated Python cell, from the project checkout."""
    reviewed = _NotebookInputs.model_validate_json(payload)
    project = await disk(Research.open, str(reviewed.project))
    return project, await _read(project.paths, reviewed.selection)
