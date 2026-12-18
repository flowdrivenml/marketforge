"""Bounded input evidence and drafts following the current Rust TOML catalogue."""

import csv
import gzip
import io
import json
import re
import tarfile
import tomllib
import zipfile
import zlib
from decimal import Decimal
from pathlib import Path, PurePosixPath
from typing import cast

from forge.datasets.metadata import timestamp_ns
from forge.historical.imports.models import ImportConfig, ImportError, freeze_inputs
from forge.shared.config.toml import dumps

SAMPLE_BYTES = 65536


ZIP_DIRECTORY_BYTES = 8 * 1024 * 1024
COMPRESSED_SAMPLE_BYTES = 2 * 1024 * 1024
TAR_SAMPLE_BYTES = 8 * 1024 * 1024


class BoundedArchiveReader(io.BufferedReader):
    """Limit physical reads when compressed input yields little or no output."""

    def __init__(self, path: Path, limit: int) -> None:
        super().__init__(io.FileIO(path, "rb"))
        self.remaining = limit

    def read(self, size: int | None = -1, /) -> bytes:
        # Also bound reads that ask for the entire tail of the archive.
        request = self.remaining + 1 if size is None or size < 0 else min(size, self.remaining + 1)
        result = super().read(request)
        if len(result) > self.remaining:
            raise ArchiveSampleLimit("Compressed input exceeds the bounded sample read limit.")
        self.remaining -= len(result)
        return result


class ArchiveSampleLimit(OSError):
    pass


def tar_sample(payload: bytes, member: str | None) -> tuple[dict[str, object], bytes]:
    """Inventory a bounded decompressed TAR without extracting to disk."""
    if len(payload) > TAR_SAMPLE_BYTES:
        raise ArchiveSampleLimit("TAR inventory exceeds the decoded sample budget.")
    names: set[str] = set()
    files: list[tarfile.TarInfo] = []
    with tarfile.open(fileobj=io.BytesIO(payload), mode="r:", errors="strict") as archive:
        for entry in archive:
            name = entry.name
            if (
                name in names
                or "\\" in name
                or "\x00" in name
                or name[1:2] == ":"
                or any(part in {"", ".", ".."} for part in name.split("/"))
            ):
                raise ArchiveSampleLimit("Unsafe or duplicate TAR member name.")
            names.add(name)
            if entry.isdir():
                continue
            if (
                entry.type not in (tarfile.REGTYPE, tarfile.AREGTYPE)
                or entry.issparse()
                or entry.size < 0
            ):
                raise ArchiveSampleLimit(
                    "Only ordinary files and directories are supported in TAR."
                )
            files.append(entry)
        if member is None and len(files) > 1:
            return {
                "container": "tar_gzip",
                "layout": "requires_member",
                "members": [entry.name for entry in files[:20]],
                "reason": "Choose --member explicitly. Layouts may differ.",
            }, b""
        selected = next((entry for entry in files if member is None or entry.name == member), None)
        if selected is None:
            raise ArchiveSampleLimit("No matching TAR member.")
        stream = archive.extractfile(selected)
        if stream is None:
            raise ArchiveSampleLimit("Unreadable TAR member.")
        with stream:
            return {"container": "tar_gzip", "member": selected.name}, stream.read(SAMPLE_BYTES)


