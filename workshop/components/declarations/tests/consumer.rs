//! An external development consumer of the same typed settings used by Live.

#[cfg(feature = "numerical")]
#[test]
fn separate_fields_keep_identity_and_validate_before_use() {
    use marketforge_declarations::{decimal, fixed, ticks};
    use marketforge_numerical::{Decimal, Domain::*, Error};
    use marketforge_sdk::numerical::DecodeNumber;
    use serde_json::json;

    let (price, cents) = fixed(2, Signed).unwrap();
    let (quantity, millis) = fixed(3, Signed).unwrap();
    assert_eq!(price.implementation, "marketforge-numerical.fixed");
    assert_eq!(price.implementation, quantity.implementation);
    assert_eq!(price.version, quantity.version);
    assert_eq!(price.contract, "numerical.decode");
    assert_eq!(price.revision, "1");
    assert!(price.requirements.contains(&"C01.1"));
    assert_eq!(price.configuration, json!({"domain":"signed", "scale":2}));
    assert_ne!(price.configuration, quantity.configuration);
    assert_eq!(cents.decode_text(b"-12.35").unwrap().units(), -1235);
    assert_eq!(millis.decode_text(b"-12.35").unwrap().units(), -12350);
    let (unsigned, positive) = fixed(2, NonNegative).unwrap();
    assert_ne!(price.capabilities, unsigned.capabilities);
    assert_eq!(positive.decode_text(b"-1"), Err(Error::Negative));
    assert_eq!(fixed(29, Signed).unwrap_err(), Error::InvalidScale);

    let (tick, index) = ticks(Some(Decimal::new(50, 3)), NonNegative).unwrap();
    assert_eq!(tick.configuration["quantum"], "0.05");
    assert_eq!(
        tick,
        ticks(Some(Decimal::new(5, 2)), NonNegative).unwrap().0
    );
    assert_eq!(index.decode_text(b"12.35").unwrap().ticks(), 247);
    assert_eq!(index.decode_text(b"12.36"), Err(Error::Inexact));
    assert_eq!(ticks(None, Signed).unwrap_err(), Error::MissingTick);
    assert_eq!(
        ticks(Some(Decimal::ZERO), Signed).unwrap_err(),
        Error::InvalidTick
    );
    let (compatibility, decoder) = decimal(Signed);
    assert_eq!(compatibility.contract, price.contract);
    assert_ne!(compatibility.representation, price.representation);
    assert_eq!(
        decoder.decode_text(b"-12.35").unwrap(),
        Decimal::new(-1235, 2)
    );

    let mut exported = json!(price);
    assert!(price.matches_export(&exported));
    assert!(!quantity.matches_export(&exported));
    exported["representation"] = json!("ticks_i64");
    assert!(!price.matches_export(&exported));
}

#[cfg(feature = "exchanges")]
#[test]
fn mixed_encoding_requires_an_exact_experimental_selection() {
    use marketforge_declarations::feed;
    use marketforge_exchanges::{Catalog, Encoding::*, Exchange::*, Market::*};
    use serde_json::json;

    let catalog = Catalog::load().unwrap();
    let select = |exchange, encoding| {
        feed(
            &catalog,
            exchange,
            Spot,
            "publicTrade",
            encoding,
            None,
            None,
        )
    };
    let (sbe, candidate) = select(
        Bitget,
        Sbe {
            schema_id: 1,
            version: 5,
        },
    )
    .unwrap();
    assert_eq!(candidate.endpoint.control, Json);
    assert_eq!(sbe.configuration["data"]["format"], "sbe");
    assert_eq!(sbe.capabilities["control"]["format"], "json");
    assert_eq!(sbe.capabilities["template_id"], 1003);
    assert!(
        select(
            Bitget,
            Sbe {
                schema_id: 1,
                version: 4
            }
        )
        .is_err()
    );
    assert!(
        select(
            Bybit,
            Sbe {
                schema_id: 1,
                version: 0
            }
        )
        .is_err()
    );
    assert!(
        feed(
            &catalog,
            GateIo,
            Spot,
            "trades",
            Sbe {
                schema_id: 2,
                version: 2
            },
            None,
            None
        )
        .is_err()
    );
    let json = select(Bitget, Json).unwrap().0;
    assert_ne!(json.configuration, sbe.configuration);
    let mut forged = json!(sbe);
    forged["verified"] = json!(true);
    assert!(!sbe.matches_export(&forged));
}

