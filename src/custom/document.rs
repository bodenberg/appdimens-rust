use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::engine::ScalingStrategy;
use super::formula::Formula;
use super::json::{self, Object, Value};
use super::settings::{Axis, Condition, Curve, FontScale, Limits, Range, Rule, Settings, Transform};
use super::{CustomError, Result};
use crate::strategy::{BASE_HEIGHT, BASE_WIDTH};
use crate::Device;

/// The built-in strategies and then the presets, in the format of the documents.
const KNOWN: &str = r#"[
{"id":"scaled"},
{"id":"power","curve":"power"},
{"id":"logarithmic","curve":"logarithmic"},
{"id":"interpolated","curve":"interpolated"},
{"id":"diagonal","axis":"diagonal"},
{"id":"perimeter","axis":"perimeter"},
{"id":"fixed","curve":"constant"},
{"id":"tabletFriendly","clamp":{"max":1.8},"rules":[{"name":"large","when":{"device":["tablet","desktop"]},"set":{"curve":{"type":"power","exponent":0.5}}}]},
{"id":"compactFirst","reference":{"width":360,"height":640},"curve":"interpolated","clamp":{"min":0.9,"max":1.4}},
{"id":"tvSafe","rules":[{"name":"tv","when":{"device":"tv"},"set":{"axis":"height","reference":{"width":960,"height":540},"clamp":{"min":1,"max":2}}}]},
{"id":"wearable","rules":[{"name":"watch","when":{"device":"watch"},"set":{"axis":"min","reference":{"width":192,"height":192},"clamp":{"min":0.85,"max":1.15}}}]},
{"id":"gameHud","axis":"min","curve":{"type":"power","exponent":0.85},"aspectRatio":true,"clamp":{"min":0.75,"max":2.5},"fontScale":"ignore"},
{"id":"readableText","curve":"logarithmic","fontScale":{"max":1.3}}
]"#;

/// How many strategies may extend one another in a row.
const MAX_ANCESTORS: usize = 64;

/// Strategies by id: yours, the built-in ones and the presets.
///
/// ```
/// use appdimens::custom::Strategies;
/// use appdimens::{Dimens, Metrics};
///
/// let mut strategies = Strategies::new();
/// strategies.load_json(r#"{
///     "version": 1,
///     "default": "brand",
///     "strategies": [
///         { "id": "brand", "curve": { "type": "power", "exponent": 0.8 }, "clamp": { "max": 1.6 } },
///         { "id": "title", "extends": "brand", "fontScale": { "max": 1.3 } }
///     ]
/// }"#)?;
///
/// let d = Dimens::new(Metrics::new(800.0, 1280.0));
/// let title = strategies.get("title").expect("it is in the document");
/// assert_eq!(d.csp(20.0, title), 32.0);
/// assert_eq!(strategies.default_strategy().id(), "brand");
/// # Ok::<(), appdimens::custom::CustomError>(())
/// ```
///
/// The built-in ids are `scaled` `power` `logarithmic` `interpolated` `diagonal` `perimeter` `fixed`, and the presets
/// `tabletFriendly` `compactFirst` `tvSafe` `wearable` `gameHud` `readableText`. A strategy of yours with the same id
/// hides them.
///
/// There is no global registry. Keep one of these where your theme lives.
#[derive(Clone, Debug)]
pub struct Strategies {
    known: Vec<ScalingStrategy>,
    own: BTreeMap<String, ScalingStrategy>,
    default: Option<String>,
}

impl Default for Strategies {
    fn default() -> Self {
        Strategies::new()
    }
}

impl Strategies {
    /// Only the built-in strategies and the presets.
    pub fn new() -> Self {
        let mut empty = Strategies { known: Vec::new(), own: BTreeMap::new(), default: None };
        // The text is a constant of this crate and a test reads it.
        let (known, _) = empty.decode(KNOWN).expect("the presets are valid");
        empty.known = known;
        empty
    }

