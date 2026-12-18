"""Verify or complete exact shared trio trade obligations."""

from workshop.builder.trade_verification import Verifier
from workshop.conformance.shared_trio_cases import SUITE, Session
from workshop.conformance.sources import LoadedSource

_verifier = Verifier[Session](SUITE, LoadedSource(__file__))
verify = _verifier.verify
complete = _verifier.complete
