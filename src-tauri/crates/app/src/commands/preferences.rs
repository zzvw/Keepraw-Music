//! App-wide preferences and main-window settings.

use std::sync::atomic::{AtomicBool, Ordering};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tauri_plugin_autostart::ManagerExt;

use crate::{error::AppResult, state::AppState};

const KEY_SORT_IGNORE_ARTICLES: &str = "library.sort_ignore_articles";

/// Hydrate whether artist and album listings set a leading article aside
/// ("The Beatles" under B) once at boot. Missing key → `true`. The value
/// lives in the `NAME` collation's process-wide flag, which every listing
/// reads; this only puts the stored choice there.
pub async fn load_sort_ignore_articles(app_db: &SqlitePool) {
    let stored = sqlx::query_scalar::<_, String>("SELECT value FROM app_setting WHERE key = ?")
        .bind(KEY_SORT_IGNORE_ARTICLES)
        .fetch_optional(app_db)
        .await
        .unwrap_or_else(|err| {
            tracing::warn!(%err, "could not read library.sort_ignore_articles; using the default");
            None
        });
    let enabled = stored.map(|v| v == "true" || v == "1").unwrap_or(true);
    keepraw_music_core::repository::sqlite::collation::set_ignore_articles(enabled);
}

#[tauri::command]
pub async fn get_sort_ignore_articles() -> AppResult<bool> {
    Ok(keepraw_music_core::repository::sqlite::collation::ignores_articles())
}

#[tauri::command]
pub async fn set_sort_ignore_articles(
    state: tauri::State<'_, AppState>,
    enabled: bool,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO app_setting (key, value, value_type, updated_at)
         VALUES (?, ?, 'bool', ?)
         ON CONFLICT(key) DO UPDATE
            SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(KEY_SORT_IGNORE_ARTICLES)
    .bind(if enabled { "true" } else { "false" })
    .bind(Utc::now().timestamp_millis())
    .execute(&state.app_db)
    .await?;
    // After the write: a failed save must not leave the listings sorted
    // one way while the next launch sorts them the other.
    keepraw_music_core::repository::sqlite::collation::set_ignore_articles(enabled);
    Ok(())
}

#[tauri::command]
pub async fn get_auto_start(app: tauri::AppHandle) -> AppResult<bool> {
    Ok(app.autolaunch().is_enabled().unwrap_or(false))
}

#[tauri::command]
pub async fn set_auto_start(app: tauri::AppHandle, enabled: bool) -> AppResult<()> {
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|err| crate::error::AppError::Other(format!("autostart: {err}")))?;
    Ok(())
}

/// UI zoom level (1.0 = 100 %). Stored in `app_setting` because it's a
/// machine-level preference: a 4K user and a 1080p user on the same
/// box would never share a comfortable zoom, but switching profiles
/// on the same screen shouldn't reset the choice.
///
/// The frontend reads this on boot via `getUiZoom`, applies it through
/// `getCurrentWebviewWindow().setZoom(level)`, and rewrites the row
/// whenever the user nudges the level via the Settings card or the
/// `Ctrl+=` / `Ctrl+-` / `Ctrl+0` shortcuts. The backend keeps it
/// stateless — no atomic mirror because nothing in the hot path needs
/// to read it.
const KEY_UI_ZOOM: &str = "ui.zoom_level";

/// Bounds shared with the frontend. The Settings UI clamps to the
/// same range; this is a server-side safety net so a stray
/// `set_ui_zoom(50)` from a future caller can't blow the layout away
/// (Tauri's `set_zoom` would accept it silently).
const UI_ZOOM_MIN: f64 = 0.5;
const UI_ZOOM_MAX: f64 = 2.0;

#[tauri::command]
pub async fn get_ui_zoom(state: tauri::State<'_, AppState>) -> AppResult<f64> {
    let raw: Option<String> = sqlx::query_scalar("SELECT value FROM app_setting WHERE key = ?")
        .bind(KEY_UI_ZOOM)
        .fetch_optional(&state.app_db)
        .await?;
    let zoom = raw
        .as_deref()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX))
        .unwrap_or(1.0);
    Ok(zoom)
}

