//! Restore and reveal the main window.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager};

use crate::state::AppState;
use crate::{commands, webview_memory};

/// Minimum logical-pixel overlap for a saved window position to be considered
/// on-screen. Mirrors `MIN_VISIBLE_OVERLAP` in `miniPlayer.ts`.
const MIN_VISIBLE_OVERLAP: f64 = 80.0;
static REVEALED: AtomicBool = AtomicBool::new(false);

/// Returns `true` when the saved logical bounds overlap at least
/// [`MIN_VISIBLE_OVERLAP`] logical pixels with at least one available monitor.
/// Falls back to `true` (optimistic restore) when the monitor list cannot be
/// queried. Mirrors the frontend `boundsAreVisible` check in `miniPlayer.ts`.
fn bounds_on_screen(
    window: &tauri::WebviewWindow,
    b: &commands::preferences::MainWindowBounds,
) -> bool {
    let Ok(monitors) = window.available_monitors() else {
        return true; // can't query — optimistically restore the saved position
    };
    monitors.iter().any(|m| {
        let scale = m.scale_factor();
        let mx = m.position().x as f64 / scale;
        let my = m.position().y as f64 / scale;
        let mw = m.size().width as f64 / scale;
        let mh = m.size().height as f64 / scale;
        let overlap_x = (b.x + b.width).min(mx + mw) - b.x.max(mx);
        let overlap_y = (b.y + b.height).min(my + mh) - b.y.max(my);
        overlap_x >= MIN_VISIBLE_OVERLAP && overlap_y >= MIN_VISIBLE_OVERLAP
    })
}

/// Restore the saved bounds before showing the main window for the first time.
pub(crate) async fn restore_bounds_and_reveal(app: AppHandle) -> bool {
    apply_saved_chrome(&app).await;
    let state = app.state::<AppState>();
    if let Some(bounds) = commands::preferences::load_main_window_bounds(&state.app_db).await {
        if let Some(window) = app.get_webview_window("main") {
            if let Err(err) = window.set_size(tauri::LogicalSize::new(bounds.width, bounds.height))
            {
                tracing::warn!(?err, "failed to restore main-window size");
            }
            // Only restore the saved position when it still overlaps a real
            // monitor — a disconnected display would otherwise place the
            // window fully off-screen with no easy way to drag it back.
            if bounds_on_screen(&window, &bounds) {
                if let Err(err) =
                    window.set_position(tauri::LogicalPosition::new(bounds.x, bounds.y))
                {
                    tracing::warn!(?err, "failed to restore main-window position");
                }
            }
        }
    }
    reveal_main(&app)
}

pub(super) async fn apply_saved_chrome(app: &AppHandle) {
    let state = app.state::<AppState>();
    // Before the reveal, not after: the window is created hidden, so a
    // user who asked Keepraw Music to draw its own frame never sees the
    // desktop's appear and vanish (#696).
    if let Err(err) = commands::preferences::apply_window_chrome(
        app,
        commands::preferences::load_window_chrome(&state.app_db).await,
    ) {
        // The window keeps whatever it was created with, which is the
        // desktop's frame. Worth a line, never worth failing a launch --
        // but the interface must be told, or it would draw a title bar
        // over the one this window still has.
        tracing::warn!(?err, "could not apply the stored window chrome");
        commands::preferences::mark_window_chrome_unapplied();
    }
}

pub(super) fn show_main_window(app: &AppHandle) {
    if !REVEALED.load(Ordering::Acquire) {
        return;
    }
    #[cfg(windows)]
    if super::tray::restore(app) {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        webview_memory::sync(&window);
    }
}

pub(super) fn reveal_main(app: &AppHandle) -> bool {
    let Some(main) = app.get_webview_window("main") else {
        tracing::warn!("main window handoff: main window missing at reveal time");
        return false;
    };
    if let Err(err) = main.show() {
        tracing::warn!(?err, "main window handoff: main.show failed");
        return false;
    }
    let _ = main.set_focus();
    webview_memory::sync(&main);
    REVEALED.store(true, Ordering::Release);
    true
}
