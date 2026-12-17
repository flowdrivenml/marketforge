//! Offline, single-writer fixture storage. Rename provides atomic visibility.
use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
};

use marketforge_engine::{
    canonical::Trade, shared::persistence::config::ParquetResourceConfig,
    storage::parquet::ParquetTradeWriter,
};
use serde::Serialize;

use crate::{
    Identity, Limits,
    spool::{Spool, Start},
};

#[derive(Serialize)]
struct Payload {
    path: String,
    rows: u64,
}

struct Segment {
    staging: PathBuf,
    parquet: ParquetTradeWriter,
    opened_ns: u64,
    bytes: usize,
    first: u64,
    last: u64,
    first_id: String,
    last_id: String,
    files: Vec<Payload>,
    closed_rows: u64,
}

impl Segment {
    // One write_trade can flush at most one file. Observe every boundary
    // including finish, which can close the final partial row group.
    fn account_closed_file(&mut self) -> io::Result<()> {
        let metrics = self.parquet.metrics();
        let index = self.files.len() as u64;
        if metrics.files_written == index {
            return Ok(());
        }
        if metrics.files_written != index + 1 || metrics.trades_written <= self.closed_rows {
            return Err(io::Error::other("inconsistent Parquet rollover"));
        }
        self.files.push(Payload {
            path: format!("part-{index:06}.parquet"),
            rows: metrics.trades_written - self.closed_rows,
        });
        self.closed_rows = metrics.trades_written;
        Ok(())
    }
}

pub(crate) struct Writer {
    identity: Identity,
    limits: Limits,
    segment: Option<Segment>,
    ordinal: u64,
    committed: u64,
    clock_ns: u64,
    // Release the lease after dropping any open segment.
    spool: Spool,
}

impl Writer {
    pub(crate) fn new(
        root: &Path,
        identity: Identity,
        limits: Limits,
        start: Start,
    ) -> io::Result<Self> {
        Self::new_with_reservation(root, identity, limits, start, |_| {})
    }

    pub(crate) fn new_with_reservation(
        root: &Path,
        identity: Identity,
        limits: Limits,
        start: Start,
        reserved: impl FnOnce(u64),
    ) -> io::Result<Self> {
        if limits.segment_bytes == 0
            || limits.age_ns == 0
            || limits.row_group_bytes == 0
            || limits.row_group_bytes > limits.file_bytes
        {
            return Err(io::Error::other("invalid segment or Parquet targets"));
        }
        let binding = identity.binding()?;
        let spool = Spool::open_with(root, start, &binding, reserved)?;
        Ok(Self {
            spool,
            identity,
            limits,
            segment: None,
            ordinal: 0,
            committed: 0,
            clock_ns: 0,
        })
    }

    #[cfg(feature = "loopback")]
    pub(crate) fn deadline(&self) -> Option<u64> {
        self.segment
            .as_ref()
            .map(|s| s.opened_ns.saturating_add(self.limits.age_ns))
    }

    pub(crate) fn committed(&self) -> u64 {
        self.committed
    }

    pub(crate) fn tick(&mut self, now_ns: u64) -> io::Result<()> {
        if now_ns < self.clock_ns {
            return Err(io::Error::other("nonmonotonic collector clock"));
        }
        self.clock_ns = now_ns;
        if self
            .segment
            .as_ref()
            .is_some_and(|s| now_ns - s.opened_ns >= self.limits.age_ns)
        {
            self.seal()?;
        }
        Ok(())
    }

