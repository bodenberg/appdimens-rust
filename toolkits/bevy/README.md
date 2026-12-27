# appdimens-bevy

[AppDimens](https://github.com/bodenberg/appdimens-rust) sizes that follow the main window of
[Bevy](https://docs.rs/bevy) by themselves: size, rotation, and the scale factor of the monitor.

```rust
use appdimens_bevy::{AppDimensPlugin, Sizes};
use bevy_app::{App, Update};
use bevy_ecs::prelude::*;

fn hud(sizes: Res<Sizes>) {
    if sizes.is_changed() {
        let padding = sizes.ftsdp(16.0); // for Val::Px, which are logical pixels
    }
}

let mut app = App::new();
app.add_plugins(AppDimensPlugin).add_systems(Update, hud);
```

`Sizes` changes only when the window does, so `sizes.is_changed()`, or the condition `resource_changed::<Sizes>`, tells
when to write the interface again. For games, "fit" (`ftsdp`, `ftssp`) keeps everything on the screen.

Bevy only gives the size of its window. To add what it does not know, such as a text size from the options of the game,
use `Sizes::configure`.
