//! Custom strategies: what the shared conformance kit does not cover.
#![cfg(feature = "custom")]

use appdimens::custom::{Axis, Condition, Curve, FontScale, Formula, Rule, ScalingStrategy, Settings, Strategies};
use appdimens::{Device, Dimens, Metrics};

fn phone() -> Metrics {
    Metrics::new(360.0, 800.0).with_density(3.0).with_font_scale(1.5)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-5 * b.abs().max(1.0)
}

#[test]
fn code_and_text_agree() {
    let code = ScalingStrategy::from_value("code", |base, m| base * (m.smallest_width() / 360.0).powf(0.8)).unwrap();
    let text = ScalingStrategy::formula("base * pow(sw / 360, 0.8)").unwrap();
    let factor = ScalingStrategy::from_factor("factor", |m| (m.smallest_width() / 360.0).powf(0.8)).unwrap();
    for width in [200.0, 360.0, 411.4, 1000.0] {
        let d = Dimens::new(Metrics::new(width, 2000.0));
        assert!(close(d.cdp(16.0, &code), d.cdp(16.0, &text)));
        assert!(close(d.cdp(16.0, &factor), d.cdp(16.0, &text)));
    }
    assert_eq!(text.id(), "formula:base * pow(sw / 360, 0.8)");
}

#[test]
fn units_of_a_result() {
    let limited = Settings::new().font_scale(FontScale::Max(1.2));
    let s = ScalingStrategy::new("s", limited, []).unwrap();
    let r = s.resolve(&phone());
    assert!(close(r.dp(10.0), 12.0));
    assert!(close(r.px(10.0), 36.0));
    assert!(close(r.sp(10.0), 14.4));
    assert!(close(r.sp_px(10.0), 43.2));
    assert!(close(r.sp_unscaled(10.0) * 1.5, 14.4), "the toolkit multiplies by the scale of the system");
    let d = Dimens::new(phone());
    assert_eq!((d.cdp_px(10.0, &s), d.csp_px(10.0, &s)), (r.px(10.0), r.sp_px(10.0)));
}

/// The shortcut for formulas that only multiply `base` must not change any result.
#[test]
fn proportional_formulas_give_the_same() {
    let d = Dimens::new(phone());
    for (short, long) in [
        ("base", "base + 0"),
        ("-base", "0 - base"),
        ("base / 3 * 2", "base / 3 * 2 + 0"),
        ("2 * (base - base / 4)", "2 * (base - base / 4) + 0"),
        ("base * factor + base", "base * factor + base + 0"),
        ("sw > 300 ? base : base * 2", "(sw > 300 ? base : base * 2) + 0"),
        ("base ^ 2", "base * base"),
        ("base * base", "(base + 0) * base"),
        ("base > 10 ? base : 3", "(base > 10 ? base : 3) + 0"),
        ("!base", "!base + 0"),
        ("min(base, 12)", "min(base, 12) + 0"),
        ("1 / base", "1 / base + 0"),
        ("base + 1", "1 + base"),
        ("(phone ? base : 1) * 2", "(phone ? base : 1) * 2 + 0"),
    ] {
        let (a, b) = (ScalingStrategy::formula(short).unwrap(), ScalingStrategy::formula(long).unwrap());
        for base in [-7.5, 0.0, 1.0, 9.0, 16.0, 200.0] {
            let (a, b) = (d.cdp(base, &a), d.cdp(base, &b));
            assert!(close(a, b) || a == b, "{short} of {base}: {a} and {b}");
        }
    }
}

