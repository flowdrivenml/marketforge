"""Individual Bitget shared trio comparisons with the handwritten C04 oracle."""

from workshop.conformance import trade_cases
from workshop.conformance.sources import LoadedSource
from workshop.conformance.trade_cases import Case as Case
from workshop.conformance.trade_cases import Result as Result

EXPECTED = {
    "Accepted": "reverse confirmations and deliveries",
    "Rejected": "subscription zero rejected",
    "Malformed": "malformed frame rejected atomically",
    "Short": "confirmed close below shared limit",
    "Exhausted": "shared limit exhausted with pending confirmations",
    "CrossSymbol": "foreign or contradictory symbol rejected atomically",
}
TEST = "generated::shared_trio_case"
SUITE = trade_cases.Suite("shared_trio", TEST, EXPECTED, LoadedSource(__file__))


class Session(trade_cases.Session):
    suite = SUITE
