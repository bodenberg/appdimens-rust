//! appdimens with Bevy: a resource with the sizes, and a system that applies them when the window changes.

use appdimens::{Dimens, Metrics};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Resource, Default)]
struct Sizes(Dimens);

/// The font size of the design.
#[derive(Component)]
struct Design(f32);

#[derive(Component)]
struct Hud;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((Hud, Node { flex_direction: FlexDirection::Column, ..default() })).with_children(|hud| {
        hud.spawn((Text::new("AppDimens with Bevy"), Design(24.0)));
        hud.spawn((Text::new("Score 1200"), Design(16.0)));
    });
}

fn read_window(window: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>, mut sizes: ResMut<Sizes>) {
    let Ok(window) = window.single() else { return };
    let metrics = Metrics::new(window.width(), window.height()).with_density(window.scale_factor());
    // A window also changes when the mouse moves over it. Only a new size must run the layout.
    if sizes.0.metrics() != &metrics {
        sizes.0.set_metrics(metrics);
    }
}

fn apply(sizes: Res<Sizes>, mut hud: Query<&mut Node, With<Hud>>, mut texts: Query<(&Design, &mut TextFont)>) {
    if !sizes.is_changed() {
        return;
    }
    // "fit" is a good choice for games: nothing leaves the screen.
    let d = &sizes.0;
    for mut node in &mut hud {
        node.padding = UiRect::all(Val::Px(d.ftsdp(16.0)));
        node.row_gap = Val::Px(d.ftsdp(8.0));
    }
    for (design, mut font) in &mut texts {
        font.font_size = FontSize::Px(d.ftssp(design.0));
    }
}

fn systems(app: &mut App) {
    app.init_resource::<Sizes>().add_systems(Startup, setup).add_systems(Update, (read_window, apply).chain());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    systems(&mut app);
    app.run();
}

#[test]
fn a_resize_changes_the_hud() {
    let mut app = App::new();
    systems(&mut app);
    let mut window = Window::default();
    window.resolution.set(300.0, 533.0);
    let id = app.world_mut().spawn((window, PrimaryWindow)).id();
    let padding = |app: &mut App| {
        app.update();
        app.world_mut().query_filtered::<&Node, With<Hud>>().single(app.world()).unwrap().padding.left
    };
    assert_eq!(padding(&mut app), Val::Px(16.0));
    app.world_mut().get_mut::<Window>(id).unwrap().resolution.set(600.0, 1066.0);
    assert_eq!(padding(&mut app), Val::Px(32.0));
}
