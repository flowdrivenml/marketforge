use std::time::Duration as D;

use marketforge_exchanges::{Catalog, Encoding, Exchange, HeartbeatRule as Rule, Market};
use marketforge_heartbeat::{
    Active, Bitget, Bybit, Disabled, Error, GateFutures, GateSpot, Input, Okx, Policy,
};
use marketforge_sdk::{Transmission, heartbeat::Heartbeat};
use serde_json::json;

const S: fn(u64) -> D = D::from_secs;
const NS: D = D::from_nanos(1);

#[test]
fn every_documented_variant_has_its_endpoint_policy() {
    let catalog = Catalog::load().unwrap();
    let mut binary = 0;
    for profile in catalog.profiles() {
        let expected = match (profile.exchange, profile.market) {
            (Exchange::Binance, Market::Spot) => Rule::BinanceSpot,
            (Exchange::Binance, _) => Rule::BinanceFutures,
            (Exchange::Bybit, _) => Rule::Bybit,
            (Exchange::Bitget, _) => Rule::Bitget,
            (Exchange::Okx, _) => Rule::Okx,
            (Exchange::GateIo, Market::Spot) => Rule::GateSpot,
            (Exchange::GateIo, _) => Rule::GateFutures,
        };
        for feed in &profile.feeds {
            let endpoint = profile
                .endpoints
                .iter()
                .find(|e| e.id == feed.endpoint_id)
                .unwrap();
            assert_eq!(endpoint.protocol.heartbeat, expected);
            if matches!(endpoint.data, Encoding::Sbe { .. }) {
                assert!(matches!(expected, Rule::Bitget | Rule::GateFutures));
                binary += 1;
            }
        }
    }
    assert!(binary > 0);
}

#[test]
fn disabled_transport_only_or_optional() {
    assert_eq!(Rule::BinanceSpot.server_ping(), Some((S(20), S(60))));
    assert_eq!(Rule::BinanceFutures.server_ping(), Some((S(180), S(600))));
    assert_eq!(size_of::<Disabled>(), 0);
    for rule in [
        Rule::BinanceSpot,
        Rule::BinanceFutures,
        Rule::GateSpot,
        Rule::GateFutures,
    ] {
        let mut h = Disabled::new(rule).unwrap();
        assert_eq!(h.deadline(), None);
        assert_eq!(h.poll(D::MAX, 0), Ok(None));
        assert_eq!(h.observe(D::MAX, Input::Text("pong")), Ok(false));
    }
    for rule in [Rule::Bybit, Rule::Okx, Rule::Bitget] {
        assert_eq!(Disabled::new(rule).unwrap_err(), Error::Configuration);
    }
}

#[test]
fn reject_invalid_settings_before_io() {
    for (period, timeout) in [(0, 0), (5, 0), (30, 30), (10, 9)] {
        assert!(matches!(
            Active::<Okx>::new(Rule::Okx, D::ZERO, S(period), S(timeout)),
            Err(Error::Configuration)
        ));
    }
    assert!(Active::<Bitget>::new(Rule::Bybit, D::ZERO, S(30), S(3)).is_err());
    assert!(Active::<Bitget>::new(Rule::Bitget, D::ZERO, S(29), S(3)).is_err());
    assert!(Active::<Bybit>::new(Rule::Bybit, D::ZERO, S(20), S(21)).is_err());
    assert!(Active::<GateSpot>::new(Rule::GateSpot, D::MAX, S(10), S(3)).is_err());
}

fn probe<P: Policy>(expected: &str, interval: u64, wrong: Input<'_>, response: Input<'_>) {
    let due = S(interval);
    let mut h = Active::<P>::new(P::RULE, D::ZERO, due, S(5)).unwrap();
    assert_eq!(h.observe(S(1), response), Ok(false));
    assert_eq!(h.poll(due - NS, 11), Ok(None));
    h.observe(due - NS, Input::Activity).unwrap();
    assert_eq!(h.poll(due, 11).unwrap().as_deref(), Some(expected));
    assert_eq!(h.observe(due, response), Ok(false));
    h.sent(due + NS, Ok(())).unwrap();
    assert_eq!(h.observe(due + S(1), wrong), Ok(false));
    assert_eq!(h.observe(due + S(2), Input::Activity), Ok(false));
    assert_eq!(h.deadline(), Some(due + S(5)));
    assert_eq!(h.observe(due + S(5) - NS, response), Ok(true));
    assert_eq!(h.observe(due + S(5) - NS, response), Ok(false));
    assert_eq!(h.deadline(), Some(due * 2));
}

