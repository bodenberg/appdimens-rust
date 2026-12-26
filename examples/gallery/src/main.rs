//! An application that shows everything the crate does, for its own window or for a screen that you choose.
//!
//! ```text
//! cd examples/gallery
//! cargo run
//! ```
//!
//! Resize or rotate the window: the application itself is laid out with the crate.

mod gallery;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 760.0])
            .with_min_inner_size([320.0, 320.0]),
        ..Default::default()
    };
    eframe::run_native("AppDimens gallery", options, Box::new(|_| Ok(Box::<gallery::Gallery>::default())))
}
