use super::*;
use serde::de::{self, Deserialize, Deserializer, Visitor};
use std::fmt;

// Reject duplicate members before Value would silently collapse them.
struct Unique;
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Unique)
    }
}
impl<'de> Visitor<'de> for Unique {
    type Value = Self;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unique JSON members")
    }
    fn visit_map<M: de::MapAccess<'de>>(self, mut map: M) -> Result<Self, M::Error> {
        let mut keys = std::collections::BTreeSet::new();
        while let Some(k) = map.next_key::<String>()? {
            if !keys.insert(k) {
                return Err(de::Error::custom("duplicate"));
            }
            map.next_value::<Unique>()?;
        }
        Ok(self)
    }
    fn visit_seq<S: de::SeqAccess<'de>>(self, mut seq: S) -> Result<Self, S::Error> {
        while seq.next_element::<Unique>()?.is_some() {}
        Ok(self)
    }
    fn visit_str<E>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_unit<E>(self) -> Result<Self, E> {
        Ok(self)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Acknowledged,
    Refused,
    Unresolved,
}
#[derive(Clone, Eq, PartialEq)]
pub struct ResultItem {
    pub outcome: Outcome,
    pub code: Option<String>,
    pub time_ms: Option<u64>,
    pub order_id: Option<String>,
}
#[derive(Clone, Eq, PartialEq)]
pub struct Report {
    pub code: Option<String>,
    pub timing: ReplyTime,
    /// Same index and length as the submitted actions.
    pub items: Vec<ResultItem>,
}
fn number(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}
fn code(v: &Value, okx: bool) -> Option<String> {
    if okx {
        let s = v.as_str()?;
        s.parse::<i64>()
            .ok()
            .filter(|n| n.to_string() == s)
            .map(|_| s.to_string())
    } else {
        Some(v.as_i64()?.to_string())
    }
}
// Bybit batch results carry their status in a separate, position-paired row.
fn has_okx_fields(row: &Value) -> bool {
    ["ordId", "clOrdId", "instId", "instIdCode", "sCode", "sMsg"]
        .iter()
        .any(|k| row.get(k).is_some())
}