#[test]
fn only_the_chosen_side_counts_and_the_stack_stays_right() {
    let d = Dimens::new(phone());
    for (text, expected) in [
        ("1 + (1 ? 2 : 3) * 4", 9.0),
        ("1 + (0 ? 2 : 3) * 4", 13.0),
        ("(1 ? 0 ? 5 : 6 : 7) - 1", 5.0),
        ("min(9, 1 ? 4 : 5, 0 ? 1 : 8) + max(1, 2)", 6.0),
        ("clamp(1 ? 9 : 0, lerp(0, 4, 0.5), step(1, 2) * 6)", 6.0),
        ("0 ? ln(-1) : 7", 7.0),
        ("2 - -2 ^ 2 ^ 1 * 3", 14.0),
        ("5 > 3 == 0 || 1", f32::NAN),
    ] {
        match ScalingStrategy::formula(text) {
            Ok(s) => assert_eq!(d.cdp(1.0, &s), expected, "{text}"),
            Err(_) => assert!(expected.is_nan(), "{text}"),
        }
    }
}

/// On a small stack, like the one of a thread or of the main thread on Windows.
#[test]
fn hostile_text_is_refused_and_never_overflows() {
    let work = || {
        let nested = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
        assert!(Formula::parse(&nested(150)).is_ok());
        for text in [
            nested(100_000),
            "-".repeat(100_000) + "1",
            "!".repeat(100_000) + "1",
            "2^".repeat(100_000) + "1",
            "1?".repeat(100_000) + "1",
            "1?1:".repeat(100_000) + "1",
            "min(".repeat(100_000),
        ] {
            let error = Formula::parse(&text).unwrap_err().to_string();
            assert!(error.contains("nested too deeply"), "{error}");
        }
        // Long is fine, deep is not.
        assert!(Formula::parse(&("1+".repeat(100_000) + "1")).is_ok());
        let deep = "1+2*(".repeat(150) + "1" + &")".repeat(150);
        assert!(Formula::parse(&deep).unwrap_err().to_string().contains("too complex"));
        let fits = "1+(".repeat(150) + "1" + &")".repeat(150);
        let s = ScalingStrategy::formula(&fits).unwrap();
        assert_eq!(s.resolve(&Metrics::default()).dp(0.0), 151.0);

        for text in ["[".repeat(100_000), "{\"a\":".repeat(100_000)] {
            assert!(Strategies::new().load_json(&text).is_err());
        }
        let chain = |n: usize| {
            let items: Vec<String> = (0..n).map(|i| format!("{{\"id\":\"{i}\",\"extends\":\"{}\"}}", i + 1)).collect();
            format!("[{},{{\"id\":\"{n}\"}}]", items.join(","))
        };
        assert!(Strategies::new().load_json(&chain(50)).is_ok());
        assert!(Strategies::new().load_json(&chain(5_000)).unwrap_err().to_string().contains("too long"));
    };
    std::thread::Builder::new().stack_size(1024 * 1024).spawn(work).unwrap().join().unwrap();
}

