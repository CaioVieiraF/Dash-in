use iced::widget::{
    Container, Scrollable,
    scrollable::{self, Rail},
};

use crate::Message;

pub fn scrollable(content: Container<Message>) -> Scrollable<Message> {
    iced::widget::scrollable(content).style(scrollable::default)
}
