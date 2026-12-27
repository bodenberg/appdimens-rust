#![doc = include_str!("../README.md")]

pub use appdimens;

use std::ops::Deref;

use appdimens::{Device, Dimens, Metrics};
use bevy_app::{App, Plugin, PreUpdate};
use bevy_ecs::prelude::*;
use bevy_window::{PrimaryWindow, Window};

/// Keeps the resource [`Sizes`] equal to the primary window.
#[derive(Clone, Copy, Debug, Default)]
pub struct AppDimensPlugin;

impl Plugin for AppDimensPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sizes>().add_systems(PreUpdate, follow_window);
    }
}

/// The sizes of the primary window. It has every method of [`Dimens`].
#[derive(Resource, Clone, Debug)]
pub struct Sizes(Dimens);

impl Default for Sizes {
    fn default() -> Self {
        let metrics = Metrics::default();
        Sizes(Dimens::new(if cfg!(any(target_os = "android", target_os = "ios", target_family = "wasm")) {
            metrics // the size tells a phone from a tablet
        } else {
            metrics.with_device(Device::Desktop)
        }))
    }
}

impl Sizes {
    /// Changes what the window does not tell, such as the font size or the device. The size and the scale factor stay
    /// the ones of the window.
    pub fn configure(&mut self, change: impl FnOnce(Metrics) -> Metrics) {
        let now = *self.metrics();
        self.0.set_metrics(change(now).with_size(now.width(), now.height()).with_density(now.density()));
    }
}

impl Deref for Sizes {
    type Target = Dimens;

    fn deref(&self) -> &Dimens {
        &self.0
    }
}

fn follow_window(window: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>, mut sizes: ResMut<Sizes>) {
    let Ok(window) = window.single() else { return };
    if window.width() <= 0.0 || window.height() <= 0.0 {
        return; // minimized
    }
    let metrics = sizes.metrics().with_size(window.width(), window.height()).with_density(window.scale_factor());
    // A window also changes when the mouse moves over it. Only a new size may mark the resource as changed.
    if sizes.metrics() != &metrics {
        sizes.0.set_metrics(metrics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_app::Update;

    #[derive(Resource, Default)]
    struct Changes(u32);

    #[test]
    fn follows_the_window() {
        let mut app = App::new();
        app.add_plugins(AppDimensPlugin)
            .init_resource::<Changes>()
            .add_systems(Update, |sizes: Res<Sizes>, mut changes: ResMut<Changes>| {
                changes.0 += u32::from(sizes.is_changed())
            });
        let mut window = Window::default();
        window.resolution.set(600.0, 1066.0);
        let id = app.world_mut().spawn((window, PrimaryWindow)).id();
        let mut step = |change: &dyn Fn(&mut Window)| {
            change(&mut app.world_mut().get_mut::<Window>(id).unwrap());
            app.update();
            let sizes = app.world().resource::<Sizes>().clone();
            (sizes.sdp(16.0), sizes.sdp_px(16.0), app.world().resource::<Changes>().0)
        };
        assert_eq!(step(&|_| ()), (32.0, 32.0, 1));
        assert_eq!(step(&|w| w.title = "New".into()), (32.0, 32.0, 1)); // the same size
        assert_eq!(step(&|w| w.resolution.set(1066.0, 300.0)), (16.0, 16.0, 2));
        // Minimized, and then back.
        assert_eq!(step(&|w| w.resolution.set(0.0, 0.0)), (16.0, 16.0, 2));
        assert_eq!(step(&|w| w.resolution.set(1066.0, 300.0)), (16.0, 16.0, 2));
        // Another monitor: the same physical pixels, and twice as many per logical one.
        assert_eq!(step(&|w| w.resolution.set_scale_factor(2.0)), (8.0, 16.0, 3));
    }

    #[test]
    fn keeps_what_the_game_configured() {
        let mut sizes = Sizes::default();
        sizes.configure(|m| m.with_font_scale(1.5).with_size(1.0, 1.0));
        assert_eq!(sizes.ssp(16.0), 24.0);
    }
}
