use super::*;
use futures_util::{SinkExt, StreamExt};
use marketforge_conformance::{
    http::head,
    websocket::{accept, peer},
};
use std::time::Duration;
use tempfile::tempdir;
use tokio::{io::AsyncWriteExt, time::timeout};
use tokio_tungstenite::accept_async;

fn capture(path: &Path, id: usize) -> Capture {
    Capture {
        directory: path.join(id.to_string()),
        provenance: json!({"origin":"synthetic","connection":id}),
        duration: Duration::from_secs(3),
        max_messages: 12,
        max_bytes: 4096,
    }
}

#[tokio::test]
async fn fragmented_messages_preserve_unknowns_and_multiplexed_identity_on_replacement() {
    timeout(Duration::from_secs(6), async {
        let temp=tempdir().unwrap();
        let (listener,url)=peer().await;
        for generation in 0..2 {
            let plan=Plan::<sub::Bitget,2>::new(&Catalog::load().unwrap(),Market::Spot,
                ["BTCUSDT","ETHUSDT"].map(|s|Selection::new("publicTrade",s)),Config::default()).unwrap();
            let j=Journal::open(capture(temp.path(),generation),&url).unwrap();
            let heart=Active::<probe::Bitget>::new(HeartbeatRule::Bitget, Duration::ZERO, Duration::from_secs(30), Duration::from_secs(5)).unwrap();
            let client=connect(j,plan,heart);
            let native=r#" { "arg" : {"instType":"spot","topic":"publicTrade","symbol":"ETHUSDT"}, "data" : [ {"symbol":"ETHUSDT","p":0.10000000000000000000004} ] } "#;
            let server=async {
                let mut ws=accept_async(accept(&listener).await).await.unwrap();
                let request=ws.next().await.unwrap().unwrap().into_data();
                let doc=serde_json::from_slice::<Value>(&request).unwrap();
                for arg in doc["args"].as_array().unwrap(){
                    ws.send(Message::text(json!({"event":"subscribe","arg":arg}).to_string())).await.unwrap();
                }
                ws.get_mut().write_all(b"\x01\x02ab\x89\x01?\x80\x02cd\x82\x02\x00\xff").await.unwrap();
                assert_eq!(ws.next().await.unwrap().unwrap(),Message::Pong(b"?".as_slice().into()));
                ws.send(Message::text(native)).await.unwrap();
                ws.close(None).await.unwrap();
                assert!(ws.next().await.unwrap().unwrap().is_close());
                request
            };
            let (response,wire)=tokio::join!(client,server);
            let result=response.unwrap();
            let (manifest,data)=replay(&temp.path().join(generation.to_string())).unwrap();
            assert_eq!(manifest,result);
            assert_eq!(manifest.outcome,"closed");
            assert_eq!(manifest.states,["Accepted","Accepted"]);
            assert_eq!(manifest.provenance["connection"],generation);
            assert_eq!(data[0],wire);
            assert_eq!(data[3],b"?");
            assert_eq!(manifest.records[3].annotation["transport_generated_reply"],"pong");
            assert_eq!(data[4],b"abcd");
            assert_eq!(manifest.records[4].annotation["error"],"invalid_json");
            assert_eq!(data[5],b"\x00\xff");
            assert!(manifest.records[5].annotation["error"].is_string());
            assert_eq!(data[6],native.as_bytes());
            assert_eq!(manifest.records[6].annotation["hits"],json!([1]));
            assert_eq!(manifest.records[7].kind,"close");
        }
    }).await.unwrap()
}

