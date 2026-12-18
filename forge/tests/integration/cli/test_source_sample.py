"""Exercise bounded source previews without registration or database access."""

import gzip
import io
import json
import tarfile
import zipfile
from decimal import Decimal
from pathlib import Path

import pytest
from rich.console import Console

from forge.cli.main import main
from forge.historical.imports import formats
from forge.historical.imports.formats import SAMPLE_BYTES, sample
from forge.historical.profiles.documentation import PROFILE_REFERENCE
from forge.historical.profiles.source_sample import MAX_DEPTH, MAX_FIELDS, inspect_source
from forge.shared.terminal.source_sample import render_source_sample
from forge.shared.terminal.theme import build_theme

ROOT = Path(__file__).resolve().parents[4]
TRADES = ROOT / "docs/content/examples/catalogue/synthetic-trades.csv"


def test_csv_positions_quotes_and_irregular_width(tmp_path: Path) -> None:
    path = tmp_path / "records.csv"
    path.write_text(
        'Time,Price,Notes\n1730125800000000000,233.62,"two, tokens"\n42\n1,2,three,extra\n'
    )
    result = inspect_source(path, header=True)
    assert [f.name for f in result.fields] == ["Time", "Price", "Notes"]
    assert [f.position for f in result.fields] == [1, 2, 3]
    assert result.preview[0] == ("1730125800000000000", "233.62", "two, tokens")
    assert result.fields[1].missing == 1
    assert "irregular widths" in " ".join(result.warnings)


def test_duplicate_empty_headers_are_distinguished_by_position(tmp_path: Path) -> None:
    path = tmp_path / "records.csv"
    path.write_text("Same,Same,\n1,2,\n")
    result = inspect_source(path, header=True)
    assert [field.name for field in result.fields] == ["Same", "Same", ""]
    assert result.fields[-1].representation == "Empty"
    assert "duplicate or empty" in " ".join(result.warnings)


def test_json_shapes_and_exact_values(tmp_path: Path) -> None:
    path = tmp_path / "rows.jsonl"
    exact = "233.12345000000000000000000009"
    path.write_text(
        '{"data":{"ts":1730125800000000000,"price":'
        + exact
        + ',"size":"10","token":"2.50","ok":true,"book":[[1,"2"],[3,4]]}}\n'
        + '{"data":{"price":null,"ok":"false"}}\n'
    )
    result = inspect_source(path)
    fields = {field.name: field for field in result.fields}
    assert fields["data.ts"].examples == ("1730125800000000000",)
    assert fields["data.ts"].missing == 1
    assert fields["data.price"].examples == (exact, "null")
    assert fields["data.price"].representation == "Mixed"
    assert fields["data.price"].nulls == 1
    assert fields["data.token"].representation == "Decimal-like string"
    assert fields["data.size"].representation == "Numeric string"
    assert fields["data.ok"].representation == "Mixed"
    assert fields["data.book"].representation == "Array"
    serialized = json.loads(result.evidence_json(), parse_float=Decimal)
    assert serialized["representative_rows"][0]["data"]["price"] == Decimal(exact)


def test_json_path_conflicts_and_bounds(tmp_path: Path) -> None:
    path = tmp_path / "rows.jsonl"
    text = '{"a":{"b":1},"a.b":2}\n{"a":3}\n'
    text += '{"deep":' + '{"child":' * 50 + "0" + "}" * 51 + "\n"
    text += json.dumps({f"field_{i}": i for i in range(100)})
    path.write_text(text)
    result = inspect_source(path)
    assert len(result.fields) == MAX_FIELDS
    warnings = " ".join(result.warnings)
    assert "Literal dotted" in warnings
    assert "alternate between" in warnings
    assert "depth limit" in warnings
    assert all(field.name.count(".") < MAX_DEPTH for field in result.fields)


@pytest.mark.parametrize(
    ("text", "reason"),
    [
        ("", "Empty"),
        ('"unterminated,12\n', "Malformed"),
        ('{"a":1,"a":2}\n', "duplicate key"),
        ('{"a":', "Malformed"),
        ("[1,2]\n", "Malformed"),
    ],
)
def test_unreadable_samples_report_reason(tmp_path: Path, text: str, reason: str) -> None:
    path = tmp_path / ("data.csv" if text.startswith('"') else "data.jsonl")
    path.write_text(text)
    result = inspect_source(path)
    assert result.reason is not None and reason in result.reason
    assert not result.preview


def test_bounded_prefix_excludes_incomplete_record(tmp_path: Path) -> None:
    path = tmp_path / "rows.csv"
    path.write_text("1,2\n" + "3" * (SAMPLE_BYTES * 2) + ",4\n")
    result = inspect_source(path, header=False, rows=20)
    assert result.preview == (("1", "2"),)
    assert "65,536-byte prefix" in " ".join(result.warnings)


