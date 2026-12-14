//! Offline Live composition. No transport or runtime dependency.
use marketforge_exchanges::{Access, Catalog, Encoding::*, Error, Exchange::*, Market::*};

#[test]
fn resolve_experimental_candidates() {
    let catalog = Catalog::load().unwrap();
    let json = catalog
        .websocket(Bybit, Spot, "publicTrade", Json, None, None)
        .unwrap();
    assert_eq!(json.endpoint.url, "wss://stream.bybit.com/v5/public/spot");
    let rest = catalog.rest(Bybit, Spot, "recent-trade").unwrap();
    assert_eq!(
        (rest.base, rest.path),
        ("https://api.bybit.com", "/v5/market/recent-trade")
    );
    let data = Sbe {
        schema_id: 1,
        version: 5,
    };
    let binary = catalog
        .websocket(Bitget, Linear, "books50", data, Some(50), Some(20))
        .unwrap();
    assert_eq!(binary.endpoint.control, Json);
    assert_eq!(binary.endpoint.data, data);
    assert_eq!(binary.feed.template_id, Some(1001));
}

#[test]
fn reject_ambiguous_or_restricted_candidates() {
    let catalog = Catalog::load().unwrap();
    for schema_id in [1, 2] {
        assert_eq!(
            catalog
                .websocket(
                    GateIo,
                    Spot,
                    "trades",
                    Sbe {
                        schema_id,
                        version: 2
                    },
                    None,
                    None
                )
                .unwrap_err(),
            Error::Unavailable(Access::Unresolved)
        );
    }
    assert_eq!(
        catalog
            .websocket(Okx, Inverse, "books-l2-tbt", Json, Some(400), Some(10))
            .unwrap_err(),
        Error::Unavailable(Access::Restricted)
    );
}
