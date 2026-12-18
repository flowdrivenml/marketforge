"""Static D13 diagnostic consumer. No catalog addresses accepted at runtime."""

from workshop.builder.depth import Depth, DepthPair, Units
from workshop.builder.generate import rust_literal


def _field(units: Units) -> tuple[str, str]:
    if units.tick is None:
        return "Fixed", f"Fixed::new({units.scale})?"
    return "Ticks", f"Ticks::new(marketforge_numerical::Decimal::new({units.tick}, {units.scale}))?"


def _book(spec: Depth, context: str) -> tuple[str, str]:
    emit = str(spec.changes).lower()
    if spec.grid:
        low, high, step = spec.grid
        bitmap = str(spec.storage == "dense-bitmap").lower()
        return (
            f"marketforge_books::DenseBook<{context}, i64, i64, (), {bitmap}, {emit}>",
            f'new(context, {low}, {high}, {step}).map_err(|_| "invalid grid")?',
        )
    if spec.storage == "btree":
        return (
            f"marketforge_books::BTreeBook<{context}, i64, i64, (), {emit}>",
            f"bounded(context, {spec.capacity})",
        )
    binary = str(spec.storage == "vec-binary").lower()
    return (
        f"marketforge_books::SortedVecBook<{context}, i64, i64, (), {binary}, {emit}>",
        f'new(context, {spec.capacity}).map_err(|_| "invalid capacity")?',
    )


_INLINE_INVALIDATION = 'retirement = writeln!(out,"invalidated {id:?}"); retirement.is_ok()'


def _consumer(spec: Depth, venue: str, context: str) -> str:
    if spec.storage == "none":
        return f"""
    runtime.block_on(live_depth::observe::<{venue},_,_>(config, context, |event| {{
        match event {{
            Event::Observation{{id,baseline,rows,..}}=>
                writeln!(out,"observation {{id:?}} baseline={{baseline:?}} rows={{rows:?}}").is_ok(),
            Event::Invalidated(id)=>{{ {_INLINE_INVALIDATION} }},
            _=>false,
        }}
    }}))?;"""
    setup, session = _session(spec, venue, context, queued=False)
    return f"{setup}runtime.block_on({session})?;"


def _session(
    spec: Depth, venue: str, context: str, *, queued: bool, reconnect: bool = False
) -> tuple[str, str]:
    store, constructor = _book(spec, context)
    write = "report" if queued else "writeln"
    invalidate = 'report!(out,"invalidated {id:?}").is_ok()' if queued else _INLINE_INVALIDATION
    rest = ", Some(&mut owner), &mut allowance" if spec.snapshot else ""
    setup = ""
    query = "let analytics=();"
    revoke = ""
    if spec.analytics != "none":
        setup = f"""
    use marketforge_book_analytics::{{Binding,Version}};
    let terms=Binding::new(context, config.id.subscription, {spec.quote_scale}).map_err(|_|"invalid terms")?;
    let mut ordinal=0u64;"""
        reset = ""
        if reconnect:
            setup += "\n    let mut generation=config.id.generation;"
            reset = "if generation != id.generation { generation=id.generation; ordinal=0; }"
        method = "terms.direct"
        if spec.analytics == "prefix":
            setup += """
    let mut prefix=marketforge_book_analytics::Prefix::new(terms);"""
            method = "prefix.publish"
            revoke = "prefix.invalidate();"
        query = f"""
                {reset}let Some(next)=ordinal.checked_add(1) else {{ {revoke} return false }};
                ordinal=next;
                let version=Version{{stream:id.subscription,generation:id.generation,ordinal}};
                let Ok(analytics)={method}(version,book).and_then(|view|
                    Ok((view.all(Side::Bid)?,view.all(Side::Ask)?))) else {{
                    {revoke}
                    return false
                }};"""
    initialization = f"""
    use marketforge_sdk::depth::{{Side, Best}};
    type Store<'a>={store};
    let book=Store::{constructor};
    {setup}
    """
    call = f"""live_depth::run::<{venue},_,_,_,{str(spec.changes).lower()}>(
        config,book{rest},|event| {{
        match event {{
            Event::Published{{id,book,recovered,changes}}=>{{
                {query}
                {write}!(out,"published {{id:?}} recovered={{recovered}} header={{:?}} bid={{:?}} ask={{:?}} changes={{changes:?}} analytics={{analytics:?}}",
                    book.header(),book.best(Side::Bid),book.best(Side::Ask)).is_ok()
            }},
            Event::Recovering(id)=>{{{revoke} {write}!(out,"recovering {{id:?}}").is_ok()}},
            Event::Invalidated(id)=>{{{revoke} {invalidate}}},
            Event::Unverified(id)=>{{{revoke} {write}!(out,"unverified {{id:?}}").is_ok()}},
            Event::Observation{{..}}=>false,
        }}
    }})"""
    return initialization, call


