# Custom strategies

A custom strategy is your own rule for how sizes grow. The JSON document, the formula language and the presets are the
ones of the whole family, described in the
[hub](https://github.com/bodenberg/appdimens/blob/main/DOCS/CUSTOM.md). Everything here is in `appdimens::custom`
(feature `custom`, on by default).

| You want | Use |
|---|---|
| A factor from code | `ScalingStrategy::from_factor("id", \|m\| …)` |
| The final value from code | `ScalingStrategy::from_value("id", \|base, m\| …)` |
| A formula in text | `ScalingStrategy::formula("base * …")` |
| Limits, rules per device, font-scale policy | `ScalingStrategy::new("id", Settings::new()…, [rules])` |
| One file for every platform | `Strategies::load_json(text)` |

## From code

```rust
use appdimens::custom::{Condition, Curve, FontScale, Rule, ScalingStrategy, Settings};
use appdimens::{Device, Dimens, Metrics};

let d = Dimens::new(Metrics::new(800.0, 1280.0));

let product = ScalingStrategy::from_factor("product", |m| (m.width() / 360.0).clamp(0.85, 1.8))?;
assert_eq!(d.cdp(10.0, &product), 18.0);

let brand = ScalingStrategy::new(
    "brand",
    Settings::new()
        .reference(360.0, 640.0)
        .curve(Curve::Power(0.8))
        .clamp(0.85, 1.6)
        .font_scale(FontScale::Max(1.3)),
    [
        Rule::new(Condition::new().smallest_width(600.0..), Settings::new().curve(Curve::Logarithmic(0.4))).named("large"),
        Rule::new(Condition::new().device(Device::Tv), Settings::new().clamp(1.0, 2.0)).named("tv"),
    ],
)?;

d.cdp(16.0, &brand);    // layout
d.csp(16.0, &brand);    // text, with the font-scale policy of the strategy
d.cdp_px(16.0, &brand); // physical pixels

// For many values, resolve once per window. Each value is then one multiplication.
let sizes = brand.resolve(d.metrics());
let (padding, title) = (sizes.dp(16.0), sizes.sp(24.0));
println!("{}", sizes.explain()); // which rules applied and why the factor is what it is
# assert!(padding > 16.0 && title > 24.0);
# Ok::<(), appdimens::custom::CustomError>(())
```

Rules are read in order, and each one that matches changes only what it sets. A `Range` includes its start and not its
end, as in `600.0..840.0`.

`strategy.extend("id", settings, rules)` makes a new strategy on top of another one, and `with_axis` the same strategy
that follows another side.

A function from code must be pure: the same window must always give the same number. It cannot be written to JSON.

## Text formulas

```rust
use appdimens::custom::ScalingStrategy;
use appdimens::{Dimens, Metrics};

let hud = ScalingStrategy::formula("tv ? base * 1.5 : base * clamp(shortSide / 360, 0.8, 1.6)")?;
let d = Dimens::new(Metrics::new(411.0, 914.0));
assert!((d.cdp(16.0, &hud) - 18.27).abs() < 0.01);
# Ok::<(), appdimens::custom::CustomError>(())
```

| Names | Meaning |
|---|---|
| `base` | the value you pass, the 16 in `cdp(16.0, …)` |
| `scaled` `factor` | the result and the factor of the settings, before the formula |
| `sw` `width` `height` `shortSide` `longSide` `diagonal` `perimeter` `aspectRatio` | the window, in logical pixels |
| `ratio` `axis` `ref` `refWidth` `refHeight` | the measure that the strategy follows, its reference, and `axis / ref` |
| `density` `fontScale` | pixels per logical pixel, and the text size of the user |
| `phone` `tablet` `desktop` `tv` `watch` `car` `vr` `landscape` `portrait` `multiWindow` | 1 or 0 |
| `pi` `e` `true` `false` | constants |

| Functions | |
|---|---|
| one value | `sqrt` `exp` `ln` (or `log`) `log10` `log2` `abs` `sign` `floor` `ceil` `round` |
| more values | `pow(x, y)` `min(…)` `max(…)` `clamp(x, min, max)` `lerp(a, b, t)` `step(edge, x)` `smoothstep(a, b, x)` |

Operators, from the last to the first to act: `? :`, `||`, `&&`, `== !=`, `< <= > >=`, `+ -`, `* / %`, signs and `!`, `^`.

## JSON

```rust
use appdimens::custom::Strategies;
use appdimens::{Dimens, Metrics};

let mut strategies = Strategies::new();
strategies.load_json(r#"{
  "version": 1,
  "default": "brand",
  "strategies": [
    {
      "id": "brand",
      "reference": { "width": 360, "height": 640 },
      "axis": "smallestWidth",
      "curve": { "type": "power", "exponent": 0.8 },
      "clamp": { "min": 0.85, "max": 1.6 },
      "fontScale": { "max": 1.3 },
      "rules": [
        { "name": "large", "when": { "smallestWidth": { "min": 600 } }, "set": { "multiplier": 0.9 } }
      ]
    },
    { "id": "touch", "extends": "brand", "valueClamp": { "min": 44 } }
  ]
}"#)?;

let d = Dimens::new(Metrics::new(411.0, 914.0));
if let Some(touch) = strategies.get("touch") {
    assert_eq!(d.cdp(24.0, touch), 44.0);
}
d.cdp(16.0, strategies.default_strategy());
# Ok::<(), appdimens::custom::CustomError>(())
```

| Field | Values |
|---|---|
| `extends` | the id of another strategy, in the document, already loaded or built in |
| `reference` | `{ "width", "height" }` of the design. The default is 300 × 533 |
| `axis` | `smallestWidth` `width` `height` `min` `max` `diagonal` `perimeter` |
| `curve` | `"linear"`, `"power"`, … or an object with `type`: `power` (`exponent`), `logarithmic` (`k`), `interpolated` (`t`), `constant` (`factor`), `breakpoints` (`points` of `at` and `factor`), `expression` (`formula`) |
| `multiplier` | multiplies the factor |
| `clamp` | `min` and `max` of the factor |
| `valueClamp` | `min` and `max` of the final value |
| `aspectRatio` | `true` or `false`; `sensitivity` sets how much it counts |
| `fontScale` | `"follow"`, `"ignore"` or `{ "max": 1.3 }` |
| `ignoreMultiWindow` | keeps the size of the design when the app shares the screen |
| `formula` | text, as above |
| `rules` | a list of `when` and `set`. `when` accepts `smallestWidth` `width` `height` `aspectRatio` (`min`, `max`), `device`, `orientation`, `multiWindow` |

A document loads as a whole or not at all, and the error says where the problem is. `to_json()` writes a strategy or the
whole set.

Always there: `scaled` `power` `logarithmic` `interpolated` `diagonal` `perimeter` `fixed`, and the presets
`tabletFriendly` `compactFirst` `tvSafe` `wearable` `gameHud` `readableText`.

## Safety

A document may come from the network. It is parsed by this crate, which has no `unsafe` code. A formula has no loops and
no access to your program, and the depth of formulas, of JSON and of `extends` is limited. Put your own limit on the size
of what you download.

A formula can still divide by zero. The result is then not finite, as in every library of the family: check
`resolve(…).is_finite()` before you draw with a formula that you did not write.

A strategy that has only a factor never does that: when the factor is not finite, it uses 1.
