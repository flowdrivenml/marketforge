"""Verify or complete exact OKX pair trade obligations."""

from workshop.builder.trade_verification import Verifier
from workshop.conformance.okx_pair_cases import SUITE, Session
from workshop.conformance.sources import LoadedSource

_verifier = Verifier[Session](SUITE, LoadedSource(__file__))
verify = _verifier.verify
complete = _verifier.complete
