# appdimens-winit

[AppDimens](https://github.com/bodenberg/appdimens-rust) sizes that follow a [winit](https://docs.rs/winit) window by
themselves: size, rotation, and the scale factor of the monitor. For wgpu, softbuffer, glutin and everything else that
draws in a winit window.

```rust,no_run
use appdimens_winit::WindowSizes;
use winit::event::WindowEvent;
use winit::window::Window;

struct State {
    window: Window,
    sizes: WindowSizes, // WindowSizes::new(&window), when the window is created
}

impl State {
    /// In `ApplicationHandler::window_event`, before your own code.
    fn window_event(&mut self, event: &WindowEvent) {
        if self.sizes.on_event(event) {
            self.window.request_redraw(); // something changed: run the layout again
        }
    }

    fn draw(&self) {
        let padding = self.sizes.asdp_px(16.0); // physical pixels, the unit of the surface
    }
}
```

`WindowSizes` has every method of `Dimens`. Keep one per window.

On Linux it builds winit with X11 and Wayland. If your app picks only one, write
`appdimens-winit = { version = "0.1", default-features = false }` and choose the features in your own `winit`.
