"""Contract and failure controls for the opt-in v2 OKX pair."""

import subprocess
from pathlib import Path

import pytest

from workshop.builder import generate
from workshop.builder.depth import DepthPair
from workshop.builder.generate_depth import emit_depth
from workshop.builder.plan import resolve
from workshop.conformance.paired_depth import paired


@pytest.mark.asyncio
async def test_v2_owner_contract() -> None:
    base = paired("prefix")
    pair = base.model_copy(update={"reconnect": "native-v2"})
    original = await resolve(base)
    plan = await resolve(pair)
    generate.validate(plan)
    assert plan.identity != original.identity and "reconnect" not in original.snapshot()
    for owner in (0, 1):
        role = f"{owner}.session"
        b = plan.nodes[role].candidate.binding
        assert b.declaration.version == b.declaration.revision == "2"
        assert b.configuration["reconnects"] == 1 - owner
        assert b.configuration["backoff_ms"] == 1 and b.configuration["v2_publication_cap"] == 2
        assert original.nodes[role].candidate.binding.declaration.version == "1"
    with pytest.raises(ValueError):
        await resolve(pair, imported=original.snapshot())
    for change in ({"storage": "none"}, {"snapshot": 400}, {"frame_limit": 0}):
        with pytest.raises(ValueError):
            DepthPair.model_validate(
                pair.model_copy(update={"ordinary": base.ordinary.model_copy(update=change)})
            )


def test_refused_generation_fence(tmp_path: Path) -> None:
    # Exercise the actual emitted report macro under deterministic queue pressure.
    # Drop's invalidation result is ignored; the next generation must still stop.
    source = emit_depth(paired("prefix").model_copy(update={"reconnect": "native-v2"}))
    start = source.index("let mut refused = false;")
    end = source.index("live_depth::run", start)
    assert "limit != 2" in source and "reconnects: u16::from(subscription == 0)" in source
    main = tmp_path / "main.rs"
    main.write_text(
        "fn main() { let (out, rx) = std::sync::mpsc::sync_channel(4);"
        + source[start:end]
        + """
        let mut callback = |event: &str| report!(out, "{}", event).is_ok();
        for _ in 0..4 { assert!(callback("gen1")); }
        assert!(!callback("invalidated gen1"));
        for _ in 0..4 { assert_eq!(rx.recv().unwrap(), "gen1"); }
        assert!(!callback("recovering gen2"));
        assert!(!callback("published gen2"));
        assert!(rx.try_recv().is_err()); }
        """
    )
    exe = tmp_path / "check"
    subprocess.run(["rustc", "--edition=2024", str(main), "-o", str(exe)], check=True, timeout=30)
    subprocess.run([exe], check=True, timeout=5)