#[tokio::test]
async fn get_retains_exact_error_body_and_distinguishes_truncation() {
    timeout(Duration::from_secs(5), async {
        let temp=tempdir().unwrap();
        let (listener,_)=peer().await;
        let endpoint=format!("http://{}/trades?symbol=A_B&limit=1",listener.local_addr().unwrap());
        for (i,payload) in [b"\x00\xff \n".as_slice(), b"ab",b"1234"].into_iter().enumerate(){
            let server=async {
                let mut stream=accept(&listener).await;
                assert!(head(&mut stream).await.starts_with("GET /trades?symbol=A_B&limit=1 HTTP/1.1"));
                stream.write_all(b"HTTP/1.1 429 Rate Limited\r\nContent-Length: 4\r\nRetry-After: 30\r\n\r\n").await.unwrap();
                stream.write_all(payload).await.unwrap();
            };
            let mut cfg=capture(temp.path(),i);
            if i==2 {cfg.max_bytes=3;}
            let (result,())=tokio::join!(get(cfg,&endpoint),server);
            let m=result.unwrap();
            let (persisted,data)=replay(&temp.path().join(i.to_string())).unwrap();
            assert_eq!(persisted,m);
            assert_eq!(m.status,Some(429));
            if i==0 {
                assert_eq!(m.outcome,"response");
                assert_eq!(data[1],payload);
                assert!(m.records[1].annotation["headers"].as_array().unwrap().contains(&json!(["retry-after",b"30"])));
            } else {
                assert!(m.outcome.starts_with("truncated:"),"{m:?}");
                assert_eq!(data.len(),1);
            }
        }
        let denied=get(capture(temp.path(),4),"https://api.binance.com/api/v3/trades?key=private").await;
        assert!(matches!(denied,Err(Error::Configuration)));
    }).await.unwrap()
}

#[tokio::test]
async fn interruption_and_corruption_never_replay_as_complete() {
    let temp = tempdir().unwrap();
    let (listener, _) = peer().await;
    let endpoint = format!("http://{}/trades", listener.local_addr().unwrap());
    {
        let mut future = Box::pin(get(capture(temp.path(), 0), &endpoint));
        assert!(futures_util::poll!(future.as_mut()).is_pending());
    }
    assert!(matches!(
        replay(&temp.path().join("0")),
        Err(Error::Integrity)
    ));
    assert!(matches!(
        Journal::open(capture(temp.path(), 0), &endpoint),
        Err(Error::Storage(_))
    ));
    let mut j = Journal::open(capture(temp.path(), 1), &endpoint).unwrap();
    j.record("in", "binary", b"data").unwrap();
    j.finish("closed").unwrap();
    let path = temp.path().join("1");
    fs::write(path.join("0.bin"), b"fake").unwrap();
    assert!(matches!(replay(&path), Err(Error::Integrity)));
    fs::write(path.join("0.bin"), b"data").unwrap();
    fs::write(path.join("manifest.json"), b"{}").unwrap();
    assert!(matches!(replay(&path), Err(Error::Integrity)));
    let mut j = Journal::open(capture(temp.path(), 2), &endpoint).unwrap();
    fs::create_dir(j.directory.join("0.bin")).unwrap();
    assert!(matches!(
        j.record("in", "text", b"data"),
        Err(Error::Storage(_))
    ));
    assert!(replay(&j.directory).is_err());
}