def _recovery(spec: Depth) -> str:
    return f"""
    use marketforge_recovery::{{Recovery,Endpoint,Limits}};
    let mut owner=Recovery::new(Endpoint::Loopback(address),Default::default(),Limits{{
        depth:{spec.snapshot},frames:128,bytes:8<<20,attempts:1,backoff:Duration::ZERO,total:Duration::from_secs(10),
    }})?;
    let mut allowance=allowance::Allowance({spec.weight});"""


def _arguments(spec: Depth, reconnect: bool = False) -> str:
    cap_guard = f" || limit != {spec.frame_limit}" if reconnect else ""
    http_guard = (
        """
    let address: std::net::SocketAddr = http.parse()?;
    if !address.ip().is_loopback() || address.port() == 0 || http.contains('%') {
        return Err("expected loopback HTTP address".into());
    }"""
        if spec.snapshot
        else ""
    )

    return f"""    let args: Vec<_> = std::env::args_os().skip(1)
        .map(|s| s.into_string().map_err(|_| "non UTF-8 argument"))
        .collect::<std::result::Result<_,_>>()?;
    let [peer, ack, limit{", http" if spec.snapshot else ""}] = args.as_slice() else {{
        return Err("expected PEER ACK_MS FRAME_LIMIT{" HTTP" if spec.snapshot else ""}".into());
    }};
    let addr: std::net::SocketAddr = peer.parse()?;
    let ack_timeout = Duration::from_millis(ack.parse()?);
    let limit: usize = limit.parse()?;
    if !addr.ip().is_loopback() || addr.port() == 0 || peer.contains('%')
        || ack_timeout.is_zero() || limit == 0{cap_guard} {{
        return Err("expected loopback peer and positive timeout and limit".into());
    }}{http_guard}"""


def emit_depth(spec: Depth | DepthPair) -> str:
    if isinstance(spec, DepthPair) or spec.placement == "writer":
        return _queued(spec)
    venue = {"gate": "GateIo", "bitget-usdc": "Bitget"}.get(spec.venue, spec.venue.title())
    p, price = _field(spec.price)
    q, quantity = _field(spec.quantity)
    product = 'Some("usdc-futures")' if spec.venue == "bitget-usdc" else "None"
    encoding = "Encoding::Json"
    if spec.encoding == "sbe":
        encoding = f"Encoding::Sbe{{schema_id:1,version:{1 if venue == 'GateIo' else 5}}}"
    recovery = ""
    modules = ""
    if spec.snapshot:
        modules = "mod allowance;"
        recovery = _recovery(spec)
    contract = "None"
    if spec.contract:
        unit = "Base" if spec.market == "linear" else "Quote"
        contract = f"Some(Contract{{amount:marketforge_numerical::Decimal::new({spec.contract.tick}, {spec.contract.scale}),unit:Denomination::{unit}}})"
    depth = f"Some({spec.depth})" if spec.depth else "None"
    interval = f"Some({spec.interval_ms})" if spec.interval_ms else "None"
    return f"""// Generated D13 loopback composition
pub mod live_depth;
{modules}
use live_depth::{{Config, Event}};
use marketforge_depth::{{Context,Denomination}};
use marketforge_depth_decoding::*;
use marketforge_subscription::{venue};
use std::{{io::Write,time::Duration}};

fn main() -> std::result::Result<(),Box<dyn std::error::Error>> {{
{_arguments(spec)}
    let config=Config{{id:marketforge_depth::StreamId{{subscription:{int("rpi" in spec.feed.lower())}, generation:1}},peer:Some(addr),ack_timeout,
        publication_limit:Some(limit),..Default::default()}};
    let selection=Selection{{name:{rust_literal(spec.feed)},symbol:{rust_literal(spec.symbol)},depth:{depth},
        interval_ms:{interval},product:{product},encoding:{encoding}}};
    let catalog=Catalog::load().map_err(|_|"invalid catalog")?;
    let route=Decoder::websocket(&catalog,Exchange::{venue},Market::{spec.market.title()},selection)?.route();
    let native=Denomination::{spec.native.title()};
    let context=Context{{instrument:Instrument{{route,revision:{spec.revision},native,contract:{contract}}},
        price:{price},quantity:{quantity},denomination:native}};
    let runtime=tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let mut out=std::io::stdout().lock();
    // Delivery::close can revoke from Drop, which has no error return.
    let mut retirement = Ok(());
    {recovery}
    {_consumer(spec, venue, f"marketforge_integrity::Binding<'a,{p},{q}>")}
    retirement?;
    out.flush()?;
    Ok(())
}}
"""