#[tauri::command]
pub async fn set_ui_zoom(state: tauri::State<'_, AppState>, zoom: f64) -> AppResult<()> {
    let clamped = if zoom.is_finite() {
        zoom.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX)
    } else {
        1.0
    };
    // `app_setting.value_type` CHECK constraint only accepts
    // `'string' | 'int' | 'bool' | 'json'` (initial migration). We
    // serialize the zoom as a stringified float anyway, so
    // `'string'` is the honest tag — adding `'real'` would require
    // a migration that none of the persisted keys actually need.
    sqlx::query(
        "INSERT INTO app_setting (key, value, value_type, updated_at)
         VALUES (?, ?, 'string', ?)
         ON CONFLICT(key) DO UPDATE
            SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(KEY_UI_ZOOM)
    .bind(format!("{clamped}"))
    .bind(Utc::now().timestamp_millis())
    .execute(&state.app_db)
    .await?;
    Ok(())
}

/// The version whose "What's new" the installation is past. App-wide: an
/// update arrives once per installation, and a second profile does not see
/// the panel again. The comparison lives with the pages, in
/// `src/lib/whatsNew.ts`; this only keeps the string.
const KEY_WHATS_NEW_MARKER: &str = "whats_new.seen_version";

async fn read_whats_new_marker(pool: &sqlx::SqlitePool) -> AppResult<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT value FROM app_setting WHERE key = ?")
            .bind(KEY_WHATS_NEW_MARKER)
            .fetch_optional(pool)
            .await?,
    )
}

async fn write_whats_new_marker(pool: &sqlx::SqlitePool, version: &str) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO app_setting (key, value, value_type, updated_at)
         VALUES (?, ?, 'string', ?)
         ON CONFLICT(key) DO UPDATE
            SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(KEY_WHATS_NEW_MARKER)
    .bind(version)
    .bind(Utc::now().timestamp_millis())
    .execute(pool)
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn get_whats_new_marker(state: tauri::State<'_, AppState>) -> AppResult<Option<String>> {
    read_whats_new_marker(&state.app_db).await
}

#[tauri::command]
pub async fn set_whats_new_marker(
    state: tauri::State<'_, AppState>,
    version: String,
) -> AppResult<()> {
    write_whats_new_marker(&state.app_db, &version).await
}

const KEY_MAIN_WINDOW_BOUNDS: &str = "main_window.bounds";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MainWindowBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Shared validity predicate for persisted bounds. Mirrors the guard in
/// `set_main_window_bounds` so corrupted or
/// default-zero rows stored by a previous build are never applied.
fn bounds_are_valid(b: &MainWindowBounds) -> bool {
    b.x.is_finite()
        && b.y.is_finite()
        && b.width.is_finite()
        && b.height.is_finite()
        && b.width > 0.0
        && b.height > 0.0
}

/// Non-command helper used by the `app://ready` boot path (`startup/setup.rs`) to read
/// the persisted main-window bounds before the window is made visible, so
/// the window appears at the saved size/position with no jump.
pub async fn load_main_window_bounds(app_db: &SqlitePool) -> Option<MainWindowBounds> {
    let raw: Option<String> =
        match sqlx::query_scalar("SELECT value FROM app_setting WHERE key = ?")
            .bind(KEY_MAIN_WINDOW_BOUNDS)
            .fetch_optional(app_db)
            .await
        {
            Ok(v) => v,
            Err(err) => {
                // A query failure (e.g. a transient SQLITE_BUSY at boot) is NOT the
                // same as "no saved bounds": log it so the read error is
                // diagnosable instead of silently masquerading as a first-run
                // default. We still fall back to `None` — the splash handoff must
                // reveal the window at default bounds rather than block on a
                // cosmetic bounds read (see `restore_bounds_and_reveal` in `startup/window.rs`).
                tracing::warn!(?err, "failed to read persisted main-window bounds");
                None
            }
        };
    raw.and_then(|s| serde_json::from_str::<MainWindowBounds>(&s).ok())
        .filter(bounds_are_valid)
}

#[tauri::command]
pub async fn get_main_window_bounds(
    state: tauri::State<'_, AppState>,
) -> AppResult<Option<MainWindowBounds>> {
    let raw: Option<String> = sqlx::query_scalar("SELECT value FROM app_setting WHERE key = ?")
        .bind(KEY_MAIN_WINDOW_BOUNDS)
        .fetch_optional(&state.app_db)
        .await?;
    Ok(raw
        .and_then(|s| serde_json::from_str::<MainWindowBounds>(&s).ok())
        .filter(bounds_are_valid))
}

