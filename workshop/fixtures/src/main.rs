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
}

impl Run<'_> {
    async fn attempt(&self, r: &Route, number: usize) -> Result<Manifest> {
        let id = format!("{number:04}");
        let limit = Duration::from_secs(if r.priority <= 2 { 8 } else { 4 });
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

async fn acquire(root: &Path, trades: bool) -> Result<()> {
    let catalog = Catalog::load().map_err(catalog_error)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let routes = routes::routes_at(&catalog, now.as_secs()).map_err(catalog_error)?;
    if !git(&["status", "--porcelain"])?.is_empty() {
        return Err("capture requires a clean checkout".into());
    }
    let checkout = fs::canonicalize(git(&["rev-parse", "--show-toplevel"])?)?;
    let parent = fs::canonicalize(root.parent().ok_or("missing output parent")?)?;
    if parent.starts_with(&checkout) || env::current_dir()? != checkout {
        return Err("run at repository root with a new directory outside the checkout".into());
    }
    let source = json!({"format":1,"start_ns":u64::try_from(now.as_nanos())?,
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
    };
    use Exchange::*;
    let (a, b, c, d, e) = tokio::join!(
        run.venue(Bitget),
        run.venue(GateIo),
        run.venue(Binance),
        run.venue(Bybit),
        run.venue(Okx)
    );
    let rows: Vec<_> = [a?, b?, c?, d?, e?].into_iter().flatten().collect();
    let matrix = root.join("matrix.json");
    fs::write(&matrix, serde_json::to_vec_pretty(&rows)?)?;
    println!("{}  matrix.json", digest(&matrix)?);
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, dir] if mode == "trades" || mode == "all" => {
            acquire(Path::new(dir), mode == "trades").await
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
            "usage: marketforge-fixtures list | trades NEW_DIR | all NEW_DIR | replay DIR".into(),
        ),
    }
}

fn catalog_error(error: marketforge_exchanges::Error) -> String {
    format!("invalid acquisition inventory: {error:?}")
}
