"""Content identities for local verification inputs and imported Python code."""

import hashlib
import os
import stat
from collections.abc import Generator
from contextlib import contextmanager
from dataclasses import dataclass, field
from io import BufferedReader
from pathlib import Path


@contextmanager
def regular_file(path: str | Path) -> Generator[BufferedReader]:
    """Open a regular source, artifact or tool without waiting for a FIFO writer."""
    # Toolchain names can legitimately be symlinks. Check the opened target.
    with open(path, "rb", opener=lambda name, flags: os.open(name, flags | os.O_NONBLOCK)) as f:
        if not stat.S_ISREG(os.fstat(f.fileno()).st_mode):
            raise ValueError(f"Expected a regular file: {path}")
        yield f


def file_digest(path: str | Path) -> str:
    with regular_file(path) as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


@dataclass(frozen=True)
class LoadedSource:
    """Capture a Python source at import, before the first scope can be requested."""

    path: str
    _digest: str = field(init=False)

    def __post_init__(self) -> None:
        object.__setattr__(self, "_digest", file_digest(self.path))

    def checked_digest(self) -> str:
        if file_digest(self.path) != self._digest:
            raise ValueError(
                f"Verification source changed since import: {self.path}. Restart Python."
            )
        return self._digest


SOURCE = LoadedSource(__file__)
