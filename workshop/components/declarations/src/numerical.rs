use crate::Declaration;
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, Error, FixedPointDecoder, IntegerTickDecoder,
};
use serde_json::json;

fn field(
    implementation: &'static str,
    representation: &'static str,
    domain: Domain,
    constraints: &'static [&'static str],
) -> Declaration {
    let sign = match domain {
        Domain::Signed => "signed",
        Domain::NonNegative => "non_negative",
    };
    Declaration {
        implementation,
        version: "1",
        contract: "numerical.decode",
        revision: "1",
        requirements: &["C01.1", "C01.2", "C01.3", "C01.4"],
        representation,
        constraints,
        configuration: json!({"domain":sign}),
        capabilities: json!({"negative_inputs":domain == Domain::Signed}),
    }
}

pub fn fixed(scale: u32, domain: Domain) -> Result<(Declaration, FixedPointDecoder), Error> {
    let decoder = FixedPointDecoder::new(scale, domain)?;
    let mut declaration = field(
        "marketforge-numerical.fixed",
        "fixed_i64",
        domain,
        &["scale 0..=28", "exact rescaling"],
    );
    declaration.configuration["scale"] = json!(scale);
    Ok((declaration, decoder))
}

pub fn decimal(domain: Domain) -> (Declaration, DecimalDecoder) {
    (
        field(
            "marketforge-numerical.decimal",
            "decimal",
            domain,
            &["96-bit magnitude", "scale 0..=28"],
        ),
        DecimalDecoder::new(domain),
    )
}

pub fn ticks(
    quantum: Option<Decimal>,
    domain: Domain,
) -> Result<(Declaration, IntegerTickDecoder), Error> {
    let decoder = IntegerTickDecoder::new(quantum, domain)?;
    let mut declaration = field(
        "marketforge-numerical.ticks",
        "ticks_i64",
        domain,
        &["positive tick size", "exact multiple"],
    );
    declaration.configuration["quantum"] =
        json!(quantum.map(|value| value.normalize().to_string()));
    Ok((declaration, decoder))
}
