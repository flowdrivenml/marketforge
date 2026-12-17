use marketforge_fixtures::{Manifest, replay};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

const RUN: &str = "b04-19d8a39d";
// Batch 04 RESULT.md, Native evidence. Local sidecars alone do not authenticate a run.
const INDEX: &str = "6078157b665e3ca2671b417c865fb76016ec43f551bde3531b1482553af7ed6c";
const HISTORY: &str =
    "https://api.binance.com/api/v3/historicalTrades?symbol=BTCUSDT&fromId=1&limit=20";
const RECENT: &str = "https://api.binance.com/api/v3/trades?symbol=BTCUSDT&limit=20";
const WS: &str = "wss://stream.binance.com:9443/ws";

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn metadata(path: PathBuf) -> Vec<u8> {
    assert!(fs::metadata(&path).unwrap().len() <= 1 << 20);
    fs::read(path).unwrap()
}

fn pinned(path: PathBuf, expected: &str) -> Value {
    let bytes = metadata(path);
    assert_eq!(digest(&bytes), expected);
    serde_json::from_slice(&bytes).unwrap()
}

pub struct Archive {
    run: PathBuf,
    index: Value,
    matrix: Value,
    audit: Value,
}

pub struct Capture {
    pub manifest: Manifest,
    pub payloads: Vec<Vec<u8>>,
}

impl Archive {
    pub fn open() -> Self {
        let root = PathBuf::from(
            std::env::var_os("MARKETFORGE_B04_FIXTURES")
                .expect("set MARKETFORGE_B04_FIXTURES to the B04 archive root"),
        );
        let run = root.join(RUN);
        let index = pinned(root.join("b04-trades.json"), INDEX);
        assert_eq!(index["format"], 1);
        let matrix = pinned(
            run.join("matrix.json"),
            index["matrix_sha256"][RUN].as_str().unwrap(),
        );
        let audit =
            serde_json::from_slice(&metadata(root.join(format!("{RUN}.audit.json")))).unwrap();
        Self {
            run,
            index,
            matrix,
            audit,
        }
    }

    pub fn captures(&self) -> [Capture; 3] {
        [("0005", WS), ("0025", HISTORY), ("0023", RECENT)].map(|(connection, endpoint)| {
            self.verify(&self.run.join(connection), connection, endpoint)
                .unwrap()
        })
    }

    fn verify(
        &self,
        dir: &Path,
        connection: &str,
        endpoint: &str,
    ) -> Result<Capture, &'static str> {
        let mut attempt = self.index["attempts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["run"] == RUN && a["connection"] == connection)
            .unwrap()
            .clone();
        attempt.as_object_mut().unwrap().remove("run");
        let mut audited = self
            .audit
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["connection"] == connection);
        assert_eq!(audited.next(), Some(&attempt));
        assert_eq!(audited.next(), None);
        let matrix = self
            .matrix
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["connection"] == connection)
            .unwrap();
        let bytes = metadata(dir.join("manifest.json"));
        if attempt["fixture_sha256"] != digest(&bytes) {
            return Err("manifest pin");
        }
        let (manifest, payloads) = replay(dir).map_err(|_| "record integrity")?;
        assert_eq!(
            manifest,
            serde_json::from_slice::<Manifest>(&bytes).unwrap()
        );
        let p = &manifest.provenance;
        assert_eq!(p["connection"], connection);
        assert_eq!(p["environment"], "public");
        assert_eq!(p["generation"], 0);
        assert_eq!(
            p["run"]["revision"],
            "19d8a39d7dc96a82736fea63d44e957981ae247d"
        );
        assert_eq!(manifest.catalog, "2026-12-14.2");
        assert_eq!(matrix["fixture_sha256"], attempt["fixture_sha256"]);
        let route = &p["route"];
        for key in ["variant", "exchange", "market", "name", "symbol", "request"] {
            assert_eq!(matrix[key], attempt[key]);
            assert_eq!(route[key], attempt[key]);
        }
        assert_eq!(route["exchange"], "Binance");
        assert_eq!(route["market"], "Spot");
        assert_eq!(route["symbol"], "BTCUSDT");
        if manifest.endpoint != endpoint {
            return Err("request binding");
        }
        assert!(manifest.connected);
        for observation in [&matrix["observation"], &attempt["observation"]] {
            assert_eq!(observation["connected"], manifest.connected);
            assert_eq!(observation["outcome"], manifest.outcome);
            assert_eq!(observation["status"], manifest.status.unwrap());
        }
        let records = &manifest.records;
        assert_eq!(records[0].direction, "out");
        assert!(records[1..].iter().all(|r| r.direction == "in"));
        if endpoint == WS {
            assert_eq!(route["name"], "trade");
            assert_eq!(manifest.status, Some(101));
            assert_eq!(manifest.states, ["Accepted"]);
            assert_eq!(records.len(), 12);
            assert!(records.iter().all(|r| r.kind == "text"));
            assert_eq!(
                payloads[0],
                br#"{"id":1,"method":"SUBSCRIBE","params":["btcusdt@trade"]}"#
            );
            assert_eq!(payloads[1], br#"{"result":null,"id":1}"#);
        } else {
            assert_eq!(route["request"]["get"], endpoint);
            assert_eq!(manifest.status, Some(200));
            assert_eq!(records.len(), 2);
            assert_eq!(records[0].kind, "get");
            assert!(payloads[0].is_empty());
            assert_eq!(records[1].kind, "body");
            assert_eq!(records[1].annotation["status"], 200);
        }
        Ok(Capture { manifest, payloads })
    }
}

#[test]
#[ignore = "requires MARKETFORGE_B04_FIXTURES"]
fn rejects_rebinding_substitution_and_corruption() {
    let archive = Archive::open();
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path();
    for file in ["manifest.json", "manifest.sha256", "0.bin", "1.bin"] {
        fs::copy(archive.run.join("0025").join(file), copy.join(file)).unwrap();
    }
    let verify = |endpoint: &str| archive.verify(copy, "0025", endpoint);
    verify(HISTORY).unwrap();
    for wrong in [
        RECENT,
        &HISTORY.replace("historicalTrades", "aggTrades"),
        &HISTORY.replace("limit=20", "limit=10"),
        &HISTORY.replace("fromId=1", "fromId=2"),
        &HISTORY.replace("BTC", "ETH"),
    ] {
        assert_eq!(verify(wrong).err(), Some("request binding"));
    }
    assert_eq!(
        archive
            .verify(&archive.run.join("0023"), "0023", HISTORY)
            .err(),
        Some("request binding")
    );
    let path = copy.join("1.bin");
    let mut body = fs::read(&path).unwrap();
    body[10] ^= 1;
    fs::write(&path, &body).unwrap();
    assert_eq!(verify(HISTORY).err(), Some("record integrity"));

    // Even a self-consistent replacement with a new local sidecar must fail.
    let path = copy.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    manifest["records"][1]["sha256"] = digest(&body).into();
    let bytes = serde_json::to_vec(&manifest).unwrap();
    fs::write(path, &bytes).unwrap();
    fs::write(copy.join("manifest.sha256"), digest(&bytes)).unwrap();
    replay(copy).unwrap();
    assert_eq!(verify(HISTORY).err(), Some("manifest pin"));
}