#[cfg(feature = "websocket")]
#[test]
fn explicit_default_and_independent_ws_limits() {
    use marketforge_declarations::websocket;
    use marketforge_websocket::Config;
    use std::time::Duration;

    let default = websocket(&Config::default()).unwrap();
    let mut config = Config {
        nodelay: true,
        close_timeout: Duration::from_secs(5),
        ..Default::default()
    };
    assert_eq!(websocket(&config).unwrap(), default);
    config.max_message_bytes = 512;
    config.write_timeout = Duration::new(0, 1);
    let bounded = websocket(&config).unwrap();
    assert_eq!(bounded.configuration["write_timeout"]["nanos"], 1);
    assert_eq!(
        bounded.configuration["read_timeout"],
        default.configuration["read_timeout"]
    );
    assert_eq!(bounded.capabilities["single_frame_payload_limit"], 512);
    assert_ne!(default.configuration, bounded.configuration);
    assert!(bounded.configuration.get("roots").is_none());
    config.roots.roots.pop();
    assert!(websocket(&config).is_err());
    assert!(
        websocket(&Config {
            read_timeout: Duration::MAX,
            ..Default::default()
        })
        .is_err()
    );
}

#[cfg(feature = "http")]
#[tokio::test]
async fn effective_limits_agree_with_live_transport() {
    use marketforge_declarations::http;
    use marketforge_http::{Cause, Config, Request};
    use marketforge_sdk::http::HttpTransport;
    use std::time::Duration;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    assert!(matches!(
        http(Config {
            max_response_bytes: 0,
            ..Default::default()
        }),
        Err(Cause::Config)
    ));
    let (standard, mut reusable) = http(Config::default()).unwrap();
    let (small, mut fresh) = http(Config {
        reuse_for: None,
        max_response_bytes: 4,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(standard.capabilities["same_origin_reuse"], true);
    assert_eq!(small.capabilities["same_origin_reuse"], false);
    assert_eq!(small.configuration["max_response_bytes"], 4);
    assert_eq!(
        standard.configuration["request_timeout"],
        small.configuration["request_timeout"]
    );
    tokio::time::timeout(Duration::from_secs(5), async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let uri = format!("http://{}/snapshot", listener.local_addr().unwrap());
        let peer = async {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut head = Vec::new();
                while !head.ends_with(b"\r\n\r\n") {
                    assert!(head.len() < 1024);
                    head.push(stream.read_u8().await.unwrap());
                }
                stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\n12.35")
                    .await
                    .unwrap();
            }
        };
        let request = || Request::get(&uri).body(Vec::new()).unwrap();
        let ((), large, tiny) =
            tokio::join!(peer, reusable.execute(request()), fresh.execute(request()));
        assert_eq!(large.unwrap().body(), b"12.35");
        assert!(matches!(tiny.unwrap_err().cause, Cause::Capacity));
    })
    .await
    .unwrap();
}

#[cfg(feature = "books")]
#[test]
fn book_policy_is_bound_to_the_actual_constructor() {
    use marketforge_declarations::books::{Units, dense, tree, vector};
    use marketforge_depth::Denomination;
    let u = Units {
        instrument: "spot/book/v1",
        price: 2,
        quantity: 4,
        denomination: Denomination::Base,
    };
    assert!(dense::<true, false>(u, 10, 5, 1).is_err());
    let (a, book) = dense::<true, false>(u, 10, 14, 2).unwrap();
    let b = dense::<false, false>(u, 10, 14, 2).unwrap().0;
    assert_eq!(book.capacity_per_side(), Some(3));
    assert_eq!(a.implementation, b.implementation);
    assert!(!a.matches_export(&serde_json::to_value(b).unwrap()));
    let (d, v) = vector::<true, true>(u, 4).unwrap();
    assert_eq!(
        d.configuration["storage"]["capacity_per_side"],
        v.capacity_per_side().unwrap()
    );
    assert_eq!(d.capabilities["changes"], true);
    assert_ne!(d.implementation, tree::<true>(u).0.implementation);
}
