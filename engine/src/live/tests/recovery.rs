//! Deterministic, loopback-only recovery. Public markets are never contacted.
use futures_util::stream::{self, StreamExt};
use marketforge_books::BTreeBook;
use marketforge_depth::{Context, Denomination::Base};
use marketforge_depth_decoding::{Encoding, Exchange, Fixed, Instrument, Market, Route};
use marketforge_http::Response;
use marketforge_integrity::{Current, Error as Integrity, Stream};
use marketforge_recovery::{Budget, Cost, Endpoint, Error, Input, Limits, Recovery, StreamId};
use marketforge_sdk::depth::{Exact, Liquidity, Side};
use std::time::Duration;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    time::timeout,
};

struct FiveUnits(u16);
impl Budget for FiveUnits {
    fn reserve(&mut self, cost: Cost<'_>) -> bool {
        assert_eq!(cost.weight, 5);
        let Some(left) = self.0.checked_sub(cost.weight) else {
            return false;
        };
        self.0 = left;
        true
    }
    fn status(&mut self, _: Cost<'_>, status: u16) {
        assert_eq!(status, 200);
    }
    fn response(&mut self, _: Cost<'_>, response: &Response<Vec<u8>>) {
        assert_eq!(response.status(), 200);
    }
}

#[tokio::test]
async fn recover_spot_or_reject_nonoverlapping_fixtures() {
    let c = Context {
        instrument: Instrument {
            route: Route {
                exchange: Exchange::Binance,
                market: Market::Spot,
                name: "depth",
                symbol: "BTCUSDT",
                product: None,
                depth: None,
                interval_ms: Some(100),
                rest: false,
                encoding: Encoding::Json,
            },
            revision: 4,
            native: Base,
            contract: None,
        },
        price: Fixed::new(2).unwrap(),
        quantity: Fixed::new(6).unwrap(),
        denomination: Base,
    };
    let id = StreamId {
        generation: 3,
        subscription: 22,
    };
    let mut state =
        Stream::<_, _, _, Current>::new(BTreeBook::<_>::new(c), c, id.generation).unwrap();
    let mut cases=vec![(
        br#"{"lastUpdateId":20,"bids":[["10.99","1.2"]],"asks":[["11","3"]]}"#.to_vec(),
        br#"{"s":"BTCUSDT","e":"depthUpdate","E":99,"U":20,"u":21,"b":[["10.99","1.000009"]],"a":[]}"#.to_vec(),
        true
    )];
    if let Some(directory) = std::env::var_os("MARKETFORGE_B04_DEPTH_RUN") {
        let root = std::path::Path::new(&directory);
        // Independent B06 captures. The actual first U exceeds lastUpdateId.
        cases.push((
            std::fs::read(root.join("0105/1.bin")).unwrap(),
            std::fs::read(root.join("0151/2.bin")).unwrap(),
            false,
        ));
    }
    for (body, bytes, linked) in cases {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let server = async {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut reader = BufReader::new(&mut socket).lines();
            assert_eq!(
                reader.next_line().await.unwrap().unwrap(),
                "GET /api/v3/depth?symbol=BTCUSDT&limit=50 HTTP/1.1"
            );
            while !reader.next_line().await.unwrap().unwrap().is_empty() {}
            socket
                .write_all(
                    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes(),
                )
                .await
                .unwrap();
            socket.write_all(&body).await.unwrap();
        };
        let mut recovery = Recovery::new(
            Endpoint::Loopback(listener.local_addr().unwrap()),
            Default::default(),
            Limits {
                depth: 50,
                frames: 2,
                bytes: 65536,
                attempts: 1,
                backoff: Duration::ZERO,
                total: Duration::from_secs(2),
            },
        )
        .unwrap();
        let mut updates = stream::iter([Input::Frame {
            stream: id,
            received_ns: 450,
            bytes,
        }])
        .chain(stream::pending());
        let mut budget = FiveUnits(5);
        let (result, _) = timeout(Duration::from_secs(3), async {
            tokio::join!(
                recovery.run(&mut state, id, &mut updates, &mut budget),
                server
            )
        })
        .await
        .unwrap();
        assert_eq!(budget.0, 0);
        if linked {
            assert_eq!(result.unwrap().stream, id);
            assert_eq!(state.baseline().unwrap().last, 21);
            assert!(
                matches!(state.authoritative().unwrap().exact(Side::Bid,&1099),Liquidity::Present(l) if l.quantity==1_000_009)
            );
        } else {
            assert!(matches!(
                result.unwrap_err().error,
                Error::Integrity(Integrity::Unmatched)
            ));
            assert!(state.authoritative().is_none() && state.baseline().is_none());
        }
    }
}
