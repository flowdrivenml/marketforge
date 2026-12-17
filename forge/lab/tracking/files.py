"""Private run storage. No path traversal through links or replacement on commit."""

import ctypes
import hashlib
import os
import shutil
import stat
from collections.abc import Generator
from contextlib import ExitStack, contextmanager
from pathlib import Path
from typing import BinaryIO
from uuid import uuid4

from forge.lab import projects

_READ = os.O_RDONLY | os.O_NOFOLLOW
_DIRECTORY = _READ | os.O_DIRECTORY


@contextmanager
def directory(parent: int, name: str) -> Generator[int]:
    fd = os.open(name, _DIRECTORY, dir_fd=parent)
    try:
        yield fd
    finally:
        os.close(fd)


@contextmanager
def regular(parent: int, name: str) -> Generator[BinaryIO]:
    fd = os.open(name, _READ | os.O_NONBLOCK, dir_fd=parent)
    with os.fdopen(fd, "rb") as stream:
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
            raise ValueError("Expected an unaliased regular file.")
        yield stream
        after = os.stat(name, dir_fd=parent, follow_symlinks=False)
        if not os.path.samestat(info, after) or info.st_ctime_ns != after.st_ctime_ns:
            raise ValueError("File changed during access.")


def fingerprint(source: Path, *, copy_to: BinaryIO | None = None) -> str:
    if ".." in source.parts:
        raise ValueError("Invalid source path.")
    with ExitStack() as stack:
        parent = projects.open_directory(stack, source.absolute().parent)
        with regular(parent, source.name) as stream:
            return digest(stream, copy_to)


def digest(stream: BinaryIO, copy_to: BinaryIO | None = None) -> str:
    sha = hashlib.sha256()
    size = 0
    while chunk := stream.read(1024 * 1024):
        sha.update(chunk)
        size += len(chunk)
        if copy_to is not None:
            copy_to.write(chunk)
    return f"sha256:{sha.hexdigest()}:{size}"


@contextmanager
def create(parent: int, name: str) -> Generator[BinaryIO]:
    fd = os.open(name, os.O_CREAT | os.O_WRONLY | os.O_EXCL, 0o600, dir_fd=parent)
    with os.fdopen(fd, "wb") as stream:
        yield stream
        stream.flush()
        os.fsync(fd)


def occupied(parent: int, name: str) -> bool:
    try:
        os.stat(name, dir_fd=parent, follow_symlinks=False)
        return True
    except FileNotFoundError:
        return False


def commit(parent: int, stage: str, final: str) -> None:
    # POSIX rename can overwrite an unrelated empty directory. Linux
    # renameat2 with RENAME_NOREPLACE publishes the entire tree exclusively.
    libc = ctypes.CDLL(None, use_errno=True)
    if not hasattr(libc, "renameat2"):
        raise OSError("Atomic directory publication requires renameat2.")
    rename = libc.renameat2
    rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    rename.restype = ctypes.c_int
    if rename(parent, os.fsencode(stage), parent, os.fsencode(final), 1):
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error))
    os.fsync(parent)


@contextmanager
def stage(parent: int) -> Generator[tuple[str, int]]:
    name = f".{uuid4()}.tmp"
    os.mkdir(name, 0o700, dir_fd=parent)
    with directory(parent, name) as folder:
        try:
            yield name, folder
        finally:
            try:
                entry = os.stat(name, dir_fd=parent, follow_symlinks=False)
            except FileNotFoundError:
                pass
            else:
                if os.path.samestat(os.fstat(folder), entry):
                    shutil.rmtree(name, dir_fd=parent)