def read_sample(path: Path, member: str | None) -> tuple[dict[str, object], bytes]:
    """Read one bounded plain or compressed prefix without extracting archive members."""
    if not path.is_file():
        raise OSError(f"Source sample requires a regular file: {path}")
    with path.open("rb") as source:
        magic = source.read(4)
    container = "plain"
    selected_member = None
    try:
        if magic.startswith(b"PK\x03\x04"):
            container = "zip"
            # Bound central-directory allocation before constructing ZipFile.
            with path.open("rb") as source:
                size = source.seek(0, 2)
                source.seek(max(0, size - 65557))
                tail = source.read(65557)
            offset = tail.rfind(b"PK\x05\x06")
            import struct

            if (
                offset < 0
                or len(tail) - offset < 22
                or (offset >= 20 and tail[offset - 20 : offset - 16] == b"PK\x06\x07")
                or struct.unpack_from("<I", tail, offset + 12)[0] > ZIP_DIRECTORY_BYTES
            ):
                return {
                    "container": container,
                    "layout": "unsupported",
                    "reason": "ZIP directory is absent or exceeds 8 MiB sample limit.",
                }, b""
            with (
                BoundedArchiveReader(path, ZIP_DIRECTORY_BYTES + COMPRESSED_SAMPLE_BYTES) as raw,
                zipfile.ZipFile(raw) as archive,
            ):
                members = [i for i in archive.infolist() if not i.is_dir()]
                if member is None and len(members) != 1:
                    return {
                        "container": container,
                        "layout": "requires_member",
                        "members": [i.filename for i in members[:20]],
                        "reason": "Choose --member explicitly; layouts are not assumed identical.",
                    }, b""
                selected_member = member or members[0].filename
                matches = [item for item in members if item.filename == selected_member]
                if len(matches) != 1:
                    return {
                        "container": container,
                        "layout": "unsupported",
                        "reason": "ZIP member is absent or ambiguous. Choose an exact listed member.",
                    }, b""
                address = PurePosixPath(selected_member)
                if address.is_absolute() or ".." in address.parts or "\\" in selected_member:
                    return {
                        "container": container,
                        "layout": "unsupported",
                        "reason": "Unsafe ZIP member name.",
                    }, b""
                if matches[0].compress_type not in {zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED}:
                    return {
                        "container": container,
                        "layout": "unsupported",
                        "reason": "The bounded sampler supports only stored or deflated ZIP members.",
                    }, b""
                with archive.open(matches[0]) as source:
                    content = source.read(SAMPLE_BYTES)
        elif magic.startswith(b"\x1f\x8b"):
            container = "gzip"
            with (
                BoundedArchiveReader(path, COMPRESSED_SAMPLE_BYTES) as raw,
                gzip.GzipFile(fileobj=raw) as source,
            ):
                content = source.read(SAMPLE_BYTES)
                if content[257:262] == b"ustar":
                    container = "tar_gzip"
                    extra = max(0, TAR_SAMPLE_BYTES + 1 - len(content))
                    return tar_sample(content + source.read(extra), member)
        else:
            with path.open("rb") as source:
                content = source.read(SAMPLE_BYTES)
        if member is not None and selected_member is None:
            raise ArchiveSampleLimit("A member selector requires a ZIP or TAR.GZ input.")
        return {"container": container, "member": selected_member}, content
    except ArchiveSampleLimit as error:
        return {"container": container, "layout": "unsupported", "reason": str(error)}, b""
    except (
        OSError,
        ValueError,
        tarfile.TarError,
        zipfile.BadZipFile,
        EOFError,
        RuntimeError,
        OverflowError,
        zlib.error,
    ):
        return {
            "container": container,
            "layout": "unsupported",
            "reason": "Binary or unreadable text sample; importing raw bytes is still supported.",
        }, b""


