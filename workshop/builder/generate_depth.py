"""Static D13 diagnostic consumer. No catalog addresses accepted at runtime."""

from workshop.builder.depth import Depth, Units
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


def _consumer(spec: Depth, venue: str, context: str) -> str:
    if spec.storage == "none":
        return f"""
    runtime.block_on(live_depth::observe::<{venue},_,_>(config, context, |event| {{
        match event {{
            Event::Observation{{id,baseline,rows,..}}=>
                writeln!(out,"observation {{id:?}} baseline={{baseline:?}} rows={{rows:?}}").is_ok(),
            Event::Invalidated(id)=>writeln!(out,"invalidated {{id:?}}").is_ok(),
            _=>false,
        }}
    }}))?;"""
    store, constructor = _book(spec, context)
    rest = ", Some(&mut owner), &mut allowance" if spec.snapshot else ""
    setup = ""
    query = "let analytics=();"
    revoke = ""
    if spec.analytics != "none":
        setup = f"""
    use marketforge_book_analytics::{{Binding,Version}};
    let terms=Binding::new(context, config.id.subscription, {spec.quote_scale}).map_err(|_|"invalid terms")?;
    let mut ordinal=0u64;"""
        method = "terms.direct"
        if spec.analytics == "prefix":
            setup += """
    let mut prefix=marketforge_book_analytics::Prefix::new(terms);"""
            method = "prefix.publish"
            revoke = "prefix.invalidate();"
        query = f"""
                let Some(next)=ordinal.checked_add(1) else {{ {revoke} return false }};
                ordinal=next;
                let version=Version{{stream:id.subscription,generation:id.generation,ordinal}};
                let Ok(analytics)={method}(version,book).and_then(|view|
                    Ok((view.all(Side::Bid)?,view.all(Side::Ask)?))) else {{
                    {revoke}
                    return false
                }};"""
    return f"""
    use marketforge_sdk::depth::{{Side, Best}};
    type Store<'a>={store};
    let book=Store::{constructor};
    {setup}
    runtime.block_on(live_depth::run::<{venue},_,_,_,{str(spec.changes).lower()}>(
        config,book{rest},|event| {{
        match event {{
            Event::Published{{id,book,recovered,changes}}=>{{
                {query}
                writeln!(out,"published {{id:?}} recovered={{recovered}} header={{:?}} bid={{:?}} ask={{:?}} changes={{changes:?}} analytics={{analytics:?}}",
                    book.header(),book.best(Side::Bid),book.best(Side::Ask)).is_ok()
            }},
            Event::Recovering(id)=>{{{revoke} writeln!(out,"recovering {{id:?}}").is_ok()}},
            Event::Invalidated(id)=>{{{revoke} writeln!(out,"invalidated {{id:?}}").is_ok()}},
            Event::Unverified(id)=>{{{revoke} writeln!(out,"unverified {{id:?}}").is_ok()}},
            Event::Observation{{..}}=>false,
        }}
    }}))?;"""


def emit_depth(spec: Depth) -> str:
    venue = {"gate": "GateIo", "bitget-usdc": "Bitget"}.get(spec.venue, spec.venue.title())
    p, price = _field(spec.price)
    q, quantity = _field(spec.quantity)
    product = 'Some("usdc-futures")' if spec.venue == "bitget-usdc" else "None"
    encoding = "Encoding::Json"
    if spec.encoding == "sbe":
        encoding = f"Encoding::Sbe{{schema_id:1,version:{1 if venue == 'GateIo' else 5}}}"
    args = ", http" if spec.snapshot else ""
    recovery = ""
    modules = ""
    if spec.snapshot:
        modules = "mod allowance;"
        recovery = f"""
    use marketforge_recovery::{{Recovery,Endpoint,Limits}};
    let mut owner=Recovery::new(Endpoint::Loopback(http.parse()?),Default::default(),Limits{{
        depth:{spec.snapshot},frames:128,bytes:8<<20,attempts:1,backoff:Duration::ZERO,total:Duration::from_secs(10),
    }})?;
    let mut allowance=allowance::Allowance({spec.weight});"""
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
    let args:Vec<_>=std::env::args_os().skip(1).map(|s|s.into_string().map_err(|_|"non UTF-8 argument")).collect::<std::result::Result<_,_>>()?;
    let [peer,ack,limit{args}]=args.as_slice() else {{
        return Err("expected PEER ACK_MS FRAME_LIMIT{" HTTP" if spec.snapshot else ""}".into())
    }};
    let config=Config{{id:marketforge_depth::StreamId{{subscription:{int("rpi" in spec.feed.lower())}, generation:1}},peer:Some(peer.parse()?),ack_timeout:Duration::from_millis(ack.parse()?),
        publication_limit:Some(limit.parse()?),..Default::default()}};
    let selection=Selection{{name:{rust_literal(spec.feed)},symbol:{rust_literal(spec.symbol)},depth:{depth},
        interval_ms:{interval},product:{product},encoding:{encoding}}};
    let catalog=Catalog::load().map_err(|_|"invalid catalog")?;
    let route=Decoder::websocket(&catalog,Exchange::{venue},Market::{spec.market.title()},selection)?.route();
    let native=Denomination::{spec.native.title()};
    let context=Context{{instrument:Instrument{{route,revision:{spec.revision},native,contract:{contract}}},
        price:{price},quantity:{quantity},denomination:native}};
    let runtime=tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let mut out=std::io::stdout().lock();
    {recovery}
    {_consumer(spec, venue, f"marketforge_integrity::Binding<'a,{p},{q}>")}
    Ok(())
}}
"""