impl Prepared<'_> {
    /// Retain before sending. Use this baseline after transport failure or cancellation.
    pub fn unresolved(&self) -> Report {
        let okx = match self.scope().environment {
            Environment::BybitDemo | Environment::BybitTestnet => false,
            Environment::OkxDemo => true,
        };
        let missing = ResultItem {
            outcome: Outcome::Unresolved,
            code: None,
            time_ms: None,
            order_id: None,
        };
        Report {
            code: None,
            timing: if okx {
                ReplyTime::Okx {
                    in_us: None,
                    out_us: None,
                }
            } else {
                ReplyTime::Bybit { time_ms: None }
            },
            items: vec![missing; self.targets.len()],
        }
    }
    /// Offline classification. For sockets require the outer request identifier.
    pub fn classify(&self, bytes: &[u8], request: Option<&str>) -> Report {
        let okx = match self.scope().environment {
            Environment::BybitDemo | Environment::BybitTestnet => false,
            Environment::OkxDemo => true,
        };
        let mut report = self.unresolved();
        if serde_json::from_slice::<Unique>(bytes).is_err() {
            return report;
        }
        let Ok(v) = serde_json::from_slice::<Value>(bytes) else {
            return report;
        };
        if !v.is_object()
            || self.ws != request.is_some()
            || v.get(if okx { "reqId" } else { "id" }).is_some()
            || if okx {
                ["retCode", "retExtInfo", "time", "header", "result"]
                    .iter()
                    .any(|k| v.get(k).is_some())
            } else {
                [
                    "code",
                    "inTime",
                    "outTime",
                    if self.ws { "result" } else { "data" },
                    if self.ws { "time" } else { "header" },
                ]
                .iter()
                .any(|k| v.get(k).is_some())
            }
            || !self.ws && ["id", "op", "reqId"].iter().any(|k| v.get(k).is_some())
            || self.ws && v.get("channel").is_some()
            || ["event", "topic", "arg", "req_id", "success"]
                .iter()
                .any(|k| v.get(k).is_some())
        {
            return report;
        }
        if self.ws
            && (v["op"] != self.op || v[if okx { "id" } else { "reqId" }].as_str() != request)
        {
            return report;
        }
        report.timing = if okx {
            ReplyTime::Okx {
                in_us: number(&v["inTime"]),
                out_us: number(&v["outTime"]),
            }
        } else {
            ReplyTime::Bybit {
                time_ms: number(if self.ws {
                    &v["header"]["Timenow"]
                } else {
                    &v["time"]
                }),
            }
        };
        report.code = code(&v[if okx { "code" } else { "retCode" }], okx);
        let envelope = report.code.as_deref();
        let ambiguous =
            |s: &str| marketforge_execution::is_indeterminate_code(self.scope().environment, s);
        let conflicting_summary =
            okx && envelope != Some("1") && v["msg"] == "All operations failed";
        let invalid_time = matches!(report.timing,ReplyTime::Okx{in_us:Some(start),out_us:Some(end)} if start>end)
            || if okx {
                ["inTime", "outTime"]
                    .iter()
                    .any(|k| v.get(k).is_some_and(|t| number(t).is_none()))
            } else if self.ws {
                v.get("header").is_some_and(|header| {
                    !header.is_object()
                        || header.get("Timenow").is_some_and(|t| number(t).is_none())
                })
            } else {
                v.get("time").is_some_and(|t| number(t).is_none())
            };
        let body = &v[if okx || self.ws { "data" } else { "result" }];
        let crossed_instrument = |row: &Value| {
            row.get("symbol")
                .is_some_and(|s| s != self.instrument.symbol)
                || row.get("category").is_some_and(|s| {
                    s != match self.instrument.category {
                        Category::Spot => "spot",
                        Category::Option => "option",
                        Category::Linear => "linear",
                        Category::Inverse => "inverse",
                    }
                })
        };
        // Container-level item evidence has no unambiguous batch slot.
        let misplaced = |container: &Value| {
            crossed_instrument(container)
                || has_okx_fields(container)
                || [
                    "orderId",
                    "orderLinkId",
                    "reqId",
                    "code",
                    "retCode",
                    "op",
                    "ts",
                ]
                .iter()
                .any(|k| container.get(k).is_some())
        };
        if !okx && (misplaced(&v["retExtInfo"]) || self.batch && misplaced(body)) {
            return report;
        }
        let status_list = v["retExtInfo"].get("list");
        let statuses = status_list.and_then(Value::as_array);
        let rows = if okx {
            body.as_array().map(Vec::as_slice)
        } else if self.batch {
            body["list"].as_array().map(Vec::as_slice)
        } else {
            if body.get("list").is_some() || status_list.is_some() {
                return report;
            }
            Some(std::slice::from_ref(body))
        };
        let Some(rows) = rows else { return report };
        if !self.batch && rows.len() != 1 {
            return report;
        }
        if self.batch && !okx && statuses.is_none_or(|s| s.len() != rows.len()) {
            return report;
        }
        for (index, target) in self.targets.iter().enumerate() {
            let (field, id) = match target {
                Target::Venue(id) => (if okx { "ordId" } else { "orderId" }, id),
                Target::Client(id) => (if okx { "clOrdId" } else { "orderLinkId" }, id),
            };
            let mut matches = rows.iter().enumerate().filter(|(_, r)| r[field] == *id);
            let Some((pos, row)) = matches.next() else {
                continue;
            };
            if matches.next().is_some()
                || ["code", "retCode", "list", "op", "retExtInfo"]
                    .iter()
                    .any(|k| row.get(k).is_some())
                || if okx {
                    ["orderId", "orderLinkId", "category", "symbol"]
                        .iter()
                        .any(|k| row.get(k).is_some())
                } else {
                    has_okx_fields(row)
                        || statuses.is_some_and(|entries| {
                            let status = &entries[pos];
                            has_okx_fields(status)
                                || ["ts", "reqId", "op", "retCode", "list", "retExtInfo"]
                                    .iter()
                                    .any(|k| status.get(k).is_some())
                                || ["orderId", "orderLinkId", "symbol", "category"].iter().any(
                                    |k| {
                                        status.get(k).is_some_and(|value| row.get(k) != Some(value))
                                    },
                                )
                        })
                }
                || row
                    .get("instId")
                    .is_some_and(|s| s != self.instrument.symbol)
                || row.get("instIdCode").is_some_and(|s| {
                    self.instrument_code.is_none() || s.as_u64() != self.instrument_code
                })
                || crossed_instrument(row)
                || match self.amendments[index] {
                    Some(id) => row["reqId"] != id,
                    None => row.get("reqId").is_some_and(|id| id != ""),
                }
            {
                continue;
            }
            let item = &mut report.items[index];
            item.code = if okx {
                code(&row["sCode"], true)
            } else if self.batch {
                statuses.and_then(|s| code(&s[pos]["code"], false))
            } else {
                report.code.clone()
            };
            item.time_ms = number(&row["ts"]);
            item.order_id = row[if okx { "ordId" } else { "orderId" }]
                .as_str()
                .filter(|id| venue_id(id, okx))
                .map(String::from);
            let (Some(top), Some(native)) = (envelope, item.code.as_deref()) else {
                continue;
            };
            if !okx && top != "0" && top != native
                || invalid_time
                || row.get("ts").is_some_and(|t| !okx || number(t).is_none())
                || ambiguous(top)
                || ambiguous(native)
                || top == "51412"
                || conflicting_summary
            {
                continue;
            }
            if item.order_id.as_ref().is_some_and(|id| {
                rows.iter()
                    .filter(|r| r[if okx { "ordId" } else { "orderId" }] == *id)
                    .count()
                    != 1
            }) {
                continue;
            }
            if native == "0" {
                if (top == "0" || okx && top == "2") && item.order_id.is_some() {
                    item.outcome = Outcome::Acknowledged
                }
            } else if (!okx || matches!(top, "1" | "2"))
                && (native != "51412"
                    || self.kind == Kind::Cancel
                        && v.get("msg").is_none_or(Value::is_string)
                        && row["sMsg"] == "The order has been triggered and can't be canceled."
                        && v["msg"]
                            .as_str()
                            .is_none_or(|s| s.is_empty() || s == "All operations failed"))
            {
                item.outcome = Outcome::Refused
            }
        }
        if okx
            && envelope == Some("2")
            && report
                .items
                .iter()
                .all(|i| i.outcome == report.items[0].outcome)
        {
            for item in &mut report.items {
                item.outcome = Outcome::Unresolved
            }
        }
        report
    }
}