    /// Adds the strategies of a document and uses its `default`, when it has one.
    ///
    /// Either everything is valid or nothing changes and the error says where the problem is. The format is described
    /// in the [guide](https://github.com/bodenberg/appdimens-rust/blob/main/docs/CUSTOM.md#json).
    pub fn load_json(&mut self, text: &str) -> Result<()> {
        let (strategies, default) = self.decode(text)?;
        if let Some(id) = &default {
            if !strategies.iter().any(|s| s.id() == id) && self.get(id).is_none() {
                return Err(CustomError::new(format!("default: there is no strategy {id:?}")));
            }
        }
        for strategy in strategies {
            self.register(strategy);
        }
        if default.is_some() {
            self.default = default;
        }
        Ok(())
    }

    /// Adds one strategy, in the place of another with the same id.
    pub fn register(&mut self, strategy: ScalingStrategy) {
        self.own.insert(strategy.id().to_owned(), strategy);
    }

    /// Takes out a strategy of yours.
    pub fn unregister(&mut self, id: &str) -> Option<ScalingStrategy> {
        self.own.remove(id)
    }

    /// The strategy with this id. The built-in ids and the presets ignore case.
    pub fn get(&self, id: &str) -> Option<&ScalingStrategy> {
        self.own.get(id).or_else(|| self.known.iter().find(|s| s.id().eq_ignore_ascii_case(id)))
    }

    /// Your strategies, by id.
    pub fn iter(&self) -> impl Iterator<Item = &ScalingStrategy> {
        self.own.values()
    }

    /// The built-in strategies and the presets.
    pub fn built_in(&self) -> impl Iterator<Item = &ScalingStrategy> {
        self.known.iter()
    }

    /// The strategy to use when nobody names one: the one chosen, or `scaled`.
    pub fn default_strategy(&self) -> &ScalingStrategy {
        // `scaled` is the first one known.
        self.default.as_deref().and_then(|id| self.get(id)).unwrap_or(&self.known[0])
    }

    /// Chooses the default strategy.
    pub fn set_default(&mut self, id: &str) -> Result<()> {
        if self.get(id).is_none() {
            return Err(CustomError::new(format!("there is no strategy {id:?}")));
        }
        self.default = Some(id.to_owned());
        Ok(())
    }

    /// Your strategies as a document for any library of the family. It fails when a part is a function.
    pub fn to_json(&self) -> Result<String> {
        let mut out = String::new();
        let mut root = Object::new(&mut out);
        root.number("version", Some(1.0));
        if let Some(default) = &self.default {
            root.text("default", default);
        }
        let list = root.field("strategies");
        list.push('[');
        for (i, strategy) in self.iter().enumerate() {
            if i > 0 {
                list.push(',');
            }
            write_strategy(list, strategy)?;
        }
        list.push(']');
        root.end();
        Ok(out)
    }

