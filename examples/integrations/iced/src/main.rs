//! appdimens with iced: the window tells its size, and the view asks for the sizes.

use appdimens::{Dimens, Metrics};
use iced::widget::{button, column, container, text};
use iced::{window, Element, Fill, Subscription};

struct App {
    d: Dimens,
}

#[derive(Debug, Clone)]
enum Message {
    Resized(iced::Size),
    Pressed,
}

const WINDOW: iced::Size = iced::Size::new(411.0, 700.0);

impl App {
    fn new() -> Self {
        App { d: Dimens::new(Metrics::new(WINDOW.width, WINDOW.height)) }
    }

    fn update(&mut self, message: Message) {
        if let Message::Resized(size) = message {
            // iced draws the view again after each message, with the new sizes.
            self.d.set_metrics(self.d.metrics().with_size(size.width, size.height));
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let d = &self.d;
        let card = column![
            text("AppDimens with iced").size(d.assp(24.0)),
            text(format!("16 is {:.2} in this window", d.asdp(16.0))).size(d.assp(16.0)),
            button(text("Continue").size(d.assp(16.0))).padding(d.asdp(12.0)).on_press(Message::Pressed),
        ];
        container(card.spacing(d.asdp(12.0))).padding(d.asdp(24.0)).center(Fill).into()
    }

    fn subscription(&self) -> Subscription<Message> {
        window::resize_events().map(|(_, size)| Message::Resized(size))
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .subscription(App::subscription)
        .title("AppDimens with iced")
        .window_size(WINDOW)
        .run()
}

#[test]
fn a_resize_changes_the_sizes() {
    let mut app = App::new();
    let _ = app.view();
    app.update(Message::Resized(iced::Size::new(600.0, 900.0)));
    assert_eq!(app.d.sdp(16.0), 32.0);
}
