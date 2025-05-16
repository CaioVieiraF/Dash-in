use iced::Task;

use crate::Message;

use super::DashIn;

fn open_app(name: impl Into<String>) {
    let name = name.into();
    println!("{name}");
}

pub fn update(state: &mut DashIn, message: Message) -> Task<Message> {
    match message {
        Message::Search(content) => {
            state.search_app_list = state
                .all_apps
                .iter()
                .filter(|x| x.to_lowercase().contains(&content.to_lowercase()))
                .map(|y| *y)
                .collect();
            state.input = content;
            Task::none()
        }
        Message::Launch => {
            if let Some(name) = &state.app_name {
                open_app(name);
            }

            iced::exit()
        }
    }
}
