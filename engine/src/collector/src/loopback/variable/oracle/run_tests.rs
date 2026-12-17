use super::{ComparisonError::*, verify_run};
use crate::{
    RECEIPT,
    evidence::tests::{bound, controls, write_epoch},
    loopback::{Outcome, Retirement, variable::Reader},
    spool::Start,
};

fn report(epoch: Option<u64>, count: usize) -> Outcome {
    Outcome {
        epoch,
        reason: Retirement::Closed,
        early_rows: 0,
        accepted: count,
        committed: count as u64,
        suppressed: 0,
        peak_events: 0,
        peak_bytes: 0,
        max_commit_lag: None,
        receipts: vec![RECEIPT as i64; count],
    }
}

fn messages() -> [String; 3] {
    [7, 2, 8].map(|id| crate::wire(id, true).replace("1700000000123", "1700000000000"))
}

#[test]
fn empty_run_requires_a_matching_reservation_without_publications() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let source = bound();
    let check = |epoch| verify_run(root, &source, &report(epoch, 0), std::iter::empty());
    assert_eq!(check(None), Err(NoReservation));
    write_epoch(root, &source, Start::Fresh, &[&[7]]);
    write_epoch(root, &source, Start::Restart, &[]);
    assert_eq!(check(Some(1)), Err(UnexpectedPublication(1)));
    assert_eq!(check(Some(2)), Ok(0));
    assert_eq!(check(Some(3)), Err(MissingEpoch(3)));
    for other in controls() {
        assert!(matches!(
            verify_run(root, &other, &report(Some(2), 0), std::iter::empty()),
            Err(Read(_))
        ));
    }
}

#[test]
fn full_run_rejects_retention_gaps_even_with_another_complete_epoch() {
    let source = bound();
    let reader = Reader::for_source(&source);
    let inputs = messages();
    for missing in 0..3 {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for start in [Start::Fresh, Start::Restart] {
            write_epoch(root, &source, start, &[&[7], &[2], &[8]]);
        }
        let check = |epoch, count| {
            verify_run(
                root,
                &source,
                &report(Some(epoch), count),
                inputs.iter().map(String::as_bytes),
            )
        };
        assert_eq!(check(1, 2), Err(UnexpectedPublication(3)));
        let selected = reader.discover(root).unwrap();
        reader.retire(root, &selected[missing..=missing]).unwrap();
        assert_eq!(check(1, 3), Err(MissingPublication(missing as u64 + 1)));
        assert_eq!(check(2, 3), Ok(3));
    }
}

#[test]
fn evidence_failures_and_plausible_substitutions_release_all_pins() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let source = bound();
    write_epoch(root, &source, Start::Fresh, &[&[7], &[2, 8]]);
    let out = report(Some(1), 3);
    let mut inputs = messages();
    let check = |run: &Outcome, frames: &[String]| {
        verify_run(root, &source, run, frames.iter().map(String::as_bytes))
    };
    assert_eq!(check(&out, &inputs), Ok(3));
    assert_eq!(check(&out, &inputs[..1]), Err(MissingEvidence(2)));
    let mut changed = out.clone();
    changed.receipts[2] += 1;
    assert_eq!(check(&changed, &inputs), Err(Mismatch(3)));
    changed.receipts.pop();
    assert_eq!(check(&changed, &inputs), Err(MissingEvidence(3)));
    inputs[2] = inputs[2].replace("12345.6700", "12345.6701");
    assert_eq!(check(&out, &inputs), Err(Mismatch(3)));
    inputs[2].clear();
    assert_eq!(check(&out, &inputs), Err(InvalidEvidence(3)));
    let reader = Reader::for_source(&source);
    let selected = reader.discover(root).unwrap();
    for segment in selected {
        crate::spool::existing_lock(&segment.dir(root).join("pin.lock"))
            .unwrap()
            .try_lock()
            .unwrap();
    }
}