#[cfg(all(test, any(feature = "http", feature = "websocket")))]
mod tests {
    use super::*;
    use crate::{Environment::*, sample::operation};
    use Outcome::*;
    #[test]
    fn g03_timeouts_and_conflicting_context() {
        for env in [BybitDemo, BybitTestnet] {
            let p = operation(env, false, true, 2);
            for (outer, inner) in [(0, 170007), (170007, 0), (170007, 123), (10001, 10002)] {
                let v = json!({"retCode":outer,"result":{"list":[{"orderLinkId":"L1","orderId":"42"}]},"retExtInfo":{"list":[{"code":inner}]}});
                let r = p.classify(v.to_string().as_bytes(), None);
                assert_eq!(r.items[0].outcome, Unresolved);
                assert_eq!(r.items[0].code, Some(inner.to_string()));
                assert_eq!(r.code, Some(outer.to_string()));
            }
        }
        let p = operation(OkxDemo, false, false, 2);
        for (message, summary, expected) in [
            (
                "Cancellation timed out, please try again later.",
                "",
                Unresolved,
            ),
            (
                "The order has been triggered and can't be canceled.",
                "",
                Refused,
            ),
            (
                "The order has been triggered and can't be canceled.",
                "timeout",
                Unresolved,
            ),
            ("", "", Unresolved),
        ] {
            let v = json!({"code":"1","msg":summary,"data":[{"clOrdId":"L1","sCode":"51412","sMsg":message}]});
            assert_eq!(
                p.classify(v.to_string().as_bytes(), None).items[0].outcome,
                expected
            );
        }
    }
    #[test]
    fn g03_malformed_clock_or_extra_single_result_cannot_acknowledge() {
        let p = operation(BybitTestnet, true, false, 2);
        let mut v = json!({"op":"order.cancel","reqId":"o1","retCode":0,
            "header":{"Timenow":"100"},"data":{"orderLinkId":"L1","orderId":"42"}});
        let classify = |v: &Value| p.classify(v.to_string().as_bytes(), Some("o1"));
        let good = classify(&v);
        assert_eq!(good.items[0].outcome, Acknowledged);
        assert_eq!(good.timing, ReplyTime::Bybit { time_ms: Some(100) });
        for header in [
            json!({"Timenow":false}),
            json!({"Timenow":"bad"}),
            json!([]),
        ] {
            v["header"] = header;
            let report = classify(&v);
            assert_eq!(report.items[0].outcome, Unresolved);
            assert_eq!(report.code.as_deref(), Some("0"));
        }
        let p = operation(OkxDemo, false, false, 2);
        let v = json!({"code":"0","data":[{"clOrdId":"L1","ordId":"42","sCode":"0"},
            {"clOrdId":"another","ordId":"43","sCode":"0"}]});
        assert_eq!(
            p.classify(v.to_string().as_bytes(), None).items[0].outcome,
            Unresolved
        );
    }

