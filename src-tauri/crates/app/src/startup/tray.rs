use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewWindow,
};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{
        GetWindowPlacement, SetWindowPlacement, SW_HIDE, SW_SHOWMAXIMIZED, WINDOWPLACEMENT,
        WPF_RESTORETOMAXIMIZED,
    },
};

const ID: &str = "keepraw-transport";
const APP: &str = "Keepraw Music";
static PARKED: Mutex<Option<Placement>> = Mutex::new(None);
static RESTORING: AtomicBool = AtomicBool::new(false);
static RESTORE_PENDING: AtomicBool = AtomicBool::new(false);
static MAIN_NAVIGATION: Mutex<Option<serde_json::Value>> = Mutex::new(None);

pub(crate) fn remember_navigation(route: serde_json::Value) {
    *MAIN_NAVIGATION.lock().unwrap() = Some(route);
}

fn navigation_script(route: &serde_json::Value) -> String {
    let json = serde_json::to_string(&route.to_string()).expect("JSON string is serializable");
    format!("window.__keeprawTrayNavigation = JSON.parse({json});")
}

#[derive(Clone, Copy)]
struct Placement(Option<WINDOWPLACEMENT>);

fn keep_running(exit_code: Option<i32>, parked: bool) -> bool {
    exit_code.is_none() && parked
}

pub(super) fn keep_running_after_close(exit_code: Option<i32>) -> bool {
    keep_running(exit_code, PARKED.lock().unwrap().is_some())
}

pub(super) fn restore_pending(app: &AppHandle) {
    if RESTORE_PENDING.swap(false, Ordering::AcqRel) {
        restore(app);
    }
}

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
    let menu = menu(app, language)?;
    let Some(icon) = app.default_window_icon() else {
        return Ok(());
    };
    build_icon(app, &menu, icon.clone())
}

fn menu(app: &AppHandle, language: u16) -> tauri::Result<Menu<tauri::Wry>> {
    let [toggle, previous, next, show, quit] = labels(language);
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "tray-toggle", toggle, true, None::<&str>)?,
            &MenuItem::with_id(app, "tray-previous", previous, true, None::<&str>)?,
            &MenuItem::with_id(app, "tray-next", next, true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "tray-show", show, true, None::<&str>)?,
            &MenuItem::with_id(app, "tray-quit", quit, true, None::<&str>)?,
        ],
    )
}

pub(crate) fn set_language(app: &AppHandle, chinese: bool) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(ID) {
        tray.set_menu(Some(menu(app, if chinese { 0x0804 } else { 0x0409 })?))?;
    }
    Ok(())
}

fn build_icon(
    app: &AppHandle,
    menu: &Menu<tauri::Wry>,
    icon: tauri::image::Image<'_>,
) -> tauri::Result<()> {
    TrayIconBuilder::with_id(ID)
        .icon(icon)
        .tooltip(APP)
        .menu(menu)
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

pub(super) fn destroy_if_minimized(window: &WebviewWindow) {
    if window.is_minimized().unwrap_or(false)
        && window.is_visible().unwrap_or(false)
        && window.app_handle().tray_by_id(ID).is_some()
    {
        let mut parked = PARKED.lock().unwrap();
        if parked.is_some() || RESTORING.load(Ordering::Acquire) {
            return;
        }
        let placement = window.hwnd().ok().and_then(|hwnd| {
            let mut placement = WINDOWPLACEMENT {
                length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            unsafe { GetWindowPlacement(HWND(hwnd.0), &mut placement) }
                .ok()
                .map(|_| placement)
        });
        *parked = Some(Placement(placement));
        drop(parked);
        if let Err(err) = window.destroy() {
            *PARKED.lock().unwrap() = None;
            tracing::warn!(%err, "could not destroy minimized window");
        }
    }
}

pub(super) fn restore(app: &AppHandle) -> bool {
    let Some(placement) = *PARKED.lock().unwrap() else {
        return false;
    };
    if RESTORING.swap(true, Ordering::AcqRel) {
        return true;
    }
    if app.get_webview_window("main").is_some() {
        RESTORE_PENDING.store(true, Ordering::Release);
        RESTORING.store(false, Ordering::Release);
        return true;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(err) = rebuild(&app, placement).await {
            tracing::warn!(%err, "could not rebuild the main window from the tray");
        }
        RESTORING.store(false, Ordering::Release);
    });
    true
}

async fn rebuild(app: &AppHandle, placement: Placement) -> crate::error::AppResult<()> {
    use crate::error::AppError;

    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .ok_or_else(|| AppError::Other("missing main window configuration".into()))?;
    let mut builder = tauri::WebviewWindowBuilder::from_config(app, config)?;
    if let Some(route) = MAIN_NAVIGATION.lock().unwrap().as_ref() {
        builder = builder.initialization_script(navigation_script(route));
    }
    let window = builder.build()?;
    super::window::apply_saved_chrome(app).await;

    let (tx, rx) = tokio::sync::oneshot::channel();
    let handle = app.clone();
    let rebuilt = window.run_on_main_thread(move || {
        if let Some(buttons) = handle.try_state::<crate::taskbar_buttons::TaskbarButtons>() {
            buttons.attach(&handle);
        }
        if let (Some(main), Some(mut saved)) = (handle.get_webview_window("main"), placement.0) {
            let maximized = saved.showCmd == SW_SHOWMAXIMIZED.0 as u32
                || saved.flags.contains(WPF_RESTORETOMAXIMIZED);
            saved.showCmd = SW_HIDE.0 as u32;
            saved.flags = Default::default();
            if let Ok(hwnd) = main.hwnd() {
                let _ = unsafe { SetWindowPlacement(HWND(hwnd.0), &saved) };
            }
            if maximized {
                let _ = main.maximize();
            }
        }
        let revealed = super::window::reveal_main(&handle);
        if revealed {
            *PARKED.lock().unwrap() = None;
        }
        let _ = tx.send(revealed);
    });
    if rebuilt.is_ok() && rx.await.unwrap_or(false) {
        Ok(())
    } else {
        let _ = window.destroy();
        Err(AppError::Other(
            "could not reveal the rebuilt main window".into(),
        ))
    }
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

#[cfg(test)]
#[test]
fn only_the_tray_close_keeps_the_windowless_app_alive() {
    assert!(keep_running(None, true));
    assert!(!keep_running(None, false));
    assert!(!keep_running(Some(0), true));
}

#[cfg(test)]
#[test]
fn restored_navigation_is_passed_to_the_webview_as_json_data() {
    let route = serde_json::json!({
        "profileId": 7,
        "history": [{ "id": "home" }, { "id": "tag-workshop", "path": "C:\\音乐\\\"quote.mp3" }],
        "index": 1
    });
    let script = navigation_script(&route);
    let argument = script
        .strip_prefix("window.__keeprawTrayNavigation = JSON.parse(")
        .unwrap()
        .strip_suffix(");")
        .unwrap();
    let json: String = serde_json::from_str(argument).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&json).unwrap(),
        route
    );
}