    pub(crate) fn append(
        &mut self,
        trade: Trade,
        position: u64,
        bytes: usize,
        now_ns: u64,
    ) -> io::Result<()> {
        #[cfg(feature = "loopback")]
        if self.identity.evidence.is_some()
            && (trade.envelope.instrument_id != self.identity.instrument_id
                || trade.envelope.stream_id != self.identity.stream_id
                || !self
                    .identity
                    .allows_event(trade.envelope.event_timestamp_ns))
        {
            return Err(io::Error::other("trade outside bound spot source"));
        }
        self.tick(now_ns)?;
        let previous = self.segment.as_ref().map_or(self.committed, |s| s.last);
        if previous.checked_add(1) != Some(position) || bytes == 0 {
            return Err(io::Error::other("invalid collector batch"));
        }
        let id = trade
            .trade_id
            .as_ref()
            .ok_or_else(|| io::Error::other("missing native ID"))?;
        if self.segment.is_none() {
            self.ordinal = self
                .ordinal
                .checked_add(1)
                .ok_or_else(|| io::Error::other("segment ordinal overflow"))?;
            let staging = self.spool.stage(self.ordinal)?;
            let parquet = ParquetTradeWriter::new(
                &staging,
                ParquetResourceConfig {
                    row_group_target_bytes: self.limits.row_group_bytes,
                    file_target_bytes: self.limits.file_bytes,
                },
            )
            .map_err(io::Error::other)?;
            self.segment = Some(Segment {
                staging,
                parquet,
                opened_ns: now_ns,
                bytes: 0,
                first: position,
                last: previous,
                first_id: id.clone(),
                last_id: String::new(),
                files: Vec::new(),
                closed_rows: 0,
            });
        }
        let s = self.segment.as_mut().expect("opened segment");
        s.bytes = s
            .bytes
            .checked_add(bytes)
            .ok_or_else(|| io::Error::other("segment size overflow"))?;
        s.last_id.clone_from(id);
        s.parquet.write_trade(trade).map_err(io::Error::other)?;
        s.account_closed_file()?;
        s.last = position;
        if s.bytes >= self.limits.segment_bytes {
            self.seal()?;
        }
        Ok(())
    }