    /// Reads a document without changing anything.
    fn decode(&self, text: &str) -> Result<(Vec<ScalingStrategy>, Option<String>)> {
        let root = json::parse(text)?;
        let mut default = None;
        let items = match &root {
            Value::Array(items) => items.as_slice(),
            Value::Object(_) => match root.field("strategies") {
                None => core::slice::from_ref(&root),
                Some(list) => {
                    if let Some(Value::Number(version)) = root.field("version") {
                        if *version >= 2.0 {
                            return Err(CustomError::new(format!("version {version} is newer than this library")));
                        }
                    }
                    default = root.get("default").and_then(Value::as_text).map(str::to_owned);
                    array(list, "strategies")?
                }
            },
            _ => return Err(CustomError::new("a document is an object or an array")),
        };

        let mut position = BTreeMap::new();
        for (i, item) in items.iter().enumerate() {
            let path = format!("strategies[{i}]");
            object(item, &path)?;
            let id = item.get("id").and_then(Value::as_text);
            let id = id.ok_or_else(|| CustomError::new(format!("{path}: it needs a text \"id\"")))?;
            if position.insert(id, i).is_some() {
                return Err(CustomError::new(format!("{path}: the id {id:?} is repeated")));
            }
        }

        let mut done: Vec<Option<ScalingStrategy>> = Vec::new();
        done.resize_with(items.len(), || None);
        for first in 0..items.len() {
            // From the strategy up to the first ancestor that is ready, and then down again.
            let mut chain = Vec::new();
            let mut next = Some(first);
            while let Some(i) = next.filter(|&i| done[i].is_none()) {
                if chain.contains(&i) {
                    return Err(CustomError::new(format!("strategies[{i}]: \"extends\" goes around in a circle")));
                }
                chain.push(i);
                if chain.len() > MAX_ANCESTORS {
                    return Err(CustomError::new(format!("strategies[{first}]: \"extends\" is too long")));
                }
                next = parent_id(&items[i]).and_then(|id| position.get(id).copied());
            }
            for &i in chain.iter().rev() {
                let parent = match parent_id(&items[i]) {
                    None => None,
                    Some(id) => {
                        let sibling = position.get(id).and_then(|&p| done[p].as_ref());
                        let found = sibling.or_else(|| self.get(id));
                        Some(found.ok_or_else(|| {
                            CustomError::new(format!("strategies[{i}]: it extends {id:?}, which does not exist"))
                        })?)
                    }
                };
                done[i] = Some(read_strategy(&items[i], parent)?);
            }
        }
        Ok((done.into_iter().flatten().collect(), default))
    }
}

fn parent_id(item: &Value) -> Option<&str> {
    item.get("extends").and_then(Value::as_text)
}

fn wrong(path: &str, expected: &str) -> CustomError {
    CustomError::new(format!("{path} must be {expected}"))
}

fn object<'a>(value: &'a Value, path: &str) -> Result<&'a Value> {
    match value {
        Value::Object(_) => Ok(value),
        _ => Err(wrong(path, "an object")),
    }
}

fn array<'a>(value: &'a Value, path: &str) -> Result<&'a [Value]> {
    match value {
        Value::Array(items) => Ok(items),
        _ => Err(wrong(path, "an array")),
    }
}

/// A field and its path, for the errors.
struct Field<'a> {
    value: &'a Value,
    path: String,
}

fn field<'a>(of: &'a Value, path: &str, name: &str) -> Option<Field<'a>> {
    of.get(name).map(|value| Field { value, path: format!("{path}.{name}") })
}

fn number(of: &Value, path: &str, name: &str) -> Result<Option<f32>> {
    match field(of, path, name) {
        None => Ok(None),
        Some(Field { value: Value::Number(v), .. }) => Ok(Some(*v)),
        Some(f) => Err(wrong(&f.path, "a number")),
    }
}

fn boolean(of: &Value, path: &str, name: &str) -> Result<Option<bool>> {
    match field(of, path, name) {
        None => Ok(None),
        Some(Field { value: Value::Bool(v), .. }) => Ok(Some(*v)),
        Some(f) => Err(wrong(&f.path, "true or false")),
    }
}

fn limits(of: &Value, path: &str, name: &str) -> Result<Limits> {
    let Some(f) = field(of, path, name) else {
        return Ok(Limits::default());
    };
    object(f.value, &f.path)?;
    Ok(Limits { min: number(f.value, &f.path, "min")?, max: number(f.value, &f.path, "max")? })
}

fn read_strategy(item: &Value, parent: Option<&ScalingStrategy>) -> Result<ScalingStrategy> {
    let id = item.get("id").and_then(Value::as_text).unwrap_or_default().to_owned();
    let own = read_settings(item, &id)?;
    let mut rules = Vec::new();
    if let Some(list) = field(item, &id, "rules") {
        for (i, rule) in array(list.value, &list.path)?.iter().enumerate() {
            rules.push(read_rule(rule, &format!("{}[{i}]", list.path))?);
        }
    }
    let Some(parent) = parent else {
        return ScalingStrategy::build(id, own, Vec::new(), rules);
    };
    // An explicit null drops what the parent has.
    let mut inherited = parent.settings().clone();
    let dropped = |name| item.field(name) == Some(&Value::Null);
    if dropped("clamp") {
        inherited.clamp = Limits::default();
    }
    if dropped("valueClamp") {
        inherited.value_clamp = Limits::default();
    }
    if dropped("formula") {
        inherited.transform = None;
    }
    parent.child(id, own, rules, &inherited)
}

