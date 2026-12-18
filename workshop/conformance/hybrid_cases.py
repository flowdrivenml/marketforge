"""Individual Bitget hybrid comparisons with the handwritten C04 oracle."""

from workshop.conformance import trade_cases
from workshop.conformance.sources import LoadedSource
from workshop.conformance.trade_cases import WRITERS as WRITERS
from workshop.conformance.trade_cases import Case as Case
from workshop.conformance.trade_cases import Result as Result
from workshop.conformance.trade_cases import observe as observe

EXPECTED = {
    "Partial": "partial acknowledgement",
    "Burst": "shared burst",
    "Short": "early close",
    "PendingCap": "incomplete at cap",
    "PendingClose": "incomplete on close",
    "RejectShared": "second shared rejection",
    "RejectIsolated": "isolated rejection",
    "ExpireShared": "second shared expiry",
    "ForeignReply": "correlation refusal",
    "ForeignTrade": "isolated decode refusal",
    "BadTail": "shared decode refusal",
}
TEST = "generated::hybrid_case"
SUITE = trade_cases.Suite("hybrid", TEST, EXPECTED, LoadedSource(__file__))
fixture = SUITE.fixture
scopes = SUITE.scopes


class Session(trade_cases.Session):
    suite = SUITE
