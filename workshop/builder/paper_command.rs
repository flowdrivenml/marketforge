//! Diagnostic transport for the statically selected local spot robot.
//! A feed supplies fresh synthetic liquidity only. No venue or order socket.
use marketforge_execution::paper::{Event, MAX_EVENTS, Outcome, Paper, Plan, Policy, replay};
use marketforge_execution::workload::Object;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const USAGE: &str = "expected replay on stdin or paper LOOPBACK_PEER";
const SESSION: Duration = Duration::from_secs(10);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    stream: String,
    events: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Message {
    sequence: usize,
    event: Object<Event>,
}

fn read<T: DeserializeOwned>(source: &mut impl BufRead) -> Result<T, String> {
    let mut line = Vec::new();
    let bytes = source
        .take(257)
        .read_until(b'\n', &mut line)
        .map_err(|e| e.to_string())?;
    if bytes > 256 || !line.ends_with(b"\n") {
        return Err("missing or oversized record".into());
    }
    let Object(value) = serde_json::from_slice(&line).map_err(|e| e.to_string())?;
    Ok(value)
}

fn count(input: &mut impl BufRead) -> Result<usize, String> {
    let header: Header = read(input)?;
    if header.stream != "synthetic-fresh-spot-asks-v1:BASEQUOTE"
        || !(1..=MAX_EVENTS).contains(&header.events)
    {
        return Err("invalid paper stream or length".into());
    }
    Ok(header.events)
}

fn event(input: &mut impl BufRead, sequence: usize) -> Result<Event, String> {
    let packet: Message = read(input)?;
    if packet.sequence != sequence {
        return Err(format!("expected sequence {sequence}"));
    }
    Ok(packet.event.0)
}

fn end(input: &mut impl BufRead) -> Result<(), String> {
    if !input.fill_buf().map_err(|e| e.to_string())?.is_empty() {
        return Err("extra data after final record".into());
    }
    Ok(())
}

struct Peer {
    socket: TcpStream,
    started: Instant,
}

impl Read for Peer {
    fn read(&mut self, data: &mut [u8]) -> io::Result<usize> {
        let remaining = SESSION.saturating_sub(self.started.elapsed());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.socket.set_read_timeout(Some(remaining))?;
        self.socket.read(data)
    }
}

fn current(plan: Plan, policy: impl Policy, address: &str) -> Result<Outcome, String> {
    let address = address
        .parse::<SocketAddr>()
        .ok()
        .filter(|a| a.ip().is_loopback() && a.port() != 0)
        .ok_or(USAGE)?;
    let mut owner = Paper::new(plan, policy).map_err(|e| format!("{e:?}"))?;
    let started = Instant::now();
    let socket = TcpStream::connect_timeout(&address, SESSION).map_err(|e| e.to_string())?;
    let mut input = BufReader::new(Peer { socket, started });
    for sequence in 1..=count(&mut input)? {
        owner = owner
            .admit(event(&mut input, sequence)?)
            .map_err(|e| format!("{e:?}"))?;
        // Report local progress even when the publisher withholds the next
        // offer. No part of the strategy or account is sent to the peer.
        let state = owner.outcome();
        let mut output = io::stdout().lock();
        writeln!(
            output,
            "{{\"admitted\":{sequence},\"filled\":{},\"reserved\":{}}}",
            state.filled, state.reserved
        )
        .and_then(|_| output.flush())
        .map_err(|e| e.to_string())?;
    }
    end(&mut input)?;
    owner.finish().map_err(|e| format!("{e:?}"))
}

fn execute(plan: Plan, policy: impl Policy) -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let outcome = match (args.next(), args.next(), args.next()) {
        (Some(mode), None, None) if mode == "replay" => {
            let mut input = io::stdin().lock();
            let events = (1..=count(&mut input)?)
                .map(|sequence| event(&mut input, sequence))
                .collect::<Result<Vec<_>, _>>()?;
            end(&mut input)?;
            replay(plan, policy, &events).map_err(|e| format!("{e:?}"))?
        }
        (Some(mode), Some(peer), None) if mode == "paper" => {
            current(plan, policy, peer.to_str().ok_or(USAGE)?)?
        }
        _ => return Err(USAGE.into()),
    };
    let mut output = io::stdout().lock();
    serde_json::to_writer(&mut output, &outcome).map_err(|e| e.to_string())?;
    writeln!(output)
        .and_then(|_| output.flush())
        .map_err(|e| e.to_string())
}

pub fn run(plan: Plan, policy: impl Policy) -> ExitCode {
    if let Err(message) = execute(plan, policy) {
        eprintln!("{message}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
