//! Explicit public acquisition. The default command never contacts a venue.
mod inspect;
mod routes;

use marketforge_exchanges::{Catalog, Exchange, REVISION};
use marketforge_fixtures::{Capture, Manifest, get, replay, websocket};
use marketforge_subscription::Config;
use routes::{Route, Target};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs, io,
    path::Path,
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::time::{Instant, sleep_until};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ATTEMPTS: usize = 130;
const SECONDS: u64 = 840;
const PAYLOAD: usize = 4 << 20;
const MESSAGES: usize = 12;

fn digest(path: &Path) -> io::Result<String> {
    Ok(Sha256::digest(fs::read(path)?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn git(args: &[&str]) -> Result<String> {
    let output = Command::new("git").args(args).output()?;
    if !output.status.success() {
        return Err("cannot identify source checkout".into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn describe(r: &Route) -> Value {
    let request = match &r.target {
        Target::Ws {
            endpoint,
            selection: s,
            template,
            schema_sha256,
        } => json!({
            "ws":endpoint,"product":s.product,"depth":s.depth,"interval_ms":s.interval_ms,
            "encoding":format!("{:?}",s.encoding),"template":template,"schema_sha256":schema_sha256
        }),
        Target::Get { url } => json!({"get":url}),
        Target::Excluded { reason, binary } => json!({"excluded":reason,"binary":binary}),
    };
    json!({"exchange":format!("{:?}",r.exchange),"market":format!("{:?}",r.market),
        "variant":r.variant,"symbol":r.symbol,"name":r.name,"request":request})
}

struct Run<'a> {
    catalog: &'a Catalog,
    routes: &'a [Route],
    root: &'a Path,
    source: Value,
    deadline: Instant,
    trades: bool,
    selected: &'a [String],
}

impl Run<'_> {
    async fn attempt(&self, r: &Route, number: usize) -> Result<Manifest> {
        let id = format!("{number:04}");
        let limit = Duration::from_secs(if self.selected.len() == 1 && r.priority <= 1 {
            // A single quiet market can have minutes between trade bursts.
            300
        } else if !self.selected.is_empty() && r.priority <= 1 {
            60
        } else if !self.selected.is_empty()
            && matches!(
                r.name,
                "forceOrder"
                    | "allLiquidation"
                    | "liquidation"
                    | "liquidation-orders"
                    | "public_liquidates"
            )
        {
            120
        } else if !self.selected.is_empty() && r.name == "contract_stats" {
            70
        } else if !self.selected.is_empty() && matches!(r.name, "tickers" | "miniTicker") {
            12
        } else if r.priority <= 2 {
            8
        } else {
            4
        });
        let duration = limit.min(self.deadline.saturating_duration_since(Instant::now()));
        let capture = Capture {
            directory: self.root.join(&id),
            provenance: json!({"run":self.source,"connection":id,"generation":0,
                "route":describe(r),"environment":"public","duration_ms":duration.as_millis(),
                "max_messages":MESSAGES,"max_payload":PAYLOAD,"retry_limit":0}),
            duration,
            max_messages: MESSAGES,
            max_bytes: PAYLOAD,
        };
        Ok(match &r.target {
            Target::Ws { selection, .. } => {
                websocket(
                    capture,
                    self.catalog,
                    r.exchange,
                    r.market,
                    [*selection],
                    Config::default(),
                )
                .await?
            }
            Target::Get { url } => get(capture, url).await?,
            Target::Excluded { .. } => return Err("excluded target".into()),
        })
    }

    // One owner per venue. Use the shared venue spacing even after failures.
    async fn venue(&self, exchange: Exchange) -> Result<Vec<Value>> {
        let mut next = Instant::now();
        let mut attempts = 0;
        let mut stop = None;
        let mut rows = Vec::new();
        for (number, r) in self
            .routes
            .iter()
            .enumerate()
            .filter(|(_, r)| r.exchange == exchange)
        {
            let mut row = describe(r);
            let skip = if let Target::Excluded { reason, .. } = r.target {
                Some(reason)
            } else if !self.selected.is_empty() && !self.selected.contains(&r.variant) {
                Some("outside selected variants")
            } else if self.trades && r.priority > 2 {
                Some("outside trade selection")
            } else if attempts >= ATTEMPTS {
                Some("attempt budget")
            } else if next.max(Instant::now()) + Duration::from_secs(1) >= self.deadline {
                Some("time budget")
            } else {
                stop
            };
            if let Some(reason) = skip {
                row["unattempted"] = json!(reason);
            } else {
                sleep_until(next).await;
                attempts += 1;
                let manifest = self.attempt(r, number).await?;
                next = Instant::now() + r.spacing;
                let id = format!("{number:04}");
                let directory = self.root.join(&id);
                let (_, bytes) = replay(&directory)?;
                let observation = inspect::observations(self.catalog, r, &manifest, &bytes)?;
                if observation["restricted"] == true {
                    stop = Some("access or rate refusal")
                }
                row["connection"] = json!(id);
                row["fixture_sha256"] = json!(digest(&directory.join("manifest.json"))?);
                row["observation"] = observation;
                eprintln!(
                    "{id} {} {} {:?}",
                    r.variant, manifest.outcome, manifest.states
                );
            }
            rows.push(row);
        }
        Ok(rows)
    }
}

async fn acquire(root: &Path, trades: bool, selected: &[String]) -> Result<()> {
    let catalog = Catalog::load().map_err(catalog_error)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let routes =
        routes::inventory(&catalog, now.as_secs(), routes::FORMAT).map_err(catalog_error)?;
    if selected.len() > 32
        || selected.iter().any(|key| {
            !routes
                .iter()
                .any(|r| r.variant == *key && !matches!(r.target, Target::Excluded { .. }))
        })
    {
        return Err("select one to 32 public variant IDs from list".into());
    }
    if !git(&["status", "--porcelain"])?.is_empty() {
        return Err("capture requires a clean checkout".into());
    }
    let checkout = fs::canonicalize(git(&["rev-parse", "--show-toplevel"])?)?;
    let parent = fs::canonicalize(root.parent().ok_or("missing output parent")?)?;
    if parent.starts_with(&checkout) || env::current_dir()? != checkout {
        return Err("run at repository root with a new directory outside the checkout".into());
    }
    let source = json!({"format":routes::FORMAT,"selected":selected,"start_ns":u64::try_from(now.as_nanos())?,
        "catalog":REVISION,"revision":git(&["rev-parse","HEAD"])?,
        "executable_sha256":digest(&env::current_exe()?)?,"trades_only":trades,
        "max_seconds":SECONDS,"attempts_per_venue":ATTEMPTS});
    fs::create_dir(root)?;
    fs::write(root.join("run.json"), serde_json::to_vec_pretty(&source)?)?;
    let run = Run {
        catalog: &catalog,
        routes: &routes,
        root,
        source,
        deadline: Instant::now() + Duration::from_secs(SECONDS),
        trades,
        selected,
    };
    collect(&run).await
}

async fn collect(run: &Run<'_>) -> Result<()> {
    use Exchange::*;
    let (a, b, c, d, e) = tokio::try_join!(
        run.venue(Bitget),
        run.venue(GateIo),
        run.venue(Binance),
        run.venue(Bybit),
        run.venue(Okx)
    )?;
    let rows: Vec<_> = [a, b, c, d, e].into_iter().flatten().collect();
    let matrix = run.root.join("matrix.json");
    let pending = run.root.join("matrix.pending");
    fs::write(&pending, serde_json::to_vec_pretty(&rows)?)?;
    fs::rename(pending, &matrix)?;
    println!("{}  matrix.json", digest(&matrix)?);
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, dir] if mode == "trades" || mode == "all" => {
            acquire(Path::new(dir), mode == "trades", &[]).await
        }
        [mode, dir, keys @ ..] if mode == "select" && !keys.is_empty() => {
            acquire(Path::new(dir), false, keys).await
        }
        [mode, dir] if mode == "replay" => inspect::verify(Path::new(dir)),
        [mode] if mode == "list" => {
            for route in
                routes::routes(&Catalog::load().map_err(catalog_error)?).map_err(catalog_error)?
            {
                println!("{}", describe(&route))
            }
            Ok(())
        }
        _ => Err(
            "usage: marketforge-fixtures list | trades NEW_DIR | all NEW_DIR | select NEW_DIR VARIANT... | replay DIR".into(),
        ),
    }
}

fn catalog_error(error: marketforge_exchanges::Error) -> String {
    format!("invalid acquisition inventory: {error:?}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use marketforge_conformance::{
        http::head,
        websocket::{accept, peer},
    };
    use tokio::{io::AsyncWriteExt, time::timeout};

    #[tokio::test]
    async fn storage_failure_cancels_other_venues_without_publishing() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let catalog = Catalog::load().unwrap();
        let (blocked, _) = peer().await;
        let (failing, _) = peer().await;
        let mut routes = routes::routes_at(&catalog, 120, routes::FORMAT).unwrap();
        routes.truncate(2);
        routes[0].exchange = Exchange::Bitget;
        routes[0].target = Target::Get {
            url: format!("http://{}/first", blocked.local_addr().unwrap()),
        };
        routes[1].exchange = Exchange::GateIo;
        routes[1].target = Target::Get {
            url: format!("http://{}/second", failing.local_addr().unwrap()),
        };
        let run = Run {
            catalog: &catalog,
            routes: &routes,
            root,
            source: json!({}),
            deadline: Instant::now() + Duration::from_secs(30),
            trades: false,
            selected: &[],
        };
        let serve = async {
            let mut stalled = accept(&blocked).await;
            head(&mut stalled).await;
            let mut other = accept(&failing).await;
            head(&mut other).await;
            // Collide with the next exclusive payload create after both GETs reached the peers.
            fs::write(root.join("0001/1.bin"), b"occupied").unwrap();
            other
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}")
                .await
                .unwrap();
            stalled
        };
        let (result, _stalled) = timeout(Duration::from_secs(3), async {
            tokio::join!(collect(&run), serve)
        })
        .await
        .unwrap();
        assert!(result.is_err());
        assert!(!root.join("matrix.json").exists());
        for id in ["0000", "0001"] {
            let path = root.join(id);
            assert!(path.join("pending.json").exists());
            assert!(replay(&path).is_err());
        }
    }
}