/// Fields of `reference`, `axis`, `extends`, `orientation` and `name` with a wrong type are ignored, as the reference
/// of the family does, so that a document loads here when it loads there.
fn read_settings(of: &Value, path: &str) -> Result<Settings> {
    let mut set = Settings::new();
    if let Some(Field { value: size @ Value::Object(_), path }) = field(of, path, "reference") {
        set.reference = Some((
            number(size, &path, "width")?.unwrap_or(BASE_WIDTH as f32),
            number(size, &path, "height")?.unwrap_or(BASE_HEIGHT as f32),
        ));
    }
    if let Some(Field { value: Value::Text(name), path }) = field(of, path, "axis") {
        let same = |axis: &Axis| axis.name().eq_ignore_ascii_case(name);
        let axis = Axis::ALL.into_iter().find(same);
        let axis = axis.or(name.eq_ignore_ascii_case("smallest_width").then_some(Axis::SmallestWidth));
        set.axis =
            Some(axis.ok_or_else(|| wrong(&path, "smallestWidth, width, height, min, max, diagonal or perimeter"))?);
    }
    if let Some(curve) = field(of, path, "curve") {
        set.curve = Some(read_curve(&curve)?);
    }
    set.multiplier = number(of, path, "multiplier")?;
    set.clamp = limits(of, path, "clamp")?;
    set.value_clamp = limits(of, path, "valueClamp")?;
    match field(of, path, "aspectRatio") {
        None => {}
        Some(Field { value: Value::Bool(on), .. }) => set.aspect_ratio = Some(*on),
        Some(Field { value: ratio @ Value::Object(_), path }) => {
            set.aspect_ratio = Some(boolean(ratio, &path, "enabled")?.unwrap_or(true));
            set.sensitivity = number(ratio, &path, "sensitivity")?;
        }
        Some(f) => return Err(wrong(&f.path, "true, false or an object")),
    }
    set.sensitivity = set.sensitivity.or(number(of, path, "sensitivity")?);
    if let Some(f) = field(of, path, "fontScale") {
        let max = match f.value {
            Value::Object(_) => number(f.value, &f.path, "max")?,
            _ => None,
        };
        set.font_scale = Some(match (f.value.as_text(), max) {
            (Some("follow"), _) => FontScale::Follow,
            (Some("ignore"), _) => FontScale::Ignore,
            (None, Some(max)) => FontScale::Max(max),
            _ => return Err(wrong(&f.path, "\"follow\", \"ignore\" or {\"max\": number}")),
        });
    }
    set.ignore_multi_window = boolean(of, path, "ignoreMultiWindow")?;
    if let Some(f) = field(of, path, "formula") {
        set.transform = Some(Transform::Text(read_formula(f.value, &f.path)?));
    }
    Ok(set)
}

fn read_formula(value: &Value, path: &str) -> Result<Formula> {
    let text = value.as_text().ok_or_else(|| wrong(path, "a text"))?;
    Formula::parse(text).map_err(|e| e.at(path))
}

