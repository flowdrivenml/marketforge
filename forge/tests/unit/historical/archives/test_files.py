"""Basic content and compression validation without network or database access."""

import asyncio
import gzip
import io
import threading
import zipfile
from pathlib import Path

import pytest

from forge.historical.archives.storage.files import ArchiveFileError, disk, validate_file


@pytest.mark.parametrize(
    "content",
    [
        b"<html>error</html>",
        gzip.compress(b"<html>error</html>"),
        b"random document",
        b"\x1f\x8bbroken",
        b"",
    ],
)
def test_rejects_non_archives_and_error_documents(tmp_path: Path, content: bytes) -> None:
    path = tmp_path / "archive"
    path.write_bytes(content)
    with pytest.raises(ArchiveFileError):
        validate_file(path)


def test_zip_is_validated_without_extracting_members(tmp_path: Path) -> None:
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w") as archive:
        archive.writestr("../../outside.csv", b"a,b\n1,2\n")
    path = tmp_path / "archive.zip"
    path.write_bytes(output.getvalue())
    validate_file(path)
    assert list(tmp_path.iterdir()) == [path]


@pytest.mark.asyncio
@pytest.mark.parametrize("fail", [False, True])
async def test_disk_joins_after_repeated_cancellation(tmp_path: Path, fail: bool) -> None:
    started = asyncio.Event()
    release = threading.Event()
    loop = asyncio.get_running_loop()
    path = tmp_path / "joined"

    def write() -> None:
        loop.call_soon_threadsafe(started.set)
        assert release.wait(5)
        path.write_text("finished")
        if fail:
            raise OSError("publication failed")

    operation = asyncio.create_task(disk(write))
    try:
        await asyncio.wait_for(started.wait(), timeout=2)
        for _ in range(3):
            operation.cancel()
            await asyncio.sleep(0)
        assert not operation.done()
    finally:
        release.set()
    with pytest.raises(OSError if fail else asyncio.CancelledError):
        await asyncio.wait_for(operation, timeout=2)
    assert path.read_text() == "finished"
