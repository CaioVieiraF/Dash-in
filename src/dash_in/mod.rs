pub mod subscription;
pub mod update;
pub mod view;

use std::sync::Arc;
pub use subscription::on_window_event;
pub use update::update;
pub use view::view;

use iced::{Color, Theme, theme::Palette};

#[derive(Default)]
pub enum LaunchMode {
    #[default]
    AppLauncher,
    AiPrompt,
}

pub struct DashIn<'a> {
    input: String,
    mode: LaunchMode,
    output_from_ai: String,
    app_name: Option<&'a str>,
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
            input: String::from(""),
            mode: LaunchMode::default(),
            app_name: Option::default(),
            output_from_ai: String::from("Result will be shown here..."),
            all_apps: Arc::from(app_list.clone()),
            search_app_list: Arc::from(app_list),
        }
    }
}

impl DashIn<'_> {
    pub fn with_mode<'a>(mode: LaunchMode) -> DashIn<'a> {
        DashIn {
            mode,
            ..Default::default()
        }
    }
    pub fn theme(&self) -> Theme {
        let base_palette = Theme::KanagawaDragon.palette();
        let new_palette = Palette {
            background: Color::from_rgba(0.0, 0.0, 0.0, 0.0),
            primary: base_palette.background,
            ..base_palette
        };

        Theme::custom("DashIn".to_string(), new_palette)
    }
}
