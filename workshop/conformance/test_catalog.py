"""Catalog evidence must remain bound to the exact local verification run."""

from pathlib import Path
from unittest.mock import Mock, patch

import pytest

from workshop.conformance import catalog
from workshop.conformance.test_evidence import VERIFIED
from workshop.registry.catalog import Candidate


def test_catalog_snapshot(tmp_path: Path) -> None:
    source = tmp_path / "src" / "native" / "schema.rs"
    inventory = tmp_path / "tests" / "inventory.rs"
    for file in (source, inventory, tmp_path / "Cargo.toml"):
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text("before")
    build = VERIFIED.model_copy(update={"component_profile": {"debuginfo": {"kind": "none"}}})
    candidate = Mock(spec=Candidate)
    candidate.binding = Mock()
    candidate.binding.declaration = Mock(
        implementation="marketforge-exchanges",
        version="1",
        contract="exchanges.websocket",
        revision="1",
        requirements=("B03.1",),
        representation="feed",
    )
    candidate.binding.configuration = {"market": "spot"}
    candidate.provenance = Mock(source="source", dependencies="deps", features="features")
    passed = "\n".join(f"test {name} ... ok" for name in catalog.CASES)
    with (
        patch.object(catalog, "ROOT", tmp_path),
        patch.object(catalog, "cargo_build", return_value=build),
        patch.object(catalog, "output", return_value=passed),
    ):
        suite = catalog.CatalogVerification()
        first, second = suite.required(candidate)
        expected = first.digest(), second.digest()
        assert first.verification_build is not None
        nested = first.verification_build.component_profile["debuginfo"]
        assert isinstance(nested, dict)
        nested["kind"] = "modified"
        assert first.digest() != expected[0]
        assert second.digest() == expected[1]
        build.component_profile.clear()
        assert tuple(case.digest() for case in suite.required(candidate)) == expected
        source.write_text("after")
        with pytest.raises(ValueError, match="Stale catalog"):
            suite.required(candidate)
