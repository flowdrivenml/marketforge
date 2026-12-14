//! Development-only composition. No credential lookup or order operation.
use marketforge_auth::{
    Environment, Scope,
    ws::{Channel, Event, Session},
};
use marketforge_conformance::http::{get, head, peer};
use marketforge_execution::{AccountMode, Binding, Product, Terms, balance, check_reply};
use marketforge_http::{Client, Config};
use marketforge_numerical::{Decimal, Domain, FixedPointDecoder};
use marketforge_sdk::{
    Transmission,
    execution::{
        Balance, Category, Change, Fill, Instrument, Item, ItemResult, Order, Quantity, Reply,
        ReplyTime, Request, Side, Update,
    },
    http::HttpTransport,
    numerical::Denomination,
};
use tokio::time::{Duration, timeout};

const ACCOUNT: Scope<'static> = Scope {
    environment: Environment::BybitDemo,
    id: "local-a",
};
const OTHERS: [Scope<'static>; 2] = [
    Scope {
        id: "local-b",
        ..ACCOUNT
    },
    Scope {
        environment: Environment::BybitTestnet,
        ..ACCOUNT
    },
];

// A projection of one synthetic Bybit wallet update. No initial snapshot.
const WALLET: &str = r#"{"topic":"wallet","id":"w1","creationTime":1730000000001,
    "data":[{"accountType":"UNIFIED","coin":[{"coin":"USDT","walletBalance":"10.2500"}]}]}"#;

