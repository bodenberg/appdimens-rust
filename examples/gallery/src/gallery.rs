use appdimens::custom::{Resolved, ScalingStrategy, Strategies};
use appdimens::{Device, Dimens, Inverter, Kind, Metrics, Qualifier, ResizeRange, Strategy, Token};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, DragValue, FontId, Grid, Rect, RichText, ScrollArea, Sense,
    Slider, TextEdit, Ui, Vec2,
};

const DESIGN: &str = include_str!("../../strategies.json");
const ACCENT: Color32 = Color32::from_rgb(29, 78, 216);

/// All that egui needs to feed the crate: its points are logical pixels.
fn metrics_of(ctx: &egui::Context, font_scale: f32) -> Metrics {
    let size = ctx.content_rect().size();
    Metrics::new(size.x, size.y)
        .with_density(ctx.pixels_per_point())
        .with_font_scale(font_scale)
        .with_device(Device::Desktop)
}

fn presets() -> [(&'static str, Metrics); 6] {
    [
        ("Phone", Metrics::new(411.0, 914.0).with_density(2.625).with_ppi(420.0).with_device(Device::Phone)),
        ("Foldable", Metrics::new(700.0, 840.0).with_density(2.5).with_ppi(380.0).with_device(Device::Tablet)),
        ("Tablet", Metrics::new(800.0, 1280.0).with_density(2.0).with_ppi(320.0).with_device(Device::Tablet)),
        ("Desktop", Metrics::new(1920.0, 1080.0).with_ppi(92.0).with_device(Device::Desktop)),
        ("TV", Metrics::new(960.0, 540.0).with_density(4.0).with_ppi(80.0).with_device(Device::Tv)),
        ("Watch", Metrics::new(192.0, 192.0).with_density(2.0).with_ppi(320.0).with_device(Device::Watch)),
    ]
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tab {
    Layout,
    Strategies,
    Custom,
    Resize,
    Units,
    Text,
}

impl Tab {
    const ALL: [Tab; 6] = [Tab::Layout, Tab::Strategies, Tab::Custom, Tab::Resize, Tab::Units, Tab::Text];
}

pub struct Gallery {
    pub tab: Tab,
    /// The screen to study, or `None` for the window of the application.
    pub screen: Option<Metrics>,
    pub font_scale: f32,
    pub multi_window: bool,
    pub base: f32,
    pub token: Token,
    /// The sizes of the window. They are computed again only when it changes.
    own: Dimens,
    limits: (f32, f32),
    pub formula: String,
    pub json: String,
    strategies: Strategies,
    json_error: Option<String>,
    title: String,
    box_size: Vec2,
    range: (f32, f32, f32),
}

impl Default for Gallery {
    fn default() -> Self {
        let mut gallery = Gallery {
            tab: Tab::Layout,
            screen: None,
            font_scale: 1.0,
            multi_window: false,
            base: 16.0,
            token: Token::SDP,
            own: Dimens::default(),
            limits: (0.85, 1.8),
            formula: "base * pow(sw / 360, 0.8)".into(),
            json: DESIGN.into(),
            strategies: Strategies::new(),
            json_error: None,
            title: "The largest text that fits".into(),
            box_size: vec2(320.0, 80.0),
            range: (12.0, 72.0, 0.5),
        };
        gallery.load_json();
        gallery
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// `18.27`, without the noise of the last decimals.
fn short(value: f32) -> String {
    format!("{value:.2}")
}

impl Gallery {
    pub fn show(&mut self, ui: &mut Ui) {
        self.own.set_metrics(metrics_of(ui.ctx(), self.font_scale).with_multi_window(self.multi_window));
        let d = self.own.clone();
        self.style(ui, &d);

        // The sizes under study: a simulated screen, or this window.
        let studied = match self.screen {
            Some(m) => Dimens::new(m.with_font_scale(self.font_scale).with_multi_window(self.multi_window)),
            None => d.clone(),
        };

        egui::Panel::top("controls").show(ui, |ui| self.controls(ui, &d));
        egui::CentralPanel::default().show(ui, |ui| {
            ScrollArea::both().auto_shrink(false).show(ui, |ui| match self.tab {
                Tab::Layout => self.layout_tab(ui, &studied),
                Tab::Strategies => self.strategies_tab(ui, &studied),
                Tab::Custom => self.custom_tab(ui, &d, &studied),
                Tab::Resize => self.resize_tab(ui, &studied),
                Tab::Units => self.units_tab(ui, &studied),
                Tab::Text => self.text_tab(ui, &studied),
            });
        });
    }

    /// The application uses the crate for itself: "auto" grows gently on large windows.
    fn style(&self, ui: &mut Ui, d: &Dimens) {
        let style = ui.style_mut();
        for (kind, font) in style.text_styles.iter_mut() {
            font.size = match kind {
                egui::TextStyle::Heading => d.fssp(20.0),
                egui::TextStyle::Small => d.fssp(11.0),
                _ => d.fssp(14.0),
            };
        }
        // Less air when the window is low.
        let gap = d.fsdp(d.rotate(9.0, 7.0));
        style.spacing.item_spacing = vec2(gap, gap);
        style.spacing.button_padding = vec2(gap, gap * 0.6);
        // At least 24 for the finger or the mouse, whatever the window.
        style.spacing.interact_size.y = d.fsdp(26.0).max(24.0);
    }

    fn controls(&mut self, ui: &mut Ui, d: &Dimens) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Screen (drag the numbers)");
            if ui.selectable_label(self.screen.is_none(), "This window").clicked() {
                self.screen = None;
            }
            for (name, metrics) in presets() {
                let device = metrics.device();
                let selected = self.screen.is_some_and(|m| m.device() == device && m.density() == metrics.density());
                if ui.selectable_label(selected, name).clicked() {
                    self.screen = Some(metrics);
                }
            }
            if let Some(m) = self.screen {
                if ui.button("Rotate").clicked() {
                    self.screen = Some(m.with_size(m.height(), m.width()));
                }
            }
        });
        if let Some(m) = self.screen {
            let (mut w, mut h, mut density) = (m.width(), m.height(), m.density());
            ui.horizontal_wrapped(|ui| {
                ui.add(DragValue::new(&mut w).range(100.0..=2600.0).max_decimals(0).prefix("width "));
                ui.add(DragValue::new(&mut h).range(100.0..=2600.0).max_decimals(0).prefix("height "));
                ui.add(DragValue::new(&mut density).range(0.5..=5.0).speed(0.01).prefix("density "));
            });
            self.screen = Some(m.with_size(w, h).with_density(density));
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(DragValue::new(&mut self.base).range(1.0..=100.0).speed(0.2).max_decimals(0).prefix("value "));
            ui.add(DragValue::new(&mut self.font_scale).range(0.8..=2.0).speed(0.01).prefix("font scale "));
            ui.checkbox(&mut self.multi_window, "shares the screen");
        });
        ui.horizontal_wrapped(|ui| {
            for tab in Tab::ALL {
                ui.selectable_value(&mut self.tab, tab, RichText::new(format!("{tab:?}")).size(d.fssp(16.0)));
            }
        });
    }

    fn describe(&self, ui: &mut Ui, d: &Dimens) {
        let m = d.metrics();
        ui.label(format!(
            "{} x {} dp, smallest side {}, density {:.3}, {}, {}, font scale {:.2}",
            m.width().round(),
            m.height().round(),
            m.smallest_width().round(),
            m.density(),
            m.device().name(),
            if m.is_landscape() { "landscape" } else { "portrait" },
            m.font_scale(),
        ));
    }

    /// The same card with fixed sizes and with the crate, drawn inside a small copy of the screen.
    fn layout_tab(&mut self, ui: &mut Ui, d: &Dimens) {
        ui.heading("One card, two ways");
        self.describe(ui, d);
        ui.label("Left: fixed numbers. Right: the same numbers through asdp and assp. Change the screen above.");
        let m = *d.metrics();
        let space = vec2((ui.available_width() / 2.0 - 12.0).max(120.0), 420.0);
        let zoom = (space.x / m.width().max(1.0)).min(space.y / m.height().max(1.0));
        ui.horizontal_top(|ui| {
            for (name, scale) in [("Fixed", false), ("AppDimens", true)] {
                ui.vertical(|ui| {
                    ui.label(name);
                    let (rect, _) = ui.allocate_exact_size(vec2(m.width(), m.height()) * zoom, Sense::hover());
                    card(
                        ui,
                        rect,
                        zoom,
                        |v| if scale { d.asdp(v) } else { v },
                        |v| {
                            if scale {
                                d.assp(v)
                            } else {
                                v * m.font_scale()
                            }
                        },
                    );
                });
            }
        });
    }

    fn strategies_tab(&mut self, ui: &mut Ui, d: &Dimens) {
        ui.heading("The 12 strategies");
        self.describe(ui, d);
        ui.horizontal_wrapped(|ui| {
            for (name, qualifier) in
                [("smallest side", Qualifier::SmallWidth), ("height", Qualifier::Height), ("width", Qualifier::Width)]
            {
                if ui.selectable_value(&mut self.token.qualifier, qualifier, name).changed() {
                    self.token.inverter = Inverter::Default;
                }
            }
            ui.separator();
            for (name, kind) in [("layout", Kind::Dp), ("text", Kind::Sp), ("text without scale", Kind::Em)] {
                ui.selectable_value(&mut self.token.kind, kind, name);
            }
        });
        ui.horizontal_wrapped(|ui| {
            let inverters: &[(&str, Inverter)] = match self.token.qualifier {
                Qualifier::SmallWidth => &[
                    ("Ph", Inverter::SwToPh),
                    ("Lh", Inverter::SwToLh),
                    ("Pw", Inverter::SwToPw),
                    ("Lw", Inverter::SwToLw),
                ],
                Qualifier::Height => &[("Lw", Inverter::PhToLw), ("Pw", Inverter::LhToPw)],
                Qualifier::Width => &[("Lh", Inverter::PwToLh), ("Ph", Inverter::LwToPh)],
            };
            ui.selectable_value(&mut self.token.inverter, Inverter::Default, "no inverter");
            for &(name, inverter) in inverters {
                ui.selectable_value(&mut self.token.inverter, inverter, name);
            }
            ui.separator();
            ui.checkbox(&mut self.token.aspect_ratio, "a: aspect ratio");
            ui.checkbox(&mut self.token.ignore_multi_window, "i: ignore a shared screen");
        });

        let rows = Strategy::ALL.map(|strategy| {
            let token = Token { strategy, ..self.token };
            (token, d.factor(token), d.resolve(self.base, token), d.resolve(self.base, Token { px: true, ..token }))
        });
        let largest = rows.iter().map(|row| row.2).fold(1.0, f32::max);
        Grid::new("strategies").num_columns(6).striped(true).show(ui, |ui| {
            for title in ["Name", "Strategy", "Factor", "dp", "px", ""] {
                ui.strong(title);
            }
            ui.end_row();
            for (token, factor, dp, px) in rows {
                ui.monospace(token.to_string());
                ui.label(token.strategy.name());
                ui.monospace(format!("{factor:.4}"));
                ui.monospace(short(dp));
                ui.monospace(short(px));
                bar(ui, dp.max(0.0) / largest);
                ui.end_row();
            }
        });
        let percent = format!(
            "10% of the window: {} wide, {} high, {} of the smallest side",
            short(d.space_w(10.0)),
            short(d.space_h(10.0)),
            short(d.space_sw(10.0))
        );
        ui.label(percent);
    }

    pub fn load_json(&mut self) {
        // A document with an error changes nothing, so the last good one goes on working while you type.
        let mut strategies = Strategies::new();
        self.json_error = match strategies.load_json(&self.json) {
            Ok(()) => {
                self.strategies = strategies;
                None
            }
            Err(error) => Some(error.to_string()),
        };
    }

    fn custom_tab(&mut self, ui: &mut Ui, own: &Dimens, d: &Dimens) {
        ui.heading("Your own strategy");
        self.describe(ui, d);
        let base = self.base;
        let result = |ui: &mut Ui, resolved: &Resolved<'_>| {
            let (dp, sp) = (resolved.dp(base), resolved.sp(base));
            ui.monospace(format!("{base} -> {} dp, {} as text", short(dp), short(sp)));
        };

        ui.strong("A factor from code");
        ui.horizontal_wrapped(|ui| {
            ui.monospace("|m| (m.width() / 360.0).clamp(min, max)");
            ui.add(Slider::new(&mut self.limits.0, 0.5..=1.0).text("min"));
            ui.add(Slider::new(&mut self.limits.1, 1.0..=3.0).text("max"));
        });
        let (min, max) = self.limits;
        if let Ok(code) = ScalingStrategy::from_factor("code", move |m| (m.width() / 360.0).clamp(min, max)) {
            result(ui, &code.resolve(d.metrics()));
        }

        ui.separator();
        ui.strong("A formula in text");
        ui.add(TextEdit::singleline(&mut self.formula).code_editor().desired_width(own.space_w(60.0)));
        match ScalingStrategy::formula(&self.formula) {
            Ok(formula) => result(ui, &formula.resolve(d.metrics())),
            Err(error) => drop(ui.colored_label(ui.visuals().error_fg_color, error.to_string())),
        }

        ui.separator();
        ui.strong("A JSON document, the same for every AppDimens library");
        let editor = TextEdit::multiline(&mut self.json).code_editor().desired_width(own.space_w(80.0)).desired_rows(8);
        let changed = ScrollArea::vertical()
            .id_salt("json")
            .max_height(own.space_h(30.0))
            .show(ui, |ui| ui.add(editor).changed());
        if changed.inner {
            self.load_json();
        }
        if let Some(error) = &self.json_error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        Grid::new("custom").num_columns(4).striped(true).show(ui, |ui| {
            for title in ["Strategy", "dp", "text", "How"] {
                ui.strong(title);
            }
            ui.end_row();
            for strategy in self.strategies.iter().chain(self.strategies.built_in()) {
                let resolved = strategy.resolve(d.metrics());
                ui.monospace(strategy.id());
                ui.monospace(short(resolved.dp(base)));
                ui.monospace(short(resolved.sp(base)));
                ui.small(resolved.explain());
                ui.end_row();
            }
        });
    }

    fn resize_tab(&mut self, ui: &mut Ui, d: &Dimens) {
        ui.heading("The largest text that fits");
        self.describe(ui, d);
        ui.text_edit_singleline(&mut self.title);
        ui.horizontal_wrapped(|ui| {
            ui.add(Slider::new(&mut self.box_size.x, 40.0..=900.0).text("box width"));
            ui.add(Slider::new(&mut self.box_size.y, 10.0..=300.0).text("box height"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(Slider::new(&mut self.range.0, 4.0..=100.0).text("smallest"));
            ui.add(Slider::new(&mut self.range.1, 4.0..=200.0).text("largest"));
            ui.add(Slider::new(&mut self.range.2, 0.1..=10.0).text("step"));
        });
        // The limits also follow the screen, and the font scale of the user.
        let range = ResizeRange::new(d.assp(self.range.0), d.assp(self.range.1), self.range.2);
        let size_of = |ui: &Ui, size: f32| {
            let font = FontId::proportional(size);
            ui.painter().layout_no_wrap(self.title.clone(), font, Color32::WHITE).size()
        };
        let mut measures = 0;
        let size = range.fit_box(self.box_size.x, self.box_size.y, |size| {
            measures += 1;
            size_of(ui, size).into()
        });
        ui.label(format!("{} points, from {} candidates with {measures} measures", short(size), range.len()));
        let (rect, _) = ui.allocate_exact_size(self.box_size, Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, ACCENT);
        ui.painter_at(rect).text(
            rect.center(),
            Align2::CENTER_CENTER,
            &self.title,
            FontId::proportional(size),
            Color32::WHITE,
        );
    }

    fn units_tab(&mut self, ui: &mut Ui, d: &Dimens) {
        use appdimens::units::{radius, radius_from_circumference, to_px, to_sp, Unit};
        ui.heading("Physical units");
        self.describe(ui, d);
        let m = d.metrics();
        ui.label(format!("{} pixels per inch. A true size needs the real number of the panel.", short(m.ppi())));
        Grid::new("units").num_columns(6).striped(true).show(ui, |ui| {
            for title in ["", "dp", "px", "sp", "radius", "radius of a loop"] {
                ui.strong(title);
            }
            ui.end_row();
            for (name, unit) in [("mm", Unit::Mm), ("cm", Unit::Cm), ("inch", Unit::Inch), ("dp", Unit::Dp)] {
                ui.label(format!("{} {name}", self.base));
                for convert in [appdimens::units::to_dp, to_px, to_sp, radius, radius_from_circumference] {
                    ui.monospace(short(convert(self.base, unit, m)));
                }
                ui.end_row();
            }
        });
        ui.label("A ruler of 5 cm:");
        let (rect, _) = ui.allocate_exact_size(vec2(d.cm(5.0) + 1.0, 40.0), Sense::hover());
        let stroke = ui.visuals().widgets.noninteractive.fg_stroke;
        for mm in 0..=50 {
            let x = rect.left() + d.mm(mm as f32);
            let length = if mm % 10 == 0 { 30.0 } else { 14.0 };
            ui.painter().vline(x, rect.top()..=rect.top() + length, stroke);
        }
    }

    fn text_tab(&mut self, ui: &mut Ui, d: &Dimens) {
        ui.heading("Text and the font scale");
        self.describe(ui, d);
        ui.label("Move the font scale above. Text that people read must follow it.");
        let readable = self.strategies.get("readableText").map_or(0.0, |s| d.csp(self.base, s));
        for (name, size, note) in [
            ("assp", d.assp(self.base), "follows it"),
            ("asem", d.asem(self.base), "ignores it: only for text that is part of a drawing"),
            ("csp, readableText", readable, "a preset that follows it up to 1.3"),
        ] {
            ui.label(format!("{name}: {}, {note}", short(size)));
            ui.label(RichText::new("The quick brown fox jumps over the lazy dog").size(size));
        }
    }
}

fn bar(ui: &mut Ui, part: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(160.0, 12.0), Sense::hover());
    let filled = Rect::from_min_size(rect.min, vec2(rect.width() * part, rect.height()));
    ui.painter().rect_filled(filled, CornerRadius::same(3), ACCENT);
}

