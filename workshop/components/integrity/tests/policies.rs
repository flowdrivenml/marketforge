use marketforge_books::{BTreeBook, DenseBook, Error as BookError, SortedVecBook};
use marketforge_depth::{Context, Coverage, Denomination::Base, Sequence};
use marketforge_depth_decoding::{
    Encoding, Exchange, Exchange::*, Fixed, Instrument, Kind, Kind::*, Market, Market::*, Metadata,
    Native, Number::Text, Route, Row, Settings, Size,
};
use marketforge_integrity::{
    Current, Decision::*, Error::*, HistoricalCrc, Limits, Observer, RestImage, Status, Stream,
};
use marketforge_sdk::depth::{
    Exact, Liquidity,
    Side::{self, *},
};
use std::time::{Duration, Instant};

type C = marketforge_integrity::Binding<'static, Fixed, Fixed>;
type TestStream = Stream<'static, BTreeBook<C>, Fixed, Fixed>;
fn route(exchange: Exchange, name: &'static str, market: Market) -> Route<'static> {
    Route {
        exchange,
        name,
        market,
        symbol: "X",
        depth: Some(20),
        interval_ms: Some(100),
        product: None,
        rest: false,
        encoding: Encoding::Json,
    }
}
fn bind(route: Route<'static>) -> C {
    Context {
        instrument: Instrument {
            route,
            revision: 1,
            native: Base,
            contract: None,
        },
        price: Fixed::new(2).unwrap(),
        quantity: Fixed::new(3).unwrap(),
        denomination: Base,
    }
}
fn stream(r: Route<'static>) -> TestStream {
    let c = bind(r);
    TestStream::new(BTreeBook::new(c), c, 1).unwrap()
}
fn row(side: Side, p: &'static str, q: &'static str) -> Row<'static> {
    Row {
        side,
        price: Text(p),
        quantity: Size::Single(Text(q)),
        count: None,
    }
}
fn frame(r: Route<'static>, kind: Kind, id: i128, link: i128) -> Native<'static> {
    let prev = matches!(r.exchange, Bitget | Okx) || r.exchange == Binance && r.market != Spot;
    let range = matches!(r.exchange, GateIo | Binance) && kind == Absolute;
    let metadata = Metadata {
        route: r,
        bytes: b"frame",
        kind,
        sequence: Sequence {
            first: range.then_some(link),
            last: Some(id),
            previous: prev.then_some(link),
        },
        cross_sequence: (r.exchange == Bybit).then_some(link as u64),
        binary: None,
        checksum: None,
        engine: None,
        service: None,
        max_depth: None,
    };
    Native {
        metadata,
        rows: vec![row(Bid, "10", if kind == Absolute { "2" } else { "1" })],
    }
}
fn limits(t: Instant) -> Limits {
    Limits {
        frames: 8,
        bytes: 4096,
        deadline: t + Duration::from_secs(2),
    }
}
fn rest(mut r: Route<'static>, id: i128) -> RestImage<'static, Fixed, Fixed> {
    r.rest = true;
    r.name = match r.exchange {
        GateIo => "order_book",
        Bybit => "full_orderbook",
        _ => r.name,
    };
    r.depth = None;
    r.interval_ms = None;
    let mut image = frame(r, Snapshot, id, 90);
    image.metadata.sequence.previous = None;
    RestImage {
        context: bind(r),
        limit: 20,
        frame: image,
        received_ns: 4,
    }
}
#[test]
fn observation_has_no_delta_authority() {
    let r = route(Binance, "partialDepth", Spot);
    let ctx = bind(r);
    assert!(matches!(
        TestStream::new(BTreeBook::new(ctx), ctx, 1),
        Err(Binding)
    ));
    let mut o = Observer::new(r, 1, Settings::new(1, Base, ctx.price, ctx.quantity)).unwrap();
    let f = frame(r, Observation, 7, 0);
    assert_eq!(o.observe(1, &f), Ok(Image));
    assert_eq!(o.observe(1, &frame(r, Observation, 200, 0)), Ok(Image));
    assert_eq!(o.observe(1, &f), Ok(Stale));
    assert_eq!(o.observe(1, &frame(r, Observation, 200, 0)), Ok(Duplicate));
    let mut bad = frame(r, Observation, 200, 0);
    bad.rows.clear();
    assert_eq!(o.observe(1, &bad), Err(Conflict));
    assert_eq!(o.latest().unwrap().0.last, 200);
    assert!(matches!(
        Observer::new(
            route(Binance, "depth", Spot),
            1,
            Settings::new(1, Base, ctx.price, ctx.quantity)
        ),
        Err(Binding)
    ));
}
#[test]
fn gate_overlap_and_absolute_duplicate() {
    let r = route(GateIo, "order_book_update", Linear);
    let mut s = stream(r);
    assert_eq!(s.receive(1, Ok(frame(r, Snapshot, 8, 0)), 0), Ok(Image));
    assert_eq!(s.receive(1, Ok(frame(r, Absolute, 12, 7)), 1), Ok(Update));
    assert_eq!(
        s.receive(1, Ok(frame(r, Absolute, 12, 7)), 2),
        Ok(Duplicate)
    );
    assert_eq!(s.receive(1, Ok(frame(r, Absolute, 11, 7)), 2), Ok(Stale));
    assert_eq!(s.receive(1, Ok(frame(r, Absolute, 14, 14)), 3), Err(Gap));
    assert_eq!(s.baseline().unwrap().last, 12);
    assert_eq!(s.status(), Status::Invalid(Gap));
    assert!(s.authoritative().is_none());
}
#[test]
fn chains_replacement_maintenance_and_liveness() {
    for venue in [Bitget, Okx] {
        let r = route(venue, "books", Linear);
        let mut s = stream(r);
        let reset = if venue == Okx { -1 } else { 0 };
        s.receive(1, Ok(frame(r, Snapshot, 40, reset)), 0).unwrap();
        s.receive(1, Ok(frame(r, Absolute, 45, 40)), 1).unwrap();
        let mut ping = frame(r, Absolute, 45, 45);
        ping.rows.clear();
        if venue == Okx {
            assert_eq!(s.receive(1, Ok(ping), 2), Ok(Keepalive));
        }
        assert_eq!(
            s.receive(1, Ok(frame(r, Absolute, 3, 45)), 3),
            Ok(LinkedReset)
        );
        assert_eq!(s.receive(1, Ok(frame(r, Absolute, 4, 3)), 4), Ok(Update));
        assert_eq!(s.receive(1, Ok(frame(r, Snapshot, 8, reset)), 5), Ok(Image));
        assert_eq!(s.receive(1, Ok(frame(r, Absolute, 11, 7)), 6), Err(Gap));
        assert_eq!(s.baseline().unwrap().last, 8);
        s.restart(2).unwrap();
        s.receive(2, Ok(frame(r, Snapshot, 40, reset)), 0).unwrap();
        assert_eq!(
            s.receive(2, Ok(frame(r, Absolute, 40, 40)), 0),
            Err(Conflict)
        );
    }
}
#[test]
fn generation_and_failure_isolation() {
    let r = route(Bitget, "books", Spot);
    let mut a = stream(r);
    let mut b = stream(r);
    for s in [&mut a, &mut b] {
        s.receive(1, Ok(frame(r, Snapshot, 3, 0)), 0).unwrap();
    }
    let wrong = route(Bitget, "rpi-books", Spot);
    assert_eq!(
        a.receive(1, Ok(frame(wrong, Absolute, 4, 3)), 1),
        Err(Binding)
    );
    assert_eq!(
        a.receive(0, Err(marketforge_depth_decoding::Error::Message), 2),
        Err(Generation)
    );
    assert!(a.authoritative().is_some());
    assert_eq!(a.receive(1, Ok(frame(r, Absolute, 5, 0)), 3), Err(Reset));
    assert!(a.authoritative().is_none() && b.authoritative().is_some());
    assert_eq!(a.restart(1), Err(Generation));
    a.restart(2).unwrap();
    assert_eq!(
        a.receive(1, Ok(frame(r, Snapshot, 2, 0)), 4),
        Err(Generation)
    );
    assert_eq!(
        a.receive(2, Ok(frame(r, Absolute, 6, 5)), 5),
        Err(MissingImage)
    );
    assert_eq!(
        b.receive(1, Err(marketforge_depth_decoding::Error::Message), 6),
        Err(Decode)
    );
}
#[test]
fn monotonic_is_not_proof() {
    for r in [
        route(Bybit, "orderbook", Linear),
        route(Bybit, "orderbook.rpi", Spot),
        route(GateIo, "order_book", Inverse),
    ] {
        let mut s = stream(r);
        s.receive(1, Ok(frame(r, Snapshot, 5, 30)), 0).unwrap();
        assert!(s.authoritative().is_some());
        s.receive(1, Ok(frame(r, Absolute, 20, 50)), 1).unwrap();
        assert!(s.authoritative().is_none() && s.unverified().is_some());
        if r.exchange == Bybit {
            assert_eq!(
                s.receive(1, Ok(frame(r, Absolute, 21, 49)), 2),
                Err(Conflict)
            );
            s.restart(2).unwrap();
            s.receive(2, Ok(frame(r, Snapshot, 30, 500)), 3).unwrap();
            assert_eq!(s.receive(2, Ok(frame(r, Snapshot, 1, 10)), 4), Ok(Stale));
            assert_eq!(s.baseline().unwrap().last, 30);
            assert_eq!(s.receive(2, Ok(frame(r, Snapshot, 1, 501)), 5), Ok(Image));
        }
    }
}

#[test]
fn current_and_historical_commit_equivalent_across_stores() {
    let r = route(Okx, "books", Spot);
    let c = bind(r);
    macro_rules! run{
        ($store:expr,$k:ty,$crc:expr)=>{{
            let mut s=Stream::<_,_,_,$k>::new($store,c,1).unwrap();
            let mut f=frame(r,Snapshot,10,-1);
            f.rows=vec![row(Bid,"9","4"),row(Ask,"12","3"),row(Bid,"10.00","2.000")];
            f.metadata.checksum=Some(if $crc{-350088766}else{0});
            s.receive(1,Ok(f),1).unwrap();
            let mut d=frame(r,Absolute,12,10);
            d.rows=vec![row(Bid,"10.00","2.500")];
            d.metadata.checksum=Some(if $crc{1937860306}else{0});
            s.receive(1,Ok(d),2).unwrap();
            let b=s.authoritative().unwrap();
            assert_eq!(b.header().unwrap().coverage,Coverage::Bounded{bid_floor:Some(900),ask_ceiling:Some(1200)});
            assert!(matches!(b.exact(Bid,&1000),Liquidity::Present(l) if l.quantity==2500));
            let mut del=frame(r,Absolute,14,12);
            del.rows=vec![row(Bid,"10.00","0")];
            del.metadata.checksum=Some(if $crc{1925749226}else{0});
            s.receive(1,Ok(del),3).unwrap();
            assert_eq!(s.authoritative().unwrap().exact(Bid,&1000),Liquidity::Absent);
            let mut corrupt=frame(r,Absolute,15,14);
            corrupt.metadata.checksum=Some(99999);
            assert_eq!(s.receive(1,Ok(corrupt),4),Err(Checksum));
            assert_eq!(s.baseline().unwrap().last,14);
            assert!(s.authoritative().is_none() && s.unverified().is_none());
        }}
    }
    run!(
        BTreeBook::<_, i64, i64, (), true>::new(c),
        HistoricalCrc,
        true
    );
    run!(
        DenseBook::<_>::new(c, 900, 1200, 1).unwrap(),
        HistoricalCrc,
        true
    );
    run!(SortedVecBook::<_>::new(c, 3).unwrap(), HistoricalCrc, true);
    run!(BTreeBook::<_>::new(c), Current, false);
    assert_eq!(size_of::<Current>(), 0);
}
#[test]
fn checksum_limit_and_mandatory_inputs() {
    let r = route(Okx, "books", Spot);
    let c = bind(r);
    let mut s = Stream::<_, _, _, HistoricalCrc>::new(BTreeBook::<_>::new(c), c, 1).unwrap();
    let names: Vec<_> = (1..=26).map(|p| p.to_string()).collect();
    let mut f = frame(r, Snapshot, 3, -1);
    f.rows = names
        .iter()
        .map(|p| Row {
            price: Text(p),
            ..row(Bid, "0", "1")
        })
        .collect();
    f.metadata.checksum = Some(-1248065898);
    s.receive(1, Ok(f), 0).unwrap();
    assert_eq!(s.receive(1, Ok(frame(r, Absolute, 4, 3)), 1), Err(Checksum));
    assert_eq!(s.baseline().unwrap().last, 3);
}

#[test]
fn late_bad_edit_preserves_baseline() {
    let r = route(Okx, "books", Spot);
    let mut s = stream(r);
    s.receive(1, Ok(frame(r, Snapshot, 7, -1)), 0).unwrap();
    let mut f = frame(r, Absolute, 8, 7);
    f.rows.push(row(Bid, "9", "2"));
    assert_eq!(s.receive(1, Ok(f), 1), Err(Mutation(BookError::Coverage)));
    assert_eq!(s.baseline().unwrap().last, 7);
    assert!(s.authoritative().is_none());
}

#[test]
fn spot_and_gate_rest_bridges() {
    let now = Instant::now();
    for r in [
        route(Binance, "depth", Spot),
        route(GateIo, "order_book_update", Linear),
    ] {
        let mut s = stream(r);
        let mut b = s.bridge(1, now, limits(now)).unwrap();
        b.retain(1, now, frame(r, Absolute, 10, 8), 1).unwrap();
        b.retain(1, now, frame(r, Absolute, 14, 10), 2).unwrap();
        b.retain(1, now, frame(r, Absolute, 17, 15), 3).unwrap();
        assert_eq!(b.reconcile(0, now, rest(r, 10)), Err(Generation));
        b.reconcile(1, now, rest(r, 10)).unwrap();
        drop(b);
        assert_eq!(s.baseline().unwrap().last, 17);
        let book = s.authoritative().unwrap();
        assert_eq!(book.header().unwrap().context, bind(r));
        assert_eq!(book.header().unwrap().received_ns, Some(3));
        assert!(matches!(book.exact(Bid,&1000),Liquidity::Present(l) if l.quantity==2000));
    }
}
#[test]
fn futures_require_previous_after_inclusive_bridge() {
    let now = Instant::now();
    for r in [
        route(Binance, "depth", Linear),
        route(Binance, "depth", Inverse),
        route(Binance, "rpiDepth", Linear),
    ] {
        let mut s = stream(r);
        let mut b = s.bridge(1, now, limits(now)).unwrap();
        let mut first = frame(r, Absolute, 20, 16);
        first.metadata.sequence.previous = Some(8);
        b.retain(1, now, first, 1).unwrap();
        b.reconcile(1, now, rest(r, 20)).unwrap();
        drop(b);
        let mut next = frame(r, Absolute, 60, 55);
        next.metadata.sequence.previous = Some(20);
        assert_eq!(s.receive(1, Ok(next), 2), Ok(Update));
        let mut lost = frame(r, Absolute, 70, 61);
        lost.metadata.sequence.previous = Some(59);
        assert_eq!(s.receive(1, Ok(lost), 3), Err(Gap));
    }
}
#[test]
fn full_bybit_exact_pair_gaps_and_restart() {
    let now = Instant::now();
    let r = route(Bybit, "orderbook.full", Inverse);
    for fail in [Gap, Reset] {
        let mut s = stream(r);
        let mut b = s.bridge(1, now, limits(now)).unwrap();
        for (u, seq) in [(7, 71), (8, 90), (9, 100)] {
            b.retain(1, now, frame(r, Absolute, u, seq), 0).unwrap();
        }
        b.reconcile(1, now, rest(r, 8)).unwrap();
        drop(b);
        assert_eq!(s.baseline().unwrap().last, 9);
        let next = if fail == Gap { 11 } else { 1 };
        assert_eq!(
            s.receive(1, Ok(frame(r, Absolute, next, 130)), 2),
            Err(fail)
        );
        assert_eq!(s.status(), Status::Invalid(fail));
        assert!(s.authoritative().is_none());
        assert_eq!(s.baseline().unwrap().last, 9);
    }
    let mut s = stream(r);
    let mut b = s.bridge(1, now, limits(now)).unwrap();
    b.retain(1, now, frame(r, Absolute, 9, 90), 0).unwrap();
    assert_eq!(b.reconcile(1, now, rest(r, 8)), Err(Unmatched));
    drop(b);
    assert!(s.baseline().is_none() && s.authoritative().is_none());
}
#[test]
fn no_rebinding_without_exact_compatibility() {
    let now = Instant::now();
    let r = route(GateIo, "order_book_update", Spot);
    for issue in 0..5 {
        let mut s = stream(r);
        let mut image = rest(r, 8);
        match issue {
            0 => image.limit = 50,
            1 => image.context.instrument.revision += 1,
            2 => image.context.price = Fixed::new(1).unwrap(),
            3 => image = rest(route(GateIo, "order_book_update", Linear), 8),
            _ => image = rest(route(GateIo, "rpi_obu", Spot), 8),
        }
        if issue == 4 {
            image.context.instrument.route.name = "rpi_order_book";
            image.frame.metadata.route = image.context.instrument.route;
        }
        let mut b = s.bridge(1, now, limits(now)).unwrap();
        b.retain(1, now, frame(r, Absolute, 10, 9), 1).unwrap();
        assert_eq!(b.reconcile(1, now, image), Err(Binding));
        drop(b);
        assert_eq!(s.status(), Status::Invalid(Binding));
        assert!(s.baseline().is_none());
    }
}
#[test]
fn private_reconciliation_discards_wrong_tail() {
    let now = Instant::now();
    let r = route(Binance, "depth", Spot);
    let mut s = stream(r);
    let mut b = s.bridge(1, now, limits(now)).unwrap();
    b.retain(1, now, frame(r, Absolute, 10, 7), 0).unwrap();
    b.retain(1, now, frame(r, Absolute, 20, 15), 1).unwrap();
    assert_eq!(b.reconcile(1, now, rest(r, 8)), Err(Gap));
    drop(b);
    assert_eq!(s.status(), Status::Invalid(Gap));
    assert!(s.baseline().is_none() && s.authoritative().is_none());
}
#[test]
fn bridge_limits_drop_and_expiry() {
    let now = Instant::now();
    let r = route(Bitget, "books", Linear);
    for issue in 0..4 {
        let mut s = stream(r);
        let mut limits = limits(now);
        limits.frames = 1;
        if issue == 0 {
            limits.bytes = 2;
        }
        let mut b = s.bridge(1, now, limits).unwrap();
        let retain = b.retain(1, now, frame(r, Snapshot, 8, 0), 0);
        let expected = match issue {
            0 => {
                assert_eq!(retain, Err(Overflow));
                Overflow
            }
            1 => {
                retain.unwrap();
                assert_eq!(
                    b.retain(1, now, frame(r, Absolute, 10, 8), 1),
                    Err(Overflow)
                );
                Overflow
            }
            2 => {
                retain.unwrap();
                assert_eq!(b.poll(1, limits.deadline), Err(Expired));
                Expired
            }
            _ => {
                retain.unwrap();
                Interrupted
            }
        };
        drop(b);
        assert_eq!(s.status(), Status::Invalid(expected));
        assert!(s.authoritative().is_none());
    }
}
#[test]
fn websocket_bridge_and_bounded_policy_workload() {
    let now = Instant::now();
    let r = route(Bitget, "books", Linear);
    let mut s = stream(r);
    let mut b = s.bridge(1, now, limits(now)).unwrap();
    b.retain(1, now, frame(r, Snapshot, 8, 0), 0).unwrap();
    b.retain(1, now, frame(r, Absolute, 10, 8), 1).unwrap();
    b.confirm(1, now).unwrap();
    drop(b);
    for id in 11..=1010 {
        assert_eq!(
            s.receive(1, Ok(frame(r, Absolute, id, id - 1)), id),
            Ok(Update)
        );
        assert_eq!(s.baseline().unwrap().last, id);
        assert!(s.authoritative().is_some());
    }
}

#[test]
fn gate_stale_snapshot_and_invalid_header() {
    let r = route(GateIo, "obu", Linear);
    let mut s = stream(r);
    s.receive(1, Ok(frame(r, Snapshot, 20, 0)), 1).unwrap();
    assert_eq!(s.receive(1, Ok(frame(r, Snapshot, 17, 0)), 2), Ok(Stale));
    assert_eq!(s.baseline().unwrap().last, 20);
    assert_eq!(
        s.receive(1, Ok(frame(r, Absolute, 22, 25)), 3),
        Err(Sequence)
    );
}
#[test]
fn checksum_success_with_failed_store_never_publishes() {
    let r = route(Okx, "books", Spot);
    let c = bind(r);
    let mut s = Stream::<_, _, _, HistoricalCrc>::new(SortedVecBook::<_>::new(c, 1).unwrap(), c, 1)
        .unwrap();
    let mut f = frame(r, Snapshot, 10, -1);
    f.metadata.checksum = Some(969898763);
    s.receive(1, Ok(f), 1).unwrap();
    let mut replacement = frame(r, Snapshot, 20, -1);
    replacement.rows = vec![
        row(Bid, "9", "4"),
        row(Ask, "12", "3"),
        row(Bid, "10.00", "2.000"),
    ];
    replacement.metadata.checksum = Some(-350088766);
    assert_eq!(
        s.receive(1, Ok(replacement), 2),
        Err(Mutation(BookError::Capacity))
    );
    assert!(s.authoritative().is_none() && s.unverified().is_none());
    assert_eq!(s.baseline().unwrap().last, 10);
}

#[test]
fn gate_v2_requires_exact_successor() {
    for name in ["obu", "rpi_obu"] {
        for market in [Spot, Linear, Inverse] {
            let r = route(GateIo, name, market);
            let mut s = stream(r);
            s.receive(1, Ok(frame(r, Snapshot, 8, 0)), 1).unwrap();
            assert_eq!(s.receive(1, Ok(frame(r, Absolute, 11, 9)), 2), Ok(Update));
            assert_eq!(
                s.receive(1, Ok(frame(r, Absolute, 11, 9)), 3),
                Ok(Duplicate)
            );
            assert_eq!(s.receive(1, Ok(frame(r, Absolute, 13, 11)), 4), Err(Gap));
            assert!(s.authoritative().is_none());
            assert_eq!(s.baseline().unwrap().last, 11);
        }
    }
}

#[test]
fn gate_full_push_replaces_pending_or_linked_rest_image() {
    let now = Instant::now();
    for (linked, gap) in [(true, false), (false, false), (true, true)] {
        let r = route(GateIo, "order_book_update", Spot);
        let mut s = stream(r);
        let mut b = s.bridge(1, now, limits(now)).unwrap();
        if linked {
            b.retain(1, now, frame(r, Absolute, 10, 9), 1).unwrap();
        }
        let mut image = frame(r, Snapshot, 12, 0);
        image.rows = vec![row(Bid, "9", "3")];
        b.retain(1, now, image, 2).unwrap();
        b.retain(1, now, frame(r, Snapshot, 7, 0), 3).unwrap();
        let mut tail = frame(r, Absolute, 14, if gap { 14 } else { 13 });
        tail.rows.clear();
        b.retain(1, now, tail, 4).unwrap();
        let result = b.reconcile(1, now, rest(r, 8));
        drop(b);
        if gap {
            assert_eq!(result, Err(Gap));
            assert!(s.authoritative().is_none() && s.baseline().is_none());
        } else {
            result.unwrap();
            assert_eq!(s.baseline().unwrap().last, 14);
            assert!(
                matches!(s.authoritative().unwrap().exact(Bid,&900),Liquidity::Present(l) if l.quantity==3000)
            );
        }
    }
}

fn bybit_message(
    r: Route<'static>,
    kind: Kind,
    u: i128,
    seq: i128,
    cts: u64,
    ts: u64,
) -> Native<'static> {
    use marketforge_depth_decoding::Timestamp::Millis;
    let mut f = frame(r, kind, u, seq);
    f.metadata.engine = Some(Millis(cts));
    f.metadata.service = Some(Millis(ts));
    f
}

#[test]
fn bybit_level_one_restart_fences_both_clocks_and_generation() {
    let r = Route {
        depth: Some(1),
        ..route(Bybit, "orderbook", Linear)
    };
    let c = bind(r);
    let mut o = Observer::new(r, 7, Settings::new(1, Base, c.price, c.quantity)).unwrap();
    let image = |id, seq, cts, ts| bybit_message(r, Observation, id, seq, cts, ts);
    assert_eq!(o.observe(7, &image(20, 80, 40, 50)), Ok(Image));
    assert_eq!(o.observe(7, &image(20, 81, 40, 55)), Ok(Duplicate));
    let before = o.latest().unwrap().0;
    for (id, seq, cts, ts) in [
        (19, 82, 41, 56),
        (1, 80, 41, 56),
        (1, 81, 41, 56),
        (1, 82, 39, 56),
        (1, 82, 41, 54),
    ] {
        assert_eq!(o.observe(7, &image(id, seq, cts, ts)), Ok(Stale));
        assert_eq!(o.latest().unwrap().0, before);
    }
    let mut conflicting = image(20, 100, 60, 65);
    conflicting.rows.clear();
    assert_eq!(o.observe(7, &conflicting), Err(Conflict));
    assert_eq!(o.latest().unwrap().0, before);
    let fresh = image(1, 82, 40, 55);
    assert_eq!(o.observe(6, &fresh), Err(Generation));
    assert_eq!(o.observe(7, &fresh), Ok(Image));
    assert_eq!(o.observe(7, &fresh), Ok(Duplicate));
    assert_eq!(o.observe(7, &image(2, 90, 43, 59)), Ok(Image));
    assert_eq!(o.observe(7, &image(20, 81, 40, 55)), Ok(Stale));
    assert_eq!(o.latest().unwrap().0.last, 2);
}

#[test]
fn bybit_replacement_orders_against_latest_delta_and_new_generation() {
    for r in [
        route(Bybit, "orderbook", Linear),
        route(Bybit, "orderbook.rpi", Spot),
    ] {
        let mut s = stream(r);
        s.receive(1, Ok(bybit_message(r, Snapshot, 8, 40, 90, 100)), 1)
            .unwrap();
        s.receive(1, Ok(bybit_message(r, Absolute, 12, 70, 94, 105)), 2)
            .unwrap();
        let before = s.baseline();
        for (u, seq, cts, ts) in [
            (10, 71, 95, 106),
            (14, 69, 95, 106),
            (1, 69, 95, 106),
            (1, 70, 95, 106),
            (1, 71, 93, 106),
            (1, 71, 95, 104),
        ] {
            assert_eq!(
                s.receive(1, Ok(bybit_message(r, Snapshot, u, seq, cts, ts)), 3),
                Ok(Stale)
            );
            assert_eq!(s.baseline(), before);
            assert!(s.authoritative().is_none());
            assert!(
                matches!(s.unverified().unwrap().exact(Bid,&1000),Liquidity::Present(l) if l.quantity==2000)
            );
        }
        assert_eq!(
            s.receive(1, Ok(bybit_message(r, Snapshot, 1, 71, 94, 105)), 4),
            Ok(Image)
        );
        assert!(s.authoritative().is_some());
        assert_eq!(
            s.receive(1, Ok(bybit_message(r, Absolute, 2, 78, 100, 109)), 5),
            Ok(Update)
        );
        s.restart(2).unwrap();
        assert_eq!(
            s.receive(1, Ok(bybit_message(r, Snapshot, 1, 80, 101, 110)), 6),
            Err(Generation)
        );
        assert_eq!(
            s.receive(2, Ok(bybit_message(r, Snapshot, 1, 1, 1, 2)), 7),
            Ok(Image)
        );
    }
}

#[test]
fn pending_rest_never_publishes_until_explicit_finish() {
    let now = Instant::now();
    let r = route(Binance, "depth", Spot);
    for forget in [false, true] {
        let mut s = stream(r);
        let mut b = s.recover(1, now, limits(now)).unwrap();
        assert!(!b.begin_rest(1, now, rest(r, 10)).unwrap());
        assert_eq!(
            b.advance(0, now, frame(r, Absolute, 11, 10), 1),
            Err(Generation)
        );
        assert!(b.advance(1, now, frame(r, Absolute, 11, 10), 1).unwrap());
        if forget {
            std::mem::forget(b);
            assert_eq!(s.status(), Status::Pending);
            assert_eq!(
                s.receive(1, Ok(frame(r, Absolute, 12, 11)), 2),
                Err(Invalid)
            );
            assert!(s.baseline().is_none());
            s.interrupt(1).unwrap();
        } else {
            drop(b);
        }
        assert_eq!(s.status(), Status::Invalid(Interrupted));
        assert!(s.baseline().is_none());
        assert!(s.authoritative().is_none());
    }
}

#[test]
fn websocket_only_policy_cannot_install_rest_candidate() {
    let now = Instant::now();
    let r = route(GateIo, "obu", Linear);
    let mut s = stream(r);
    let mut b = s.recover(1, now, limits(now)).unwrap();
    assert_eq!(b.begin_rest(1, now, rest(r, 10)), Err(Binding));
    assert_eq!(
        b.advance(1, now, frame(r, Absolute, 11, 11), 0),
        Err(Invalid)
    );
    drop(b);
    assert!(s.baseline().is_none() && s.authoritative().is_none());
}
