#![doc = include_str!("../README.md")]

pub use appdimens;

use appdimens::{Device, Dimens, Metrics};
use iced_core::{Element, Renderer, Size};
use iced_widget::Responsive;

/// A widget that fills its space and builds its content with the sizes of that space. Put it around the view.
pub fn responsive<'a, Message, Theme, R>(
    view: impl Fn(&Dimens) -> Element<'a, Message, Theme, R> + 'a,
) -> Responsive<'a, Message, Theme, R>
where
    R: Renderer,
{
    Responsive::new(move |size| view(&Dimens::new(metrics(size))))
}

/// The metrics of a window of iced, whose sizes are logical pixels.
pub fn metrics(size: Size) -> Metrics {
    let metrics = Metrics::new(size.width, size.height);
    if cfg!(any(target_os = "android", target_os = "ios", target_family = "wasm")) {
        metrics // the size tells a phone from a tablet
    } else {
        metrics.with_device(Device::Desktop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_core::layout::Limits;
    use iced_core::widget::Tree;
    use iced_widget::Space;

    #[test]
    fn follows_the_window() {
        let mut root: Element<'_, (), (), ()> =
            responsive(|d| Space::new().width(d.sdp(16.0)).height(d.wdp(16.0)).into()).into();
        let mut tree = Tree::new(&root);
        let mut child = |width, height| {
            let window = Size::new(width, height);
            let node = root.as_widget_mut().layout(&mut tree, &(), &Limits::new(Size::ZERO, window));
            assert_eq!(node.size(), window);
            node.children()[0].size()
        };
        assert_eq!(child(300.0, 533.0), Size::new(16.0, 16.0));
        assert_eq!(child(600.0, 1066.0), Size::new(32.0, 32.0));
        assert_eq!(child(1500.0, 300.0), Size::new(16.0, 80.0)); // rotated
    }
}
