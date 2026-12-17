use super::*;

fn send(c: &mut Collector, id: u64) -> io::Result<Action> {
    c.admit(&source(), wire(id, true).as_bytes(), RECEIPT)
}

#[test]
fn refused_frames_do_not_reserve_identity_or_positions() {
    let root = tempfile::tempdir().unwrap();
    let mut c = Collector::new(root.path(), source(), LIMITS).unwrap();
    let original = wire(1, true);
    for different in [
        Identity {
            stream_id: "other".into(),
            ..source()
        },
        Identity {
            instrument_id: 42,
            ..source()
        },
        Identity {
            revision: 8,
            ..source()
        },
        Identity {
            generation: 0,
            ..source()
        },
        Identity {
            generation: 2,
            ..source()
        },
    ] {
        assert!(c.admit(&different, original.as_bytes(), RECEIPT).is_err());
    }
    for bad in [
        original.replace("BTCUSDT", "ETHUSDT"),
        original.replace("12345.6700", "0"),
        original.replace("trade", "aggTrade"),
        format!("[{original},{original}]"),
        format!("{original}x"),
        original.replace("12345.6700", "12345.6700000000000000000000000000000001"),
        format!("{original}{}", " ".repeat(4096)),
    ] {
        assert!(
            c.admit(&source(), bad.as_bytes(), RECEIPT).is_err(),
            "{bad}"
        );
    }
    assert!(c.admit(&source(), original.as_bytes(), i128::MAX).is_err());
    assert_eq!((c.accepted, c.bytes, c.queue.len()), (0, 0, 0));
    assert_eq!(send(&mut c, 1).unwrap(), Action::Accept);
    let used = c.bytes;
    let equivalent = original
        .replace("12345.6700", "12345.67")
        .replace("0127", "0128");
    assert_eq!(
        c.admit(&source(), equivalent.as_bytes(), RECEIPT + 1)
            .unwrap(),
        Action::Suppress
    );
    for conflict in [
        wire(1, false),
        original.replace("0123", "0124"),
        original.replace("12345.67", "12345.68"),
        original.replace("0001\"", "0002\""),
    ] {
        assert!(c.admit(&source(), conflict.as_bytes(), RECEIPT).is_err());
        assert_eq!(send(&mut c, 1).unwrap(), Action::Suppress);
    }
    assert_eq!((c.accepted, c.bytes, c.queue.len()), (1, used, 1));
    assert_eq!(send(&mut c, 2).unwrap(), Action::Accept);
}

#[test]
fn queue_and_claim_share_event_and_byte_budget() {
    for by_bytes in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut c = Collector::new(root.path(), source(), LIMITS).unwrap();
        send(&mut c, 1).unwrap();
        if by_bytes {
            c.limits.events = 3;
            c.limits.bytes = 2 * c.bytes;
        }
        c.claim();
        send(&mut c, 2).unwrap();
        assert_eq!(
            send(&mut c, 3).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!((c.accepted, c.writer.committed()), (2, 0));
        c.drain(0, false).unwrap();
        assert_eq!((c.bytes, c.writer.committed()), (0, 0));
        assert_eq!(send(&mut c, 3).unwrap(), Action::Accept);
        c.drain(100, false).unwrap();
        assert_eq!((c.accepted, c.writer.committed()), (3, 2));
        c.drain(101, true).unwrap();
        assert_eq!(c.writer.committed(), 3);
        assert!(send(&mut c, 4).is_err());
    }
}

#[test]
fn sink_error_retires_admission_and_preserves_positions() {
    let root = tempfile::tempdir().unwrap();
    let mut c = Collector::new(root.path(), source(), LIMITS).unwrap();
    send(&mut c, 1).unwrap();
    c.drain(0, false).unwrap();
    c.drain(100, false).unwrap();
    send(&mut c, 2).unwrap();
    c.drain(100, false).unwrap();
    std::fs::create_dir(root.path().join("staging/1/2/manifest.json")).unwrap();
    assert!(c.drain(100, true).is_err());
    assert!(send(&mut c, 3).is_err());
    assert!(c.drain(101, true).is_err());
    assert_eq!((c.accepted, c.writer.committed()), (2, 1));
    assert!(!root.path().join("committed/1/2").exists());
    assert!(Collector::new(root.path(), source(), LIMITS).is_err());
}

#[test]
fn logical_size_publishes_only_after_a_complete_frame() {
    let root = tempfile::tempdir().unwrap();
    let mut c = Collector::new(
        root.path(),
        source(),
        Limits {
            segment_bytes: 1,
            ..LIMITS
        },
    )
    .unwrap();
    send(&mut c, 1).unwrap();
    assert_eq!(c.writer.committed(), 0);
    c.drain(0, false).unwrap();
    assert_eq!(c.writer.committed(), 1);
    send(&mut c, u64::MAX).unwrap();
    c.drain(0, true).unwrap();
    assert_eq!(c.writer.committed(), 2);
    assert_eq!(
        std::fs::read_dir(root.path().join("committed/1"))
            .unwrap()
            .count(),
        2
    );
    assert!(root.path().join("committed/1/2/manifest.json").is_file());
}
