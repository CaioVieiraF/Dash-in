use iced::{
    Subscription,
    widget::text_input::Id,
    window::{self, Event},
};

use crate::Message;

use super::DashIn;

pub fn on_window_event(_: &DashIn) -> Subscription<Message> {
    window::events().map(|(_id, event)| match event {
        Event::Unfocused => Message::Close,
        _ => Message::PromptFocus(Id::from("prompt")),
    })
}
