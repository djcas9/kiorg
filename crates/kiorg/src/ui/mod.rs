pub mod center_panel;
pub mod egui_notify;
pub mod file_list;
pub mod help_window;
pub mod left_panel;
pub mod notification;
pub mod path_nav;
pub mod popup;
pub mod preview;
pub mod right_panel;
pub mod search_bar;
pub mod separator;
pub mod style;

#[cfg(not(target_arch = "wasm32"))]
pub mod terminal;

#[cfg(target_arch = "wasm32")]
pub mod terminal {
    pub struct TerminalContext;

    impl TerminalContext {
        // Using impl AsRef<std::path::Path> allows both &Path and PathBuf to be passed
        pub fn new(
            _ctx: &egui::Context,
            _path: impl AsRef<std::path::Path>,
        ) -> Result<Self, String> {
            Err("Terminal not supported in browser".to_string())
        }
    }

    pub fn draw(_ctx: &egui::Context, _app: &mut crate::app::Kiorg) {}
}

pub mod top_banner;

#[cfg(not(target_arch = "wasm32"))]
pub mod update;

#[cfg(target_arch = "wasm32")]
pub mod update {
    #[derive(Debug, Clone)]
    pub struct Release;
    #[derive(Debug, Clone)]
    pub struct UpdateProgressData;
    pub fn show_update_confirm_popup(_ctx: &egui::Context, _app: &mut crate::app::Kiorg) {}
    pub fn show_update_progress(_ctx: &egui::Context, _app: &mut crate::app::Kiorg) {}
    pub fn show_update_restart_popup(_ctx: &egui::Context, _app: &mut crate::app::Kiorg) {}
    pub fn check_for_updates(_app: &mut crate::app::Kiorg) {}
}

#[cfg(target_arch = "wasm32")]
pub struct TerminalContext;

#[cfg(target_arch = "wasm32")]
impl TerminalContext {
    // This MUST be inside an impl block to satisfy TerminalContext::new calls
    pub fn new(_ctx: &egui::Context, _path: &std::path::Path) -> Result<Self, String> {
        Err("Terminal not supported in browser".to_string())
    }
}
