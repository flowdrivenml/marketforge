"""Exact C04 controls for shared, dedicated and mixed OKX spot trade pairs."""

from workshop.builder.plan import Subscription, Trades
from workshop.conformance import trade_cases
from workshop.conformance.sources import LoadedSource
from workshop.conformance.trade_cases import Case as Case
from workshop.conformance.trade_cases import Result as Result

TEST = "generated::pair::okx_pair::allocation_case"
EXPECTED = {
    "Accepted": "reverse-order delivery and exact native trade grouping",
    "Exhausted": "shared cap exhausted with pending confirmation",
    "WrongId": "request ID correlation refusal",
    "Sibling": "sibling argument correlation refusal",
    "Rejected": "subscription 1 rejection",
    "Tail": "malformed tail rejected atomically",
    "Expired": "subscription 1 expiry despite early data",
    "GroupedRow": "grouped row refused on individual channel",
}


def pair() -> Trades:
    return Trades(
        feed="okx",
        market="spot",
        encoding="json",
        frame_limit=2,
        subscriptions=tuple(
            Subscription(
                symbol=symbol,
                revision=7,
                native="base",
                price_scale=scale,
                quantity_scale=scale,
                signed_size=False,
            )
            for scale, symbol in enumerate(("BTC-USDT", "ETH-USDT"), start=1)
        ),
    )


class PairSuite(trade_cases.Suite):
    def fixture(self, spec: Trades) -> tuple[str, tuple[str, ...]]:
        reference = pair().model_copy(
            update={
                "allocation": spec.allocation,
                "feed": spec.feed,
                "second_feed": spec.second_feed,
                "limits": spec.limits,
                "require_verified": spec.require_verified,
            }
        )
        if spec != reference or not spec.okx_pair:
            raise ValueError("Expected the exact OKX spot trade pair")
        if spec.allocation == "one_connection" and spec.second_feed is None:
            return "okx_shared", ("Accepted", "Exhausted")
        if spec.allocation != "dedicated":
            raise ValueError("Expected a supported OKX allocation")
        if spec.second_feed is None:
            return "okx_dedicated", ("Accepted", "WrongId", "Sibling", "Rejected", "Tail")
        mixed = ("Accepted", "Sibling", "Rejected", "Expired")
        if spec.feed == "okx" and spec.second_feed == "okx-all":
            return "okx_mixed", (*mixed, "GroupedRow")
        if spec.feed == "okx-all" and spec.second_feed == "okx":
            return "okx_mixed_reversed", (*mixed, "Tail")
        raise ValueError("Expected distinct OKX channels")

    def frame_limit(self, spec: Trades, name: str) -> int:
        return 2 if spec.allocation == "one_connection" and name == "Accepted" else 1


SUITE = PairSuite("okx_pair", TEST, EXPECTED, LoadedSource(__file__))


class Session(trade_cases.Session):
    suite = SUITE