#[test]
fn every_prefix_of_a_document_is_an_error() {
    let text = r#"{"version":1,"strategies":[{"id":"é\u00e9\ud83d\ude00","curve":{"type":"expression","expression":"sw / 3e2"}}]}"#;
    let mut strategies = Strategies::new();
    for (i, _) in text.char_indices() {
        assert!(strategies.load_json(&text[..i]).is_err(), "{}", &text[..i]);
    }
    strategies.load_json(text).unwrap();
    assert!(strategies.get("éé😀").is_some());
    for wrong in [
        r#"{"id":"\ud83d"}"#,
        r#"{"id":"\ud83dx"}"#,
        r#"{"id":"\ud83d\u0041"}"#,
        r#"{"id":"\udc00"}"#,
        r#"{"id":"\u00é"}"#,
        r#"{"id":"\x"}"#,
        "{\"id\":\"a\nb\"}",
        r#"{"id":"a","multiplier":01}"#,
        r#"{"id":"a","multiplier":1.}"#,
        r#"{"id":"a","multiplier":+1}"#,
        r#"{'id':'a'}"#,
        r#"{"id":"a",}"#,
    ] {
        assert!(strategies.load_json(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn loading_is_all_or_nothing() {
    let mut s = Strategies::new();
    s.load_json(r#"{"id":"old","multiplier":2}"#).unwrap();
    let error = s
        .load_json(r#"{"default":"new","strategies":[{"id":"new"},{"id":"old","multiplier":3},{"id":"bad","rules":[{"set":{"curve":"cubic"}}]}]}"#)
        .unwrap_err();
    assert!(error.to_string().starts_with("bad.rules[0].set.curve must be linear"), "{error}");
    assert!(s.get("new").is_none());
    assert_eq!(s.get("old").unwrap().resolve(&Metrics::default()).factor(), 2.0);
    assert_eq!(s.default_strategy().id(), "scaled");
}

#[test]
fn ids() {
    let mut s = Strategies::new();
    assert_eq!(s.built_in().count(), 13);
    assert_eq!(s.get("TABLETFRIENDLY").unwrap().id(), "tabletFriendly");
    assert!(s.set_default("nope").is_err());
    // A document may extend what an earlier one registered, and hide a built-in.
    s.load_json(r#"{"id":"mine","multiplier":3}"#).unwrap();
    s.load_json(r#"[{"id":"child","extends":"mine"},{"id":"power","extends":"scaled","multiplier":5}]"#).unwrap();
    assert_eq!(s.get("child").unwrap().resolve(&Metrics::default()).factor(), 3.0);
    assert_eq!(s.get("power").unwrap().resolve(&Metrics::default()).factor(), 5.0);
    s.set_default("child").unwrap();
    assert_eq!(s.default_strategy().id(), "child");
    assert!(s.unregister("child").is_some());
    assert_eq!(s.default_strategy().id(), "scaled", "the default is gone");
    s.unregister("power");
    assert_eq!(s.get("power").unwrap().resolve(&Metrics::default()).factor(), 1.0);
}

#[test]
fn what_is_built_in_code_can_be_written_and_read() {
    let large = Condition::new()
        .device(Device::Tablet)
        .device(Device::Desktop)
        .landscape(true)
        .smallest_width(600.0..1200.5)
        .aspect_ratio(..2.0)
        .multi_window(false);
    let curve = Curve::Breakpoints(vec![(600.0, 1.5), (300.0, 1.0)]);
    let parent = ScalingStrategy::new(
        "parent \"1\"\n",
        Settings::new()
            .reference(360.0, 640.0)
            .axis(Axis::Diagonal)
            .curve(curve)
            .multiplier(1.1)
            .clamp(0.5, 3.0)
            .value_clamp(4.0, 90.0)
            .aspect_ratio(true)
            .sensitivity(0.01)
            .font_scale(FontScale::Max(1.3))
            .ignore_multi_window(true),
        [Rule::new(large, Settings::new().curve(Curve::Logarithmic(0.3))).named("large")],
    )
    .unwrap();
    let formula = Formula::parse("max(scaled, base)").unwrap();
    let child = parent
        .extend(
            "child",
            Settings::new().formula(formula),
            [Rule::new(Condition::new(), Settings::new().multiplier(2.0))],
        )
        .unwrap();
    let mut s = Strategies::new();
    s.register(parent.clone());
    s.register(child.clone());
    let text = s.to_json().unwrap();
    let mut again = Strategies::new();
    again.load_json(&text).unwrap();
    assert_eq!(again.to_json().unwrap(), text);
    for m in [Metrics::new(411.0, 914.0), Metrics::new(1280.0, 800.0), phone().with_multi_window(true)] {
        for strategy in [&parent, &child] {
            let (a, b) = (strategy.resolve(&m), again.get(strategy.id()).unwrap().resolve(&m));
            assert_eq!((a.dp(16.0), a.sp(1.0), a.factor()), (b.dp(16.0), b.sp(1.0), b.factor()));
            assert!(a.applied_rules().eq(b.applied_rules()));
        }
    }
    let rules: Vec<String> = child.resolve(&Metrics::new(1280.0, 800.0)).applied_rules().collect();
    assert_eq!(rules, ["large", "#1"]);
    assert!(ScalingStrategy::from_factor("f", |_| 1.0).unwrap().to_json().is_err());
    assert!(ScalingStrategy::from_value("f", |v, _| v).unwrap().to_json().is_err());
}

#[test]
fn settings_are_checked() {
    let s = Settings::new;
    let bad: Vec<Settings> = vec![
        s().reference(0.0, 1.0),
        s().reference(f32::INFINITY, 1.0),
        s().multiplier(f32::NAN),
        s().sensitivity(f32::INFINITY),
        s().clamp(2.0, 1.0),
        s().min_factor(f32::NAN),
        s().min_value(-1.0),
        s().font_scale(FontScale::Max(0.0)),
        s().curve(Curve::Power(f32::NAN)),
        s().curve(Curve::Breakpoints(vec![])),
        s().curve(Curve::Breakpoints(vec![(-1.0, 1.0)])),
        s().curve(Curve::Expression(Formula::parse("base").unwrap())),
    ];
    for settings in bad {
        let shown = format!("{settings:?}");
        assert!(ScalingStrategy::new("s", settings.clone(), []).is_err(), "{shown}");
        assert!(ScalingStrategy::new("s", s(), [Rule::new(Condition::new(), settings)]).is_err(), "rule {shown}");
    }
    assert!(ScalingStrategy::new(" ", s(), []).is_err());
    let rule = Rule::new(Condition::new(), s().max_factor(0.5));
    assert!(ScalingStrategy::new("s", s().min_factor(1.0), [rule.clone()]).is_err(), "together they are reversed");
    // The same through inheritance: the rule is fine until the child raises the minimum.
    let parent = ScalingStrategy::new("s", s(), [rule]).unwrap();
    assert!(parent.extend("t", s().min_factor(1.0), []).is_err());
}

#[test]
fn a_broken_factor_is_reported_and_drawable() {
    let s = ScalingStrategy::from_factor("s", |_| f32::NAN).unwrap();
    let r = s.resolve(&phone());
    assert_eq!((r.is_finite(), r.dp(16.0)), (false, 16.0));
    assert!(r.explain().contains("not finite"));
    let unseen = Metrics::new(0.0, 0.0);
    for strategy in Strategies::new().built_in() {
        assert!(strategy.resolve(&unseen).dp(16.0).is_finite(), "{}", strategy.id());
    }
}

/// The edge of a rule must not depend on how 411.4 is rounded.
#[test]
fn rule_edges_are_exact() {
    let mut s = Strategies::new();
    s.load_json(r#"{"id":"s","rules":[{"when":{"width":{"min":411.4}},"set":{"multiplier":2}}],"curve":"constant"}"#)
        .unwrap();
    let s = s.get("s").unwrap();
    assert_eq!(s.resolve(&Metrics::new(411.4, 900.0)).factor(), 2.0);
    assert_eq!(s.resolve(&Metrics::new(411.39, 900.0)).factor(), 1.0);
    let formula = ScalingStrategy::formula("width >= 411.4 ? 2 : 1").unwrap();
    assert_eq!(formula.resolve(&Metrics::new(411.4, 900.0)).dp(0.0), 2.0);
}

#[test]
fn explain_and_axis() {
    let s = Strategies::new();
    let tablet = Metrics::new(1280.0, 800.0);
    let friendly = s.get("tabletFriendly").unwrap();
    let text = friendly.resolve(&tablet).explain();
    assert!(text.contains("tablet smallestWidth=800 / 300 -> Power(0.5)"), "{text}");
    assert!(text.ends_with("rules: large"), "{text}");
    let by_width = s.get("scaled").unwrap().with_axis(Axis::Width);
    assert!(close(by_width.resolve(&tablet).dp(3.0), 12.8));
}

#[test]
fn strategies_can_be_shared() {
    fn shareable<T: Send + Sync + Clone>() {}
    shareable::<Strategies>();
    shareable::<ScalingStrategy>();
}