def test_archive_members_and_wrappers(tmp_path: Path) -> None:
    content = b"1,2\n3,4\n"
    path = tmp_path / "one.zip"
    with zipfile.ZipFile(path, "w") as zipped:
        zipped.writestr("nested/rows.csv", content)
        zipped.writestr("other.csv", content)
        zipped.writestr("../unsafe.csv", content)
    assert inspect_source(path).layout == "requires_member"
    selected = inspect_source(path, "nested/rows.csv")
    assert selected.container == "zip" and selected.member == "nested/rows.csv"
    assert selected.preview[1] == ("3", "4")
    assert inspect_source(path, "../rows.csv").reason is not None
    assert inspect_source(path, "../unsafe.csv").reason == "Unsafe ZIP member name."
    path = tmp_path / "rows.csv.gz"
    path.write_bytes(gzip.compress(content))
    assert inspect_source(path).container == "gzip"
    path = tmp_path / "rows.tar.gz"
    with tarfile.open(path, "w:gz") as tar:
        member = tarfile.TarInfo("rows.csv")
        member.size = len(content)
        tar.addfile(member, io.BytesIO(content))
    selected = inspect_source(path)
    assert (selected.container, selected.layout, selected.member) == ("tar_gzip", "csv", "rows.csv")
    assert selected.preview == (("1", "2"), ("3", "4"))