#[tokio::test]
async fn stalled_read_expires_ack_and_preserves_delivery_limits() {
    timeout(Duration::from_secs(5), async {
        let temp = tempdir().unwrap();
        let (listener, url) = peer().await;
        for i in 0..3 {
            let plan = Plan::<sub::Bitget, 1>::new(
                &Catalog::load().unwrap(),
                Market::Spot,
                [Selection::new("publicTrade", "BTCUSDT")],
                Config {
                    ack_timeout: Duration::from_millis(20),
                    ..Default::default()
                },
            )
            .unwrap();
            let mut cfg = capture(temp.path(), i);
            cfg.duration = Duration::from_millis(300);
            cfg.max_messages = 2;
            if i == 2 {
                cfg.max_bytes = 128;
            }
            let j = Journal::open(cfg, &url).unwrap();
            let heart = Active::<probe::Bitget>::new(
                HeartbeatRule::Bitget,
                Duration::ZERO,
                Duration::from_secs(30),
                Duration::from_secs(5),
            )
            .unwrap();
            let server = async {
                let mut ws = accept_async(accept(&listener).await).await.unwrap();
                assert!(ws.next().await.unwrap().unwrap().is_text());
                match i {
                    0 => {
                        let _ = ws.next().await;
                    }
                    1 => ws.send(Message::text("message")).await.unwrap(),
                    _ => ws.send(Message::binary(vec![0; 128])).await.unwrap(),
                }
            };
            let (capture, ()) = tokio::join!(connect(j, plan, heart), server);
            let m = capture.unwrap();
            match i {
                0 => {
                    assert_eq!(m.outcome, "duration");
                    assert_eq!(m.states, ["TimedOut"]);
                }
                1 => {
                    assert_eq!(m.outcome, "message_limit");
                    assert_eq!(m.records.len(), 2);
                }
                _ => {
                    assert_eq!(m.outcome, "truncated: byte_limit");
                    assert_eq!(m.records.len(), 1);
                }
            }
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn rejected_handshake_is_not_a_subscription() {
    timeout(Duration::from_secs(3), async {
        let temp = tempdir().unwrap();
        let (listener, url) = peer().await;
        let j = Journal::open(capture(temp.path(), 0), &url).unwrap();
        let plan = Plan::<sub::Binance, 1>::new(
            &Catalog::load().unwrap(),
            Market::Spot,
            [Selection::new("trade", "BTCUSDT")],
            Config::default(),
        )
        .unwrap();
        let server = async {
            let mut stream = accept(&listener).await;
            head(&mut stream).await;
            stream
                .write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n")
                .await
                .unwrap();
        };
        let (m, ()) = tokio::join!(
            connect(j, plan, Disabled::new(HeartbeatRule::BinanceSpot).unwrap()),
            server
        );
        let m = m.unwrap();
        assert_eq!(m.status, Some(403));
        assert!(!m.connected && m.states.is_empty() && m.records.is_empty());
        assert!(m.outcome.starts_with("unavailable:"));
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn binary_trade_batch_replays_with_unmodified_header_after_text_control() {
    timeout(Duration::from_secs(3), async {
        let temp=tempdir().unwrap();
        let (listener, url)=peer().await;
        let build=|| Plan::<sub::Bitget,1>::new(&Catalog::load().unwrap(),Market::Spot,[Selection{
            encoding:marketforge_exchanges::Encoding::Sbe{schema_id:1,version:5},
            ..Selection::new("publicTrade","BTCUSDT")
        }],Config::default()).unwrap();
        // UTA v1:5 template 1003, signed exponents, timestamp and two entries.
        let mut batch=vec![16,0,235,3,1,0,5,0,0xfe,0xf9];
        batch.extend(77_u64.to_le_bytes());
        batch.extend([0;6]);
        batch.extend([40,0,2,0]);
        batch.extend([1;40]);
        batch.extend([2;40]);
        batch.extend(b"\x07BTCUSDT");
        let control=r#"{"event":"subscribe","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"}}"#;
        let server=async {
            let mut ws=accept_async(accept(&listener).await).await.unwrap();
            assert!(ws.next().await.unwrap().unwrap().is_text());
            ws.send(Message::text(control)).await.unwrap();
            ws.send(Message::binary(batch.clone())).await.unwrap();
            ws.close(None).await.unwrap();
            assert!(ws.next().await.unwrap().unwrap().is_close());
        };
        let j=Journal::open(capture(temp.path(),0),&url).unwrap();
        let heart=Active::<probe::Bitget>::new(HeartbeatRule::Bitget,Duration::ZERO,Duration::from_secs(30),Duration::from_secs(5)).unwrap();
        let (result,())=tokio::join!(connect(j,build(),heart),server);
        assert_eq!(result.unwrap().states,["Accepted"]);
        let (m,data)=replay(&temp.path().join("0")).unwrap();
        assert_eq!(data[1],control.as_bytes());
        assert_eq!(data[2],batch);
        assert_eq!(m.records[2].annotation["hits"],json!([0,0]));
        let mut seen=Vec::new();
        build().classify(Frame::Binary(&data[2]),|hit|{
            let sub::Metadata::Sbe{exponents,timestamps,..}=hit.metadata else {panic!()};
            assert_eq!(exponents,Some(sub::Exponents{price:-2,size:-7}));
            assert_eq!(timestamps,sub::Timestamps::Bitget{sts:77,ts:None});
            seen.push(hit.ordinal)
        }).unwrap();
        assert_eq!(seen,[0,1]);
    }).await.unwrap()
}

#[test]
fn quiet_stream_can_wait_for_the_whole_acquisition_window() {
    let temp = tempdir().unwrap();
    let mut cfg = capture(temp.path(), 0);
    cfg.duration = Duration::from_secs(300);
    let journal = Journal::open(cfg, "ws://127.0.0.1").unwrap();
    assert_eq!(
        transport_config(&journal).read_timeout,
        Duration::from_secs(300)
    );
    assert_eq!(wake(&journal, None, None), journal.end);
    assert_eq!(
        wake(&journal, Some(Duration::from_secs(10)), None),
        journal.start + Duration::from_secs(10)
    );
    assert_eq!(
        wake(&journal, None, Some(Duration::from_secs(25))),
        journal.start + Duration::from_secs(25)
    );
}
