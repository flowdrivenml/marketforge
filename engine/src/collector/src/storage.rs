//! Single-owner fixture storage. Rename gives visibility, not crash durability.
//! The caller supplies an isolated fresh spool, never a recovered inventory.
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use marketforge_engine::{
    canonical::Trade, shared::persistence::config::ParquetResourceConfig,
    storage::parquet::ParquetTradeWriter,
};
use serde::Serialize;

use crate::{Identity, Limits};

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
    root: PathBuf,
    identity: Identity,
    limits: Limits,
    segment: Option<Segment>,
    ordinal: u64,
    committed: u64,
    clock_ns: u64,
}

impl Writer {
    pub(crate) fn new(root: &Path, identity: Identity, limits: Limits) -> io::Result<Self> {
        if limits.segment_bytes == 0
            || limits.age_ns == 0
            || limits.row_group_bytes == 0
            || limits.row_group_bytes > limits.file_bytes
        {
            return Err(io::Error::other("invalid segment or Parquet targets"));
        }
        fs::create_dir_all(root)?;
        // Fixed epoch for an isolated fixture. Refuse to reuse a spool.
        for dir in ["staging", "committed"] {
            fs::create_dir(root.join(dir))?;
            fs::create_dir(root.join(dir).join("1"))?;
        }
        Ok(Self {
            root: root.to_owned(),
            identity,
            limits,
            segment: None,
            ordinal: 0,
            committed: 0,
            clock_ns: 0,
        })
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
            let staging = self.root.join("staging/1").join(self.ordinal.to_string());
            fs::create_dir(&staging)?;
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
            "version":1,"epoch":1,"ordinal":self.ordinal,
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
        let destination = self.root.join("committed/1").join(self.ordinal.to_string());
        if destination.try_exists()? {
            return Err(io::Error::other("occupied committed segment"));
        }
        fs::rename(s.staging, destination)?;
        self.committed = s.last;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use marketforge_engine::canonical::{EventEnvelope, Exchange, TradeSide};

    fn writer(root: &Path) -> Writer {
        Writer::new(
            root,
            Identity {
                stream_id: "fixture".into(),
                instrument_id: 1,
                revision: 1,
                generation: 1,
            },
            Limits {
                events: 8,
                bytes: 8192,
                segment_bytes: 1024,
                age_ns: 10,
                row_group_bytes: 4096,
                file_bytes: 8192,
            },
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
}
