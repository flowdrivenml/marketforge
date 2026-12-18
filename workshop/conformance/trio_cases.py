"""Individual Bitget trio comparisons with the handwritten C04 oracle."""

from workshop.conformance import trade_cases
from workshop.conformance.sources import LoadedSource
from workshop.conformance.trade_cases import WRITERS as WRITERS
from workshop.conformance.trade_cases import Case as Case
from workshop.conformance.trade_cases import Result as Result
from workshop.conformance.trade_cases import observe as observe

EXPECTED = {
    "Burst": "three independent bursts",
    "Short": "early close",
    "Reject0": "subscription 0 rejection",
    "Reject2": "subscription 2 rejection",
    "Expire1": "subscription 1 expiry",
    "Expire2": "subscription 2 expiry",
    "ForeignReply": "subscription 1 correlation refusal",
    "ForeignTrade": "subscription 0 decode refusal",
    "BadTail": "subscription 2 decode refusal",
}
TEST = "generated::trio_case"
SUITE = trade_cases.Suite("trio", TEST, EXPECTED, LoadedSource(__file__))
fixture = SUITE.fixture
scopes = SUITE.scopes


class Session(trade_cases.Session):
    suite = SUITE