def unique_keys(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate key")
        result[key] = value
    return result


def reject_constant(token: str) -> None:
    raise ValueError(f"Invalid JSON constant: {token}")


def json_object(line: str, *, decimal_text: bool = False) -> dict[str, object]:
    # Dictionary previews must remain JSON-serializable without binary float conversion.
    value: object = json.loads(
        line,
        parse_float=str if decimal_text else Decimal,
        parse_constant=reject_constant,
        object_pairs_hook=unique_keys,
    )
    if not isinstance(value, dict):
        raise ValueError("expected object")
    return cast(dict[str, object], value)


def sample(path: Path, member: str | None = None, header: bool | None = None) -> dict[str, object]:
    """Legacy evidence contract. Use text for decimal tokens in dictionary previews."""
    return _sample(path, member, header, decimal_text=True)[0]


def sample_json(path: Path, member: str | None, header: bool | None) -> str:
    """Preserve original JSON number tokens and legacy default row counts."""
    evidence, raw = _sample(path, member, header)
    if raw is None:
        return json.dumps(evidence)
    del evidence["representative_rows"]
    return encoded_sample(evidence, (raw,))


def encoded_sample(metadata: dict[str, object], records: tuple[str, ...]) -> str:
    """The records must already be validated JSON. Preserve their numeric tokens."""
    return json.dumps(metadata)[:-1] + ', "representative_rows": [' + ", ".join(records) + "]}"


def _sample(
    path: Path, member: str | None, header: bool | None, *, decimal_text: bool = False
) -> tuple[dict[str, object], str | None]:
    metadata, content = read_sample(path, member)
    if "reason" in metadata:
        return metadata, None
    container = metadata["container"]
    selected_member = metadata["member"]
    if len(content) == SAMPLE_BYTES:
        content = content[: content.rfind(b"\n") + 1]
    try:
        text = content.decode("utf-8-sig")
    except UnicodeError:
        return {
            "container": container,
            "layout": "unsupported",
            "reason": "Binary or unreadable text sample; importing raw bytes is still supported.",
        }, None
    lines = text.splitlines()[:20]
    if not lines:
        return {"container": container, "layout": "unsupported", "reason": "Empty sample."}, None
    fields: list[str] = []
    layout = "unsupported"
    rows: list[object] = []
    first = text.lstrip(" \t\n\r").partition("\n")[0]
    if first.startswith("{"):
        try:
            record = json_object(first, decimal_text=decimal_text)

            def walk(value: object, prefix: str = "", depth: int = 0) -> None:

                if isinstance(value, dict) and depth < 8:
                    for key, item in cast(dict[str, object], value).items():
                        walk(item, (prefix + "." if prefix else "") + key, depth + 1)
                elif prefix:
                    fields.append(prefix)

            walk(record)
            layout = "jsonl"
            rows = [record]
        except (ValueError, TypeError, RecursionError, ArithmeticError):
            pass
    else:
        try:
            dialect = csv.Sniffer().sniff("\n".join(lines), delimiters=",\t;|")
            parsed = list(csv.reader(io.StringIO("\n".join(lines)), dialect))[:5]
            if parsed and len(parsed[0]) > 1:
                layout = "csv"
                rows = [row for row in parsed]
                fields = (
                    parsed[0]
                    if header is True
                    else [f"column_{n + 1}" for n in range(len(parsed[0]))]
                )
        except csv.Error:
            pass
    return {
        "container": container,
        "layout": layout,
        "member": selected_member,
        "fields": fields[:256],
        "header": header,
        "representative_rows": rows[:3],
        "sample_limit_bytes": SAMPLE_BYTES,
        "reason": None
        if layout != "unsupported"
        else "No supported CSV/JSONL text structure identified.",
    }, first.strip() if layout == "jsonl" else None


def draft(
    root: Path,
    config: ImportConfig,
    profile: str,
    input_reference: str,
    *,
    member: str | None = None,
    header: bool | None = None,
    overwrite: bool = False,
) -> dict[str, object]:
    if not re.fullmatch(r"[a-z][a-z0-9-]{0,100}", profile):
        raise ImportError("Profile draft name must use lowercase letters, digits and hyphens.")
    selected = next((i for i in freeze_inputs(config) if i.reference == input_reference), None)
    if selected is None:
        raise ImportError("--input must select an exact reference from the frozen import inputs.")
    evidence = sample(Path(selected.path), member, header)
    if evidence["layout"] == "requires_member":
        raise ImportError(
            "Choose --member from the inspected archive members before creating a format draft."
        )
    family = "trades" if config.data_type == "trades" else "depth"
    catalogue = root / "data" / ".config" / "historical" / "formats" / family
    templates: list[dict[str, object]] = []
    for path in sorted(catalogue.glob("*.toml")):
        with path.open("rb") as source:
            document: dict[str, object] = tomllib.load(source)
        if (
            document.get("kind") == "physical"
            and document.get("container_format") == evidence["layout"]
        ):
            templates.append(document)
    compatible = bool(templates)
    if not templates:
        for path in sorted(catalogue.glob("*.toml")):
            with path.open("rb") as source:
                candidate: dict[str, object] = tomllib.load(source)
            if candidate.get("kind") == "physical":
                templates.append(candidate)
                break
    if not templates:
        raise ImportError(
            "The current Rust format catalogue is missing; restore its physical templates before generating a draft."
        )
    from forge.markets.models import array, string

    physical = dict(templates[0])
    physical_id = "draft-" + profile
    physical.update(id=physical_id, supported_containers=[evidence["container"]])
    fields = [
        {
            "name": string(value),
            "type": "string",
            **({"position": i + 1} if evidence["layout"] == "csv" else {}),
        }
        for i, value in enumerate(array(evidence.get("fields", [])))
    ]
    schema: dict[str, object] = {"fields": fields}
    if header is not None and evidence["layout"] == "csv":
        schema["header"] = header
    physical["raw_schema"] = schema
    if not compatible:
        physical.pop("container_format", None)
    physical.pop("record_format", None)  # rows/events/snapshot_rows/book_rows are not guessed.
    identity = config.identity
    format_code = profile.upper()
    definition: dict[str, object] = {
        "schema_version": 1,
        "kind": "profile",
        "id": f"{identity.exchange}.{identity.market_category}.{identity.instrument_type}.{profile}.v1",
        "physical": physical_id,
        "format_code": format_code,
        "exchange": identity.exchange,
        "instrument_type": identity.instrument_type,
        "market_category": identity.market_category,
        "unsupported_reason": "DRAFT: unresolved normalization semantics; not approved for execution.",
        "rules": [{"target": "trade", "rules": {}}] if config.data_type == "trades" else [],
    }
    unresolved = (
        ["physical.container_format: sampled layout has no compatible engine template"]
        if not compatible
        else []
    ) + [
        "physical.record_format",
        "profile.source_ordering",
        "rules[].timestamp_encoding",
        "rules[].quantity_encoding",
    ]
    if evidence["layout"] == "csv" and header is None:
        unresolved.append("physical.raw_schema.header (use --header or --no-header when known)")
    unresolved += (
        [
            "rules[].rules.event_timestamp",
            "rules[].rules.price",
            "rules[].rules.quantity",
            "rules[].rules.side",
        ]
        if config.data_type == "trades"
        else [
            "rules[].target (l2_snapshot and/or l2_update)",
            "rules[].rules.bids/asks or compatible depth row mapping",
            "snapshot/update semantics",
            "sequence and zero-quantity rules",
        ]
    )
    if identity.exchange not in {"binance", "bybit", "okx", "gateio", "bitget"}:
        unresolved.append("Rust canonical exchange support for this venue is not established.")
    destination = root / "data" / ".config" / "historical" / "format-drafts" / profile
    if destination.exists() and not overwrite:
        raise ImportError("Draft already exists; use --overwrite explicitly.")
    destination.mkdir(parents=True, exist_ok=True)
    (destination / "physical.toml").write_text(
        "# DRAFT - outside the active format catalogue.\n" + dumps(physical), encoding="utf-8"
    )
    (destination / "profile.toml").write_text(
        "# DRAFT - incomplete and explicitly unsupported.\n" + dumps(definition), encoding="utf-8"
    )
    diagnostics = {
        "status": "draft",
        "engine_validation": "pending: no stable profile-only validation command exists in the inspected CLI",
        "profile": str(destination / "profile.toml"),
        "physical": str(destination / "physical.toml"),
        "evidence": evidence,
        "unresolved": unresolved,
        "import_configuration_updated": False,
        "profile_reference": definition["id"],
    }
    (destination / "diagnostics.json").write_text(
        json.dumps(diagnostics, indent=2), encoding="utf-8"
    )
    # Parse the generated TOML now; this is explicitly not Rust semantic validation.
    for file in ("profile.toml", "physical.toml"):
        with (destination / file).open("rb") as source:
            tomllib.load(source)
    return diagnostics


_NS_PER_UNIT = {
    "unix_seconds": 1_000_000_000,
    "unix_milliseconds": 1_000_000,
    "unix_microseconds": 1_000,
    "unix_nanoseconds": 1,
}


def _valid_timestamp(stamp: object, encoding: object, *, depth: bool) -> bool:
    """Match the Engine trade and depth readers without fractional rounding."""
    if encoding == "iso8601_nanoseconds":
        if not isinstance(stamp, str) or not re.fullmatch(
            r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}"
            r"(?:\.[0-9]{1,9})?(?:[Zz]|[+-][0-9]{2}:[0-5][0-9])",
            stamp,
        ):
            return False
        try:
            timestamp_ns(stamp.upper())
        except (ValueError, OverflowError):
            return False
        return True

    if not isinstance(encoding, str) or encoding not in _NS_PER_UNIT:
        return False
    if not isinstance(stamp, (str, int, Decimal)) or isinstance(stamp, bool):
        return False
    text = str(stamp)
    multiplier = _NS_PER_UNIT[encoding]
    if not depth and encoding != "unix_seconds":
        if not re.fullmatch(r"[+-]?[0-9]+", text):
            return False
        digits = text.lstrip("+-").lstrip("0") or "0"
        if len(digits) > 19:
            return False
        ns = (-1 if text.startswith("-") else 1) * int(digits) * multiplier
    else:
        # rust_decimal first checks the mantissa independently, then applies
        # the exponent. Bound both before conversion, even for hostile exponents.
        if not re.fullmatch(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?", text):
            return False
        base, _, exponent = text.lower().partition("e")
        digits = base.lstrip("+-").replace(".", "").lstrip("0") or "0"
        scale = len(base.partition(".")[2])
        power = exponent.lstrip("+-").lstrip("0") or "0"
        if len(power) > 2 or len(digits) > 29 or scale > 28:
            return False
        shift = int(power) * (-1 if exponent.startswith("-") else 1)
        mantissa = int(digits)
        if shift > 28 or scale - shift > 28 or mantissa >= 2**96:
            return False
        if text.startswith("-"):
            mantissa = -mantissa
        numerator = mantissa * multiplier * 10 ** max(shift - scale, 0)
        ns, remainder = divmod(numerator, 10 ** max(scale - shift, 0))
        if remainder:
            return False
    return -(2**63) <= ns < 2**63


def check_profile_sample(
    path: Path,
    definition: dict[str, object],
    symbol: str,
    native_fields: dict[str, int] | None = None,
) -> None:
    """Check bounded structural evidence against the declared profile."""
    from forge.markets.models import array, obj

    source = obj(definition["source"])
    normalization = obj(definition["normalization"])
    expected = str(source["container"])
    physical = str(source["format"])
    with path.open("rb") as stream:
        magic = stream.read(4)
    if magic.startswith(b"\x28\xb5\x2f\xfd"):
        raise ImportError(f"{path.name}: Zstandard/DBN is unsupported by the selected profile.")
    try:
        if expected == "zip" and physical == "xlsx" and magic.startswith(b"PK\x03\x04"):
            # Refuse ZIP64 or excessive directory metadata before opening ZIP.
            with path.open("rb") as stream:
                size = stream.seek(0, 2)
                stream.seek(max(0, size - 65557))
                footer = stream.read(65557)
            end = footer.rfind(b"PK\x05\x06")
            if (
                end >= 0
                and len(footer) - end >= 22
                and int.from_bytes(footer[end + 12 : end + 16], "little") <= 8 * 1024 * 1024
            ):
                with zipfile.ZipFile(path) as archive:
                    names = [item for item in archive.infolist() if not item.is_dir()]
                    if len(names) == 1 and names[0].filename.lower().endswith(".xlsx"):
                        with archive.open(names[0]) as stream:
                            if stream.read(4) == b"PK\x03\x04":
                                if native_fields:
                                    raise ImportError(
                                        f"{path.name}: native identity sampling requires CSV or JSONL."
                                    )
                                return
            raise ImportError(f"{path.name}: expected one XLSX workbook in the ZIP source.")
        evidence, _ = _sample(path, None, source.get("header") is True)
        if evidence.get("layout") == "requires_member":
            raise ImportError(f"{path.name}: registration requires one unambiguous archive member.")
        if evidence.get("container") != expected or evidence.get("layout") != physical:
            raise ImportError(
                f"{path.name}: source structure does not match {expected}/{physical}."
            )
        rows = array(evidence["representative_rows"])
        header = physical == "csv" and source.get("header") is True
        if len(rows) <= int(header):
            raise ImportError(f"{path.name}: source has no data rows in the bounded sample.")
        record = rows[int(header)]
        fields = obj(definition["fields"])
        identity = obj(normalization.get("instrument") or {}).get("field")
        timestamp = obj(normalization["event_timestamp"])["field"]
        if physical == "jsonl":

            def value(field: str) -> object:
                node: object = record
                for component in field.split("."):
                    if not isinstance(node, dict):
                        return None
                    node = cast(dict[str, object], node).get(component)
                return node
        else:

            def value(field: str) -> object:
                columns = array(record)
                declared = obj(fields.get(field) or {})
                position = declared.get("position")
                if header:
                    names = array(evidence["fields"])
                    if field not in names or names.count(field) != 1:
                        return None
                    index = names.index(field)
                    return columns[index] if index < len(columns) else None
                if type(position) is int and 0 < position <= len(columns):
                    return columns[position - 1]
                return None

        for field, expected_id in (native_fields or {}).items():
            actual_id = value(field)
            if (type(actual_id) is not int and not isinstance(actual_id, str)) or str(
                actual_id
            ) != str(expected_id):
                raise ImportError(
                    f"{path.name}: sampled native identity {field!r} differs from {expected_id}."
                )

        stamp = value(str(timestamp))
        encoding = obj(fields[str(timestamp)]).get("encoding")
        depth = (
            normalization.get("target") in ("l2_snapshot", "l2_update") or "rules" in normalization
        )
        if not _valid_timestamp(stamp, encoding, depth=depth):
            raise ImportError(
                f"{path.name}: sampled timestamp conflicts with the profile's declared encoding."
            )
        for mapping in ("price", "quantity", "bids", "asks"):
            field = normalization.get(mapping)
            if isinstance(field, dict):
                field_name = cast(dict[str, object], field).get("field")
                if field_name is not None and value(str(field_name)) is None:
                    raise ImportError(f"{path.name}: missing sampled profile field {field_name!r}.")
        if identity is not None:
            actual = value(str(identity))
            if actual != symbol:
                raise ImportError(
                    f"{path.name}: sampled instrument field conflicts with {symbol!r}."
                )
    except (OSError, EOFError, ValueError, tarfile.TarError, zipfile.BadZipFile) as error:
        raise ImportError(
            f"{path.name}: cannot confirm source structure against the profile."
        ) from error
