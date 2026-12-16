use super::*;
use aws_lc_rs::{
    encoding::{AsDer, Pkcs8V1Der},
    rsa::{KeyPair, KeySize},
    signature::KeyPair as _,
};
use base64::prelude::*;

pub const TIME: u64 = 1_700_000_000_123;

pub fn scope(environment: Environment) -> Scope<'static> {
    Scope {
        environment,
        id: "alice",
    }
}

pub fn hmac(env: Environment) -> Credentials<'static> {
    Credentials::hmac(
        scope(env),
        "marker-key",
        b"marker-secret",
        match env {
            Environment::BybitDemo | Environment::BybitTestnet => None,
            Environment::OkxDemo => Some("marker-pass"),
        },
    )
    .unwrap()
}

pub fn clock(env: Environment) -> Clock {
    let now = Instant::now();
    Clock::from_sample(env, now, now, TIME).unwrap()
}

pub fn rsa() -> (Credentials<'static>, Vec<u8>) {
    let key = KeyPair::generate(KeySize::Rsa2048).unwrap();
    let der: Pkcs8V1Der<'static> = key.as_der().unwrap();
    (
        Credentials::bybit_rsa(scope(Environment::BybitTestnet), "marker-key", der.as_ref())
            .unwrap(),
        key.public_key().as_ref().to_vec(),
    )
}

pub fn verify_rsa(public: &[u8], preimage: &[u8], signature: &str) {
    use ring::signature::{RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};
    let verifier = UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, public);
    let bytes = BASE64_STANDARD.decode(signature).unwrap();
    assert!(verifier.verify(preimage, &bytes).is_ok());
    assert!(verifier.verify(b"wrong", &bytes).is_err());
}

#[cfg(feature = "orders")]
pub fn operation(
    env: Environment,
    ws: bool,
    batch: bool,
    index: usize,
) -> crate::orders::Prepared<'static> {
    fixture(env, ws, batch, index, ["L1", "L2"]).0
}

#[cfg(feature = "orders")]
fn fixture(
    env: Environment,
    ws: bool,
    batch: bool,
    index: usize,
    ids: [&'static str; 2],
) -> (
    crate::orders::Prepared<'static>,
    marketforge_execution::Terms<'static>,
    [crate::orders::Action<'static>; 2],
) {
    use crate::orders::*;
    use marketforge_execution::*;
    use marketforge_numerical::{Decimal, DecimalDecoder, Domain::*};
    use marketforge_sdk::{execution::*, numerical::Denomination};
    let okx = match env {
        Environment::BybitDemo | Environment::BybitTestnet => false,
        Environment::OkxDemo => true,
    };
    let instrument = Instrument {
        account: scope(env),
        category: if batch && !okx {
            Category::Linear
        } else {
            Category::Spot
        },
        symbol: if okx { "BTC-USDT" } else { "BTCUSDT" },
        revision: 1,
    };
    let binding = Binding::new(
        Terms {
            instrument,
            mode: if okx {
                AccountMode::OkxSpot
            } else {
                AccountMode::BybitUnified
            },
            base: "BTC",
            quote: "USDT",
            tick: Decimal::new(1, 2),
            lot: Decimal::new(1, 3),
            product: if batch && !okx {
                Product::Perpetual(Settlement {
                    asset: "USDT",
                    multiplier: marketforge_conversion::Contract {
                        amount: Decimal::ONE,
                        unit: Denomination::Base,
                    },
                })
            } else {
                Product::Spot {
                    quote_step: Decimal::new(1, 2),
                }
            },
        },
        DecimalDecoder::new(NonNegative),
        DecimalDecoder::new(NonNegative),
    )
    .unwrap();
    let quantity = Quantity {
        value: "2.00",
        unit: Denomination::Base,
    };
    let pricing = Pricing::Limit {
        price: "100.10",
        policy: LimitPolicy::GoodTillCancelled,
    };
    let actions = ids.map(|id| {
        let target = Target::Client(id);
        match index {
            0 if okx => Action::Okx(OkxIntent {
                instrument,
                client_order_id: Some(id),
                trade_mode: TradeMode::Cash,
                side: Side::Buy,
                pricing,
                quantity,
                reduce_only: false,
                ban_amend: false,
            }),
            0 => Action::Bybit(BybitIntent {
                instrument,
                order_link_id: Some(id),
                side: Side::Buy,
                pricing,
                quantity,
                reduce_only: false,
            }),
            1 => Action::Amend {
                instrument,
                target,
                price: Some("99.00"),
                size: None,
                amendment_id: None,
                cancel_on_fail: false,
            },
            _ => Action::Cancel { instrument, target },
        }
    });
    let map = [(instrument, 42)];
    let prepared = Prepared::new(
        &binding,
        if ws {
            Route::WebSocket(if okx { &map } else { &[] })
        } else {
            Route::Rest
        },
        batch,
        &actions[..if batch { 2 } else { 1 }],
    )
    .unwrap();
    (prepared, binding.terms(), actions)
}

#[cfg(feature = "orders")]
pub fn expected(
    env: Environment,
    ws: bool,
    batch: bool,
    index: usize,
) -> (String, serde_json::Value) {
    use serde_json::json;
    let okx = match env {
        Environment::BybitDemo | Environment::BybitTestnet => false,
        Environment::OkxDemo => true,
    };
    let mut rows = ["L1", "L2"].map(|id| {
        if okx {
            let mut row = match index {
                0 => json!({
                    "tdMode":"cash","side":"buy","ordType":"limit","sz":"2.00",
                    "px":"100.10","clOrdId":id
                }),
                1 => json!({"newPx":"99.00","cxlOnFail":false,"clOrdId":id}),
                _ => json!({"clOrdId":id}),
            };
            if ws {
                row["instIdCode"] = json!(42);
            } else {
                row["instId"] = json!("BTC-USDT");
            }
            row
        } else {
            match index {
                0 => json!({
                    "symbol":"BTCUSDT","side":"Buy","orderType":"Limit","qty":"2.00",
                    "price":"100.10","timeInForce":"GTC","orderLinkId":id
                }),
                1 => json!({"symbol":"BTCUSDT","price":"99.00","orderLinkId":id}),
                _ => json!({"symbol":"BTCUSDT","orderLinkId":id}),
            }
        }
    });
    if okx {
        let names = match (ws, batch) {
            (_, false) => ["order", "amend-order", "cancel-order"],
            (true, true) => ["batch-orders", "batch-amend-orders", "batch-cancel-orders"],
            (false, true) => ["batch-orders", "amend-batch-orders", "cancel-batch-orders"],
        };
        (
            format!("{}{}", if ws { "" } else { "/api/v5/trade/" }, names[index]),
            match (ws, batch) {
                (_, true) => json!(rows),
                (true, false) => json!([rows[0]]),
                _ => rows[0].take(),
            },
        )
    } else {
        let name = format!(
            "{}{}{}",
            if ws { "order." } else { "/v5/order/" },
            ["create", "amend", "cancel"][index],
            if batch { "-batch" } else { "" }
        );
        let arg = if batch {
            if index == 0 {
                for row in &mut rows {
                    row["reduceOnly"] = json!(false)
                }
            }
            json!({"category":"linear","request":rows})
        } else {
            rows[0]["category"] = json!("spot");
            rows[0].take()
        };
        (name, if ws { json!([arg]) } else { arg })
    }
}

#[cfg(feature = "orders")]
#[path = "tracked.rs"]
pub mod tracked;
