use marketforge_execution::paper::{Direct, Event, Outcome, Paper, Plan, Policy, Reprice, replay};
use serde::{Deserialize, Serialize};
use std::io::{self, Read};
use std::process::ExitCode;

#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Replay,
    Paper,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Strategy {
    Direct,
    Reprice,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: u8,
    mode: Mode,
    policy: Strategy,
    goal: u32,
    max_position: u32,
    max_price: u32,
    latency_ms: u64,
    fee_bps: u16,
    events: Vec<Event>,
}

#[derive(Serialize)]
struct Response {
    version: u8,
    mode: Mode,
    #[serde(flatten)]
    outcome: Outcome,
}

fn execute(
    request: &Request,
    policy: impl Policy,
) -> Result<Outcome, marketforge_execution::paper::Error> {
    let plan = Plan {
        goal: request.goal,
        max_position: request.max_position,
        max_price: request.max_price,
        latency_ms: request.latency_ms,
        fee_bps: request.fee_bps,
    };
    match request.mode {
        Mode::Replay => replay(plan, policy, &request.events),
        Mode::Paper => {
            let mut session = Paper::new(plan, policy)?;
            for event in &request.events {
                session = session.admit(*event)?;
            }
            session.finish()
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    if let Some(first) = args.next() {
        if first == "--help" && args.next().is_none() {
            println!(
                "marketforge-paper < request.json   Local spot replay or paper simulation (JSON v1)"
            );
            return Ok(());
        }
        return Err("expected JSON on stdin".into());
    }
    const MAX: u64 = 1024 * 1024;
    let mut data = Vec::new();
    io::stdin()
        .take(MAX + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > MAX {
        return Err("request exceeds 1 MiB".into());
    }
    let request: Request = serde_json::from_slice(&data).map_err(|e| {
        format!(
            "invalid request at line {}, column {}",
            e.line(),
            e.column()
        )
    })?;
    if request.version != 1 {
        return Err("unsupported request version".into());
    }
    let outcome = match request.policy {
        Strategy::Direct => execute(&request, Direct),
        Strategy::Reprice => execute(&request, Reprice),
    }
    .map_err(|e| format!("simulation failed: {e:?}"))?;
    serde_json::to_writer(
        io::stdout().lock(),
        &Response {
            version: 1,
            mode: request.mode,
            outcome,
        },
    )
    .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    if let Err(message) = run() {
        eprintln!("{message}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
