use super::*;
use marketforge_execution::lifecycle::{Decision, SendState, Source};
use marketforge_numerical::Decimal;
use marketforge_sdk::{
    execution::{Fill, Order, Quantity, Report, Side, Status},
    numerical::Denomination,
};
use tokio::time::timeout;

// An explicit point lookup proves this assignment. Neither a private push
// nor matching an echoed client id would establish it.
fn reconcile(item: &mut tracked::Ledger, expected: Option<Decision>) {
    let order = Order {
        instrument: item.terms.instrument,
        order_id: "42",
        client_id: Some("L1"),
    };
    let owner = item.owner;
    let tracker = &mut item.tracker;
    let source = Source {
        owner,
        order,
        revision: 1,
    };
    tracker.resolve(source, item.attempt, true).unwrap();
    let size = Quantity {
        value: "2.00",
        unit: Denomination::Base,
    };
    let report = Report {
        order,
        status: Status::Filled,
        time_ms: TIME,
        cumulative: size,
        reason: None,
    };
    tracker.snapshot(source, report).unwrap();
    assert_eq!(tracker.view().order_gap, None);
    assert_eq!(tracker.view().fills, 0);
    assert_eq!(tracker.view().status, Some(Status::Filled));
    let fill = Fill {
        order,
        side: Side::Buy,
        price: "100.10",
        time_ms: TIME,
        execution_id: "E1",
        incremental: size,
        fee: None,
    };
    for revision in 2..=3 {
        let scan = tracker.begin(Source { revision, ..source }).unwrap();
        tracker.page(scan, 0, &[(fill, "USDT")], true).unwrap();
        assert_eq!(tracker.view().identified, Decimal::new(2, 0));
        assert_eq!(tracker.view().fills, 1);
        assert!(tracker.view().execution_gap.is_none());
        assert_eq!(tracker.action(item.attempt).unwrap().reply, expected);
    }
}

#[tokio::test]
async fn g04_lost_and_interrupted_writes_survive_reconnect() {
    tokio::time::timeout(Duration::from_secs(30), lost_placement_matrix())
        .await
        .unwrap();
}