fn read_curve(f: &Field<'_>) -> Result<Curve> {
    let (value, path) = (f.value, f.path.as_str());
    let kind = match value {
        Value::Text(kind) => kind.as_str(),
        Value::Object(_) => {
            value.get("type").and_then(Value::as_text).ok_or_else(|| wrong(path, "a curve with a type"))?
        }
        _ => return Err(wrong(path, "a name or an object")),
    };
    let or = |name: &str, default: f32| number(value, path, name).map(|v| v.unwrap_or(default));
    Ok(match kind {
        "linear" => Curve::Linear,
        "power" => Curve::Power(or("exponent", 0.75)?),
        "logarithmic" => Curve::Logarithmic(or("k", 0.4)?),
        "interpolated" => Curve::Interpolated(or("t", 0.5)?),
        "constant" => Curve::Constant(or("factor", 1.0)?),
        "expression" => {
            let f = field(value, path, "expression");
            let f = f.ok_or_else(|| wrong(path, "an expression with its text in \"expression\""))?;
            Curve::Expression(read_formula(f.value, &f.path)?)
        }
        "breakpoints" => {
            let list = field(value, path, "points");
            let list = list.ok_or_else(|| wrong(path, "breakpoints with a list of \"points\""))?;
            let mut points = Vec::new();
            for (i, point) in array(list.value, &list.path)?.iter().enumerate() {
                let path = format!("{}[{i}]", list.path);
                object(point, &path)?;
                match (number(point, &path, "at")?, number(point, &path, "factor")?) {
                    (Some(at), Some(factor)) => points.push((at, factor)),
                    _ => return Err(wrong(&path, "{\"at\": number, \"factor\": number}")),
                }
            }
            Curve::Breakpoints(points)
        }
        _ => {
            return Err(wrong(path, "linear, power, logarithmic, interpolated, constant, breakpoints or expression"));
        }
    })
}

fn read_rule(rule: &Value, path: &str) -> Result<Rule> {
    object(rule, path)?;
    let set = field(rule, path, "set").ok_or_else(|| wrong(path, "a rule with \"set\""))?;
    object(set.value, &set.path)?;
    let when = match field(rule, path, "when") {
        None => Condition::new(),
        Some(f) => read_condition(object(f.value, &f.path)?, &f.path)?,
    };
    let mut out = Rule::new(when, read_settings(set.value, &set.path)?);
    out.name = rule.get("name").and_then(Value::as_text).map(str::to_owned);
    Ok(out)
}

fn read_condition(of: &Value, path: &str) -> Result<Condition> {
    let range = |name| limits(of, path, name).map(|l| Range { min: l.min, max: l.max });
    let mut when = Condition {
        smallest_width: range("smallestWidth")?,
        width: range("width")?,
        height: range("height")?,
        aspect_ratio: range("aspectRatio")?,
        multi_window: boolean(of, path, "multiWindow")?,
        ..Condition::new()
    };
    if let Some(f) = field(of, path, "device") {
        let names = match f.value {
            Value::Array(names) => names.as_slice(),
            one => core::slice::from_ref(one),
        };
        let mut devices = 0;
        for name in names {
            let device = name.as_text().and_then(Device::from_name);
            let device = device
                .ok_or_else(|| wrong(&f.path, "phone, tablet, desktop, tv, watch, car or vr, or a list of them"))?;
            devices |= 1 << device as u8;
        }
        when.devices = Some(devices);
    }
    when.landscape = match field(of, path, "orientation") {
        Some(Field { value: Value::Text(name), path }) => match name.as_str() {
            "landscape" => Some(true),
            "portrait" => Some(false),
            _ => return Err(wrong(&path, "\"portrait\" or \"landscape\"")),
        },
        _ => None,
    };
    Ok(when)
}

pub(super) fn write_strategy(out: &mut String, strategy: &ScalingStrategy) -> Result<()> {
    let mut item = Object::new(out);
    item.text("id", strategy.id());
    write_settings(&mut item, strategy.settings()).map_err(|e| e.at(strategy.id()))?;
    for (i, rule) in strategy.rules().enumerate() {
        let list = item.list_item("rules", i);
        let mut part = Object::new(list);
        if let Some(name) = &rule.name {
            part.text("name", name);
        }
        write_condition(part.field("when"), &rule.when);
        let mut set = Object::new(part.field("set"));
        write_settings(&mut set, &rule.set).map_err(|e| e.at(strategy.id()))?;
        set.end();
        part.end();
    }
    if strategy.rules().next().is_some() {
        item.end_list();
    }
    item.end();
    Ok(())
}

