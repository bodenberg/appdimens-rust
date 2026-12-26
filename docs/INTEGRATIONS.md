# Integrations

The crate knows nothing about windows, so it works with any toolkit. The recipe is always the same:

1. Build a `Dimens` from the size of the window, in **logical** pixels, and its scale factor.
2. Change it when the window is resized or moves to another screen.
3. Pass the `dp` and `sp` names to toolkits that work in logical pixels, and the `_px` names to those that work in
   physical pixels. Never both: the size would be multiplied twice.

| Toolkit | Works in | Where the size comes from | Example |
|---|---|---|---|
| egui | logical | `ctx.content_rect()` in each frame | [gallery](../examples/gallery) |
| iced | logical | `window::resize_events()` | [iced](../examples/integrations/iced/src/main.rs) |
| Slint | logical | `changed width` and `changed height` of the window | [slint](../examples/integrations/slint/src/main.rs) |
| Bevy | logical (`Val::Px`) | the `Window` component | [bevy](../examples/integrations/bevy/src/main.rs) |
| winit, wgpu, softbuffer | physical | `WindowEvent::Resized` and `ScaleFactorChanged` | below |
| embedded-graphics, displays | physical | known when you compile | below |

```bash
cd examples/integrations/iced   # or slint, or bevy
cargo run
```

If the toolkit has a zoom of its own, such as the one of egui, choose one of the two. Two scales multiply.

## winit, wgpu and other physical pixels

```rust
use appdimens::{Dimens, Metrics};

// In `WindowEvent::Resized(size)`, with `window.scale_factor()`:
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

There is no allocation and no global state. For a panel of 480 × 320 pixels of about 190 ppi seen from close by:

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
