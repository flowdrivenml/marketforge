//! D10 grants a temporary authoritative borrow only for a Published event.
use super::*;
use marketforge_book_analytics::{Binding as Terms, Liquidity, Prefix, Version};
use marketforge_depth::Denomination::Base;

type Store = BTreeBook<C, i64, i64, (), true>;

fn resolved(mut context: C) -> C {
    context.denomination = Base;
    context.instrument.native = Base;
    context
}

struct Consumer {
    terms: Terms<C>,
    prefix: Prefix<C>,
    published: Vec<Liquidity>,
    revocations: usize,
    unverified: usize,
}

impl Consumer {
    fn new(context: C) -> Self {
        let terms = Terms::new(context, 0, 2).unwrap();
        Self {
            terms,
            prefix: Prefix::new(terms),
            published: vec![],
            revocations: 0,
            unverified: 0,
        }
    }

    fn consume(&mut self, event: Event<'_, Store>) -> bool {
        match event {
            Event::Published {
                id, book, changes, ..
            } => {
                let version = Version {
                    stream: id.subscription,
                    generation: id.generation,
                    ordinal: self.published.len() as u64,
                };
                if changes.is_some() {
                    assert!(self.prefix.last_publication().is_some());
                }
                let index = self.prefix.publish(version, book).unwrap();
                let direct = self.terms.direct(version, book).unwrap();
                let bid = index.top(Side::Bid, 1).unwrap();
                assert_eq!(direct.top(Side::Bid, 1).unwrap(), bid);
                assert_eq!(index.all(Side::Ask), direct.all(Side::Ask));
                self.published.push(bid);
            }
            Event::Invalidated(_) => {
                self.prefix.invalidate();
                assert_eq!(self.prefix.last_publication(), None);
                self.revocations += 1;
            }
            Event::Unverified(_) => {
                assert_eq!(self.prefix.last_publication(), None);
                self.unverified += 1;
            }
            Event::Recovering(_) => assert_eq!(self.prefix.last_publication(), None),
            Event::Observation { .. } => panic!("bounded observation cannot establish this book"),
        }
        true
    }

    fn finish(&self, expected: &[(u64, i128, i128)]) {
        assert_eq!(self.prefix.last_publication(), None);
        let actual: Vec<_> = self
            .published
            .iter()
            .map(|r| (r.version.generation, r.quantity, r.quote))
            .collect();
        assert_eq!(actual, expected);
    }
}

