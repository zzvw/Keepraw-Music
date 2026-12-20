//! Reduce WebView2's memory target when the main window is minimized, and
//! restore it when visible. The same window events update the display hold
//! on every platform.

/// Per window label: present once the window has been on screen, holding
/// the last level sent (`Some(idle)`), or `None` when the last call failed
/// and the level is unknown. The level spares a burst of `Resized` events
/// during a drag-resize a COM call each; forgetting only the level on a
/// failure lets the next event retry either way, while the window still
/// counts as shown.
// The bookkeeping is platform-free so its tests run on the Linux CI job,
// the only one that runs this crate's tests; only Windows calls it.
#[cfg_attr(not(windows), allow(dead_code))]
static APPLIED: std::sync::Mutex<Option<std::collections::HashMap<String, Option<bool>>>> =
    std::sync::Mutex::new(None);

/// Record `idle` as about to be sent for `label`, and say whether it needs
/// sending. `None` records that the last call failed.
#[cfg_attr(not(windows), allow(dead_code))]
fn remember(label: &str, idle: Option<bool>) -> bool {
    let mut applied = APPLIED.lock().unwrap_or_else(|e| e.into_inner());
    let applied = applied.get_or_insert_with(std::collections::HashMap::new);
    match idle {
        // A window that has never been on screen is left alone: the main
        // window is created hidden, and a page loading
        // at `Low` would pay for it in a slower launch.
        Some(true) if !applied.contains_key(label) => false,
        Some(idle) => applied.insert(label.to_string(), Some(idle)) != Some(Some(idle)),
        None => {
            if let Some(level) = applied.get_mut(label) {
                *level = None;
            }
            true
        }
    }
}

/// Forget a window that was destroyed. The next one built under its label
/// is a page loading from scratch, left alone until it has been on screen,
/// as the first one was.
pub fn forget(label: &str) {
    let mut applied = APPLIED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(applied) = applied.as_mut() {
        applied.remove(label);
    }
}

/// Re-evaluate `window` and set its WebView2 memory target to match:
/// `Low` while minimized or hidden, `Normal` otherwise.
#[cfg(windows)]
pub fn sync(window: &tauri::WebviewWindow) {
    let idle = out_of_sight(window);
    note_seen(window, idle);
    if !remember(window.label(), Some(idle)) {
        return;
    }

    let label = window.label().to_string();
    let result = window.with_webview(move |webview| match apply(&webview, idle) {
        Ok(()) => tracing::debug!(window = %label, idle, "webview memory target applied"),
        Err(e) => {
            remember(&label, None);
            tracing::debug!(window = %label, idle, error = %e, "webview memory target not applied");
        }
    });
    if let Err(e) = result {
        remember(window.label(), None);
        tracing::debug!(window = %window.label(), error = %e, "webview unavailable for memory target");
    }
}

#[cfg(not(windows))]
pub fn sync(window: &tauri::WebviewWindow) {
    note_seen(window, out_of_sight(window));
}

/// Minimized or hidden.
fn out_of_sight(window: &tauri::WebviewWindow) -> bool {
    window.is_minimized().unwrap_or(false) || !window.is_visible().unwrap_or(true)
}

/// The main window's visibility, for the theater view's display hold.
fn note_seen(window: &tauri::WebviewWindow, idle: bool) {
    if window.label() == "main" {
        crate::power::set_window_seen(!idle);
    }
}

#[cfg(windows)]
fn apply(webview: &tauri::webview::PlatformWebview, idle: bool) -> windows::core::Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows::core::Interface;

    let level = if idle {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    // SAFETY: plain COM calls on interfaces wry hands us, made on the
    // thread `with_webview` runs its closure on — the one that owns them.
    unsafe {
        let core = webview.controller().CoreWebView2()?;
        // Fails with E_NOINTERFACE on a runtime older than the API.
        let core = core.cast::<ICoreWebView2_19>()?;
        core.SetMemoryUsageTargetLevel(level)
    }
}

#[cfg(test)]
mod tests;