def _queued(selection: Depth | DepthPair) -> str:
    spec = selection.members[0]
    p, price = _field(spec.price)
    q, quantity = _field(spec.quantity)

    venue = spec.venue.title()
    depth = f"Some({spec.depth})" if spec.depth is not None else "None"
    recovery = _recovery(spec) if spec.snapshot else ""
    error = "" if spec.snapshot else '.map_err(|e| format!("stream {subscription}: {e:?}"))'
    terminal = ".into()" if spec.snapshot else ""
    typed = "::<(), Box<dyn std::error::Error>>" if spec.snapshot else ""
    reconnect = isinstance(selection, DepthPair) and selection.reconnect == "native-v2"
    retry_config = (
        "reconnects: u16::from(subscription == 0), backoff: Duration::from_millis(1), "
        if reconnect
        else ""
    )
    # A rejected retirement fence permanently closes this owner's output.
    fence_guard = "if refused { return false; } " if reconnect else ""

    def owner(member: Depth, name: str) -> str:
        setup, session = _session(
            member,
            venue,
            f"marketforge_integrity::Binding<'a,{p},{q}>",
            queued=True,
            reconnect=reconnect,
        )
        return f"""    let {name} = |subscription, name: &'static str| -> std::result::Result<_,Box<dyn std::error::Error>> {{
        let config = Config {{
            id: StreamId {{ subscription, generation: 1 }},
            peer: Some(addr), ack_timeout, publication_limit: Some(limit),
            {retry_config}..Default::default()
        }};
        let selection = Selection {{
            name, symbol: {rust_literal(spec.symbol)}, depth: {depth},
            interval_ms: Some({spec.interval_ms}), product: None, encoding: Encoding::Json
        }};
        let route = Decoder::websocket(&catalog, Exchange::{venue}, Market::Spot, selection)?.route();
        let native = Denomination::Base;
        let context = Context {{
            instrument: Instrument {{ route, revision: {spec.revision}, native, contract: None }},
            price: {price}, quantity: {quantity}, denomination: native
        }};
        let out = output.frames.clone();{recovery}
        {setup}
        Ok(async move {{
            // Delivery::close ignores the callback result during drop.
            let mut refused = false;
            macro_rules! report {{
                ($out:expr, $($args:tt)*) => {{{{
                    {fence_guard}let sent = $out.try_send(format!($($args)*));
                    refused |= sent.is_err();
                    sent
                }}}};
            }}
            {session}.await{error}?;
            if refused {{
                return Err(format!("stream {{subscription}}: terminal diagnostic refused"){terminal});
            }}
            Ok{typed}(())
        }})
    }};
"""

    owners = owner(spec, "prepare")
    title = "ordinary"
    prepare = f"let ordinary = prepare(0, {rust_literal(spec.feed)})?;"
    execute = "ordinary"
    if isinstance(selection, DepthPair):
        title += " and RPI"
        rpi = selection.members[1]
        constructor = "prepare"
        if selection.rpi_store is not None:
            constructor = "prepare_rpi"
            owners += owner(rpi, constructor)
        prepare += f"\n    let rpi = {constructor}(1, {rust_literal(rpi.feed)})?;"
        execute = "async { tokio::try_join!(ordinary, rpi) }"
    return f"""// Generated {title} depth diagnostic
mod diagnostics;{"\nmod allowance;" if spec.snapshot else ""}
pub mod live_depth;
use live_depth::{{Config, Event}};
use marketforge_depth::{{Context,Denomination,StreamId}};
use marketforge_depth_decoding::*;
use marketforge_subscription::{venue};
use std::time::Duration;

fn main() -> std::result::Result<(),Box<dyn std::error::Error>> {{
{_arguments(spec, reconnect)}
    let catalog = Catalog::load().map_err(|_| "invalid catalog")?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let mut output = diagnostics::Diagnostics::start()?;
{owners}    {prepare}
    runtime.block_on(async move {{
        let result = tokio::select! {{
            biased;
            done = &mut output.finished => {{
                done??;
                return Err("diagnostic writer stopped".into());
            }}
            r = {execute} => r,
        }};
        let drain = output.drain(None).await;
        result?;
        drain?;
        Ok(())
    }})
}}
"""
