//! Replay derives observations from original message bytes. A classified row
//! establishes routing compatibility only, never financial completeness.
use super::*;
use marketforge_sdk::subscription::Classify;
use marketforge_subscription::{Binance, Bitget, Bybit, Frame, GateIo, Okx, Plan, Venue};
use std::collections::BTreeMap;

fn refusal(value: &Value) -> bool {
    let code = value
        .get("code")
        .or_else(|| value.get("retCode"))
        .map(|v| v.to_string());
    if code.is_some_and(|s| {
        matches!(
            s.trim_matches('"'),
            "403"
                | "429"
                | "50011"
                | "50040"
                | "10006"
                | "10009"
                | "10018"
                | "40010"
                | "30006"
                | "30007"
                | "10429"
                | "20003"
        )
    }) {
        return true;
    }
    ["msg", "message", "retMsg", "ret_msg", "error", "label"]
        .iter()
        .filter_map(|k| value.get(k))
        .any(|field| {
            let text = field.to_string().to_ascii_lowercase();
            [
                "too many",
                "forbidden",
                "denied",
                "restricted",
                "rate limit",
                "too frequent",
                "frequency",
                "unauthorized",
                "banned",
                "rate_limit",
                "permission",
            ]
            .iter()
            .any(|token| text.contains(token))
        })
}

fn ws<V: Venue>(
    catalog: &Catalog,
    r: &Route,
    m: &Manifest,
    bytes: &[Vec<u8>],
) -> Result<(usize, bool)> {
    let Target::Ws { selection, .. } = r.target else {
        return Err("unexpected REST route".into());
    };
    let plan = Plan::<V, 1>::new(catalog, r.market, [selection], Config::default())?;
    if plan.endpoint() != m.endpoint {
        return Err("wrong WS endpoint".into());
    }
    let mut classified = 0;
    let mut refused = false;
    for (record, data) in m.records.iter().zip(bytes) {
        if record.direction != "in" {
            continue;
        }
        let parsed;
        let frame = match record.kind.as_str() {
            "text" => {
                let Ok(value) = serde_json::from_slice::<Value>(data) else {
                    continue;
                };
                refused |= refusal(&value);
                parsed = value;
                Frame::Json(&parsed)
            }
            "binary" => Frame::Binary(data),
            _ => continue,
        };
        let mut count = 0;
        if plan.classify(frame, |_| count += 1).is_ok() && count > 0 {
            classified += 1;
        }
    }
    Ok((classified, refused))
}

fn rest(exchange: Exchange, body: &Value) -> &'static str {
    let payload = match exchange {
        Exchange::Bybit if body["retCode"] == 0 => &body["result"],
        Exchange::Okx if body["code"] == "0" => &body["data"],
        Exchange::Bitget if body["code"] == "00000" => &body["data"],
        Exchange::Binance | Exchange::GateIo
            if !body.is_null() && body.get("code").is_none() && body.get("label").is_none() =>
        {
            body
        }
        _ => return "unconfirmed",
    };
    match payload.get("list").unwrap_or(payload) {
        Value::Array(a) if a.is_empty() => "empty",
        Value::Array(a) if a.iter().all(Value::is_object) => "records",
        Value::Object(o) if !o.is_empty() => "object",
        _ => "unconfirmed",
    }
}

pub(super) fn observations(
    catalog: &Catalog,
    r: &Route,
    m: &Manifest,
    bytes: &[Vec<u8>],
) -> Result<Value> {
    let mut restricted = matches!(m.status, Some(401 | 403 | 418 | 429 | 451));
    let payload = match &r.target {
        Target::Ws { .. } => {
            let (matches, refused) = match r.exchange {
                Exchange::Binance => ws::<Binance>(catalog, r, m, bytes),
                Exchange::Bybit => ws::<Bybit>(catalog, r, m, bytes),
                Exchange::Bitget => ws::<Bitget>(catalog, r, m, bytes),
                Exchange::GateIo => ws::<GateIo>(catalog, r, m, bytes),
                Exchange::Okx => ws::<Okx>(catalog, r, m, bytes),
            }?;
            restricted |= refused;
            json!({"classified_messages":matches})
        }
        Target::Get { url } => {
            if &m.endpoint != url {
                return Err("wrong HTTP endpoint".into());
            }
            let body = m
                .records
                .iter()
                .zip(bytes)
                .find(|(record, _)| record.kind == "body")
                .and_then(|(_, b)| serde_json::from_slice::<Value>(b).ok());
            if let Some(value) = &body {
                restricted |= refusal(value)
            }
            let envelope = match (m.status, body) {
                (Some(200..=299), Some(value)) => rest(r.exchange, &value),
                _ => "unconfirmed",
            };
            json!({"rest_envelope":envelope})
        }
        Target::Excluded { .. } => return Err("excluded target".into()),
    };
    Ok(
        json!({"connected":m.connected,"status":m.status,"outcome":m.outcome,"states":m.states,
        "restricted":restricted,"payload":payload}),
    )
}

fn read_index(path: &Path) -> Result<Value> {
    if fs::metadata(path)?.len() > 8 << 20 {
        return Err("excessive index".into());
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

pub(super) fn verify(root: &Path) -> Result<()> {
    let run = read_index(&root.join("run.json"))?;
    if run["format"] != 1 || run["catalog"] != REVISION {
        return Err("incompatible catalog".into());
    }
    let start = run["start_ns"].as_u64().ok_or("missing run timestamp")?;
    let catalog = Catalog::load().map_err(catalog_error)?;
    let routes = routes::routes_at(&catalog, start / 1_000_000_000).map_err(catalog_error)?;
    let matrix = read_index(&root.join("matrix.json"))?;
    let mut entries = BTreeMap::new();
    for row in matrix.as_array().ok_or("invalid matrix")? {
        let key = row["variant"].as_str().ok_or("missing variant")?;
        if entries.insert(key, row).is_some() {
            return Err("duplicate variant".into());
        }
    }
    let mut count = 0;
    for (i, r) in routes.iter().enumerate() {
        let row = entries.remove(r.variant.as_str()).ok_or("missing route")?;
        let mut expected = describe(r);
        let id = format!("{i:04}");
        let directory = root.join(&id);
        if let Some(reason) = row["unattempted"].as_str() {
            if directory.exists() {
                return Err("unindexed fixture".into());
            }
            expected["unattempted"] = json!(reason);
        } else {
            let (m, bytes) = replay(&directory)?;
            if m.provenance["run"] != run
                || m.provenance["connection"] != id
                || m.provenance["route"] != expected
            {
                return Err("fixture provenance mismatch".into());
            }
            expected["connection"] = json!(id);
            expected["fixture_sha256"] = json!(digest(&directory.join("manifest.json"))?);
            expected["observation"] = observations(&catalog, r, &m, &bytes)?;
            count += 1;
        }
        if &expected != row {
            return Err(format!("matrix mismatch for {}", r.variant).into());
        }
    }
    if !entries.is_empty() {
        return Err("unexpected routes".into());
    }
    println!("Verified {count} attempts across {} entries", routes.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn application_errors_do_not_establish_payload_compatibility() {
        let error = json!({"retCode":10006,"result":{"list":[{}]}});
        assert!(refusal(&error));
        assert_eq!(rest(Exchange::Bybit, &error), "unconfirmed");
        assert!(refusal(&json!({"error":{"message":"Access denied"}})));
        assert_eq!(
            rest(Exchange::Bitget, &json!({"code":"00000","data":[]})),
            "empty"
        );
        assert_eq!(
            rest(Exchange::Okx, &json!({"code":"0","data":[{"px":"1"}]})),
            "records"
        );
    }
}
