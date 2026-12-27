#![doc = include_str!("../README.md")]

pub use appdimens;

use std::sync::Arc;

use appdimens::{Device, Dimens, Metrics};
use egui::{Context, Id};

/// The sizes of the window that is being drawn.
pub fn sizes(ctx: &Context) -> Arc<Dimens> {
    let metrics = metrics(ctx);
    let id = Id::unique("appdimens").with(ctx.viewport_id());
    ctx.data_mut(|data| {
        let kept = data.get_temp_mut_or_insert_with(id, || Arc::new(Dimens::new(metrics)));
        if kept.metrics() != &metrics {
            *kept = Arc::new(Dimens::new(metrics));
        }
        kept.clone()
    })
}

/// What egui knows about the window that is being drawn.
pub fn metrics(ctx: &Context) -> Metrics {
    let size = ctx.content_rect().size();
    let metrics = Metrics::new(size.x, size.y).with_density(ctx.pixels_per_point());
    if cfg!(any(target_os = "android", target_os = "ios", target_family = "wasm")) {
        metrics // the size tells a phone from a tablet
    } else {
        metrics.with_device(Device::Desktop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2, RawInput, Rect, ViewportId, ViewportInfo};

    fn frame(ctx: &Context, window: ViewportId, size: egui::Vec2, scale: f32) -> Arc<Dimens> {
        let mut input = RawInput {
            viewport_id: window,
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
            ..Default::default()
        };
        let info = ViewportInfo { native_pixels_per_point: Some(scale), ..Default::default() };
        input.viewports.insert(window, info);
        let mut out = None;
        ctx.run_ui(input, |ui| out = Some(sizes(ui.ctx()))).textures_delta.clear();
        out.unwrap()
    }

    #[test]
    fn follows_the_window() {
        let (ctx, root) = (Context::default(), ViewportId::ROOT);
        assert_eq!(frame(&ctx, root, vec2(300.0, 533.0), 1.0).sdp(16.0), 16.0);
        let large = frame(&ctx, root, vec2(600.0, 1066.0), 1.0);
        assert_eq!(large.sdp(16.0), 32.0);
        let same = frame(&ctx, root, vec2(600.0, 1066.0), 1.0);
        assert!(Arc::ptr_eq(&large, &same), "the same window must not be computed again");
        let rotated = frame(&ctx, root, vec2(1066.0, 600.0), 1.0);
        assert_eq!((rotated.sdp(16.0), rotated.metrics().is_landscape()), (32.0, true));
        assert_eq!(frame(&ctx, root, vec2(1066.0, 600.0), 2.0).sdp_px(16.0), 64.0);
    }

    #[test]
    fn each_window_has_its_sizes() {
        let (ctx, second) = (Context::default(), ViewportId::from_hash_of("second"));
        let first = frame(&ctx, ViewportId::ROOT, vec2(300.0, 533.0), 1.0);
        assert_eq!(frame(&ctx, second, vec2(600.0, 1066.0), 1.0).sdp(16.0), 32.0);
        assert!(Arc::ptr_eq(&first, &frame(&ctx, ViewportId::ROOT, vec2(300.0, 533.0), 1.0)));
    }
}
