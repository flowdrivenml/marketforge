"""Static Live bindings. No user-supplied Rust fragments."""

from workshop.builder.depth import Depth
from workshop.builder.plan import Plan, Trades

_FEEDS = {
    "binance-trade": ("Binance", "BinanceTrade"),
    "binance-aggregate": ("Binance", "BinanceAggregate"),
    "bybit": ("Bybit", "BybitTrade"),
    "bitget": ("Bitget", "BitgetTrade"),
    "bitget-usdc": ("Bitget", "BitgetUsdcTrade"),
    "gate": ("GateIo", "GateTrades"),
    "okx": ("Okx", "OkxTrades"),
    "okx-all": ("Okx", "OkxAll"),
}


def validate(plan: Plan) -> None:
    """A new provider or declaration revision needs an explicit generation mapping."""
    socket = ("marketforge-websocket", "websocket")
    spec = plan.specification
    if isinstance(spec, Depth):
        roles = {
            "socket": socket,
            "0.feed": ("marketforge-exchanges", "feed"),
            "session": ("marketforge-live.depth", "observe" if spec.storage == "none" else "run"),
        }
        if spec.snapshot:
            roles["snapshot"] = ("marketforge-http", "http")
    else:
        roles = _trade_roles(spec, socket)
    _check_roles(plan, roles)


def _trade_roles(spec: Trades, socket: tuple[str, str]) -> dict[str, tuple[str, str]]:
    session = {
        "socket": socket,
        "requests": ("marketforge-subscription", "Plan::new"),
        "ack": ("marketforge-subscription", "Plan::new"),
        "heartbeat": ("marketforge-heartbeat", "Profile::heartbeat"),
        "projection": ("marketforge-trades", "normalize::Settings::new"),
    }
    if spec.encoding == "sbe":
        session["classifier"] = ("marketforge-subscription", "Plan::classify")
    roles = {
        spec.connection_role(owner, role): binding
        for owner in range(len(spec.groups))
        for role, binding in session.items()
    }
    for i, sub in enumerate(spec.subscriptions):
        roles[f"{i}.feed"] = ("marketforge-exchanges", "feed")
        for field, scale in (("price", sub.price_scale), ("quantity", sub.quantity_scale)):
            decoder = "decimal" if scale is None else "fixed"
            roles[f"{i}.{field}"] = (f"marketforge-numerical.{decoder}", decoder)
    return roles


def _check_roles(plan: Plan, roles: dict[str, tuple[str, str]]) -> None:
    if roles.keys() != plan.nodes.keys():
        raise ValueError("Unsupported static composition")
    for role, binding in roles.items():
        declaration = plan.nodes[role].candidate.binding.declaration
        if (
            (declaration.implementation, declaration.constructor) != binding
            or declaration.version != "1"
            or declaration.revision != "1"
        ):
            raise ValueError(f"Unsupported implementation for {role}")


def rust_literal(value: str) -> str:
    # Rust Unicode escapes also cover delimiters, newlines and non-BMP scalars.
    return '"' + "".join(f"\\u{{{ord(c):x}}}" for c in value) + '"'


def _decoder(scale: int | None, signed: bool) -> str:
    domain = "Domain::Signed" if signed else "Domain::NonNegative"
    if scale is None:
        return f"marketforge_numerical::DecimalDecoder::new({domain})"
    return f"marketforge_numerical::FixedPointDecoder::new({scale}, {domain})?"


def _configuration(encoding: str, dedicated: bool) -> str:
    if dedicated:
        return f"""    let addr: std::net::SocketAddr = peer.parse()?;
    if !addr.ip().is_loopback() || addr.port() == 0 || peer.contains('%') {{
        return Err("expected a loopback peer with nonzero port".into());
    }}
    let ack_timeout = Duration::from_millis(ack.parse()?);
    let frame_limit = if limit == "none" {{ None }} else {{ Some(limit.parse()?) }};
    if ack_timeout.is_zero() || frame_limit == Some(0) {{
        return Err("expected positive acknowledgment timeout and frame limit".into());
    }}
    let config = || Config {{
        peer: Some(addr),
        encoding: {encoding},
        frame_limit,
        ack_timeout,
        ..Default::default()
    }};"""
    return f"""    let config = Config {{
        peer: if peer == "catalog" {{ None }} else {{ Some(peer.parse()?) }},
        encoding: {encoding},
        frame_limit: if limit == "none" {{ None }} else {{ Some(limit.parse()?) }},
        ack_timeout: Duration::from_millis(ack.parse()?),
        ..Default::default()
    }};"""


