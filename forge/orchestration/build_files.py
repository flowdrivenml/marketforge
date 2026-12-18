"""Descriptor-relative access to bounded local Builder metadata."""

import os
import stat
from collections.abc import Generator
from contextlib import contextmanager
from pathlib import Path

_MAX_BYTES = 256 * 1024


@contextmanager
def directory(name: str | Path, parent: int | None = None) -> Generator[int]:
    fd = os.open(name, os.O_DIRECTORY | os.O_NOFOLLOW | os.O_RDONLY, dir_fd=parent)
    try:
        yield fd
    finally:
        os.close(fd)


@contextmanager
def store(root: Path, kind: str) -> Generator[int]:
    with (
        directory(root) as project,
        directory("target", project) as target,
        directory("workshop", target) as workshop,
        directory(kind, workshop) as store,
    ):
        yield store


def read(parent: int, name: str) -> bytes:
    fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=parent)
    with os.fdopen(fd, "rb") as stream:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise ValueError("Invalid file")
        data = stream.read(_MAX_BYTES + 1)
    if len(data) > _MAX_BYTES:
        raise ValueError("Oversized metadata")
    return data