#[tauri::command]
pub async fn set_main_window_bounds(
    state: tauri::State<'_, AppState>,
    bounds: MainWindowBounds,
) -> AppResult<()> {
    if !bounds_are_valid(&bounds) {
        return Ok(());
    }
    let json = serde_json::to_string(&bounds)
        .map_err(|err| crate::error::AppError::Other(format!("main_window bounds: {err}")))?;
    sqlx::query(
        "INSERT INTO app_setting (key, value, value_type, updated_at)
         VALUES (?, ?, 'json', ?)
         ON CONFLICT(key) DO UPDATE
            SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(KEY_MAIN_WINDOW_BOUNDS)
    .bind(json)
    .bind(Utc::now().timestamp_millis())
    .execute(&state.app_db)
    .await?;
    Ok(())
}

/// Forget the persisted main-window size + position. The next launch
/// falls back to the default bounds from `tauri.conf.json`. Exposed as a
/// Settings → Appearance "Reset window position" action for users whose
/// window ended up somewhere awkward (or who just want the default size
/// back). Deleting the row rather than writing a default keeps the
/// "no saved bounds → use the manifest default" path as the single
/// source of truth.
#[tauri::command]
pub async fn clear_main_window_bounds(state: tauri::State<'_, AppState>) -> AppResult<()> {
    sqlx::query("DELETE FROM app_setting WHERE key = ?")
        .bind(KEY_MAIN_WINDOW_BOUNDS)
        .execute(&state.app_db)
        .await?;
    Ok(())
}

/// Who draws the frame around the window: the desktop (`system`, the
/// default), the desktop in a current GNOME app's style (`adwaita`), or
/// Keepraw Music itself (`app`).
///
/// Issue #696 asked for the appearance choice Chrome offers on Linux. That
/// option does not translate one-to-one — Chrome paints its own chrome from
/// the GTK or Qt theme, while everything inside our window is a web view we
/// already theme. What the desktop actually owns is the frame, so the frame
/// is what this switches.
///
/// **The platforms differ in kind, not in degree**, so the resolution lives
/// here rather than in three `if (platform)` branches in the interface:
///
/// - **Linux**: `app` drops the decorations and the interface draws its own
///   title bar. `adwaita` keeps the frame GTK draws and restyles it as a
///   libadwaita header bar ([`crate::adwaita_frame`]) — the answer to GTK3
///   client-side decorations looking dated next to libadwaita
///   (`docs/upstream-blockers.md`, B1) that keeps everything the toolkit
///   gives a frame. Only offered where GTK draws the frame, which is its
///   Wayland backend: under X11 the window manager does, and a stored
///   `adwaita` is the desktop's frame there. `app` is not offered on a
///   Wayland compositor that draws the frame itself and keeps it (KWin,
///   #1089): the window is created decorated, the compositor ignores a
///   later removal, and the interface's bar would sit under its own. A
///   stored `app` is the desktop's frame there until XWayland is on.
/// - **macOS**: dropping the decorations would take the traffic lights with
///   them, and drawing our own would be the one thing a macOS user would
///   call *not* native. `app` makes the title bar a transparent overlay
///   instead, so the real traffic lights float over our own top bar.
/// - **Windows**: not offered. A frame we drew ourselves would lose Snap
///   Layouts and the system menu, which is a worse Windows than the one the
///   user has — and nobody asked. `supported` says so, and the resolver
///   below refuses `app` there even if the row says otherwise (a profile
///   database carried over from a Linux install).
const KEY_WINDOW_CHROME: &str = "ui.window_chrome";

/// Set when the stored choice could **not** be put on the window at
/// startup, for this session only.
///
/// What the interface draws follows what the backend reports, so reporting
/// the *stored* choice after a failed apply would have the frontend draw a
/// title bar over the system one the window in fact still has — two title
/// bars, from a preference nobody could honour. The preference itself is
/// left alone: it is the user's, the failure is this run's.
///
/// A process-wide mirror of a stored setting, like
/// other app-wide settings — the difference being that
/// this one records what the window *accepted*, not what was asked for.
static WINDOW_CHROME_UNAPPLIED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowChrome {
    /// The desktop's own frame.
    System,
    /// The desktop's frame, styled as a libadwaita header bar.
    Adwaita,
    /// Keepraw Music draws it.
    App,
}

/// Which choices this platform, and this launch, can honour.
///
/// `adwaita` depends on the launch, not only the platform: it needs the
/// frame GTK draws, which only its Wayland backend does. Pure data, so the
/// rules below are testable without a window to ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChromeSupport {
    app: bool,
    adwaita: bool,
    /// `app` is refused only because the Wayland compositor draws the frame
    /// whatever the window asks (KWin): XWayland would honour it. Kept
    /// apart from `app` so the interface can say why and offer the way out.
    app_needs_xwayland: bool,
}

