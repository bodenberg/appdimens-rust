# Integrations

The window has a size, so your app should not write one. For the toolkits below a small companion crate reads the window and
follows it: resize, rotation, split screen, and a move to a monitor with another scale factor.

| Toolkit | Crate | You write | Example |
|---|---|---|---|
| egui, eframe | [`appdimens-egui`](../toolkits/egui) | `let d = appdimens_egui::sizes(ui.ctx());` | [gallery](../examples/gallery) |
| iced | [`appdimens-iced`](../toolkits/iced) | `responsive(\|d\| …)` around the view | [iced](../examples/integrations/iced/src/main.rs) |
| Bevy | [`appdimens-bevy`](../toolkits/bevy) | `AppDimensPlugin`, and `Res<Sizes>` in a system | [bevy](../examples/integrations/bevy/src/main.rs) |
| winit, wgpu, softbuffer, glutin | [`appdimens-winit`](../toolkits/winit) | `sizes.on_event(&event)` in `window_event` | [README](../toolkits/winit) |
| Slint | none: two lines in the `.slint` file | `changed width` and `changed height` | [slint](../examples/integrations/slint/src/main.rs) |

```toml
[dependencies]
appdimens-egui = { git = "https://github.com/bodenberg/appdimens-rust" } # or -iced, -bevy, -winit
```

Each crate also exports `appdimens`, so one dependency is enough. They need the Rust version of their toolkit, which can be
newer than the 1.82 of `appdimens`.

egui, iced, Slint and Bevy work in **logical** pixels: use the plain names. winit and what draws on it work in **physical**
pixels: use the `_px` names. Never both, or the size is multiplied twice. If the toolkit has a zoom of its own, such as the
one of egui, choose one of the two.

## Any other toolkit

`appdimens` itself knows nothing about windows, so it works everywhere. Make one `Dimens` per window, and change it in the
event of the toolkit for a new size or scale factor:

```rust
use appdimens::{Dimens, Metrics};

// The size in physical pixels and the scale factor, both from the event.
let (width, height, scale_factor) = (1080, 2400, 2.625_f64);
let d = Dimens::new(Metrics::from_pixels(width, height, scale_factor as f32));
let padding = d.asdp_px(16.0);
# assert!(padding > 0.0);
```

## Microcontrollers

```toml
[dependencies]
appdimens = { git = "https://github.com/bodenberg/appdimens-rust", default-features = false, features = ["libm"] }
```

A panel never changes its size, and nothing on the chip can tell it, so here you write it. There is no allocation and no
global state. For a panel of 480 × 320 pixels of about 190 ppi seen from close by:

```rust
use appdimens::{Dimens, Metrics};

let d = Dimens::new(Metrics::from_pixels(480, 320, 1.0).with_ppi(190.0));
let margin = d.sdp_px(8.0) as u32;
let button = d.mm(9.0); // 9 mm is comfortable for a finger
# assert!(margin == 8 && button > 60.0);
```

Resolve what you need when the program starts and keep the numbers. Chips without an FPU then pay for the math only once.
Add the feature `custom` when the program has an allocator and pointer-sized atomics.

## Font scale, device and real sizes

Toolkits rarely tell these, so pass them when you know them:

| Method | Give it |
|---|---|
| `with_font_scale` | the text size chosen by the user, from the settings of the system or of your app |
| `with_device` | `Device::Desktop`, `Tv`, `Watch`… Without it a window is a phone, or a tablet from 600 |
| `with_ppi` | the real density of the panel, for `mm`, `cm` and `inch`. Without it they are estimates |
| `with_multi_window` | `true` in split screen, for the names with the flag `i` |
