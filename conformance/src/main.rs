//! Answers the conformance kit of the family:
//!
//! ```text
//! cargo build --release -p appdimens-conformance
//! python3 ../appdimens/conformance/run.py -- target/release/appdimens-conformance
//! ```
//!
//! Every answer comes from the public API. Nothing is computed here.

use std::collections::HashMap;
use std::error::Error;
use std::fmt::Write as _;

use appdimens::custom::{ScalingStrategy, Strategies};
use appdimens::units::{self, Unit};
use appdimens::{Device, Dimens, Inverter, Kind, Metrics, Qualifier, ResizeRange, Strategy, Token};
use serde_json::{json, Value};

type Answer = Result<Value, Box<dyn Error>>;

fn number(of: &Value, name: &str) -> f32 {
    of[name].as_f64().unwrap_or_else(|| panic!("{name} is not a number")) as f32
}

fn text<'a>(of: &'a Value, name: &str) -> &'a str {
    of[name].as_str().unwrap_or_else(|| panic!("{name} is not a text"))
}

fn flag(of: &Value, name: &str) -> bool {
    of[name].as_bool().unwrap_or_else(|| panic!("{name} is not a boolean"))
}

fn metrics(s: &Value) -> Metrics {
    Metrics::new(number(s, "width"), number(s, "height"))
        .with_smallest_width(number(s, "smallestWidth"))
        .with_density(number(s, "density"))
        .with_font_scale(number(s, "fontScale"))
        .with_landscape(flag(s, "landscape"))
        .with_multi_window(flag(s, "multiWindow"))
        .with_device(Device::from_name(text(s, "device")).expect("device"))
}

fn strategy(name: &str) -> Strategy {
    Strategy::ALL.into_iter().find(|s| s.name() == name).expect("strategy")
}

fn inverter(name: &str) -> Inverter {
    match name {
        "DEFAULT" => Inverter::Default,
        "PH_TO_LW" => Inverter::PhToLw,
        "PW_TO_LH" => Inverter::PwToLh,
        "LH_TO_PW" => Inverter::LhToPw,
        "LW_TO_PH" => Inverter::LwToPh,
        "SW_TO_LH" => Inverter::SwToLh,
        "SW_TO_LW" => Inverter::SwToLw,
        "SW_TO_PH" => Inverter::SwToPh,
        "SW_TO_PW" => Inverter::SwToPw,
        _ => panic!("inverter {name}"),
    }
}

fn unit(name: &str) -> Unit {
    match name {
        "mm" => Unit::Mm,
        "cm" => Unit::Cm,
        "inch" => Unit::Inch,
        "dp" => Unit::Dp,
        _ => panic!("unit {name}"),
    }
}

fn answer(op: &str, c: &Value, documents: &mut HashMap<String, Strategies>) -> Answer {
    Ok(match op {
        "factor" => {
            let d = Dimens::new(metrics(&c["screen"]));
            let token = Token {
                strategy: strategy(text(c, "strategy")),
                qualifier: match text(c, "qualifier") {
                    "SMALL_WIDTH" => Qualifier::SmallWidth,
                    "HEIGHT" => Qualifier::Height,
                    _ => Qualifier::Width,
                },
                inverter: inverter(text(c, "inverter")),
                aspect_ratio: flag(c, "aspectRatio"),
                ignore_multi_window: flag(c, "ignoreMultiWindow"),
                ..Token::SDP
            };
            json!({"value": match c["sensitivity"].as_f64() {
                Some(k) if token.aspect_ratio => d.factor_with_sensitivity(token, k as f32),
                _ => d.factor(token),
            }})
        }
        "name" => {
            let d = Dimens::new(metrics(&c["screen"]));
            json!({"value": d.resolve(number(c, "base"), Token::parse(text(c, "name"))?)})
        }
        "size" => {
            let d = Dimens::new(metrics(&c["screen"]));
            let kind = match text(c, "kind") {
                "dp" => Kind::Dp,
                "sp" => Kind::Sp,
                _ => Kind::Em,
            };
            let token = Token { strategy: strategy(text(c, "strategy")), kind, px: flag(c, "px"), ..Token::SDP };
            json!({"value": d.resolve(number(c, "base"), token)})
        }
        "space" => {
            let d = Dimens::new(metrics(&c["screen"]));
            let percent = number(c, "percent");
            json!({"value": match text(c, "axis") {
                "SMALL_WIDTH" => d.space_sw(percent),
                "HEIGHT" => d.space_h(percent),
                _ => d.space_w(percent),
            }})
        }
        "unit" | "radius" => {
            let m = Metrics::new(300.0, 533.0)
                .with_density(number(c, "density"))
                .with_font_scale(number(c, "fontScale"))
                .with_ppi(number(c, "ppi"));
            let convert = match (op, c["to"].as_str(), c["from"].as_str()) {
                ("unit", Some("dp"), _) => units::to_dp,
                ("unit", Some("px"), _) => units::to_px,
                ("unit", _, _) => units::to_sp,
                (_, _, Some("diameter")) => units::radius,
                _ => units::radius_from_circumference,
            };
            json!({"value": convert(number(c, "value"), unit(text(c, "unit")), &m)})
        }
        "resize" | "resizeSteps" => {
            let range = ResizeRange::new(number(c, "min"), number(c, "max"), number(c, "step"));
            if op == "resize" {
                let limit = number(c, "limit");
                json!({"value": range.largest(|size| size <= limit).unwrap_or(0.0)})
            } else {
                json!({"count": range.len(), "first": range.get(0), "last": range.get(range.len() - 1)})
            }
        }
        "expression" => match ScalingStrategy::formula(text(c, "formula")) {
            Err(_) => json!({"error": true}),
            Ok(strategy) => {
                let value = Dimens::new(metrics(&c["screen"])).cdp(number(c, "base"), &strategy);
                if value.is_finite() {
                    json!({"value": value})
                } else {
                    json!({"nonFinite": true})
                }
            }
        },
        "document" => json!({"accepted": Strategies::new().load_json(text(c, "document")).is_ok()}),
        "custom" => {
            let document = text(c, "document");
            if !documents.contains_key(document) {
                let mut strategies = Strategies::new();
                strategies.load_json(document)?;
                // Writing and reading again must not change a single answer.
                let mut again = Strategies::new();
                again.load_json(&strategies.to_json()?)?;
                documents.insert(document.to_owned(), again);
            }
            let strategy = documents[document].get(text(c, "strategy")).ok_or("no such strategy")?;
            let resolved = strategy.resolve(&metrics(&c["screen"]));
            let base = number(c, "base");
            let rules: Vec<String> = resolved.applied_rules().collect();
            json!({"factor": resolved.factor(), "dp": resolved.dp(base), "spDp": resolved.sp(base), "rules": rules})
        }
        _ => json!({"unsupported": op}),
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(requests), Some(answers)) = (arguments.next(), arguments.next()) else {
        return Err("usage: appdimens-conformance <requests.jsonl> <answers.jsonl>".into());
    };
    let mut documents = HashMap::new();
    let mut out = String::new();
    for line in std::fs::read_to_string(requests)?.lines().filter(|line| !line.trim().is_empty()) {
        let request: Value = serde_json::from_str(line)?;
        let id = &request["id"];
        let mut result =
            answer(text(&request, "op"), &request["in"], &mut documents).map_err(|error| format!("{id}: {error}"))?;
        result["id"] = id.clone();
        writeln!(out, "{result}")?;
    }
    std::fs::write(answers, out)?;
    Ok(())
}
