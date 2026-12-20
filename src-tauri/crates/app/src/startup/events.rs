//! The handlers `run` registers on the builder: a second launch, the
//! window events, and the run events.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Manager, WindowEvent};

use crate::audio::AudioEngine;
use crate::{launch_args, render_mode, skin_recovery, webview_memory};

use super::resume_point::write_resume_point;
use super::window::show_main_window;

/// A launch turned away by the single-instance plugin, seen from the
/// instance that is already running.
pub(crate) fn on_second_instance(app: &AppHandle, argv: Vec<String>, cwd: String) {
    // The launch that was just turned away armed the renderer
    // marker before this plugin could stop it — it runs from
    // inside `Builder`, and the marker has to be on disk before
    // any window can fail to paint. Left there, it would send
    // the *next* launch into software rendering because someone
    // opened the app twice (#595). This instance is the one
    // that knows the truth, so it writes it back.
    render_mode::restore_after_duplicate_launch();
    skin_recovery::restore_after_duplicate_launch();
    show_main_window(app);
    // A file the turned-away launch was opened with plays here, and
    // a handoff it carried is taken over here.
    launch_args::open_when_ready(app, argv, Some(std::path::Path::new(&cwd)));
}

pub(crate) fn on_window_event(window: &tauri::Window, event: &WindowEvent) {
    match event {
        WindowEvent::CloseRequested { .. } if window.label() == "main" => {
            if let Some(engine) = window.app_handle().try_state::<Arc<AudioEngine>>() {
                engine.shared().paused_output.store(true, Ordering::Release);
            }
        }
        WindowEvent::Destroyed if window.label() == "main" => {
            webview_memory::forget("main");
            crate::power::set_window_seen(false);
        }
        WindowEvent::Resized(_) | WindowEvent::Focused(_) if window.label() == "main" => {
            if let Some(webview) = window.app_handle().get_webview_window(window.label()) {
                #[cfg(windows)]
                super::tray::destroy_if_minimized(&webview);
                webview_memory::sync(&webview);
            }
        }
        _ => {}
    }
}

pub(crate) fn on_run_event(app: &AppHandle, event: tauri::RunEvent) {
    #[cfg(windows)]
    if let tauri::RunEvent::ExitRequested { code, api, .. } = &event {
        if super::tray::keep_running_after_close(*code) {
            api.prevent_exit();
            super::tray::restore_pending(app);
        }
    }
    // macOS opens files by sending them to the running app rather
    // than on its command line, at launch as well as later.
    #[cfg(target_os = "macos")]
    if let tauri::RunEvent::Opened { urls } = &event {
        let paths = launch_args::paths_from_urls(urls);
        if !paths.is_empty() {
            show_main_window(app);
            launch_args::play_when_ready(app, paths);
        }
    }
    if matches!(event, tauri::RunEvent::Exit) {
        skin_recovery::graceful_exit();
        tauri::async_runtime::block_on(async {
            let engine = app.try_state::<Arc<AudioEngine>>();
            // Silent first, as the close path makes it: the ring still
            // holds audio that would play through both writes below.
            if let Some(engine) = &engine {
                engine.shared().paused_output.store(true, Ordering::Release);
            }
            write_resume_point(app).await;
            // After the resume point, which reads the position the
            // shutdown is about to leave behind.
            if let Some(engine) = engine {
                engine.shut_down_and_flush(Duration::from_secs(2)).await;
            }
        });
    }
}
