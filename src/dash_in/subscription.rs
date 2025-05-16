use iced::{Subscription, window};

use crate::Message;

use super::DashIn;

pub fn subscription(state: &DashIn) -> Subscription<Message> {
    if let Some(_id) = &state.input_field {
        window::open_events().map(|_id| Message::Launch)
    } else {
        window::open_events().map(|_id| Message::Launch)
    }
}
