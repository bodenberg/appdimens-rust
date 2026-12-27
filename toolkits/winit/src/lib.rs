#![doc = include_str!("../README.md")]

pub use appdimens;

use std::ops::Deref;

use appdimens::{Device, Dimens, Metrics};
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::window::Window;

/// The sizes of one window. It has every method of [`Dimens`].
#[derive(Clone, Debug)]
pub struct WindowSizes {
    dimens: Dimens,
    size: PhysicalSize<u32>,
}

impl WindowSizes {
    /// Reads the size and the scale factor of the window.
    pub fn new(window: &Window) -> Self {
        Self::from_parts(window.inner_size(), window.scale_factor())
    }

    fn from_parts(size: PhysicalSize<u32>, scale_factor: f64) -> Self {
        let mut sizes = WindowSizes { dimens: Dimens::default(), size };
        let metrics = if cfg!(any(target_os = "android", target_os = "ios", target_family = "wasm")) {
            Metrics::default() // the size tells a phone from a tablet
        } else {
            Metrics::default().with_device(Device::Desktop)
        };
        sizes.dimens.set_metrics(metrics);
        sizes.read(size, scale_factor as f32);
        sizes
    }

    /// Follows the window. Pass every event of it. `true` means that the sizes changed and the layout must run again.
    pub fn on_event(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::Resized(size) => self.read(*size, self.dimens.metrics().density()),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => self.read(self.size, *scale_factor as f32),
            _ => false,
        }
    }

    fn read(&mut self, size: PhysicalSize<u32>, scale_factor: f32) -> bool {
        // Some systems say 0 × 0 while the window is minimized. The last size is the one that will come back.
        if size.width > 0 && size.height > 0 {
            self.size = size;
        }
        let m = self.dimens.metrics().with_density(scale_factor);
        let density = m.density();
        self.dimens.set_metrics(m.with_size(self.size.width as f32 / density, self.size.height as f32 / density))
    }

    /// Changes what the window does not tell, such as the font size of the user or the ppi of the panel. The size and
    /// the scale factor stay the ones of the window. `true` means that something changed.
    pub fn configure(&mut self, change: impl FnOnce(Metrics) -> Metrics) -> bool {
        let now = *self.dimens.metrics();
        self.dimens.set_metrics(change(now).with_size(now.width(), now.height()).with_density(now.density()))
    }
}

impl Deref for WindowSizes {
    type Target = Dimens;

    fn deref(&self) -> &Dimens {
        &self.dimens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_window() {
        let mut sizes = WindowSizes::from_parts(PhysicalSize::new(600, 1066), 2.0);
        assert_eq!((sizes.sdp(16.0), sizes.sdp_px(16.0)), (16.0, 32.0));
        assert!(sizes.on_event(&WindowEvent::Resized(PhysicalSize::new(1200, 2132))));
        assert_eq!(sizes.sdp(16.0), 32.0);
        assert!(sizes.on_event(&WindowEvent::Resized(PhysicalSize::new(2132, 1200)))); // rotated
        assert_eq!(sizes.sdp(16.0), 32.0);
        assert!(sizes.metrics().is_landscape());
        assert!(!sizes.on_event(&WindowEvent::Resized(PhysicalSize::new(2132, 1200))));
        assert!(!sizes.on_event(&WindowEvent::Focused(true)));
        // Minimized and back.
        assert!(!sizes.on_event(&WindowEvent::Resized(PhysicalSize::new(0, 0))));
        assert_eq!(sizes.sdp(16.0), 32.0);
    }

    #[test]
    fn follows_the_monitor() {
        let mut sizes = WindowSizes::from_parts(PhysicalSize::new(600, 1066), 2.0);
        // winit tells the new scale factor first, and then the new size.
        assert!(sizes.read(sizes.size, 1.0));
        assert!(sizes.on_event(&WindowEvent::Resized(PhysicalSize::new(300, 533))));
        assert_eq!((sizes.sdp(16.0), sizes.sdp_px(16.0)), (16.0, 16.0));
    }

    #[test]
    fn keeps_what_the_app_configured() {
        let mut sizes = WindowSizes::from_parts(PhysicalSize::new(300, 533), 1.0);
        assert!(sizes.configure(|m| m.with_font_scale(1.5).with_size(1.0, 1.0)));
        assert_eq!(sizes.ssp(16.0), 24.0);
        sizes.on_event(&WindowEvent::Resized(PhysicalSize::new(600, 1066)));
        assert_eq!(sizes.ssp(16.0), 48.0);
    }
}