impl ChromeSupport {
    fn detect(app: &tauri::AppHandle) -> Self {
        let platform_app = cfg!(any(
            target_os = "linux",
            target_os = "macos",
            target_os = "windows"
        ));
        let compositor_frame = platform_app && crate::adwaita_frame::compositor_draws_frame(app);
        Self {
            app: platform_app && !compositor_frame,
            // GTK draws no frame where the compositor does, so the style has
            // nothing to restyle there: not offered either.
            adwaita: crate::adwaita_frame::available(app) && !compositor_frame,
            app_needs_xwayland: compositor_frame,
        }
    }

    /// The choices to offer, in the order the card shows them. A lone
    /// `system` means there is nothing to choose.
    fn options(self) -> Vec<&'static str> {
        let mut options = vec![WindowChrome::System.as_str()];
        if self.adwaita {
            options.push(WindowChrome::Adwaita.as_str());
        }
        if self.app {
            options.push(WindowChrome::App.as_str());
        }
        options
    }
}

impl WindowChrome {
    fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Adwaita => "adwaita",
            Self::App => "app",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "adwaita" => Some(Self::Adwaita),
            "app" => Some(Self::App),
            _ => None,
        }
    }

    /// The stored choice, narrowed to what can be honoured here: a row
    /// written on a Wayland session means the desktop's frame on X11, and
    /// also means the desktop's frame on Windows.
    fn resolved(self, support: ChromeSupport) -> Self {
        match self {
            Self::Adwaita if !support.adwaita => Self::System,
            Self::App if !support.app => Self::System,
            other => other,
        }
    }

    /// What the interface has to draw for a resolved choice — the one
    /// thing the frontend needs, already decided per platform:
    ///
    /// - `none`: the desktop's frame is there, nothing to add (`adwaita`
    ///   included: it is still the desktop's frame, only restyled).
    /// - `titlebar`: no frame at all, draw one.
    /// - `overlay`: the frame is there but transparent over our content,
    ///   so leave the traffic lights room and give them a drag region.
    fn draw(self) -> &'static str {
        match self {
            Self::System | Self::Adwaita => "none",
            Self::App if cfg!(target_os = "macos") => "overlay",
            Self::App => "titlebar",
        }
    }
}

/// The choice narrowed twice: to what this platform and launch can
/// honour, and to what this session's window actually accepted.
///
/// Pure, and takes the session flag rather than reading it, so the rule is
/// testable without a window to fail against.
fn effective_chrome(stored: WindowChrome, unapplied: bool, support: ChromeSupport) -> WindowChrome {
    if unapplied {
        WindowChrome::System
    } else {
        stored.resolved(support)
    }
}

/// What the frontend needs to know in one round-trip.
#[derive(Debug, Serialize)]
pub struct WindowChromeState {
    /// The choice in use: `"system"`, `"adwaita"` or `"app"`.
    pub chrome: String,
    /// What to draw: `"none"`, `"titlebar"` or `"overlay"`.
    pub draw: String,
    /// Whether to offer the choice in Settings at all.
    pub supported: bool,
    /// The choices this platform and launch offer, in display order.
    pub options: Vec<&'static str>,
    /// `app` is not among `options` because this Wayland compositor draws
    /// the frame itself; it comes back under XWayland (restart needed).
    pub app_needs_xwayland: bool,
}

impl WindowChromeState {
    fn new(chrome: WindowChrome, support: ChromeSupport) -> Self {
        let options = support.options();
        Self {
            chrome: chrome.as_str().to_string(),
            draw: chrome.draw().to_string(),
            // The card also shows when the only thing to say is why `app`
            // is missing, or a KDE user is left with a blank page (#1089).
            supported: options.len() > 1 || support.app_needs_xwayland,
            options,
            app_needs_xwayland: support.app_needs_xwayland,
        }
    }
}

/// Record that the stored choice could not be put on the window. Called by
/// the startup path, which logs rather than fails — see
/// [`WINDOW_CHROME_UNAPPLIED`].
pub fn mark_window_chrome_unapplied() {
    WINDOW_CHROME_UNAPPLIED.store(true, Ordering::Relaxed);
}