def test_compressed_input_budget(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    path = tmp_path / "rows.csv.gz"
    path.write_bytes(gzip.compress(b"1,2\n"))
    monkeypatch.setattr(formats, "COMPRESSED_SAMPLE_BYTES", 8)
    result = inspect_source(path)
    assert result.layout == "unsupported"
    assert result.reason == "Compressed input exceeds the bounded sample read limit."


def test_default_and_explicit_row_count_and_json(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    path = tmp_path / "rows.csv"
    original = b"Time,Price\n" + b"10,2.5\n" * 25
    path.write_bytes(original)
    args = ["normalize", "profiles", "sample", "--file", str(path), "--header"]
    assert main(args) == 0
    assert "5 rows" in capsys.readouterr().out
    assert main([*args, "--rows", "10", "--fields"]) == 0
    output = capsys.readouterr().out
    assert "10 rows" in output and "Data preview" not in output
    assert output.count(PROFILE_REFERENCE) == 1
    assert main(["--json", *args]) == 0
    assert json.loads(capsys.readouterr().out) == sample(path, header=True)
    assert main(["--json", *args, "--rows", "20"]) == 0
    observed = json.loads(capsys.readouterr().out)
    assert len(observed["representative_rows"]) == 21
    assert observed["representative_rows"][0] == ["Time", "Price"]
    with pytest.raises(SystemExit):
        main([*args, "--rows", "21"])
    assert path.read_bytes() == original
    assert inspect_source(TRADES).preview[0][0] == "1730125800000000000"


@pytest.mark.parametrize("width", [80, 120, 160])
def test_render_source_at_terminal_width(width: int) -> None:
    stream = io.StringIO()
    console = Console(file=stream, width=width, force_terminal=False, theme=build_theme())
    render_source_sample(console, inspect_source(TRADES, header=False), fields_only=False)
    result = stream.getvalue()
    assert all(len(line) <= width for line in result.splitlines())
    assert "1730125800000000000" in result
    assert "column_1" in result and "Data preview" in result
    assert "\x1b" not in result


def make_tar(path: Path, entries: list[tuple[str, bytes]]) -> None:
    with tarfile.open(path, "w:gz") as archive:
        for name, data in entries:
            member = tarfile.TarInfo(name)
            member.size = len(data)
            archive.addfile(member, io.BytesIO(data))


def declaration(container: str) -> dict[str, object]:
    return {
        "source": {"format": "jsonl", "container": container},
        "normalization": {
            "instrument": {"field": "symbol"},
            "event_timestamp": {"field": "time"},
            "price": {"field": "price"},
        },
        "fields": {"time": {"encoding": "unix_seconds"}},
    }


def test_tar_selection_and_registration(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    path = tmp_path / "archive.tar.gz"
    decimal = "0.100000000000000003"
    row = ('{"symbol":"B","time":7,"price":' + decimal + "}\n").encode()
    make_tar(path, [("a.csv", b"1,2\n"), ("nested/b.jsonl", row)])
    assert inspect_source(path).members == ("a.csv", "nested/b.jsonl")
    assert inspect_source(path, "missing").layout == "unsupported"
    with pytest.raises(formats.ImportError):
        formats.check_profile_sample(path, declaration("tar_gzip"), "B")
    args = [
        "--json",
        "normalize",
        "profiles",
        "sample",
        "--file",
        str(path),
        "--member",
        "nested/b.jsonl",
    ]
    for options in [[], ["--rows", "2"]]:
        assert main(args + options) == 0
        result = json.loads(capsys.readouterr().out, parse_float=Decimal)
        assert result["member"] == "nested/b.jsonl"
        assert result["representative_rows"] == [
            {"symbol": "B", "time": 7, "price": Decimal(decimal)}
        ]
    assert sample(path, "nested/b.jsonl")["representative_rows"] == [
        {"symbol": "B", "time": 7, "price": decimal}
    ]
    make_tar(path, [("one.jsonl", row)])
    formats.check_profile_sample(path, declaration("tar_gzip"), "B")
    with pytest.raises(formats.ImportError):
        formats.check_profile_sample(path, declaration("tar_gzip"), "A")
    monkeypatch.setattr(formats, "TAR_SAMPLE_BYTES", 1024)
    assert "budget" in str(inspect_source(path).reason)
    with pytest.raises(formats.ImportError):
        formats.check_profile_sample(path, declaration("tar_gzip"), "B")


@pytest.mark.parametrize("name", ["a.csv", "../escape.csv", "/root.csv", r"a\b.csv", "C:file.csv"])
def test_tar_refuses_unsafe_or_duplicate_inventory(tmp_path: Path, name: str) -> None:
    path = tmp_path / "archive.tar.gz"
    make_tar(path, [("a.csv", b"1,2\n"), (name, b"3,4\n")])
    assert inspect_source(path, "a.csv").layout == "unsupported"


@pytest.mark.parametrize(
    "record",
    [
        '{"symbol":"A","symbol":"B","time":7,"price":1}',
        '{"symbol":"B","time":7,"price":NaN}',
        '{"symbol":"B","time":7,"price":Infinity}',
        '{"symbol":"B","time":7,"price":1,"data":{"id":1,"id":2}}',
    ],
)
def test_ambiguous_evidence_is_never_registration_proof(tmp_path: Path, record: str) -> None:
    path = tmp_path / "trades.jsonl"
    path.write_text(record)
    assert sample(path)["layout"] == "unsupported"
    assert inspect_source(path).layout == "unsupported"
    with pytest.raises(formats.ImportError):
        formats.check_profile_sample(path, declaration("plain"), "B")


def test_tar_links_and_damaged_container_cannot_supply_a_sample(tmp_path: Path) -> None:
    path = tmp_path / "archive.tar.gz"
    with tarfile.open(path, "w:gz") as archive:
        regular = tarfile.TarInfo("good.csv")
        regular.size = 4
        archive.addfile(regular, io.BytesIO(b"1,2\n"))
        link = tarfile.TarInfo("alias")
        link.type = tarfile.SYMTYPE
        link.linkname = "good.csv"
        archive.addfile(link)
    assert inspect_source(path, "good.csv").layout == "unsupported"
    make_tar(path, [("records.csv", b"1,2\n")])
    path.write_bytes(path.read_bytes()[:-2])
    assert inspect_source(path).layout == "unsupported"


def test_numeric_json_identity_cannot_become_text_in_registration(tmp_path: Path) -> None:
    path = tmp_path / "records.jsonl"
    path.write_text('{"symbol":3.50,"time":7,"price":1}')
    with pytest.raises(formats.ImportError):
        formats.check_profile_sample(path, declaration("plain"), "3.50")


@pytest.mark.parametrize(
    "stamp",
    [
        "1700000000.1234",
        "1.7000000001234e9",
        "-0.000000001",
        "9223372036.854775807",
        "-9223372036.854775808",
    ],
)
def test_bybit_fractional_seconds_in_gzip(tmp_path: Path, stamp: str) -> None:
    import tomllib

    profile = (
        ROOT / "data/.config/engine/normalize/profiles/trades/bybit.perpetual.linear.trades.toml"
    )
    with profile.open("rb") as source:
        definition = tomllib.load(source)
    entry = tmp_path / "trades.csv.gz"
    entry.write_bytes(
        gzip.compress(
            (
                "timestamp,symbol,side,size,price,tickDirection,trdMatchID,grossValue,homeNotional,foreignNotional,RPI\n"
                f"{stamp},BTCUSDT,Buy,1,100,PlusTick,1,1,1,100,0\n"
            ).encode()
        )
    )
    formats.check_profile_sample(entry, definition, "BTCUSDT")


@pytest.mark.parametrize(
    ("encoding", "stamp", "depth", "valid"),
    [
        ("unix_seconds", "1e-10", False, False),
        ("unix_seconds", "9223372036.854775808", False, False),
        ("unix_seconds", "-9223372036.854775809", False, False),
        ("unix_seconds", "1e999999999", False, False),
        ("unix_seconds", "0.10000000000000000000000000001", False, False),
        ("unix_milliseconds", "1e0", False, False),
        ("unix_milliseconds", "1.5e1", False, False),
        ("unix_milliseconds", "1e0", True, True),
        ("unix_milliseconds", "0.00000000000000000000000000001e29", True, False),
        ("unix_milliseconds", "0.0000000000000000000000000001e28", True, True),
        ("unix_milliseconds", "1.123456", False, False),
        ("unix_milliseconds", "1.123456", True, True),
        ("unix_milliseconds", "1.1234567", True, False),
        ("unix_microseconds", "-9223372036854776", False, False),
        ("unix_nanoseconds", "-9223372036854775808", False, True),
        ("unix_nanoseconds", "9223372036854775808", True, False),
        ("iso8601_nanoseconds", "2024-02-29T14:30:00.510827641+01:00", False, True),
        ("iso8601_nanoseconds", "2262-04-11T23:47:16.854775807Z", True, True),
        ("iso8601_nanoseconds", "2262-04-11T23:47:16.854775808Z", True, False),
        ("iso8601_nanoseconds", "2024-02-30T14:30:00Z", False, False),
        ("iso8601_nanoseconds", "2024-02-29T14:30:60Z", True, False),
        ("iso8601_nanoseconds", "2024-02-29T14:30:00+01:60", True, False),
        ("iso8601_nanoseconds", "2024-02-29T14:30:00.1234567890Z", False, False),
    ],
)
def test_registration_timestamp_contract(
    tmp_path: Path, encoding: str, stamp: str, depth: bool, valid: bool
) -> None:
    path = tmp_path / "records.jsonl"
    definition = declaration("plain")
    definition["normalization"] = {
        "target": "l2_snapshot" if depth else "trade",
        "event_timestamp": {"field": "hd.time"},
    }
    definition["fields"] = {"hd.time": {"encoding": encoding}}
    # Both quoted and numeric JSON fields reach the same Engine timestamp parser.
    tokens = [json.dumps(stamp)]
    if encoding != "iso8601_nanoseconds":
        tokens.append(stamp)
    for token in tokens:
        path.write_text('{"symbol":"B","hd":{"time":' + token + '},"price":1}')
        if valid:
            formats.check_profile_sample(path, definition, "B")
        else:
            with pytest.raises(formats.ImportError, match="timestamp"):
                formats.check_profile_sample(path, definition, "B")


@pytest.mark.parametrize(("token", "valid"), [("7", True), ('"7"', True), ("7e0", False)])
def test_registration_does_not_coerce_native_identity(
    tmp_path: Path, token: str, valid: bool
) -> None:
    path = tmp_path / "records.jsonl"
    path.write_text('{"symbol":"B","time":7,"price":1,"id":' + token + "}")
    if valid:
        formats.check_profile_sample(path, declaration("plain"), "B", {"id": 7})
    else:
        with pytest.raises(formats.ImportError, match="native identity"):
            formats.check_profile_sample(path, declaration("plain"), "B", {"id": 7})


def test_workbook_registration_uses_bounded_zip_sampling(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    path = tmp_path / "records.zip"
    definition = declaration("zip")
    definition["source"] = {"format": "xlsx", "container": "zip"}
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("nested/data.xlsx", b"PK\x03\x04workbook")
    formats.check_profile_sample(path, definition, "B")
    with pytest.raises(formats.ImportError, match="native identity"):
        formats.check_profile_sample(path, definition, "B", {"id": 7})
    monkeypatch.setattr(formats, "COMPRESSED_SAMPLE_BYTES", 8)
    assert "bounded sample read limit" in str(inspect_source(path).reason)
    with pytest.raises(formats.ImportError):
        formats.check_profile_sample(path, definition, "B")


@pytest.mark.parametrize("comment_length", [0, 65535])
def test_registration_refuses_zip64_directory_even_with_maximum_comment(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, comment_length: int
) -> None:
    path = tmp_path / "records.zip"
    definition = declaration("zip")
    definition["source"] = {"format": "xlsx", "container": "zip"}
    with monkeypatch.context() as patch:
        patch.setattr(zipfile, "ZIP64_LIMIT", 1)
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("data.xlsx", b"PK\x03\x04workbook")
            archive.comment = b"!" * comment_length
    assert b"PK\x06\x07" in path.read_bytes()
    with pytest.raises(formats.ImportError):
        formats.check_profile_sample(path, definition, "B")
    assert "ZIP64" in str(inspect_source(path).reason)
