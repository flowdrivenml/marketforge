use super::*;
use crate::evidence::{Source, tests as fixture};
use oracle::ComparisonError;
use std::time::{SystemTime, UNIX_EPOCH};

const DURATION: Duration = Duration::from_secs(10);
const WATCHDOG: Duration = Duration::from_secs(30);

/// Compare to peer expectations even if the verification copies are incomplete.
fn readback(report: &Capture, source: &Source, epoch: u64, rows: &[Expected]) {
    let root = report.root();
    let out = &report.outcome;
    assert_eq!(report.source(), source);
    assert_eq!(report.generation(), GENERATION);
    assert_eq!(out.epoch, Some(epoch));
    assert_eq!(out.committed, rows.len() as u64);
    assert_eq!(out.receipts.len(), out.accepted);
    assert_eq!(out.max_commit_lag.is_some(), !rows.is_empty());
    assert!(out.peak_events <= 8 && out.peak_bytes <= 8192);
    assert_eq!(out.peak_events > 0 && out.peak_bytes > 0, out.accepted > 0);

    let reader = Reader::for_source(source);
    let mut selected = reader.discover(root).unwrap();
    selected.retain(|segment| segment.epoch == epoch);
    assert!(
        selected
            .iter()
            .flat_map(crate::Selection::positions)
            .eq(1..=out.committed)
    );
    if !rows.is_empty() {
        let held = reader.pin(root, &selected).unwrap();
        assert_eq!(
            oracle::check_source(
                &held,
                &selected,
                &[(epoch, rows, &out.receipts[..rows.len()])],
                57
            ),
            Ok(rows.len())
        );
    }

    let lab = oracle::verify_run(root, source, out, report.messages());
    match report.first_missing() {
        Some(i) if i <= rows.len() => {
            assert_eq!(lab, Err(ComparisonError::MissingEvidence(i as u64)))
        }
        _ => assert_eq!(lab, Ok(rows.len())),
    }
    if !rows.is_empty() && lab.is_ok() {
        // A plausible but foreign receipt in the final segment must disagree.
        let mut changed = out.clone();
        changed.receipts[rows.len() - 1] ^= 1;
        assert_eq!(
            oracle::verify_run(root, source, &changed, report.messages()),
            Err(ComparisonError::Mismatch(out.committed))
        );
    }
    for segment in selected {
        spool::existing_lock(&segment.dir(root).join("pin.lock"))
            .unwrap()
            .try_lock()
            .unwrap();
    }

    eprintln!(
        "epoch={epoch} limits={:?} usage={:?} acquisition={:?} writer={:?} early={} delivered={} suppressed={} accepted={} published={} peak={}/{} lag_ns={:?} copies={}/{} missing={:?} peer_lab={} evidence_lab={lab:?}",
        report.limits,
        report.usage,
        report.acquisition,
        report.writer,
        out.early_rows,
        report.delivered,
        out.suppressed,
        out.accepted,
        out.committed,
        out.peak_events,
        out.peak_bytes,
        out.max_commit_lag.map(|lag| lag.as_nanos()),
        report.retained_bytes(),
        report.byte_limit(),
        report.first_missing(),
        rows.len()
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cutoff {
    Eighth,
    RefuseNinth,
    Both,
    SealFault,
    Deadline,
}

async fn replay(root: &Path, epoch: u64, cutoff: Cutoff, copies: usize) {
    use Cutoff::*;
    let rows = trace();
    let inputs: Vec<_> = rows[..6].iter().map(frame).collect();
    let mut early = rows[0].clone();
    early.price = Decimal::new(1, 0);
    let mut script = vec![frame(&early), Message::text(r#"{"id":1,"result":null}"#)];
    script.extend_from_slice(&inputs[..5]);
    script.push(inputs[0].clone());
    script.push(inputs[5].clone());

    let total = script.iter().map(Message::len).sum::<usize>();
    let (messages, bytes, reason, charged, accepted) = match cutoff {
        Eighth => (8, 4096, Limit::Messages, 8, 5),
        RefuseNinth => (16, total - 1, Limit::Bytes, 8, 5),
        Both | SealFault => (9, total, Limit::MessagesAndBytes, 9, 6),
        Deadline => (16, 4096, Limit::Deadline, 9, 6),
    };
    let limits = AcquisitionLimits {
        duration: DURATION,
        messages,
        bytes,
    };
    let charged_bytes = script[..charged].iter().map(Message::len).sum::<usize>();
    let refused = (cutoff == RefuseNinth).then_some(script[8].len());
    if cutoff == Eighth {
        script.truncate(8);
    } else if cutoff == SealFault {
        script.swap(7, 8);
    }
    let copy_bytes = inputs[..copies].iter().map(Message::len).sum::<usize>();
    let source = fixture::bound();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = Some(listener.local_addr().unwrap());
    let (_tx, stop) = oneshot::channel();
    let h = handoff();
    h.state.lock().unwrap().manual = Some(0);
    let mode = if epoch == 1 {
        Start::Fresh
    } else {
        Start::Restart
    };
    let run = source.observe_limited(root, addr, stop, copy_bytes, (mode, h.clone()), limits);
    let peer = async {
        let mut ws = subscribed(&listener).await;
        for (i, message) in script.into_iter().enumerate() {
            if cutoff == SealFault && i == 8 {
                h.until(|s| s.outcome.accepted == 6 && s.charged == 0).await;
                assert_eq!(h.state.lock().unwrap().outcome.committed, 5);
                fs::create_dir(root.join(format!("staging/{epoch}/2/manifest.json"))).unwrap();
            }
            ws.send(message).await.unwrap();
        }
        if cutoff == Deadline {
            h.until(|s| s.outcome.accepted == 6 && s.charged == 0).await;
        }
        ws
    };
    let report = timeout(WATCHDOG, async {
        tokio::pin!(run);
        let mut ws = tokio::select! {
            biased;
            ws = peer => ws,
            _ = &mut run => panic!("capture retired before peer completed its script"),
        };
        if cutoff == Deadline {
            // Park the collector while a valid seventh trade becomes ready.
            // Resume polling only after the acquisition deadline has elapsed.
            ws.send(frame(&rows[6])).await.unwrap();
            tokio::time::pause();
            tokio::time::advance(DURATION).await;
            tokio::time::resume();
        }
        let report = run.await.unwrap();
        drop(ws);
        report
    })
    .await
    .unwrap();

    let out = &report.outcome;
    assert_eq!(report.root(), root);
    assert!(report.started && report.confirmed);
    assert_eq!(report.limits, Some(limits));
    assert_eq!(
        (
            report.usage.messages,
            report.usage.bytes,
            report.usage.refused_bytes
        ),
        (charged, charged_bytes, refused)
    );
    assert_eq!(report.acquisition, Some(Retirement::Limit(reason)));
    assert_eq!(
        (
            out.early_rows,
            report.delivered,
            out.suppressed,
            out.accepted
        ),
        (1, accepted + 1, 1, accepted)
    );
    let published = if cutoff == SealFault {
        assert_eq!(report.writer, WriterStatus::Failed);
        assert!(matches!(out.reason, Retirement::Sink(_)));
        5
    } else {
        assert_eq!(report.writer, WriterStatus::Finished);
        assert_eq!(out.reason, Retirement::Limit(reason));
        accepted
    };
    let kept = copies.min(accepted);
    assert_eq!(report.byte_limit(), copy_bytes);
    assert_eq!(
        report.first_missing(),
        (kept < accepted).then_some(kept + 1)
    );
    assert!(
        report.messages().eq(inputs[..kept]
            .iter()
            .map(|message| message.to_text().unwrap().as_bytes()))
    );
    readback(&report, &fixture::bound(), epoch, &rows[..published]);
}

#[tokio::test]
async fn immediate_cutoff_and_refusal_publish_the_same_prefix() {
    for cutoff in [Cutoff::Eighth, Cutoff::RefuseNinth] {
        let temp = tempfile::tempdir().unwrap();
        replay(temp.path(), 1, cutoff, 6).await;
    }
}

#[tokio::test]
async fn exact_limits_with_and_without_final_seal_failure() {
    for cutoff in [Cutoff::Both, Cutoff::SealFault] {
        let temp = tempfile::tempdir().unwrap();
        replay(temp.path(), 1, cutoff, 6).await;
        // The sixth copy is required only when the final seal succeeds.
        replay(temp.path(), 2, cutoff, 5).await;
    }
}

#[tokio::test]
async fn expiry_precedes_buffered_trade() {
    let temp = tempfile::tempdir().unwrap();
    replay(temp.path(), 1, Cutoff::Deadline, 6).await;
}

fn archive_source() -> Source {
    let mut definition = fixture::definition();
    definition.validity = 40_000_000..42_000_000;
    fixture::resolve(&definition, definition.validity.clone())
}

#[tokio::test]
async fn portable_archive_counts_early_trade_and_reply() {
    let fixture = tempfile::tempdir().unwrap();
    let trace = archive::portable(fixture.path());
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let source = archive_source();
    for (epoch, messages, accepted) in [(1, 2, 0), (2, 3, 1)] {
        let limits = AcquisitionLimits {
            duration: DURATION,
            messages,
            bytes: 4096,
        };
        let frames = &trace.frames[..messages];
        let bytes = frames.iter().map(String::len).sum::<usize>();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = Some(listener.local_addr().unwrap());
        let (_tx, stop) = oneshot::channel();
        let peer = async {
            let mut ws = subscribed(&listener).await;
            for text in frames {
                ws.send(Message::text(text.clone())).await.unwrap();
            }
            ws
        };
        let run = async {
            if epoch == 1 {
                source.run_limited(root, addr, stop, 1024, limits).await
            } else {
                source.restart_limited(root, addr, stop, 1024, limits).await
            }
        };
        let receipt_ns = || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos() as i64
        };
        let start = receipt_ns();
        let (_ws, result) = timeout(WATCHDOG, async { tokio::join!(peer, run) })
            .await
            .unwrap();
        let report = result.unwrap();
        let out = &report.outcome;
        assert!(report.started && report.confirmed);
        assert_eq!(report.limits, Some(limits));
        assert_eq!(
            (
                report.usage.messages,
                report.usage.bytes,
                report.usage.refused_bytes
            ),
            (messages, bytes, None)
        );
        assert_eq!(report.acquisition, Some(Retirement::Limit(Limit::Messages)));
        assert_eq!(out.reason, Retirement::Limit(Limit::Messages));
        assert_eq!(report.writer, WriterStatus::Finished);
        assert_eq!(
            (
                out.early_rows,
                report.delivered,
                out.suppressed,
                out.accepted
            ),
            (1, accepted, 0, accepted)
        );
        assert_eq!(report.first_missing(), None);
        assert!(
            report
                .messages()
                .eq(frames[2..].iter().map(String::as_bytes))
        );
        if accepted == 1 {
            // The portable manifest's final record has utc_ns=103. C04 must
            // timestamp this connection afresh, preserving T=41 ms separately.
            assert!((start..=receipt_ns()).contains(&out.receipts[0]));
        }
        readback(&report, &archive_source(), epoch, &trace.rows[..accepted]);
    }
}
