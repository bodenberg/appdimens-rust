<div align="center">

# AppDimens for Rust

**Write `16` once. AppDimens makes it the right size on phones, desktops, TVs, watches and microcontrollers.**

[![CI](https://github.com/bodenberg/appdimens-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/bodenberg/appdimens-rust/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-1.82%2B-1d4ed8.svg)](Cargo.toml)
[![License](https://img.shields.io/badge/license-Apache%202.0-15803d.svg)](LICENSE)

Part of the [AppDimens family](https://github.com/bodenberg/appdimens): the same names and the same math on every platform.

🇧🇷 [Resumo em português](#-resumo-em-português)

</div>

---

Works with egui, iced, Slint, Bevy, winit or any other toolkit: it follows the window by itself, through a small crate for
each toolkit, or takes a size that you give. It has no mandatory dependencies, no `unsafe` code and no global state, and also runs without the standard library.

## Install

```toml
[dependencies]
appdimens = { git = "https://github.com/bodenberg/appdimens-rust" }
```

Rust 1.82 or later. The crate is not on crates.io yet ([publishing](docs/PUBLISHING.md)).

## Use

```rust
use appdimens::{Dimens, Metrics};

// Logical pixels, and the scale factor of the window.
let mut d = Dimens::new(Metrics::new(411.0, 914.0).with_density(2.625));

d.sdp(16.0);        // 21.92: spacing that follows the smallest side
d.ssp(14.0);        // text, follows the font scale of the user
d.asdp(16.0);       // "auto": linear on phones, gentle on large screens
d.sdp_px(16.0);     // 57.54 physical pixels
d.dimen("16asdp")?; // the same as asdp(16.0), from text

// When the window changes:
d.set_metrics(d.metrics().with_size(914.0, 411.0));
# Ok::<(), appdimens::TokenError>(())
```

## Follow the window

With a toolkit there is no size to write and no event to handle. A companion crate reads the window and follows resizing,
rotation and a change of monitor:

| Toolkit | Crate | Use |
|---|---|---|
| egui | [`appdimens-egui`](toolkits/egui) | `appdimens_egui::sizes(ui.ctx()).sdp(16.0)` |
| iced | [`appdimens-iced`](toolkits/iced) | `responsive(\|d\| …)` around the view |
| Bevy | [`appdimens-bevy`](toolkits/bevy) | `AppDimensPlugin`, then `Res<Sizes>` |
| winit, wgpu | [`appdimens-winit`](toolkits/winit) | `sizes.on_event(&event)` |

Slint and any other toolkit: [Integrations](docs/INTEGRATIONS.md).

## Names

Every name of the family works: `<strategy><s|h|w><dp|sp|em>`.

| Prefix | Strategy | Prefix | Strategy | Prefix | Strategy |
|---|---|---|---|---|---|
| none | scaled | `a` | auto | `i` | interpolated |
| `p` | percent | `dg` | diagonal | `log` | logarithmic |
| `pw` | power | `fl` | fill | `pr` | perimeter |
| `f` | fluid | `ft` | fit | `d` | density |

`s` follows the smallest side, `h` the height and `w` the width. `dp` is for layout, `sp` for text that follows the font
scale, and `em` for text that ignores it. The methods with `_px` give physical pixels.

The flags `a` (aspect ratio) and `i` (ignore multi-window) and the inverters `Ph` `Lh` `Pw` `Lw` are written with
`token!`, and the compiler refuses a wrong name:

```rust
use appdimens::{token, Dimens, Metrics, Token};

// Height in portrait, width in landscape, corrected by the aspect ratio.
const HERO: Token = token!(hdpaLw);

let d = Dimens::new(Metrics::new(914.0, 411.0));
let height = d.resolve(200.0, HERO);
# assert!(height > 200.0);
```

## Your own strategy

```rust
use appdimens::custom::{ScalingStrategy, Strategies};
use appdimens::{Dimens, Metrics};

let d = Dimens::new(Metrics::new(800.0, 1280.0));

let hud = ScalingStrategy::formula("base * pow(sw / 360, 0.8)")?;
d.cdp(16.0, &hud);

let wide = ScalingStrategy::from_factor("wide", |m| (m.width() / 360.0).clamp(0.85, 1.8))?;
d.cdp(16.0, &wide);

let mut strategies = Strategies::new();
strategies.load_json(
    r#"{ "id": "brand", "curve": { "type": "power", "exponent": 0.8 }, "clamp": { "max": 1.6 } }"#,
)?;
if let Some(brand) = strategies.get("brand") {
    d.csp(14.0, brand); // text
}
# Ok::<(), appdimens::custom::CustomError>(())
```

The JSON is the same document that every AppDimens library reads. Details: [Custom strategies](docs/CUSTOM.md).

## Also included

- `ResizeRange` finds the largest text that fits in a box.
- `d.mm(10.0)`, `cm`, `inch` and the module `units` convert physical units.
- `d.rotate()`, `mode()` and `qualifier()` choose a value by orientation, device or size.

## See it working

```bash
cargo run --example tour             # in the terminal
cd examples/gallery && cargo run     # in a window
```

![The gallery: one card with fixed numbers and the same card with AppDimens, in a desktop window](docs/images/gallery.png)

The [gallery](examples/gallery) shows the 12 strategies, custom strategies from code and JSON, resize, physical units, font
scale and rotation, for its own window or for a screen that you choose. There are also small apps for
[iced, Slint and Bevy](examples/integrations).

## Features

| Feature | Default | What it does |
|---|---|---|
| `std` | yes | math functions of the standard library |
| `custom` | yes | custom strategies. Needs an allocator |
| `libm` | no | math functions for targets without the standard library |

On a microcontroller: `default-features = false, features = ["libm"]`.

## Precision and speed

- All 15,360 cases of the [shared conformance kit](https://github.com/bodenberg/appdimens/tree/main/conformance) pass, with
  the standard library and with `libm`.
- `sdp(16.0)` takes about 0.6 ns, a value of a custom strategy 0.7 ns, and a new `Dimens` for a new window 0.2 µs
  (x86-64 cloud machine). Run `cargo bench` on yours.
- The built-in factors are computed in 64 bits and rounded once.

## Docs

[Integrations](docs/INTEGRATIONS.md) · [Custom strategies](docs/CUSTOM.md) · [Publishing](docs/PUBLISHING.md) · [Theory (hub)](https://github.com/bodenberg/appdimens/blob/main/DOCS/THEORY.md) · [AI skill](skills/appdimens-rust/SKILL.md) · [LLMS.txt](LLMS.txt) · [Changelog](CHANGELOG.md)

---

<!-- appdimens-family:begin (maintained in bodenberg/appdimens tools/family_block.py) -->
## 🌍 AppDimens family

Same token names and the same math on every platform — [hub](https://github.com/bodenberg/appdimens) · [AI agent skills](https://github.com/bodenberg/appdimens-skills) · [custom strategies](https://github.com/bodenberg/appdimens/blob/main/DOCS/CUSTOM.md) (one JSON for every platform).

| Platform | Library | Scaled `16` |
|---|---|---|
| Android — Jetpack Compose, Views, Java | [appdimens-dynamic](https://github.com/bodenberg/appdimens-dynamic) | `16.sdp` · `16.sdp(context)` |
| Android — XML resources | [appdimens-sdps](https://github.com/bodenberg/appdimens-sdps) | `@dimen/_16sdp` |
| Android — XML text sizes | [appdimens-ssps](https://github.com/bodenberg/appdimens-ssps) | `@dimen/_16ssp` |
| Kotlin / Compose Multiplatform | [appdimens-kmp](https://github.com/bodenberg/appdimens-kmp) | `16.sdp` |
| iOS · macOS — SwiftUI, UIKit, AppKit, Metal | [appdimens-ios](https://github.com/bodenberg/appdimens-ios) | `16.sdp` |
| Flutter | [appdimens-flutter](https://github.com/bodenberg/appdimens-flutter) | `16.sdp` |
| React Native / Expo | [appdimens-react-native](https://github.com/bodenberg/appdimens-react-native) | `sdp(16)` |
| Web — HTML/CSS, React, Vue, Svelte, Angular | [appdimens-web](https://github.com/bodenberg/appdimens-web) | `sdp(16)` · `16sdp` |
| .NET — MAUI, WPF, WinForms, WinUI, Android | [appdimens-net-binding](https://github.com/bodenberg/appdimens-net-binding) | `16.Sdp()` · `{sdp:16}` |
| Qt 5/6 — QML, Widgets | [appdimens-qt](https://github.com/bodenberg/appdimens-qt) | `AppDimens.sdp(16)` · `16_sdp` |
| GTK 3/4 and portable C99 | [appdimens-gtk](https://github.com/bodenberg/appdimens-gtk) | `16sdp` (CSS) · `ad_sdp(&m, 16)` |
| LVGL 8/9 — MCUs, embedded Linux | [appdimens-lvgl](https://github.com/bodenberg/appdimens-lvgl) | `lv_ad_sdp(16)` |
| Roku — BrightScript / SceneGraph | [appdimens-roku](https://github.com/bodenberg/appdimens-roku) | `sdp(16)` · `ad.sdp(16)` |
| Python — Tkinter, Qt, Kivy, pygame, Blender | [appdimens-py](https://github.com/bodenberg/appdimens-py) | `ad.sdp(16)` |
| PHP — Laravel, Symfony, WordPress | [appdimens-php](https://github.com/bodenberg/appdimens-php) | `$d->sdp(16)` · `16sdp` |
| Rust — egui, iced, Slint, Bevy, embedded | **appdimens-rust** (this repository) | `d.sdp(16.0)` |
| HarmonyOS — ArkTS, ArkUI | [appdimens-harmonyos](https://github.com/bodenberg/appdimens-harmonyos) | `sdp(16)` |
| Go — Fyne, Gio, Ebitengine | [appdimens-go](https://github.com/bodenberg/appdimens-go) | `d.Sdp(16)` |
| Games — Unity, Unreal, Godot, C/C++, .NET, Android | [appdimens-games](https://github.com/bodenberg/appdimens-games) | `64f.ASdp()` · `AppDimens.asdp(64)` · `appdimens::asdp(64)` |

<!-- appdimens-family:end -->

## 🇧🇷 Resumo em português

**AppDimens para Rust** ajusta tamanhos (espaçamentos, fontes, ícones) ao tamanho da janela. Funciona com egui, iced,
Slint, Bevy, winit e microcontroladores: com uma crate pequena para cada toolkit, os tamanhos
acompanham a janela sozinhos.

- `Dimens::new(Metrics::new(411.0, 914.0)).sdp(16.0)` devolve 21,92. Use `sdp` para layout e `ssp` para texto. Em janelas
  que podem ser grandes, prefira `asdp` e `assp`.
- Tem as 12 estratégias da família e as estratégias personalizadas, por código, por fórmula ou pelo mesmo JSON das outras
  plataformas.
- Não tem dependências obrigatórias, código `unsafe` nem estado global, e roda sem a biblioteca padrão.

Ainda não está no crates.io: instale pelo Git, como em [Install](#install). Para ver tudo funcionando, entre em
`examples/gallery` e rode `cargo run`.

## Author

**Jean Bodenberg** — [@bodenberg](https://github.com/bodenberg) · Apache 2.0
