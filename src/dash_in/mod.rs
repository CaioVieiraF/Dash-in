pub mod subscription;
pub mod update;
pub mod view;

use std::sync::Arc;
pub use subscription::subscription;
pub use update::update;
pub use view::view;

use iced::{Theme, widget::text_input::Id};

#[derive(Default)]
enum LaunchMode {
    #[default]
    AppLauncher,
    AiPrompt,
}

pub struct DashIn<'a> {
    input: String,
    input_field: Option<Id>,
    app_name: Option<String>,
    all_apps: Arc<[&'a str]>,
    search_app_list: Arc<[&'a str]>,
}

fn list_apps<'a>() -> Vec<&'a str> {
    //let raw_apps = fs::read_dir("").unwrap();
    let apps = vec!["firefox", "alacritty", "steam"];
    apps
}

impl Default for DashIn<'_> {
    fn default() -> Self {
        let app_list = list_apps();
        DashIn {
            input: String::default(),
            input_field: Option::default(),
            app_name: Option::default(),
            all_apps: Arc::from(app_list.clone()),
            search_app_list: Arc::from(app_list),
        }
    }
}

impl DashIn<'_> {
    pub fn theme(&self) -> Theme {
        Theme::KanagawaDragon
    }
}
