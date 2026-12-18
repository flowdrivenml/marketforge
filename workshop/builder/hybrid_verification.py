"""Verify or complete exact hybrid trade obligations."""

from workshop.builder.trade_verification import Verifier
from workshop.conformance.hybrid_cases import SUITE, Session

_verifier = Verifier[Session](SUITE, __file__)
verify = _verifier.verify
complete = _verifier.complete