    #[test]
    fn g03_wrong_instrument_and_control_collisions() {
        let p = operation(OkxDemo, true, false, 2);
        let mut v = json!({"id":"o1","op":"cancel-order","code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0","instIdCode":42}]});
        let outcome = |v: &Value| p.classify(v.to_string().as_bytes(), Some("o1")).items[0].outcome;
        assert_eq!(outcome(&v), Acknowledged);
        for (k, value) in [
            ("event", "subscribe"),
            ("topic", "orders"),
            ("reqId", "o1"),
            ("op", "order"),
            ("id", "o2"),
        ] {
            let mut wrong = v.clone();
            wrong[k] = json!(value);
            assert_eq!(outcome(&wrong), Unresolved);
        }
        v["data"][0]["instIdCode"] = json!(43);
        assert_eq!(outcome(&v), Unresolved);
        v["data"][0]["instIdCode"] = json!(42);
        v["data"][0]["instId"] = json!("ETH-USDT");
        assert_eq!(outcome(&v), Unresolved);
    }
    #[test]
    fn g03_reconcile_by_target_without_positional_guessing() {
        let p = operation(OkxDemo, false, true, 0);
        let good = json!({"ordId":"42","clOrdId":"L1","sCode":"0","ts":"1"});
        let bad = json!({"clOrdId":"L2","sCode":"51000"});
        for (data, code, expected) in [
            (json!([bad, good]), "2", [Acknowledged, Refused]),
            (json!([good]), "0", [Acknowledged, Unresolved]),
            (json!([]), "0", [Unresolved, Unresolved]),
            (json!([good, good, bad]), "2", [Unresolved, Refused]),
            (json!([good, bad]), "0", [Acknowledged, Unresolved]),
            (json!([good, bad]), "1", [Unresolved, Refused]),
            (
                json!([{"clOrdId":"other","sCode":"0","ordId":"42"}]),
                "0",
                [Unresolved, Unresolved],
            ),
        ] {
            let v = json!({"data":data,"code":code,"inTime":"2","outTime":"3"});
            let report = p.classify(v.to_string().as_bytes(), None);
            assert_eq!(
                report.items.iter().map(|i| i.outcome).collect::<Vec<_>>(),
                expected
            );
            assert_eq!(
                report.timing,
                ReplyTime::Okx {
                    in_us: Some(2),
                    out_us: Some(3)
                }
            );
        }
        for bytes in [
            r#"{"code":"1","code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]}"#,
            r#"{"code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0","sCode":"1"}]}"#,
            "[]",
        ] {
            assert!(
                p.classify(bytes.as_bytes(), None)
                    .items
                    .iter()
                    .all(|i| i.outcome == Unresolved)
            );
        }
    }

    #[test]
    fn mixed_venue_clocks_and_item_families_never_acknowledge() {
        for env in [BybitDemo, BybitTestnet] {
            let p = operation(env, false, false, 2);
            let bybit = json!({"retCode":0,"result":{"orderLinkId":"L1","orderId":"42"}});
            let outcome = |v: &Value| p.classify(v.to_string().as_bytes(), None).items[0].outcome;
            assert_eq!(outcome(&bybit), Acknowledged);
            for field in ["inTime", "outTime", "header", "data"] {
                let mut v = bybit.clone();
                v[field] = json!("1");
                assert_eq!(outcome(&v), Unresolved);
            }
            let mut v = bybit;
            v["result"]["sCode"] = json!("1");
            assert_eq!(outcome(&v), Unresolved);
        }
        let p = operation(OkxDemo, true, false, 2);
        let mut v = json!({"id":"o1","op":p.endpoint(),"code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]});
        let outcome = |v: &Value| p.classify(v.to_string().as_bytes(), Some("o1")).items[0].outcome;
        assert_eq!(outcome(&v), Acknowledged);
        for field in ["time", "header", "result", "retExtInfo"] {
            let mut crossed = v.clone();
            crossed[field] = json!("1");
            assert_eq!(outcome(&crossed), Unresolved);
        }
        let mut amendment = v.clone();
        amendment["data"][0]["reqId"] = json!("amend42");
        assert_eq!(outcome(&amendment), Unresolved);
        amendment["data"][0]["reqId"] = json!("");
        assert_eq!(outcome(&amendment), Acknowledged);
        let mut wrong_op = v.clone();
        wrong_op["op"] = json!("order");
        assert_eq!(outcome(&wrong_op), Unresolved);
        v["data"][0]["orderId"] = json!("42");
        assert_eq!(outcome(&v), Unresolved);
    }

    #[test]
    fn bybit_single_cannot_ignore_batch_evidence() {
        for (env, ws) in [
            (BybitDemo, false),
            (BybitTestnet, false),
            (BybitTestnet, true),
        ] {
            let p = operation(env, ws, false, 0);
            let request = ws.then_some("o1");
            let body = if ws { "data" } else { "result" };
            let mut good = json!({"retCode":0,"retExtInfo":{}});
            good[body] = json!({"orderLinkId":"L1","orderId":"42"});
            if ws {
                good["reqId"] = json!("o1");
                good["op"] = json!(p.endpoint());
            }
            let outcome =
                |v: &Value| p.classify(v.to_string().as_bytes(), request).items[0].outcome;
            assert_eq!(outcome(&good), Acknowledged);
            for section in [body, "retExtInfo"] {
                let mut mixed = good.clone();
                mixed[section]["list"] = json!([{"code":170146}]);
                assert_eq!(outcome(&mixed), Unresolved);
            }
        }
    }

    #[test]
    fn bybit_batch_checks_the_status_paired_with_each_result() {
        let p = operation(BybitTestnet, false, true, 0);
        let mut v = json!({"retCode":0,"result":{"list":[
            {"orderLinkId":"L2","orderId":"43"},{"orderLinkId":"L1","orderId":"42"}
        ]},"retExtInfo":{"list":[{"code":0},{"code":0}]}});
        for status in [
            json!({"code":0,"sCode":"50004"}),
            json!({"code":10001,"ordId":"42"}),
            json!({"code":0,"orderLinkId":"L2"}),
            json!({"code":0,"orderId":"43"}),
            json!({"code":10016}),
            json!({"code":10019}),
        ] {
            v["retExtInfo"]["list"][1] = status;
            let report = p.classify(v.to_string().as_bytes(), None);
            assert_eq!(report.items[0].outcome, Unresolved);
            assert_eq!(report.items[1].outcome, Acknowledged);
        }
        v["retExtInfo"]["list"][1] = json!({"code":0,"orderLinkId":"L1","orderId":"42"});
        assert_eq!(
            p.classify(v.to_string().as_bytes(), None).items[0].outcome,
            Acknowledged
        );
        v["result"]["orderId"] = json!("99");
        assert!(
            p.classify(v.to_string().as_bytes(), None)
                .items
                .iter()
                .all(|i| i.outcome == Unresolved)
        );
    }

    #[test]
    fn bybit_misplaced_decisions_never_override_paired_status() {
        let p = operation(BybitTestnet, false, true, 0);
        let good = json!({"retCode":0,"result":{"list":[
            {"orderLinkId":"L2","orderId":"43"},{"orderLinkId":"L1","orderId":"42"}
        ]},"retExtInfo":{"list":[{"code":0},{"code":0}]}});
        for (section, field, value) in [
            ("retExtInfo", "reqId", json!("amend42")),
            ("retExtInfo", "retCode", json!(10019)),
            ("result", "code", json!(10019)),
            ("result", "list", json!([])),
        ] {
            let mut mixed = good.clone();
            mixed[section]["list"][1][field] = value;
            let report = p.classify(mixed.to_string().as_bytes(), None);
            assert_eq!(report.items[0].outcome, Unresolved);
            assert_eq!(report.items[1].outcome, Acknowledged);
        }
        for (section, field) in [
            ("result", "sCode"),
            ("result", "ordId"),
            ("retExtInfo", "orderId"),
        ] {
            let mut mixed = good.clone();
            mixed[section][field] = json!("42");
            assert!(
                p.classify(mixed.to_string().as_bytes(), None)
                    .items
                    .iter()
                    .all(|i| i.outcome == Unresolved)
            );
        }
        let single = operation(BybitDemo, false, false, 0);
        let mixed = json!({"retCode":0,"result":{"orderLinkId":"L1","orderId":"42","code":10019}});
        assert_eq!(
            single.classify(mixed.to_string().as_bytes(), None).items[0].outcome,
            Unresolved
        );
    }

    #[test]
    fn bybit_batch_containers_must_match_the_instrument() {
        for ws in [false, true] {
            let p = operation(BybitTestnet, ws, true, 0);
            let section = if ws { "data" } else { "result" };
            let mut good = json!({"retCode":0,"retExtInfo":{"list":[{"code":0},{"code":0}]}});
            good[section] = json!({"category":"linear","symbol":"BTCUSDT","list":[
                {"orderLinkId":"L2","orderId":"43"},{"orderLinkId":"L1","orderId":"42"}
            ]});
            if ws {
                good["op"] = json!(p.endpoint());
                good["reqId"] = json!("o1");
            }
            let classify = |v: &Value| p.classify(v.to_string().as_bytes(), ws.then_some("o1"));
            assert!(
                classify(&good)
                    .items
                    .iter()
                    .all(|i| i.outcome == Acknowledged)
            );
            for container in [section, "retExtInfo"] {
                for (field, wrong) in [("category", "spot"), ("symbol", "OTHER")] {
                    let mut bad = good.clone();
                    bad[container][field] = json!(wrong);
                    assert!(classify(&bad).items.iter().all(|i| i.outcome == Unresolved));
                }
            }
        }
    }

    #[test]
    fn okx_mixed_result_cannot_confirm_all_failed_summary() {
        let p = operation(OkxDemo, false, true, 2);
        let mut v = json!({"code":"2","msg":"All operations failed","data":[
            {"clOrdId":"L1","sCode":"51412","sMsg":"The order has been triggered and can't be canceled."},
            {"clOrdId":"L2","ordId":"42","sCode":"0"}
        ]});
        let classify = |v: &Value| p.classify(v.to_string().as_bytes(), None);
        assert!(classify(&v).items.iter().all(|i| i.outcome == Unresolved));
        v["msg"] = json!("");
        assert_eq!(classify(&v).items[0].outcome, Refused);
    }

    #[tokio::test(start_paused = true)]
    async fn reservations_are_scoped_to_account_environment_and_operation() {
        let mut budget = Budget::default();
        let cancel = operation(BybitTestnet, true, false, 2);
        for _ in 0..20 {
            budget.reserve_order(&cancel).unwrap();
        }
        assert_eq!(budget.reserve_order(&cancel), Err(Error::Quota));
        let mut other = operation(BybitTestnet, false, false, 2);
        other.instrument.account.id = "bob";
        budget.reserve_order(&other).unwrap();
        budget
            .reserve_order(&operation(BybitTestnet, false, false, 1))
            .unwrap();
        budget
            .reserve_order(&operation(BybitDemo, false, false, 2))
            .unwrap();
        budget
            .reserve_order(&operation(OkxDemo, true, false, 2))
            .unwrap();
        assert_eq!(budget.reserve_order(&cancel), Err(Error::Quota));
        assert_eq!(budget.orders.len(), 24);
    }
}
