use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, Error, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_sdk::numerical::DecodeNumber;

#[test]
fn fields_keep_independent_representations_and_quanta() -> Result<(), Error> {
    let price = IntegerTickDecoder::new(Some(Decimal::new(5, 2)), Domain::NonNegative)?;
    let base_quantity = FixedPointDecoder::new(3, Domain::NonNegative)?;
    let quote_quantity = DecimalDecoder::new(Domain::NonNegative);
    let contract_count = FixedPointDecoder::new(0, Domain::NonNegative)?;

    let level = price.decode_text(b"12.35")?;
    let amount = base_quantity.decode_text(b"12.35")?;
    assert_eq!(level.ticks(), 247);
    assert_eq!(amount.units(), 12_350);
    assert_eq!(price.to_decimal(level)?, Decimal::new(1235, 2));
    assert_eq!(base_quantity.to_decimal(amount), Decimal::new(1235, 2));
    assert_eq!(
        quote_quantity.decode_text(b"1.025e-1")?,
        Decimal::new(1025, 4)
    );
    assert_eq!(contract_count.decode_scaled(42, 0)?.units(), 42);
    assert_eq!(price.decode_text(b"12.36"), Err(Error::Inexact));
    assert_eq!(contract_count.decode_text(b"12.35"), Err(Error::Inexact));
    Ok(())
}