#[test]
fn periodic_public_probes_match_exact_controls() {
    probe::<Bybit>(
        r#"{"op":"ping"}"#,
        20,
        Input::Json(&json!({"success":false,"op":"ping","ret_msg":"pong"})),
        Input::Json(&json!({"success":true,"op":"ping","ret_msg":"pong"})),
    );
    probe::<Bybit>(
        r#"{"op":"ping"}"#,
        20,
        Input::Json(&json!({"success":true,"op":"ping","ret_msg":"pong","req_id":"old"})),
        Input::Json(&json!({"success":true,"op":"ping","ret_msg":"pong","req_id":""})),
    );
    probe::<Bitget>("ping", 30, Input::Text("PONG"), Input::Text("pong"));
    probe::<GateSpot>(
        r#"{"time":11,"channel":"spot.ping"}"#,
        10,
        Input::Json(&json!({"time":12,"channel":"futures.pong"})),
        Input::Json(
            &json!({"time":12,"channel":"spot.pong","event":"","error":null,"result":null}),
        ),
    );
    probe::<GateFutures>(
        r#"{"time":11,"channel":"futures.ping"}"#,
        10,
        Input::Json(&json!({"time":12,"channel":"futures.pong","error":"bad"})),
        Input::Json(&json!({"time":12,"channel":"futures.pong","event":"","result":null})),
    );
}

fn idle() -> Active<Okx> {
    Active::new(Rule::Okx, D::ZERO, S(10), S(10)).unwrap()
}

#[test]
fn idle_rearms_only_for_valid_activity_before_due_or_a_matching_reply() {
    let mut h = idle();
    for t in 0..100 {
        h.observe(S(t), Input::Activity).unwrap();
        assert_eq!(h.poll(S(t), 0), Ok(None));
    }
    assert_eq!(h.deadline(), Some(S(109)));
    h.observe(S(108), Input::Text("pong")).unwrap();
    h.observe(S(109), Input::Activity).unwrap();
    assert_eq!(h.poll(S(109), 0).unwrap().as_deref(), Some("ping"));
    h.sent(S(112), Ok(())).unwrap();
    h.observe(S(114), Input::Activity).unwrap();
    assert_eq!(h.deadline(), Some(S(119)));
    assert!(h.observe(S(118), Input::Text("pong")).unwrap());
    assert_eq!(h.deadline(), Some(S(128)));
}

#[test]
fn expiry_has_priority_and_is_terminal() {
    for t in [S(20), S(20) + NS] {
        let mut h = idle();
        assert_eq!(h.poll(t, 0), Err(Error::Missed));
        let mut h = idle();
        h.poll(S(10), 0).unwrap();
        h.sent(S(19), Ok(())).unwrap();
        assert_eq!(h.observe(t, Input::Text("pong")), Err(Error::Timeout));
        assert_eq!(h.deadline(), None);
        assert_eq!(h.poll(t, 0), Err(Error::Timeout));
        let mut replacement = idle();
        assert!(!replacement.observe(S(1), Input::Text("pong")).unwrap());
        assert_eq!(replacement.deadline(), Some(S(10)));
    }
}

#[test]
fn stalled_or_cancelled_write_never_reissues_the_probe() {
    let mut h = idle();
    assert!(h.poll(S(12), 0).unwrap().is_some());
    assert_eq!(h.poll(S(19), 0), Ok(None));
    assert_eq!(h.deadline(), Some(S(20)));
    assert_eq!(h.poll(S(20), 0), Err(Error::Send(Transmission::Uncertain)));
    for outcome in [Transmission::NotSent, Transmission::Uncertain] {
        let mut h = idle();
        h.poll(S(10), 0).unwrap();
        assert_eq!(h.sent(S(11), Err(outcome)), Err(Error::Send(outcome)));
        assert_eq!(h.poll(S(12), 0), Err(Error::Send(outcome)));
    }
}

#[test]
fn clock_regression_and_reschedule_overflow_fail_closed() {
    let mut h = idle();
    assert_eq!(h.sent(S(2), Ok(())), Err(Error::UnexpectedCompletion));
    assert_eq!(h.poll(S(1), 0), Err(Error::Clock));
    let mut h = Active::<Okx>::new(Rule::Okx, D::MAX - S(20), S(10), S(10)).unwrap();
    assert_eq!(
        h.observe(D::MAX - S(19), Input::Activity),
        Err(Error::Clock)
    );
}

#[test]
fn close_checks_are_passive_and_keep_in_flight_deadlines() {
    use marketforge_heartbeat::CloseDeadline;
    let mut disabled = Disabled::new(Rule::BinanceSpot).unwrap();
    assert_eq!(disabled.scheduled_expiry(), None);
    disabled.check_close(D::MAX).unwrap();
    let mut h = idle();
    assert_eq!(h.scheduled_expiry(), Some(S(20)));
    h.check_close(S(9)).unwrap();
    assert_eq!(h.deadline(), Some(S(10)));
    h.poll(S(10), 0).unwrap();
    assert_eq!(h.scheduled_expiry(), None);
    assert_eq!(
        h.check_close(S(20)),
        Err(Error::Send(Transmission::Uncertain))
    );
    let mut h = idle();
    h.poll(S(10), 0).unwrap();
    h.sent(S(11), Ok(())).unwrap();
    assert_eq!(h.scheduled_expiry(), None);
    h.check_close(S(20) - NS).unwrap();
    assert_eq!(h.check_close(S(20)), Err(Error::Timeout));
}