fn subscribed(channel: Channel) -> Session<'static> {
    let mut session = Session::new(ACCOUNT);
    let generation = session.begin_login().unwrap();
    assert!(matches!(
        session.accept(generation, r#"{"op":"auth","success":true}"#),
        Ok(Event::Authenticated)
    ));
    let id = session.begin_subscription(generation, channel).unwrap();
    let ack = format!(r#"{{"op":"subscribe","req_id":"{id}","success":true}}"#);
    assert_eq!(session.accept(generation, &ack), Ok(Event::Ready(channel)));
    session
}

#[test]
fn private_updates_require_a_matching_session_and_account() {
    let mut session = subscribed(Channel::Balance);
    let generation = session.generation();
    let Event::Private {
        channel: Channel::Balance,
        payload,
    } = session.accept(generation, WALLET).unwrap()
    else {
        panic!("expected wallet data")
    };
    let frame: serde_json::Value = serde_json::from_str(payload).unwrap();
    let coin = &frame["data"][0]["coin"][0];
    let update = Balance {
        account: session.scope(),
        time_ms: frame["creationTime"].as_u64().unwrap(),
        kind: Update::Delta,
        asset: coin["coin"].as_str().unwrap(),
        total: Change::Value(coin["walletBalance"].as_str().unwrap()),
        available: Change::Absent,
    };
    let cents = FixedPointDecoder::new(2, Domain::Signed).unwrap();
    for other in OTHERS {
        assert!(balance(other, "USDT", update, &cents).is_err());
    }
    let accepted = balance(ACCOUNT, "USDT", update, &cents).unwrap();
    assert_eq!(accepted.kind, Update::Delta);
    assert_eq!(accepted.time_ms, 1_730_000_000_001);
    assert_eq!(accepted.available, Change::Absent);
    assert!(matches!(accepted.total, Change::Value(n) if n.units() == 1025));
    session.disconnect();
    let next = session.begin_login().unwrap();
    assert_ne!(generation, next);
    assert!(session.accept(generation, WALLET).is_err());
}

#[tokio::test]
async fn lost_response_is_distinct_from_a_correlated_financial_reply() {
    // Drop a harmless GET after receipt. The transport cannot tell what happened.
    let (listener, uri) = peer().await;
    let mut client = Client::new(Config::default()).unwrap();
    let server = async {
        let (mut socket, _) = listener.accept().await.unwrap();
        assert!(head(&mut socket).await.starts_with("GET "));
    };
    let ((), result) = timeout(Duration::from_secs(5), async {
        tokio::join!(server, client.execute(get(&uri)))
    })
    .await
    .unwrap();
    assert_eq!(result.unwrap_err().transmission, Transmission::Uncertain);
    assert_eq!(client.failed_transmission(), Some(Transmission::Uncertain));

    // Independent scripted evidence. Only a scoped response supplies item facts.
    let mut session = subscribed(Channel::Executions);
    let generation = session.generation();
    let request = Request {
        account: session.scope(),
        generation,
        id: "r1",
    };
    let reply = Reply {
        request,
        timing: ReplyTime::Bybit {
            time_ms: Some(1_730_000_000_002),
        },
        code: "0",
        items: &[Item {
            time_ms: None,
            category: Category::Spot,
            symbol: "BTCUSDT",
            client_id: Some("c1"),
            result: ItemResult::Acknowledged { order_id: "o1" },
        }],
    };
    check_reply(request, &reply).unwrap();
    for account in OTHERS {
        assert!(check_reply(Request { account, ..request }, &reply).is_err());
    }
    assert!(
        check_reply(
            Request {
                id: "r2",
                ..request
            },
            &reply
        )
        .is_err()
    );
    // A separate execution message supplies price and incremental size.
    let wire = r#"{"topic":"execution","data":[{"category":"spot","symbol":"BTCUSDT",
        "orderId":"o1","orderLinkId":"c1","side":"Buy","execType":"Trade","execId":"e9",
        "execTime":"1730000000003","execPrice":"100.25","execQty":"0.123"}]}"#;
    let Event::Private {
        channel: Channel::Executions,
        payload,
    } = session.accept(generation, wire).unwrap()
    else {
        panic!("expected execution data")
    };
    let frame: serde_json::Value = serde_json::from_str(payload).unwrap();
    let row = &frame["data"][0];
    assert_eq!(row["category"], "spot");
    assert_eq!(row["execType"], "Trade");
    assert_eq!(row["side"], "Buy");
    let terms = Terms {
        instrument: Instrument {
            account: ACCOUNT,
            category: Category::Spot,
            symbol: "BTCUSDT",
            revision: 7,
        },
        mode: AccountMode::BybitUnified,
        base: "BTC",
        quote: "USDT",
        tick: Decimal::new(1, 2),
        lot: Decimal::new(1, 3),
        product: Product::Spot {
            quote_step: Decimal::new(1, 2),
        },
    };
    let price = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    let size = FixedPointDecoder::new(3, Domain::NonNegative).unwrap();
    let binding = Binding::new(terms, price, size).unwrap();
    let fill = Fill {
        order: Order {
            instrument: Instrument {
                account: session.scope(),
                symbol: row["symbol"].as_str().unwrap(),
                ..terms.instrument
            },
            order_id: row["orderId"].as_str().unwrap(),
            client_id: row["orderLinkId"].as_str(),
        },
        execution_id: row["execId"].as_str().unwrap(),
        time_ms: row["execTime"].as_str().unwrap().parse().unwrap(),
        side: Side::Buy,
        price: row["execPrice"].as_str().unwrap(),
        incremental: Quantity {
            unit: Denomination::Base,
            value: row["execQty"].as_str().unwrap(),
        },
        fee: None,
    };
    let observed = binding.fill(fill, "USDT", &price).unwrap();
    assert_eq!(observed.execution_id, "e9");
    assert_eq!(observed.price.units(), 10025);
    assert_eq!(observed.incremental.value.units(), 123);
    assert_eq!(observed.fee, None);
    assert_eq!(
        reply.items[0].result,
        ItemResult::Acknowledged {
            order_id: observed.order.order_id
        }
    );
    session.disconnect();
    let generation = session.begin_login().unwrap();
    assert!(
        check_reply(
            Request {
                generation,
                ..request
            },
            &reply
        )
        .is_err()
    );
}