    pub(crate) fn seal(&mut self) -> io::Result<()> {
        let Some(mut s) = self.segment.take() else {
            return Ok(());
        };
        s.parquet.finish().map_err(io::Error::other)?;
        s.account_closed_file()?;
        if s.closed_rows != s.last - s.first + 1 {
            return Err(io::Error::other("incorrect finalized segment count"));
        }
        let manifest = serde_json::json!({
            "version":self.identity.version(),"epoch":self.spool.epoch,"ordinal":self.ordinal,
            "identity":self.identity,"feed":"BinanceTrade","symbol":"BTCUSDT",
            "granularity":"individual","schema":"trade/1","normalization":"spot-json/1",
            "integrity":"TradeGate/1","coverage":"unknown","durable":false,
            "first":s.first,"last":s.last,"rows":s.closed_rows,
            "first_id":s.first_id,"last_id":s.last_id,"files":s.files
        });
        File::create_new(s.staging.join("pin.lock"))?;
        serde_json::to_writer(
            File::create_new(s.staging.join("manifest.json"))?,
            &manifest,
        )?;
        self.spool.publish(self.ordinal)?;
        self.committed = s.last;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use marketforge_engine::canonical::{EventEnvelope, Exchange, TradeSide};
    use std::fs;

    fn writer(root: &Path) -> Writer {
        Writer::new(
            root,
            Identity {
                stream_id: "fixture".into(),
                instrument_id: 1,
                revision: 1,
                generation: 1,
                #[cfg(feature = "loopback")]
                evidence: None,
            },
            Limits {
                events: 8,
                bytes: 8192,
                segment_bytes: 1024,
                age_ns: 10,
                row_group_bytes: 4096,
                file_bytes: 8192,
            },
            Start::Fresh,
        )
        .unwrap()
    }

    fn trade(id: u64) -> Trade {
        Trade {
            envelope: EventEnvelope {
                event_timestamp_ns: 100,
                system_timestamp_ns: Some(200),
                exchange: Exchange::Binance,
                instrument_id: 1,
                symbol: "BTCUSDT".into(),
                stream_id: "fixture".into(),
            },
            trade_id: Some(id.to_string()),
            sequence: None,
            side: TradeSide::Buy,
            price: 5.into(),
            quantity_base: Some(1.into()),
            quantity_quote: None,
            quantity_contracts: None,
            is_rpi: None,
            trade_iv: None,
            mark_iv: None,
            index_price: None,
            mark_price: None,
        }
    }

    #[test]
    fn finalization_failures_preserve_only_the_sealed_prefix() {
        for obstacle in ["part-000000.parquet", "manifest.json", "pin.lock"] {
            let spool = tempfile::tempdir().unwrap();
            let root = spool.path();
            let mut w = writer(root);
            w.append(trade(1), 1, 512, 0).unwrap();
            w.seal().unwrap();
            w.append(trade(2), 2, 512, 1).unwrap();
            fs::create_dir(root.join("staging/1/2").join(obstacle)).unwrap();
            assert!(w.seal().is_err());
            assert_eq!(w.committed(), 1);
            assert!(root.join("committed/1/1/manifest.json").is_file());
            assert_eq!(fs::read_dir(root.join("committed/1")).unwrap().count(), 1);
            assert!(root.join("staging/1/2").is_dir());
        }
    }

    #[test]
    fn rotate_at_complete_batch_and_exact_idle_deadline() {
        let spool = tempfile::tempdir().unwrap();
        let mut w = writer(spool.path());
        w.tick(20).unwrap();
        w.seal().unwrap();
        assert_eq!(w.ordinal, 0);
        w.append(trade(1), 1, 600, 20).unwrap();
        assert_eq!(w.committed(), 0);
        w.append(trade(2), 2, 600, 21).unwrap();
        assert_eq!(w.committed(), 2);
        w.append(trade(3), 3, 600, 22).unwrap();
        w.tick(31).unwrap();
        assert_eq!(w.committed(), 2);
        w.tick(32).unwrap();
        assert_eq!(w.committed(), 3);
        assert!(w.tick(31).is_err());
        w.seal().unwrap();
        assert_eq!(w.ordinal, 2);
    }

    #[test]
    fn account_multiple_groups_and_finish_the_partial_tail() {
        use arrow_array::{Array, Decimal256Array, StringArray};
        use marketforge_engine::historical::merge::CanonicalParquetReader;
        use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
        let temp = tempfile::tempdir().unwrap();
        let mut writer = writer(temp.path());
        writer.limits.segment_bytes = 8192;
        writer.limits.row_group_bytes = 512;
        writer.limits.file_bytes = 1 << 20;
        for id in 1..=5 {
            writer.append(trade(id), id, 512, 0).unwrap();
        }
        assert_eq!(writer.committed(), 0);
        writer.seal().unwrap();
        assert_eq!(writer.committed(), 5);
        let dir = temp.path().join("committed/1/1");
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(
            manifest["files"],
            serde_json::json!([{"path":"part-000000.parquet","rows":5}])
        );
        let file = File::open(dir.join("part-000000.parquet")).unwrap();
        let reader = ParquetRecordBatchReaderBuilder::try_new(file).unwrap();
        let groups: Vec<_> = reader
            .metadata()
            .row_groups()
            .iter()
            .map(|g| g.num_rows())
            .collect();
        assert_eq!(groups, [2, 2, 1]);
        assert_eq!(
            reader
                .build()
                .unwrap()
                .map(|b| b.unwrap().num_rows())
                .sum::<usize>(),
            5
        );

        // Start inside the first group and cross both boundaries, including
        // the one-row tail. Verify Lab's offsets and exact scale-28 values.
        let path = dir.join("part-000000.parquet");
        let lab = CanonicalParquetReader::new(3).unwrap();
        let mut ids = Vec::new();
        for batch in lab.read_range(&path, 1, 4).unwrap() {
            let id = batch
                .column_by_name("trade_id")
                .unwrap()
                .as_any()
                .downcast_ref::<StringArray>()
                .unwrap();
            let decimal = |name| {
                batch
                    .column_by_name(name)
                    .unwrap()
                    .as_any()
                    .downcast_ref::<Decimal256Array>()
                    .unwrap()
            };
            let price = decimal("price");
            let base = decimal("quantity_base");
            assert_eq!((price.scale(), base.scale()), (28, 28));
            for i in 0..batch.num_rows() {
                assert!(id.is_valid(i) && price.is_valid(i) && base.is_valid(i));
                ids.push(id.value(i).to_owned());
                assert_eq!(price.value(i).to_string(), "50000000000000000000000000000");
                assert_eq!(base.value(i).to_string(), "10000000000000000000000000000");
            }
        }
        assert_eq!(ids, ["2", "3", "4", "5"]);
    }
}