fn write_settings(out: &mut Object<'_>, set: &Settings) -> Result<()> {
    if let Some((width, height)) = set.reference {
        write_numbers(out.field("reference"), [("width", Some(width)), ("height", Some(height))]);
    }
    if let Some(axis) = set.axis {
        out.text("axis", axis.name());
    }
    if let Some(curve) = &set.curve {
        write_curve(out.field("curve"), curve)?;
    }
    out.number("multiplier", set.multiplier);
    for (name, limits) in [("clamp", set.clamp), ("valueClamp", set.value_clamp)] {
        if limits != Limits::default() {
            write_numbers(out.field(name), [("min", limits.min), ("max", limits.max)]);
        }
    }
    if let Some(on) = set.aspect_ratio {
        out.field("aspectRatio").push_str(if on { "true" } else { "false" });
    }
    out.number("sensitivity", set.sensitivity);
    match set.font_scale {
        None => {}
        Some(FontScale::Follow) => out.text("fontScale", "follow"),
        Some(FontScale::Ignore) => out.text("fontScale", "ignore"),
        Some(FontScale::Max(max)) => write_numbers(out.field("fontScale"), [("max", Some(max))]),
    }
    if let Some(on) = set.ignore_multi_window {
        out.field("ignoreMultiWindow").push_str(if on { "true" } else { "false" });
    }
    match &set.transform {
        None => Ok(()),
        Some(Transform::Text(formula)) => {
            out.text("formula", formula.source());
            Ok(())
        }
        Some(Transform::Code(_)) => Err(CustomError::new("a function cannot be written to JSON")),
    }
}

fn write_numbers<const N: usize>(out: &mut String, fields: [(&str, Option<f32>); N]) {
    let mut item = Object::new(out);
    for (name, value) in fields {
        item.number(name, value);
    }
    item.end();
}

fn write_curve(out: &mut String, curve: &Curve) -> Result<()> {
    let mut item = Object::new(out);
    let (kind, number) = match curve {
        Curve::Linear => ("linear", None),
        Curve::Power(v) => ("power", Some(("exponent", v))),
        Curve::Logarithmic(v) => ("logarithmic", Some(("k", v))),
        Curve::Interpolated(v) => ("interpolated", Some(("t", v))),
        Curve::Constant(v) => ("constant", Some(("factor", v))),
        Curve::Breakpoints(_) => ("breakpoints", None),
        Curve::Expression(_) => ("expression", None),
        Curve::Code(_) => return Err(CustomError::new("a function cannot be written to JSON")),
    };
    item.text("type", kind);
    if let Some((name, value)) = number {
        item.number(name, Some(*value));
    }
    match curve {
        Curve::Breakpoints(points) => {
            for (i, &(at, factor)) in points.iter().enumerate() {
                write_numbers(item.list_item("points", i), [("at", Some(at)), ("factor", Some(factor))]);
            }
            item.end_list();
        }
        Curve::Expression(formula) => item.text("expression", formula.source()),
        _ => {}
    }
    item.end();
    Ok(())
}

fn write_condition(out: &mut String, when: &Condition) {
    let mut item = Object::new(out);
    if let Some(devices) = when.devices {
        let names = Device::ALL.into_iter().filter(|d| devices & (1 << *d as u8) != 0);
        let names: Vec<String> = names.map(|d| format!("\"{}\"", d.name())).collect();
        let list = item.field("device");
        list.push('[');
        list.push_str(&names.join(","));
        list.push(']');
    }
    if let Some(landscape) = when.landscape {
        item.text("orientation", if landscape { "landscape" } else { "portrait" });
    }
    for (name, range) in [
        ("smallestWidth", when.smallest_width),
        ("width", when.width),
        ("height", when.height),
        ("aspectRatio", when.aspect_ratio),
    ] {
        if range != Range::default() {
            write_numbers(item.field(name), [("min", range.min), ("max", range.max)]);
        }
    }
    if let Some(on) = when.multi_window {
        item.field("multiWindow").push_str(if on { "true" } else { "false" });
    }
    item.end();
}