/// A screen with a bar on top, a picture, a title, two lines and a button. `zoom` only makes the copy small.
fn card(ui: &Ui, screen: Rect, zoom: f32, dp: impl Fn(f32) -> f32, sp: impl Fn(f32) -> f32) {
    let painter = ui.painter_at(screen);
    let radius = |v: f32| CornerRadius::same((dp(v) * zoom).min(255.0) as u8);
    let gap = dp(16.0) * zoom;
    painter.rect_filled(screen, CornerRadius::ZERO, Color32::from_gray(236));
    let bar = Rect::from_min_size(screen.min, vec2(screen.width(), dp(56.0) * zoom));
    painter.rect_filled(bar, CornerRadius::ZERO, ACCENT);
    let text = |x: f32, y: f32, align, words: &str, size: f32, color| {
        painter.text(pos2(x, y), align, words, FontId::proportional((sp(size) * zoom).max(0.5)), color);
    };
    text(bar.left() + gap, bar.center().y, Align2::LEFT_CENTER, "Inbox", 20.0, Color32::WHITE);

    let body =
        Rect::from_min_max(pos2(screen.left() + gap, bar.bottom() + gap), pos2(screen.right() - gap, screen.bottom()));
    let card = Rect::from_min_size(body.min, vec2(body.width().max(0.0), dp(190.0) * zoom));
    painter.rect_filled(card, radius(12.0), Color32::WHITE);
    let picture = dp(48.0) * zoom;
    let left = card.left() + gap;
    let top = card.top() + gap;
    painter.circle_filled(
        pos2(left + picture / 2.0, top + picture / 2.0),
        picture / 2.0,
        Color32::from_rgb(21, 128, 61),
    );
    let dark = Color32::from_gray(30);
    let beside = left + picture + gap;
    text(beside, top, Align2::LEFT_TOP, "Write 16 once", 18.0, dark);
    text(beside, top + picture, Align2::LEFT_BOTTOM, "The right size everywhere", 14.0, Color32::from_gray(95));
    let button =
        Rect::from_min_size(pos2(left, card.bottom() - gap - dp(48.0) * zoom), vec2(dp(120.0), dp(48.0)) * zoom);
    painter.rect_filled(button, radius(24.0), ACCENT);
    painter.text(
        button.center(),
        Align2::CENTER_CENTER,
        "Open",
        FontId::proportional((sp(16.0) * zoom).max(0.5)),
        Color32::WHITE,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws two frames in a window of this size, without opening one, and gives back every text on it.
    fn texts(gallery: &mut Gallery, width: f32, height: f32) -> String {
        fn collect(shape: &egui::Shape, out: &mut String) {
            match shape {
                egui::Shape::Text(text) => {
                    out.push_str(text.galley.text());
                    out.push('\n');
                }
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
                _ => {}
            }
        }
        // Loading the fonts takes longer than drawing, so each test does it once.
        thread_local!(static CONTEXT: egui::Context = egui::Context::default());
        let ctx = CONTEXT.with(Clone::clone);
        let mut out = String::new();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height))),
                ..Default::default()
            };
            let mut frame = ctx.run_ui(input, |ui| gallery.show(ui));
            frame.textures_delta.clear(); // nothing is painted
            out.clear();
            frame.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut out));
        }
        out
    }

    #[test]
    fn every_tab_in_every_screen() {
        let mut gallery = Gallery::default();
        let screens = presets().map(|(_, m)| Some(m)).into_iter().chain([None]);
        for screen in screens {
            for tab in Tab::ALL {
                for (width, height) in [(360.0, 740.0), (740.0, 360.0), (1920.0, 1080.0)] {
                    (gallery.screen, gallery.tab) = (screen, tab);
                    let shown = texts(&mut gallery, width, height);
                    assert!(shown.contains("smallest side"), "{tab:?} at {width} x {height}: {shown}");
                }
            }
        }
    }

    #[test]
    fn it_shows_the_right_numbers() {
        let mut gallery = Gallery { tab: Tab::Strategies, screen: Some(presets()[0].1), ..Gallery::default() };
        let shown = texts(&mut gallery, 1600.0, 1200.0);
        for expected in ["21.92", "57.54", "asdp", "411 x 914 dp"] {
            assert!(shown.contains(expected), "{expected} in {shown}");
        }
        // The window of the application, after a resize.
        gallery.screen = None;
        assert!(texts(&mut gallery, 600.0, 1500.0).contains("32.00"));
        assert!(texts(&mut gallery, 900.0, 1500.0).contains("48.00"));
    }

    #[test]
    fn mistakes_are_shown_and_the_last_good_document_stays() {
        let mut gallery = Gallery { tab: Tab::Custom, screen: Some(presets()[0].1), ..Gallery::default() };
        assert!(texts(&mut gallery, 1600.0, 1600.0).contains("brand"));
        gallery.json.push('}');
        gallery.load_json();
        gallery.formula = "base * swidth".into();
        let shown = texts(&mut gallery, 1600.0, 1600.0);
        for expected in ["invalid JSON", "unknown name \"swidth\"", "television", "brand"] {
            assert!(shown.contains(expected), "{expected} in {shown}");
        }
    }
}
