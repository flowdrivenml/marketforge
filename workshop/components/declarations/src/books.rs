//! Concrete exact i64 book bindings. The caller supplies authoritative
//! instrument and field revisions, as for the D01 representation itself.
use crate::Declaration;
use marketforge_books::{BTreeBook, DenseBook, Error, SortedVecBook};
use marketforge_depth::Context;
use serde_json::{Value, json};

pub type Units = Context<&'static str, u8, u8>;

fn declare(implementation: &'static str, units: Units, emit: bool, storage: Value) -> Declaration {
    Declaration {
        implementation,
        version: "1",
        contract: "depth.book",
        revision: "1",
        requirements: &["D01.1", "D01.2", "D01.3", "D01.4", "D01.5"],
        representation: "i64_price_i64_quantity_no_level_metadata",
        constraints: &[
            "positive exact price",
            "nonnegative quantity",
            "signed same-scale delta",
        ],
        configuration: json!({"instrument":units.instrument,"price_scale":units.price,
            "quantity_scale":units.quantity,"denomination":format!("{:?}",units.denomination),
            "emit":emit,"storage":storage}),
        capabilities: json!({"snapshot":true,"absolute":true,"relative":true,"changes":emit}),
    }
}

pub fn tree<const EMIT: bool>(units: Units) -> (Declaration, BTreeBook<Units, i64, i64, (), EMIT>) {
    (
        declare(
            "marketforge-books.btree",
            units,
            EMIT,
            json!({"capacity":"dynamic"}),
        ),
        BTreeBook::new(units),
    )
}

pub type Dense<const BITMAP: bool, const EMIT: bool> = DenseBook<Units, i64, i64, (), BITMAP, EMIT>;
pub fn dense<const BITMAP: bool, const EMIT: bool>(
    units: Units,
    min: i64,
    max: i64,
    tick: i64,
) -> Result<(Declaration, Dense<BITMAP, EMIT>), Error> {
    let book = DenseBook::new(units, min, max, tick)?;
    let storage = json!({"min":min,"max":max,"tick":tick,"bitmap":BITMAP});
    Ok((
        declare("marketforge-books.dense", units, EMIT, storage),
        book,
    ))
}

pub type Vector<const BINARY: bool, const EMIT: bool> =
    SortedVecBook<Units, i64, i64, (), BINARY, EMIT>;
pub fn vector<const BINARY: bool, const EMIT: bool>(
    units: Units,
    capacity_per_side: usize,
) -> Result<(Declaration, Vector<BINARY, EMIT>), Error> {
    let book = SortedVecBook::new(units, capacity_per_side)?;
    let storage = json!({"capacity_per_side":capacity_per_side,"binary":BINARY});
    Ok((
        declare("marketforge-books.sorted_vec", units, EMIT, storage),
        book,
    ))
}
