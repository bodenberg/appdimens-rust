# appdimens-iced

[AppDimens](https://github.com/bodenberg/appdimens-rust) sizes that follow the window of
[iced](https://docs.rs/iced) by themselves.

```rust
// With the crate `iced`: `use iced::{widget::{column, text}, Element};`
use appdimens_iced::responsive;
use iced_widget::{column, text};
type Element<'a> = iced_widget::core::Element<'a, (), iced_widget::Theme, iced_widget::Renderer>;

fn view(name: &str) -> Element<'_> {
    responsive(move |d| {
        column![text("Hello").size(d.assp(24.0)), text(name).size(d.assp(16.0))]
            .spacing(d.asdp(12.0))
            .padding(d.asdp(24.0))
            .into()
    })
    .into()
}
```

Put it around the whole view. There is no message to add and nothing to store: iced runs the closure again when the
window changes its size, rotates or goes to another monitor. Inside a part of the window, the sizes follow that part.

iced works in logical pixels, so use the names without `_px`.
