"""Portable Linux preflight for the single local CPU-specialized release."""

import os
import platform
import re
from pathlib import Path
from typing import Literal

from workshop.registry.catalog import Record

TARGET = "x86_64-unknown-linux-gnu"
FLAG = "-Ctarget-cpu=x86-64-v2"
# rustc --print cfg exposes Rust feature names. Linux reports SSE3 as pni.
_RUST = {"cmpxchg16b", "fxsr", "popcnt", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"}
# Include baseline ISA and LAHF/SAHF, which have no separate Rust cfg here.
_LINUX = frozenset(
    "lm fpu cx8 cmov fxsr mmx syscall sse sse2 cx16 lahf_lm popcnt pni sse4_1 sse4_2 ssse3".split()
)


class CpuUnavailable(ValueError):
    """The host cannot establish the complete requested execution contract."""


class Cpu(Record):
    flag: Literal["-Ctarget-cpu=x86-64-v2"] = FLAG
    rust_features: tuple[str, ...] = tuple(sorted(_RUST))
    linux_flags: tuple[str, ...] = tuple(sorted(_LINUX))


def requirements(target: str, cfg: str) -> Cpu:
    features = re.findall(r'^target_feature="([^"]+)"$', cfg, re.MULTILINE)
    if target != TARGET or sorted(features) != sorted(_RUST):
        raise CpuUnavailable(f"Unsupported {target} x86-64-v2 compiler features: {features}")
    return Cpu()


def _check_processors(info: str, online: int, affinity: set[int]) -> None:
    seen: set[int] = set()
    for block in info.strip().split("\n\n"):
        ids = re.findall(r"^processor[ \t]*:[ \t]*(\d+)$", block, re.MULTILINE)
        flags = re.findall(r"^flags[ \t]*:[ \t]*(.*)$", block, re.MULTILINE)
        if len(ids) != 1 or len(flags) != 1 or int(ids[0]) in seen:
            raise CpuUnavailable("Ambiguous processor evidence")
        seen.add(int(ids[0]))
        missing = _LINUX.difference(flags[0].split())
        if missing:
            raise CpuUnavailable(f"CPU {ids[0]} lacks x86-64-v2 flags: {sorted(missing)}")
    if len(seen) != online or not affinity or not affinity <= seen:
        raise CpuUnavailable("Incomplete processor coverage")


def preflight(cpu: Cpu) -> None:
    """Check all online CPUs, even if this thread currently has restricted affinity."""
    if cpu != Cpu() or (platform.system(), platform.machine()) != ("Linux", "x86_64"):
        raise CpuUnavailable("Expected a Linux x86-64 host and the complete v2 contract")
    try:
        affinity = os.sched_getaffinity(0)
        online = os.sysconf("SC_NPROCESSORS_ONLN")
        _check_processors(Path("/proc/cpuinfo").read_text(), online, affinity)
        if affinity != os.sched_getaffinity(0) or online != os.sysconf("SC_NPROCESSORS_ONLN"):
            raise CpuUnavailable("Processor availability changed during preflight")
    except (OSError, UnicodeError, AttributeError) as error:
        raise CpuUnavailable("Processor evidence unavailable") from error
