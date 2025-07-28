use iced::{Color, Theme, task::Handle, theme::Palette, widget::markdown};

pub use subscription::on_window_event;
pub use update::update;
pub use view::view;

use crate::ollama::Ollama;

pub mod subscription;
pub mod update;
pub mod view;

pub enum LaunchMode {
    AppLauncher {
        app_name: Option<String>,
        search_app_list: Vec<String>,
        all_apps: Vec<String>,
    },
    AiPrompt {
        output: Vec<markdown::Item>,
        ollama: Ollama,
    },
}

impl Default for LaunchMode {
    fn default() -> Self {
        let app_list = list_apps();
        LaunchMode::AppLauncher {
            app_name: Some(String::default()),
            all_apps: app_list.clone(),
            search_app_list: app_list,
        }
    }
}

impl LaunchMode {
    pub fn ai() -> LaunchMode {
        LaunchMode::AiPrompt {
            output: markdown::parse("Result will be shown here...").collect(),
            ollama: Ollama::default(),
        }
    }
}

pub struct DashIn {
    input: String,
    mode: LaunchMode,
    awaiting: bool,
}

fn list_apps<'a>() -> Vec<String> {
    //let raw_apps = fs::read_dir("").unwrap();
    let apps = vec![
        "firefox".to_string(),
        "alacritty".to_string(),
        "steam".to_string(),
    ];
    apps
}

impl Default for DashIn {
    fn default() -> Self {
        DashIn {
            input: String::from(""),
            mode: LaunchMode::default(),
            awaiting: false,
        }
    }
}

impl DashIn {
    pub fn with_mode<'a>(mode: LaunchMode) -> DashIn {
        DashIn {
            mode,
            ..Default::default()
        }
    }
    pub fn theme(&self) -> Theme {
        let base_palette = Theme::KanagawaDragon.palette();
        let new_palette = Palette {
            background: Color::from_rgba(0.0, 0.0, 0.0, 0.0),
            ..base_palette
        };

        Theme::custom("DashIn".to_string(), new_palette)
    }
}
