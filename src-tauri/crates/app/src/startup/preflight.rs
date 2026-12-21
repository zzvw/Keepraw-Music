//! What has to be decided or refused before the builder, the logger or
//! any window exists.

use crate::error::AppError;
use crate::{backup_prompt, db, display_backend, paths, render_mode};

use super::fatal::{exit_on_request, report_fatal_and_exit};

/// Decide how the interface will be drawn, before anything can draw it.
///
/// Runs before the webview exists, because the environment variables it
/// sets are read by the web engine when *its* process starts and the
/// `main` webview is created by `Builder::build` — before `setup` runs
/// at all. And before logging, because it mutates the process
/// environment and the logger owns a thread.
///
/// Non-fatal in every direction: a missing app-data directory means no
/// marker can be armed, which is exactly where the app was before this
/// existed, and is not a reason to refuse to start.
pub(crate) fn preflight_render_mode(identifier: &str) {
    match paths::AppPaths::root_for_identifier(identifier) {
        Ok(root) => {
            #[cfg(windows)]
            if let Err(err) = super::legacy_import::import(&root) {
                report_fatal_and_exit(&AppError::Other(format!(
                    "Couldn't copy the WaveFlow library. Close WaveFlow, then restart Keepraw Music. The original library was not changed.\n\n{err}"
                )));
            }
            // Before anything builds a window, like the renderer: GTK
            // reads `GDK_BACKEND` when it initialises (#894).
            display_backend::decide(&root);
            render_mode::decide(root);
        }
        Err(err) => {
            // Logging is not up yet, so this goes to stderr — the only
            // place there is. It is also the one case where nothing was
            // recorded at all, so silence would leave no trace anywhere.
            eprintln!("keepraw: no app-data dir ({err}); the renderer fallback is inactive");
        }
    }
}

/// Vet the databases startup is about to open, and stop with an
/// explanation if one of them came from a newer build — or, when one is
/// about to migrate and could not be copied first, ask the user whether
/// to go on, and stop if they say no.
///
/// Runs from [`run`] before `tauri::Builder` is even constructed, so a
/// refusal costs the user a dialog instead of a mystery. The detection
/// itself stays in [`db::schema_guard`], which the real opens call
/// again downstream; this is the early, best-effort pass whose only
/// privilege is being able to talk to the user.
///
/// Anything short of a verdict — no app-data dir, no database yet, a
/// file it can't read — proceeds to normal startup.
pub(crate) fn preflight_schema_guard(identifier: &str) {
    let root = match paths::AppPaths::root_for_identifier(identifier) {
        Ok(root) => root,
        Err(err) => {
            tracing::warn!(%err, "startup pre-flight: no app-data dir, skipping");
            return;
        }
    };

    let paths = paths::AppPaths::from_root(root);
    match tauri::async_runtime::block_on(db::schema_guard::preflight(
        &paths,
        &backup_prompt::ask_at_launch,
    )) {
        None => {}
        // The user was just asked and chose to stop: no second dialog.
        Some(AppError::PreMigrationBackupDeclined { .. }) => exit_on_request(),
        Some(err) => report_fatal_and_exit(&err),
    }
}
