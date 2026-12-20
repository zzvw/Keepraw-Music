use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewWindow,
};

const ID: &str = "keepraw-transport";
const APP: &str = "Keepraw Music";

fn labels(language: u16) -> [&'static str; 5] {
    if language & 0x03ff == 0x04 {
        [
            "播放／暂停",
            "上一首",
            "下一首",
            "显示 Keepraw Music",
            "退出",
        ]
    } else {
        [
            "Play / Pause",
            "Previous Track",
            "Next Track",
            "Show Keepraw Music",
            "Quit",
        ]
    }
}

pub(super) fn init(app: &AppHandle) -> tauri::Result<()> {
    let language = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    let [toggle, previous, next, show, quit] = labels(language);
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "tray-toggle", toggle, true, None::<&str>)?,
            &MenuItem::with_id(app, "tray-previous", previous, true, None::<&str>)?,
            &MenuItem::with_id(app, "tray-next", next, true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "tray-show", show, true, None::<&str>)?,
            &MenuItem::with_id(app, "tray-quit", quit, true, None::<&str>)?,
        ],
    )?;
    let Some(icon) = app.default_window_icon() else {
        return Ok(());
    };
    TrayIconBuilder::with_id(ID)
        .icon(icon.clone())
        .tooltip(APP)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            ) {
                super::window::show_main_window(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray-show" => super::window::show_main_window(app),
            "tray-quit" => app.exit(0),
            "tray-toggle" => crate::player_actions::toggle_play_pause(app, "tray"),
            "tray-previous" | "tray-next" => {
                let previous = event.id.as_ref() == "tray-previous";
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    if previous {
                        crate::player_actions::previous(&app, "tray").await;
                    } else {
                        crate::player_actions::next(&app, "tray").await;
                    }
                });
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}

pub(super) fn hide_if_minimized(window: &WebviewWindow) {
    if window.is_minimized().unwrap_or(false)
        && window.is_visible().unwrap_or(false)
        && window.app_handle().tray_by_id(ID).is_some()
    {
        match window.hide() {
            Ok(()) => suspend_rendering(window, true),
            Err(err) => tracing::warn!(%err, "could not hide minimized window"),
        }
    }
}

pub(super) fn suspend_rendering(window: &WebviewWindow, suspend: bool) {
    use webview2_com::{
        Microsoft::Web::WebView2::Win32::ICoreWebView2_3, TrySuspendCompletedHandler,
    };
    use windows::core::Interface;

    let _ = window.with_webview(move |webview| {
        let change = || unsafe {
            let controller = webview.controller();
            let view = controller.CoreWebView2()?.cast::<ICoreWebView2_3>()?;
            if suspend {
                controller.SetIsVisible(false)?;
                view.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(
                    |result, suspended| {
                        if result.is_err() || !suspended {
                            tracing::debug!(?result, "WebView2 did not suspend");
                        }
                        Ok(())
                    },
                )))
            } else {
                controller.SetIsVisible(true)?;
                view.Resume()
            }
        };
        if let Err(err) = change() {
            tracing::debug!(%err, suspend, "could not change WebView2 tray suspension");
        }
    });
}

pub(crate) fn set_track(app: &AppHandle, title: &str, artist: Option<&str>) {
    if let Some(tray) = app.tray_by_id(ID) {
        let text = artist
            .filter(|artist| !artist.is_empty())
            .map_or_else(|| title.to_owned(), |artist| format!("{title} — {artist}"));
        if let Err(err) = tray.set_tooltip(Some(text)) {
            tracing::debug!(%err, "could not update the tray tooltip");
        }
    }
}

#[cfg(test)]
#[test]
fn tray_labels_follow_the_primary_windows_language() {
    assert_eq!(labels(0x0804)[4], "退出");
    assert_eq!(labels(0x0409)[4], "Quit");
}
