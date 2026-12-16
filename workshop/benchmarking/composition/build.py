"""E08 isolated source projections. No mutation of normal Builder artifacts."""

import asyncio
import json
import shutil
import sys
import time
from pathlib import Path
from tempfile import TemporaryDirectory

from workshop.builder.compile import Recipe, compile_release, prepare
from workshop.builder.depth import Depth
from workshop.builder.generate import validate
from workshop.builder.inputs import file_digest
from workshop.builder.plan import Trades, resolve
from workshop.builder.test_artifact import selection
from workshop.builder.test_depth import BASE, CASES
from workshop.registry.catalog import digest

HERE = Path(__file__).parent
SPECS: dict[str, Trades | Depth] = {
    "bitget-json": selection("json", True, 1),
    "bitget-sbe": selection("sbe", True, 1),
    "bybit-observe": CASES["bybit-one"],
    "bybit-book": BASE,
    "bybit-direct": BASE.model_copy(update={"analytics": "direct", "quote_scale": 2}),
    "bybit-prefix": BASE.model_copy(update={"analytics": "prefix", "quote_scale": 2}),
    "okx-reset": CASES["okx"],
}


def depth_sink(spec: Depth, generated: str, hand: bool) -> str:
    if spec.storage == "none":
        return """
let result=runtime.block_on(live_depth::observe::<Bybit,_,_>(config,context,|event|match event{
 Event::Observation{id,rows,..}=>{
 let t=trace.start();
 assert_eq!(id.generation,1);
 assert_eq!(rows.len(),2);
 let mut value=0i128;
 for (side,l) in rows {value+=i128::from(l.price)*i128::from(l.quantity)*if *side==marketforge_sdk::depth::Side::Bid{1}else{10000000}}
 trace.commit(t,value)
 },
 Event::Invalidated(_)=>{trace.invalidated+=1;true},
 _=>false,
}));
"""
    pre, sep, _ = generated.partition("runtime.block_on(live_depth::run")
    assert sep
    setup = pre[pre.index("use marketforge_sdk::depth") :]
    venue = spec.venue.title()
    if hand:
        store = "marketforge_books::BTreeBook::<_,i64,i64,(),false>::bounded(context,50)"
        if venue == "Okx":
            store = 'marketforge_books::DenseBook::<_,i64,i64,(),true,false>::new(context,900,1300,1).map_err(|_|"grid")?'
        setup = f"use marketforge_sdk::depth::{{Side,Best}}; let book={store};"
        if spec.analytics != "none":
            setup += 'use marketforge_book_analytics::{Binding,Version};let terms=Binding::new(context,0,2).map_err(|_| "terms")?;let mut ordinal=0u64;'
            if spec.analytics == "prefix":
                setup += "let mut prefix=marketforge_book_analytics::Prefix::new(terms);"
    query = ""
    revoke = ""
    if spec.analytics != "none":
        method = "terms.direct"
        if spec.analytics == "prefix":
            method = "prefix.publish"
            revoke = "prefix.invalidate();"
        query = f"""
 ordinal+=1;
 let version=Version{{stream:id.subscription,generation:id.generation,ordinal}};
 let view={method}(version,book).unwrap();
 for side in [Side::Bid,Side::Ask]{{
 let all=view.all(side).unwrap();
 assert_eq!((all.occupied,all.quote_scale,all.version),(1,2,version));
 value=value*1000000+all.quote;
 value=value*1000+all.quantity;
 }}
"""
    return (
        setup
        + f"""
let result=runtime.block_on(live_depth::run::<{venue},_,_,_,false>(config,book,|event|match event{{
 Event::Published{{id,book,recovered,changes}}=>{{
 let t=trace.start();
 assert_eq!((id.generation,recovered,changes.is_some()),(1,false,false));
 let mut value=0i128;
 for side in [Side::Ask,Side::Bid]{{
 let marketforge_sdk::depth::Liquidity::Present(level)=book.best(side) else{{return false}};
 value=value*10000000+i128::from(level.price)*i128::from(level.quantity);
 }}
 {query}
 trace.commit(t,value)
 }},
 Event::Invalidated(_)=>{{{revoke}trace.invalidated+=1;true}},
 _=>false,
}}));
"""
    )


