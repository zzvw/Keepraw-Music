use tauri::AppHandle;
#[cfg(target_os = "windows")]
use tauri::Manager;

#[derive(serde::Deserialize)]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub struct TaskbarLabels {
    pub previous: String,
    pub next: String,
    pub play: String,
    pub pause: String,
}

#[tauri::command]
pub fn set_taskbar_labels(app: AppHandle, labels: TaskbarLabels, language: String) {
    #[cfg(target_os = "windows")]
    if let Err(err) = crate::startup::tray::set_language(&app, language == "zh-CN") {
        tracing::warn!(%err, "could not set the tray language");
    }
    #[cfg(target_os = "windows")]
    if let Some(buttons) = app.try_state::<crate::taskbar_buttons::TaskbarButtons>() {
        buttons.set_labels(crate::taskbar_buttons::Labels {
            previous: labels.previous,
            next: labels.next,
            play: labels.play,
            pause: labels.pause,
        });
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (app, labels, language);
}
