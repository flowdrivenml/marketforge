"""Synthetic observations only. Never invoke a compiler or start a benchmark."""

import hashlib
from pathlib import Path
from unittest.mock import Mock
from uuid import UUID

import pytest

from forge import deployment
from forge.lab.optimization import live, placement


def sha(n: int) -> str:
    return hashlib.sha256(str(n).encode()).hexdigest()


def result(rate: live.Rate) -> live.Comparison:
    study = live.Study(
        study_id=UUID(int=42),
        revision=1,
        protocol="e08-depth-v1",
        rate=rate,
        host="fixture",
        node="fixture-node",
        affinity=(10, 11),
        checkout="a" * 40,
    )
    return live.Comparison(
        study=study,
        campaign=live.Campaign(attempt=UUID(int=rate), manifest=sha(rate), receipt=sha(rate + 200)),
        builds=(
            live.Build(plan=sha(1), recipe=sha(2), executable=sha(3)),
            live.Build(plan=sha(4), recipe=sha(5), executable=sha(6)),
        ),
        workload=sha(rate + 100),
        observations=tuple(sha(i + rate + 1) for i in range(96)),
        completion_p99_ns=((100, 80), (120, 98), (110, 82)),
        signal="lower",
        service_passed=(True, True),
    )


def test_study_scope() -> None:
    a = result(1000)
    assert a.objectives_ns == (110, 82)
    assert a.candidate == "prefix" and a.study.options == ("direct", "prefix")
    for update in ({"rate": 1000.0}, {"rate": 2000}, {"revision": True}, {"transport": "udp"}):
        with pytest.raises(ValueError):
            live.Study.model_validate({**a.study.model_dump(), **update})
    compiler = a.study.model_copy(update={"protocol": "compiler-pairs-v1"})
    assert compiler.options == ("release", "thin-lto")
    assert compiler.digest != a.study.digest
    with pytest.raises(ValueError, match="1000 frames"):
        live.Study.model_validate(compiler.model_copy(update={"rate": 10000}))
    audit = Mock()
    with pytest.raises(ValueError, match="holdout"):
        live.validate(
            compiler,
            option="prefix",
            search=a.campaign,
            selected_digest=a.digest,
            validation=a.campaign,
            audit=audit,
        )
    audit.assert_not_called()


def test_explicit_profile(tmp_path: Path) -> None:
    a, b = result(1000), result(10000)

    def audit(study: live.Study, campaign: live.Campaign) -> live.Comparison:
        comparison = result(study.rate)
        assert campaign == comparison.campaign
        return comparison

    profile = live.validate(
        a.study,
        option="prefix",
        search=a.campaign,
        selected_digest=a.digest,
        validation=b.campaign,
        audit=audit,
    )
    assert profile.validation == b and not list(tmp_path.iterdir())
    pin = live.register(tmp_path, profile, audit=audit)
    assert pin == live.register(tmp_path, profile, audit=audit)
    assert live.reopen(tmp_path, pin, audit=audit) == profile
    with pytest.raises(ValueError, match="Changed evidence"):
        live.reopen(
            tmp_path,
            pin,
            audit=Mock(
                side_effect=[
                    a,
                    b.model_copy(update={"observations": tuple(sha(i) for i in range(96))}),
                ]
            ),
        )
    path = tmp_path / pin / "profile.json"
    extra = tmp_path / pin / "other.json"
    extra.touch()
    with pytest.raises(ValueError, match="Unexpected profile files"):
        live.reopen(tmp_path, pin, audit=audit)
    extra.unlink()
    path.write_text("{}")
    with pytest.raises(ValueError, match="Invalid profile pin"):
        live.reopen(tmp_path, pin, audit=audit)
    with pytest.raises(ValueError, match="Invalid profile pin"):
        live.register(tmp_path, profile, audit=audit)
    assert path.read_text() == "{}"


def test_reject_inapplicable_validation() -> None:
    a, b = result(1000), result(10000)
    audit = Mock(return_value=a)
    with pytest.raises(ValueError, match="supervised"):
        live.validate(
            a.study,
            option="prefix",
            search=a.campaign.model_copy(update={"receipt": None}),
            selected_digest=a.digest,
            validation=b.campaign,
            audit=audit,
        )
    audit.assert_not_called()
    with pytest.raises(ValueError, match="Inapplicable selection"):
        live.validate(
            a.study,
            option="prefix",
            search=a.campaign,
            selected_digest=b.digest,
            validation=b.campaign,
            audit=audit,
        )
    audit.assert_called_once_with(a.study, a.campaign)
    for update in (
        {"observations": (*b.observations[:-1], a.observations[0])},
        {"observations": (*b.observations[:-1], b.observations[0])},
        {"workload": a.workload},
        {"campaign": a.campaign},
        {"study": a.study},
        {"study": b.study.model_copy(update={"host": "other"})},
        {"signal": "inconclusive"},
        {"signal": "higher"},
        {"service_passed": (False, True)},
        {"builds": b.builds[::-1]},
    ):
        with pytest.raises(ValueError):
            live.Profile(option="prefix", search=a, validation=b.model_copy(update=update))


def test_screen_effective_affinity() -> None:
    target = deployment.Profile(
        version=1,
        ssh_alias="fixture",
        layout="/srv/mf",
        os_name="linux",
        architecture="x86_64",
        target="x86_64-unknown-linux-gnu",
        libc="glibc",
        min_glibc="2.36",
        cpu_flags=("sse2",),
        min_writable_bytes=1000,
    )
    requirements = deployment.ArtifactRequirements.model_validate(
        {**target.model_dump(exclude={"version", "ssh_alias", "layout"}), "instance": "bench"}
    )
    facts = deployment.Facts(
        os_name=target.os_name,
        architecture=target.architecture,
        target=target.target,
        libc=target.libc,
        libc_version="2.36",
        online=(10, 11),
        processors={10: ("sse2",), 11: ("sse2",)},
        layout=target.layout,
        writable=True,
        writable_bytes=1000,
    )
    assert placement.screen(target, requirements, facts, allowed=(10, 11)).eligible
    assert placement.screen(target, requirements, facts, allowed=(11,)).unavailable == (10,)
    assert not placement.screen(target, requirements, facts, allowed=None).eligible
    stale = facts.model_copy(update={"writable_bytes": 999})
    assert not placement.screen(target, requirements, stale, allowed=(10, 11)).eligible
    with pytest.raises(ValueError):
        placement.screen(target, requirements, facts, allowed=(10, 11, 12))


def test_optuna_projection() -> None:
    pytest.importorskip("optuna")
    pair = result(1000)
    audit = Mock(return_value=pair)
    view = live.analyze(pair.study, pair.campaign, audit=audit)
    assert view.study_name == pair.digest
    assert [t.value for t in view.trials] == [110.0, 82.0]
    assert view.best_params == {"analytics": "prefix"}
    assert view.trials[0].user_attrs["source"] == "retained"
    assert view.trials[1].user_attrs["campaign"]["manifest"] == pair.campaign.manifest
    with pytest.raises(ValueError, match="Unexpected comparison"):
        live.analyze(pair.study, result(10000).campaign, audit=audit)
    audit.return_value = pair.model_copy(update={"service_passed": (True, False)})
    with pytest.raises(ValueError, match="service constraints"):
        live.analyze(pair.study, pair.campaign, audit=audit)
