---
name: appdimens-rust
description: Use for responsive sizing in Rust projects — egui, iced, Slint, Bevy, winit/wgpu, embedded displays — and whenever the user mentions appdimens (Rust), the `appdimens` crate, `Dimens`, `Metrics`, `token!`, or sdp/ssp/asdp sizes in Rust code.
---

# appdimens (Rust) — workflow

**Library:** crate `appdimens` 3.3.0, Rust 1.82+, no mandatory dependencies. Not on crates.io yet: use
`appdimens = { git = "https://github.com/bodenberg/appdimens-rust" }`. Same names and math as the whole AppDimens family.

## Steps

1. Never write a fixed window size. Use the companion crate of the toolkit (same git address), which follows the window:
   `appdimens-egui` (`appdimens_egui::sizes(ui.ctx())`), `appdimens-iced` (`responsive(|d| …)` around the view),
   `appdimens-bevy` (`AppDimensPlugin`, `Res<Sizes>`), `appdimens-winit` (`WindowSizes::new(&window)`, `on_event(&event)`).
2. Without a companion (Slint, others), build one `Dimens` where the project learns the size, from **logical** pixels:
   `Dimens::new(Metrics::new(w, h).with_density(scale_factor))`, or `Metrics::from_pixels(w, h, scale_factor)` from
   physical ones. Keep it in the state of the app, and call `set_metrics` on resize and on a change of scale factor.
3. Replace fixed sizes. Spacing `d.sdp(16.0)`, text `d.ssp(14.0)`. For windows that can be large (desktop, TV) prefer
   `asdp` / `assp`. For games that must fit on the screen, `ftsdp` / `ftssp`.
4. Toolkits in logical pixels (egui, iced, Slint, Bevy UI) take the plain names. Physical pixels (winit, wgpu, embedded
   displays) take the `_px` names.
5. Check at 360, 768 and 1440 wide, in both orientations.

docs/INTEGRATIONS.md has the event to use in each toolkit, and `examples/integrations` a small app for each.

## Names

Methods are `<strategy><s|h|w><dp|sp|em>[_px]`. Flags and inverters exist only as tokens:
`const HERO: Token = token!(hdpaLw); d.resolve(200.0, HERO)`. The compiler refuses a wrong name.

## Also

- Largest text that fits a box: `ResizeRange::new(min, max, step).fit_box(w, h, measure)`.
- Physical units: `d.mm(9.0)`. They need `with_ppi` to be exact.
- Custom strategies only when the project has them: `strategies.load_json(text)?`, then
  `d.cdp(16.0, strategies.get("id")…)`. Never invent ids. For many values, `strategy.resolve(d.metrics())` once.
- Microcontrollers: `default-features = false, features = ["libm"]`.

## Don'ts

- Don't multiply a `_px` value by the scale factor again, and don't add the zoom of the toolkit on top.
- Don't use `em` for text that people read: it ignores the text size that they chose.
- Don't build a `Dimens` for each value. Building one costs hundreds of times more than using it.

For other platforms, use the skill of that library: `npx appdimens-skills` (https://github.com/bodenberg/appdimens-skills).