/// Read the stored choice, falling back to the platform default. Not yet
/// narrowed to what this launch can honour: that needs the window's
/// display, and every caller resolves it against [`ChromeSupport`].
pub async fn load_window_chrome(app_db: &SqlitePool) -> WindowChrome {
    let raw: Option<String> = sqlx::query_scalar("SELECT value FROM app_setting WHERE key = ?")
        .bind(KEY_WINDOW_CHROME)
        .fetch_optional(app_db)
        .await
        .unwrap_or_else(|err| {
            tracing::warn!(?err, "reading the window chrome preference failed");
            None
        });
    raw.as_deref()
        .and_then(WindowChrome::parse)
        .unwrap_or(if cfg!(target_os = "windows") {
            WindowChrome::App
        } else {
            WindowChrome::System
        })
}

/// Put the choice on the main window.
///
/// Called at startup **before the window is revealed** (the main window is
/// created hidden and shown by `restore_bounds_and_reveal`), so the user
/// never sees the frame they turned off appear and vanish; and again from
/// [`set_window_chrome`] when they change their mind, where the flicker is
/// the point — they asked to see the difference.
///
/// **Failure is returned, not swallowed.** What the interface draws is
/// decided by what is stored, so a stored `app` whose `set_decorations`
/// never landed would take the in-app title bar away from a window that
/// still has no frame of its own — leaving no way to move, resize or close
/// it. The caller that persists checks this first; the caller at startup
/// logs it, where the window is whatever it was created as and the
/// alternative would be to fail the launch over a frame.
pub fn apply_window_chrome(app: &tauri::AppHandle, chrome: WindowChrome) -> AppResult<()> {
    use tauri::Manager;

    let window = app.get_webview_window("main").ok_or_else(|| {
        crate::error::AppError::Other("window chrome: no main window".to_string())
    })?;
    let chrome = chrome.resolved(ChromeSupport::detect(app));

    #[cfg(target_os = "macos")]
    {
        // The title first, deliberately: it is invisible either way while
        // the style is what the user sees, so a failure here stops before
        // anything has moved rather than halfway through.
        //
        // An overlay title bar draws the window's title over our own
        // content, and `hiddenTitle` is a creation-time option with no
        // runtime switch — so the title is what we empty, and restore with
        // the frame. The app is named by the menu bar either way.
        let previous_title = window.title().ok();
        let title = match chrome {
            WindowChrome::App => "",
            WindowChrome::System | WindowChrome::Adwaita => "Keepraw Music",
        };
        window.set_title(title).map_err(|err| {
            crate::error::AppError::Other(format!("window chrome: set_title: {err}"))
        })?;
        let style = match chrome {
            WindowChrome::App => tauri::utils::TitleBarStyle::Overlay,
            WindowChrome::System | WindowChrome::Adwaita => tauri::utils::TitleBarStyle::Visible,
        };
        if let Err(err) = window.set_title_bar_style(style) {
            // Put the title back. Going first was what kept a failure from
            // being visible; leaving the window nameless because the style
            // refused would make it visible after all.
            if let Some(previous) = previous_title {
                let _ = window.set_title(&previous);
            }
            return Err(crate::error::AppError::Other(format!(
                "window chrome: set_title_bar_style: {err}"
            )));
        }
    }

    #[cfg(target_os = "linux")]
    {
        // The style first, for the same reason as the macOS title: on a
        // window without a frame the class changes nothing visible, and
        // on one with a frame it is the whole change -- so a failure here
        // stops before anything has moved.
        let was_styled = crate::adwaita_frame::apply(app, matches!(chrome, WindowChrome::Adwaita))?;
        if let Err(err) = window.set_decorations(!matches!(chrome, WindowChrome::App)) {
            // Put the style back, or the frame the window keeps would wear
            // one the caller is about to be told did not change.
            let _ = crate::adwaita_frame::apply(app, was_styled);
            return Err(crate::error::AppError::Other(format!(
                "window chrome: set_decorations: {err}"
            )));
        }
    }

    #[cfg(target_os = "windows")]
    crate::window_caption::apply(&window, chrome == WindowChrome::App)?;

    // Here, not at the caller that persists: the startup path RETRIES (ten
    // attempts, `restore_bounds_and_reveal`), so a first attempt that
    // failed and a second that worked would otherwise leave the flag
    // armed -- and the interface would stop drawing a title bar for a
    // window that really has no frame, which is the first defect with its
    // sign flipped.
    WINDOW_CHROME_UNAPPLIED.store(false, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub async fn get_window_chrome(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> AppResult<WindowChromeState> {
    let support = ChromeSupport::detect(&app);
    let chrome = effective_chrome(
        load_window_chrome(&state.app_db).await,
        WINDOW_CHROME_UNAPPLIED.load(Ordering::Relaxed),
        support,
    );
    Ok(WindowChromeState::new(chrome, support))
}

#[tauri::command]
pub async fn open_caption_system_menu(window: tauri::WebviewWindow) -> AppResult<()> {
    #[cfg(target_os = "windows")]
    if window.label() == "main" {
        return crate::window_caption::show_system_menu_at_cursor(window);
    }
    let _ = window;
    Ok(())
}

/// Put the choice on the window, then persist it — in that order, so a
/// frame that refused to change is never recorded as the one in use. The
/// frontend has nothing to apply itself, which on macOS it could not do
/// anyway (`setTitle` and the title-bar style are separate calls that must
/// move together).
#[tauri::command]
pub async fn set_window_chrome(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    chrome: String,
) -> AppResult<WindowChromeState> {
    let parsed = WindowChrome::parse(&chrome).ok_or_else(|| {
        crate::error::AppError::Other(format!(
            "set_window_chrome: unsupported value '{chrome}' (expected system, adwaita, app)"
        ))
    })?;
    // What the window has right now, for the rollback below -- and the
    // marker that says so, kept because the rollback has to restore the
    // situation it describes, not just the frame.
    let was_unapplied = WINDOW_CHROME_UNAPPLIED.load(Ordering::Relaxed);
    let support = ChromeSupport::detect(&app);
    let previous = effective_chrome(
        load_window_chrome(&state.app_db).await,
        was_unapplied,
        support,
    );
    // Clears WINDOW_CHROME_UNAPPLIED on success, so a startup failure stops
    // describing a window that has since been changed.
    apply_window_chrome(&app, parsed)?;

    let persisted = sqlx::query(
        "INSERT INTO app_setting (key, value, value_type, updated_at)
         VALUES (?, ?, 'string', ?)
         ON CONFLICT(key) DO UPDATE
            SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(KEY_WINDOW_CHROME)
    .bind(parsed.as_str())
    .bind(Utc::now().timestamp_millis())
    .execute(&state.app_db)
    .await;
    if let Err(err) = persisted {
        // Put the frame back. A window wearing a frame the store knows
        // nothing about is the disagreement this whole path exists to
        // avoid: the caller is about to be told the change failed, and it
        // must be able to believe that. If even the rollback refuses, say
        // so -- the two states really have parted, and only a restart
        // (which reads the store) settles it.
        match apply_window_chrome(&app, previous) {
            Ok(()) => {
                // `apply_window_chrome` clears the marker on success, and
                // here that is wrong: we have just put back the very
                // situation it described. The stored choice is still one
                // this session could not apply, and reporting it as in use
                // would have the interface draw a title bar for a window
                // that kept the desktop's frame -- the defect the marker
                // exists to prevent, reintroduced by the rollback.
                if was_unapplied {
                    WINDOW_CHROME_UNAPPLIED.store(true, Ordering::Relaxed);
                }
            }
            // The two states really have parted now: the window wears the
            // new frame, the store still holds the old one, and no marker
            // describes that. Only a restart, which reads the store,
            // settles it.
            Err(revert) => tracing::error!(
                ?revert,
                "window chrome: could not put the previous frame back after a failed write"
            ),
        }
        return Err(err.into());
    }

    Ok(WindowChromeState::new(parsed.resolved(support), support))
}

/// The colour of the `adwaita` frame: the background Keepraw Music's page is
/// painted with, sent by the interface whenever the theme or the skin
/// changes. A no-op off Linux, and harmless while another frame is in
/// use -- the style picks it up when it is turned on.
#[tauri::command]
pub fn set_window_frame_colors(app: tauri::AppHandle, background: String) -> AppResult<()> {
    let colors = crate::adwaita_frame::FrameColors::parse(&background).ok_or_else(|| {
        crate::error::AppError::Other(format!(
            "set_window_frame_colors: expected #rrggbb, got '{background}'"
        ))
    })?;
    crate::adwaita_frame::set_colors(&app, colors)
}

#[cfg(test)]
mod tests;
