//! appdimens with iced: `responsive` gives the view the sizes of the window, and follows it.

use appdimens_iced::responsive;
use iced::widget::{button, column, container, text};
use iced::{Element, Fill};

#[derive(Default)]
struct App {
    pressed: u32,
}

#[derive(Debug, Clone)]
enum Message {
    Pressed,
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Pressed => self.pressed += 1,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        responsive(|d| {
            let card = column![
                text("AppDimens with iced").size(d.assp(24.0)),
                text(format!("16 is {:.2} in this window", d.asdp(16.0))).size(d.assp(16.0)),
                button(text(format!("Pressed {} times", self.pressed)).size(d.assp(16.0)))
                    .padding(d.asdp(12.0))
                    .on_press(Message::Pressed),
            ];
            container(card.spacing(d.asdp(12.0))).padding(d.asdp(24.0)).center(Fill).into()
        })
        .into()
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("AppDimens with iced")
        .window_size((411.0, 700.0))
        .run()
}

#[test]
fn a_resize_changes_the_sizes() {
    use iced::advanced::{layout::Limits, widget::Tree};

    let app = App::default();
    let mut view = app.view();
    let mut tree = Tree::new(&view);
    let renderer = iced::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let mut card = |width, height| {
        let limits = Limits::new(iced::Size::ZERO, iced::Size::new(width, height));
        view.as_widget_mut().layout(&mut tree, &renderer, &limits).children()[0].children()[0].size()
    };
    assert!(card(600.0, 1066.0).width > card(300.0, 533.0).width);
}
