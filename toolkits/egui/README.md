# appdimens-egui

[AppDimens](https://github.com/bodenberg/appdimens-rust) sizes that follow the window of
[egui](https://docs.rs/egui) by themselves: size, rotation, monitor and zoom.

```rust
fn show(ui: &mut egui::Ui) {
    let d = appdimens_egui::sizes(ui.ctx());
    ui.spacing_mut().item_spacing = egui::vec2(d.asdp(8.0), d.asdp(8.0));
    ui.label(egui::RichText::new("Hello").size(d.assp(24.0)));
}
```

There is nothing to store and no event to handle. Call `sizes` where you need it: egui keeps the computed sizes, one per
window, and they are computed again only when the window changes.

egui works in logical pixels, so use the names without `_px`. For a text size chosen by the user, start from
`appdimens_egui::metrics(ctx).with_font_scale(1.2)`.
