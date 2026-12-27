//! appdimens with Bevy: the plugin keeps the sizes of the window, and a system applies them when they change.

use appdimens_bevy::{AppDimensPlugin, Sizes};
use bevy::prelude::*;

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

fn apply(sizes: Res<Sizes>, mut hud: Query<&mut Node, With<Hud>>, mut texts: Query<(&Design, &mut TextFont)>) {
    if !sizes.is_changed() {
        return;
    }
    // "fit" is a good choice for games: nothing leaves the screen.
    for mut node in &mut hud {
        node.padding = UiRect::all(Val::Px(sizes.ftsdp(16.0)));
        node.row_gap = Val::Px(sizes.ftsdp(8.0));
    }
    for (design, mut font) in &mut texts {
        font.font_size = FontSize::Px(sizes.ftssp(design.0));
    }
}

fn systems(app: &mut App) {
    app.add_plugins(AppDimensPlugin).add_systems(Startup, setup).add_systems(Update, apply);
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
    let id = app.world_mut().spawn((window, bevy::window::PrimaryWindow)).id();
    let padding = |app: &mut App| {
        app.update();
        app.world_mut().query_filtered::<&Node, With<Hud>>().single(app.world()).unwrap().padding.left
    };
    assert_eq!(padding(&mut app), Val::Px(16.0));
    app.world_mut().get_mut::<Window>(id).unwrap().resolution.set(600.0, 1066.0);
    assert_eq!(padding(&mut app), Val::Px(32.0));
}