def _session(venue: str, groups: tuple[tuple[int, ...], ...]) -> str:
    if len(groups) == 1:
        return f"""run::<{venue}, _, _, {len(groups[0])}>(
                config, settings, |generation, index, batch| {{
                    output.frames.try_send(format!("{{generation}} {{index}} {{batch:?}}")).is_ok()
                }},
            )"""
    # Only the owning socket knows which logical binding its local index zero denotes.
    calls: list[str] = []
    for (index,) in groups:
        calls.append(f"""                    async {{
                        run::<{venue}, _, _, 1>(
                            config(), [settings[{index}]], |generation, _, batch| {{
                                output.frames.try_send(format!("{{generation}} {index} {{batch:?}}")).is_ok()
                            }},
                        ).await.map_err(|error| format!("subscription {index}: {{error:?}}"))
                    }},""")
    return f"""async {{
                tokio::try_join!(
{chr(10).join(calls)}
                )
            }}"""


def _summary(dedicated: bool) -> str:
    if dedicated:
        return r"""|(first, second)| format!(
            "subscription=0 frames={} rows={} early={} ns={}\nsubscription=1 frames={} rows={} early={} ns={}",
            first.frames, first.rows, first.early_rows, first.processing.as_nanos(),
            second.frames, second.rows, second.early_rows, second.processing.as_nanos())"""
    return """|report| format!(
            "frames={} rows={} early={} ns={}",
            report.frames, report.rows, report.early_rows, report.processing.as_nanos())"""


def emit(spec: Trades) -> str:
    """Called only after fresh C05 discovery, which checks all types and ranges."""
    venue, feed = _FEEDS[spec.feed]
    groups = spec.groups
    dedicated = len(groups) == 2
    encoding = "Encoding::Json"
    if spec.encoding == "sbe":
        version = {"bitget": 5, "bitget-usdc": 5, "gate": 1}[spec.feed]
        encoding = f"Encoding::Sbe {{ schema_id: 1, version: {version} }}"
    settings: list[str] = []
    for i, sub in enumerate(spec.subscriptions):
        settings.append(f"""        // {i}.feed, {i}.price, {i}.quantity
        {{
            let symbol = {rust_literal(sub.symbol)};
            Settings::new(
                Route {{ symbol, market, feed: Feed::{feed} }},
                Instrument {{ symbol, market, exchange: Exchange::{venue}, revision: {sub.revision},
                    native: Denomination::{sub.native.title()}, contract: None }},
                {_decoder(sub.price_scale, False)},
                Native({_decoder(sub.quantity_scale, sub.signed_size)}),
            )?
        }},""")
    return f"""// Generated C04 diagnostic composition. Rust infers P and Q from Settings.
mod diagnostics;
mod live_trades;
use live_trades::{{Config, run}};
use marketforge_exchanges::{{Encoding, Exchange, Market}};
use marketforge_numerical::Domain;
use marketforge_subscription::{venue};
use marketforge_trades::{{
    Feed, Route,
    normalize::{{Denomination, Instrument, Native, Settings}},
}};
use std::{{io, time::Duration}};

fn main() -> Result<(), Box<dyn std::error::Error>> {{
    let args: Vec<_> = std::env::args_os().skip(1)
        .map(|s| s.into_string().map_err(|_| "non-UTF8 argument"))
        .collect::<Result<_, _>>()?;
    let [peer, ack, limit] = args.as_slice() else {{
        return Err("expected PEER ACK_MS FRAME_LIMIT".into());
    }};
{_configuration(encoding, dedicated)}
    let market = Market::{spec.market.title()};
    let settings = [
{chr(10).join(settings)}
    ];
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async move {{
        let mut output = diagnostics::Diagnostics::start()?;
        let result = tokio::select! {{
            biased;
            done = &mut output.finished => {{
                done??;
                return Err("diagnostic writer stopped".into());
            }}
            r = {_session(venue, groups)} => r,
        }};
        let summary = result.as_ref().ok().map({_summary(dedicated)});
        if let Err(e) = output.drain(summary).await {{
            if e.kind() == io::ErrorKind::TimedOut {{
                result?;
            }}
            return Err(e.into());
        }}
        result?;
        Ok(())
    }})
}}
"""