#[tokio::test]
async fn recovery_hides_tentative_snapshot_and_replay_before_continuous_update() {
    timeout(LIMIT, async {
        let (peer, config) = listener(2).await;
        let (http, mut recovery) = snapshot(50).await;
        let mut budget = Units(5);
        let (tx, rx) = oneshot::channel();
        let mut tx = Some(tx);
        let c = resolved(spot());
        let mut consumer = Consumer::new(c);
        let client = run::<Binance, _, _, _, true>(
            config,
            tree(c),
            Some(&mut recovery),
            &mut budget,
            |event| {
                let ok = consumer.consume(event);
                if !consumer.published.is_empty()
                    && let Some(tx) = tx.take()
                {
                    tx.send(()).unwrap();
                }
                ok
            },
        );
        let (result, _) = tokio::join!(client, bridge(peer, http, rx));
        assert_eq!(result.unwrap(), 2);
        // Initial REST quantity 2 is private. D09 applies FIRST before exposing 3.
        consumer.finish(&[(1, 300, 3000), (1, 500, 5000)]);
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn bybit_unverified_edit_revokes_before_reset_image() {
    timeout(LIMIT,async{
        let (peer,config)=listener(2).await;
        let server=async{
            let mut ws=accept(&peer,BYBIT).await;
            for frame in [
                FULL,
                r#"{"topic":"orderbook.50.X","type":"delta","ts":11,"data":{"s":"X","u":8,"seq":11,"b":[["10","7"]],"a":[]}}"#,
                r#"{"topic":"orderbook.50.X","type":"snapshot","ts":12,"data":{"s":"X","u":1,"seq":12,"b":[["9","6"]],"a":[]}}"#
            ]{ws.send(Message::text(frame)).await.unwrap();}
            ws.next().await;
        };
        let mut budget=Units(0);
        let c=resolved(bybit(50));
        let mut consumer=Consumer::new(c);
        let client=run::<Bybit,_,_,_,true>(config,tree(c),None,&mut budget,|event|consumer.consume(event));
        let (result,_)=tokio::join!(client,server);
        assert_eq!(result.unwrap(),2);
        assert_eq!((consumer.revocations,consumer.unverified),(2,1));
        consumer.finish(&[(1,200,2000),(1,600,5400)]);
    }).await.unwrap()
}

#[tokio::test]
async fn okx_gap_reconnect_and_rejected_replacement() {
    timeout(LIMIT, async {
        for (rejected, close) in [(false, false), (true, false), (false, true), (true, true)] {
            let (peer, mut config) = listener(2).await;
            config.reconnects = 1;
            config.backoff = Duration::from_millis(1);
            let server = async {
                let mut ws = accept(&peer, OK_ACK).await;
                ws.send(Message::text(OK_IMG)).await.unwrap();
                ws.send(if close {
                    Message::Close(None)
                } else {
                    Message::text(OK_GAP)
                })
                .await
                .unwrap();
                ws.next().await;
                let mut ws = accept(&peer, OK_ACK).await;
                let mut image = OK_IMG
                    .replace("\"seqId\":10", "\"seqId\":4")
                    .replace("\"2\",\"0\"", "\"6\",\"0\"");
                if rejected {
                    image = image.replace("\"ts\"", "\"checksum\":17,\"ts\"");
                }
                ws.send(Message::text(image)).await.unwrap();
                ws.next().await;
            };
            let mut budget = Units(0);
            let c = resolved(okx(false));
            let mut consumer = Consumer::new(c);
            let client = run::<Okx, _, _, _, true>(config, tree(c), None, &mut budget, |event| {
                consumer.consume(event)
            });
            let (result, _) = tokio::join!(client, server);
            assert_eq!(consumer.revocations, 2);
            if rejected {
                assert!(matches!(result, Err(Error::Integrity(Integrity::Checksum))));
                consumer.finish(&[(1, 200, 2000)]);
            } else {
                assert_eq!(result.unwrap(), 2);
                consumer.finish(&[(1, 200, 2000), (2, 600, 6000)]);
            }
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn close_revokes_before_completion_even_when_cancelled() {
    timeout(LIMIT, async {
        let (peer, config) = listener(2).await;
        let c = resolved(okx(false));
        let consumer = std::rc::Rc::new(std::cell::RefCell::new(Consumer::new(c)));
        let mut budget = Units(0);
        let (tx, rx) = oneshot::channel();
        let before = consumer.clone();
        live_depth::BEFORE_FLUSH.set(Some(Box::new(move || {
            before.borrow().finish(&[(1, 200, 2000)]);
            assert_eq!(before.borrow().revocations, 1);
        })));
        live_depth::HOLD_CLOSE.set(Some(tx));
        let client = run::<Okx, _, _, _, true>(config, tree(c), None, &mut budget, |event| {
            consumer.borrow_mut().consume(event)
        });
        let server = async {
            let mut ws = accept(&peer, OK_ACK).await;
            ws.send(Message::text(OK_IMG)).await.unwrap();
            drained(&mut ws).await;
            assert!(consumer.borrow().prefix.last_publication().is_some());
            ws.send(Message::Close(None)).await.unwrap();
            rx.await.unwrap();
            assert!(live_depth::BEFORE_FLUSH.take().is_none());
            // The session has observed Close but cannot complete its read.
            consumer.borrow().finish(&[(1, 200, 2000)]);
        };
        tokio::select! {
            result=client=>panic!("premature completion: {result:?}"),
            ()=server=>{}
        }
        consumer.borrow().finish(&[(1, 200, 2000)]);
        assert_eq!(consumer.borrow().revocations, 1);
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn closing_while_recovering_fences_snapshot_completion() {
    timeout(LIMIT, async {
        let (peer, config) = listener(1).await;
        let (http, mut recovery) = snapshot(50).await;
        let mut budget = Units(5);
        let c = resolved(spot());
        let consumer = std::rc::Rc::new(std::cell::RefCell::new(Consumer::new(c)));
        let (tx, rx) = oneshot::channel();
        let before = consumer.clone();
        live_depth::BEFORE_FLUSH.set(Some(Box::new(move || {
            before.borrow().finish(&[]);
            assert_eq!(before.borrow().revocations, 1);
        })));
        live_depth::HOLD_CLOSE.set(Some(tx));
        let client = run::<Binance, _, _, _, true>(
            config,
            tree(c),
            Some(&mut recovery),
            &mut budget,
            |event| consumer.borrow_mut().consume(event),
        );
        let server = async {
            let mut ws = accept(&peer, ACK).await;
            let socket = request(&http, PATH).await;
            ws.send(Message::text(FIRST)).await.unwrap();
            drained(&mut ws).await;
            ws.send(Message::Close(None)).await.unwrap();
            rx.await.unwrap();
            assert!(live_depth::BEFORE_FLUSH.take().is_none());
            reply(socket, IMAGE).await;
        };
        let (result, ()) = tokio::join!(client, server);
        assert!(
            matches!(
                result,
                Err(Error::Transport(marketforge_websocket::Error::Closed))
            ),
            "{result:?}"
        );
        consumer.borrow().finish(&[]);
        assert_eq!(consumer.borrow().revocations, 1);
    })
    .await
    .unwrap()
}
