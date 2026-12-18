"""Verify or complete exact trio trade obligations."""

from workshop.builder.trade_verification import Verifier
from workshop.conformance.sources import LoadedSource
from workshop.conformance.trio_cases import SUITE, Session

_verifier = Verifier[Session](SUITE, LoadedSource(__file__))
verify = _verifier.verify
complete = _verifier.complete