def project(root: Path, spec: Depth | Trades, arm: str) -> None:
    src = root / "src"
    main = src / "main.rs"
    generated = main.read_text()
    trade = isinstance(spec, Trades)
    module = src / ("live_trades.rs" if trade else "live_depth.rs")
    marker = "let received_ns = wall()?"
    assert module.read_text().count(marker) == 1
    module.write_text(module.read_text().replace(marker, "crate::meter::receipt();" + marker))
    shutil.copyfile(HERE / "meter.rs", src / "meter.rs")
    if isinstance(spec, Trades):
        sink = (HERE / "trade.rs").read_text()
        hand = (
            (HERE / "hand_trade.rs")
            .read_text()
            .replace(
                "ENCODING",
                "Encoding::Json"
                if spec.encoding == "json"
                else "Encoding::Sbe{schema_id:1,version:5}",
            )
        )
    else:
        sink = (
            "let mut trace=meter::Trace::new(config.publication_limit.unwrap());"
            + depth_sink(spec, generated, arm == "hand")
            + "trace.finish();result?;Ok(())"
        )
        hand = (
            (HERE / "hand_depth.rs")
            .read_text()
            .replace("VENUE", spec.venue.title())
            .replace("FEED", spec.feed)
            .replace("DEPTH", str(spec.depth))
            .replace("INTERVAL", str(spec.interval_ms))
        )
    (src / "sink.rs").write_text("{" + sink + "}")
    if arm == "generated":
        marker = "runtime.block_on(async move" if trade else "let mut out="
        generated = (
            generated[: generated.index(marker)]
            .replace("mod diagnostics;", "")
            .replace("io,", "")
            .replace("io::Write,", "")
        )
        generated = generated.replace(
            'if peer == "catalog" { None } else { Some(peer.parse()?) }',
            "Some(peer.parse()?)",
        )
        main.write_text("mod meter;\n" + generated + 'include!("sink.rs")\n}')
    else:
        main.write_text("mod meter;\n" + hand)


def projected_recipe(folder: Path, spec: Trades | Depth, arm: str) -> Recipe:
    recipe = prepare(folder, spec)
    project(folder, spec, arm)
    files = {str(f.relative_to(folder)): file_digest(f) for f in folder.rglob("*") if f.is_file()}
    recipe = recipe.model_copy(update={"files": files})
    return recipe


def verify_recipes(out: Path) -> None:
    """Re-resolve plans, compiler, pruned locks and graphs before isolated trials."""
    records = json.loads((out / "builds.json").read_text())
    identities = {(row["case"], row["arm"]): row for row in records}
    if len(identities) != len(records) or set(identities) != {
        (case, arm) for case in SPECS for arm in ("generated", "hand")
    }:
        raise ValueError("Invalid arm inventory")
    for case, spec in SPECS.items():
        plan = asyncio.run(resolve(spec))
        validate(plan)
        if plan.status != "experimental" or plan.rejected:
            raise ValueError(plan.rejected)
        for arm in ("generated", "hand"):
            row = identities[case, arm]
            with TemporaryDirectory() as temp:
                recipe = projected_recipe(Path(temp), spec, arm)
            if (
                row["plan"] != plan.identity
                or row["recipe"] != recipe.identity
                or row["binary"] != f"{case}-{arm}"
                or row["binding"] != digest(spec.model_dump(exclude={"analytics"}))
            ):
                raise ValueError(f"Stale recipe for {case} {arm}")


def build(out: Path) -> None:
    out.mkdir(parents=True, exist_ok=True)
    records: list[dict[str, str | int]] = []
    for case, spec in SPECS.items():
        plan = asyncio.run(resolve(spec))
        validate(plan)
        if plan.status != "experimental" or plan.rejected:
            raise ValueError(plan.rejected)
        for arm in ("generated", "hand"):
            name = case + "-" + arm
            print(name, flush=True)
            folder = out / (name + ".src")
            start = time.monotonic_ns()
            recipe = projected_recipe(folder, spec, arm)
            (out / (name + ".recipe")).write_text(recipe.model_dump_json())
            binary = compile_release(folder, recipe, out / "target")
            shutil.copy2(binary, out / name)
            build_ns = time.monotonic_ns() - start
            start = time.monotonic_ns()
            if file_digest(compile_release(folder, recipe, out / "target")) != file_digest(
                out / name
            ):
                raise ValueError("Cache mismatch")
            records.append(
                {
                    "case": case,
                    "arm": arm,
                    "binary": name,
                    "binary_sha256": file_digest(out / name),
                    "recipe": recipe.identity,
                    "graph": digest(recipe.graph),
                    "compiler": digest(recipe.compiler.model_dump()),
                    "binding": digest(spec.model_dump(exclude={"analytics"})),
                    "plan": plan.identity,
                    "build_ns": build_ns,
                    "cache_ns": time.monotonic_ns() - start,
                }
            )
            (out / "builds.json").write_text(json.dumps(records))


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve())