async fn lost_placement_matrix() {
    for interrupted in [true, false] {
        let env = OkxDemo;
        let mut c = Client::new(scope(env), Service::Private).unwrap();
        let mut b = Budget::default();
        let (g, mut peer, _) = connect(&mut c, &mut b, env, &hmac(env)).await;
        respond(&mut c, g, &mut peer, LOGIN).await.unwrap();
        let (p, mut ledgers) = tracked::place(&mut Default::default(), env, g, true, false);
        let item = &mut ledgers[0];
        let place = item.attempt;
        let time = clock(env);
        let mut visible = 0;
        if interrupted {
            c.hold_order = true;
            tokio::select! {
                _=c.order(g,&mut b,&time,p)=>panic!(),
                msg=read(&mut peer)=>{assert_eq!(msg["op"],"order");visible+=1;}
            }
            c.hold_order = false;
            assert_eq!(c.failed_transmission(), Some(Transmission::Uncertain));
            item.tracker.transmit(place, SendState::Uncertain).unwrap();
            assert_eq!(c.receive(g).await, Err(Error::Disconnected));
        } else {
            tokio::time::pause();
            let sent = Instant::now();
            let n = c.order(g, &mut b, &time, p).await.unwrap();
            item.written(&format!("o{n}"));
            assert_eq!(read(&mut peer).await["op"], "order");
            visible += 1;
            // Poll once, cancel the receive, then poll at exact expiry.
            assert!(futures_util::poll!(Box::pin(c.receive(g))).is_pending());
            tokio::time::advance(sent + Duration::from_secs(4) - Instant::now()).await;
            assert_eq!(Instant::now(), sent + Duration::from_secs(4));
            assert_eq!(c.receive(g).await, Err(Error::Timeout));
            tokio::time::resume();
        }
        item.tracker.disconnect(item.owner).unwrap();
        assert!(item.tracker.view().order_gap.is_some());
        assert!(item.tracker.view().execution_gap.is_some());
        assert!(!matches!(peer.next().await, Some(Ok(Message::Text(_)))));
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(1)).await;
        tokio::time::resume();
        let (next, mut peer, _) = connect(&mut c, &mut b, env, &hmac(env)).await;
        assert!(next > g);
        respond(&mut c, next, &mut peer, LOGIN).await.unwrap();
        item.owner.generation = next;
        item.tracker.reconnect(item.owner).unwrap();
        assert_eq!(c.receive(g).await, Err(Error::Generation));
        assert!(item.tracker.view().order_gap.is_some());
        assert!(
            timeout(Duration::from_millis(20), peer.next())
                .await
                .is_err()
        );
        assert_eq!(visible, 1);
        // Explicit follow-up only after independent evidence. The
        // original request must remain unacknowledged and unaliased.
        let order = Order {
            instrument: item.terms.instrument,
            order_id: "42",
            client_id: Some("L1"),
        };
        item.tracker.associate(item.owner, place, order).unwrap();
        let p = item.follow(true, 2);
        let n = c.order(next, &mut b, &clock(env), p).await.unwrap();
        let id = format!("o{n}");
        item.written(&id);
        let wire = read(&mut peer).await;
        visible += 1;
        assert_eq!(wire["op"], "cancel-order");
        assert_eq!(wire["id"], id);
        let reply = json!({"id":id,"op":"cancel-order","code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]});
        let Event::Order { request, report } = respond(&mut c, next, &mut peer, &reply.to_string())
            .await
            .unwrap()
        else {
            panic!()
        };
        item.record(&format!("o{request}"), report, Decision::Acknowledged);
        assert_ne!(place, item.attempt);
        let original = item.tracker.action(place).unwrap();
        assert_eq!(original.request.is_none(), interrupted);
        assert_ne!(original.request.as_deref(), Some(id.as_str()));
        assert_eq!(original.reply, None);
        assert!(original.needs_lookup());
        assert_eq!(visible, 2);
        item.attempt = place;
        reconcile(item, None);
        assert!(
            timeout(Duration::from_millis(20), peer.next())
                .await
                .is_err()
        );
    }
}

#[tokio::test]
async fn g04_stale_and_pre_completion_trade_replies() {
    tokio::time::timeout(Duration::from_secs(8), trade_receipt_matrix())
        .await
        .unwrap();
}

async fn trade_receipt_matrix() {
    for stale in [false, true] {
        let env = BybitTestnet;
        let mut c = Client::new(scope(env), Service::Trade).unwrap();
        let mut b = Budget::default();
        let (g, mut peer, _) = connect(&mut c, &mut b, env, &hmac(env)).await;
        let login = r#"{"op":"auth","retCode":0}"#;
        let reply = r#"{"reqId":"o1","op":"order.create","retCode":0,"data":{"orderId":"42","orderLinkId":"L1"}}"#;
        let (release, wait) = tokio::sync::oneshot::channel();
        if stale {
            coalesce(&mut peer, &[login, reply]).await;
            assert_eq!(c.receive(g).await, Ok(Event::Authenticated));
        } else {
            respond(&mut c, g, &mut peer, login).await.unwrap();
            // Hold local completion. The transport's own duplex tests
            // independently block poll_flush below this boundary.
            c.order_completion = Some(wait);
        }
        let (p, mut slots) = tracked::place(&mut Default::default(), env, g, true, false);
        let item = &mut slots[0];
        let time = clock(env);
        let (result, wire) = tokio::join!(c.order(g, &mut b, &time, p), async {
            let wire = read(&mut peer).await;
            if !stale {
                peer.send(Message::text(reply)).await.unwrap();
                release.send(()).unwrap();
            }
            wire
        });
        let id = format!("o{}", result.unwrap());
        assert_eq!(wire["reqId"], id);
        item.written(&id);
        if stale {
            assert_eq!(c.receive(g).await, Err(Error::Correlation));
            item.tracker.disconnect(item.owner).unwrap();
            assert_eq!(item.tracker.action(item.attempt).unwrap().reply, None);
            assert!(item.tracker.order_id().is_none());
        } else {
            let Event::Order { request, report } = c.receive(g).await.unwrap() else {
                panic!()
            };
            item.record(&format!("o{request}"), report, Decision::Acknowledged);
            reconcile(item, Some(Decision::Acknowledged));
        }
        assert_eq!(b.orders.len(), 1);
        assert!(!matches!(
            timeout(Duration::from_millis(20), peer.next()).await,
            Ok(Some(Ok(Message::Text(_))))
        ));
    }
}

#[tokio::test]
async fn g04_cancel_before_order_dispatch() {
    timeout(Duration::from_secs(30), async {
        let env = OkxDemo;
        let mut c = Client::new(scope(env), Service::Private).unwrap();
        let mut b = Budget::default();
        let (g, mut peer, _) = connect(&mut c, &mut b, env, &hmac(env)).await;
        respond(&mut c, g, &mut peer, LOGIN).await.unwrap();
        let (p, mut slots) = tracked::place(&mut Default::default(), env, g, true, false);
        let item = &mut slots[0];
        c.hold_ping = true;
        tokio::time::pause();
        tokio::time::advance(HEARTBEAT).await;
        tokio::time::resume();
        let time = clock(env);
        tokio::select! {
            _=c.order(g,&mut b,&time,p)=>panic!(),
            msg=peer.next()=>assert_eq!(msg.unwrap().unwrap().to_text().unwrap(),"ping")
        }
        assert_eq!(c.failed_transmission(), Some(Transmission::NotSent));
        item.tracker
            .transmit(item.attempt, SendState::NotSent)
            .unwrap();
        item.tracker.disconnect(item.owner).unwrap();
        let action = item.tracker.action(item.attempt).unwrap();
        assert_eq!(action.send, Some(SendState::NotSent));
        assert_eq!(action.request, None);
        assert!(b.orders.is_empty());
        assert!(!matches!(peer.next().await, Some(Ok(Message::Text(_)))));
    })
    .await
    .unwrap();
}
