use std::cell::Cell;
use std::mem::size_of;

use tauri::{Emitter, WebviewWindow};
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetClientRect, GetCursorPos, GetSystemMenu, GetWindowThreadProcessId,
    IsZoomed, PostMessageW, TrackPopupMenu, HTCAPTION, HTCLIENT, HTMAXBUTTON, HTTRANSPARENT,
    SC_MAXIMIZE, SC_MOVE, SC_RESTORE, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_CANCELMODE,
    WM_CAPTURECHANGED, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCDESTROY, WM_NCHITTEST, WM_NCLBUTTONDOWN,
    WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_NCRBUTTONDOWN, WM_SYSCOMMAND,
};

use crate::error::{AppError, AppResult};

// All caption state belongs to the main HWND's thread.
thread_local! {
    static CAPTION: Cell<Option<Caption>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
struct Caption {
    enabled: bool,
    hovered: bool,
    pressed: bool,
}

const SUBCLASS_ID: usize = 584;

pub fn apply(window: &WebviewWindow, enabled: bool) -> AppResult<()> {
    let handle = window.clone();
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    window.run_on_main_thread(move || {
        let _ = send.send(apply_on_window_thread(&handle, enabled));
    })?;
    receive
        .recv()
        .map_err(|err| AppError::Other(format!("window caption dispatch: {err}")))?
}

fn apply_on_window_thread(window: &WebviewWindow, enabled: bool) -> AppResult<()> {
    let hwnd = window.hwnd()?;
    if enabled && CAPTION.get().is_none() {
        let data = Box::into_raw(Box::new(window.clone()));
        if !unsafe { SetWindowSubclass(hwnd, Some(parent_proc), SUBCLASS_ID, data as usize) }
            .as_bool()
        {
            drop(unsafe { Box::from_raw(data) });
            return Err(AppError::Other(
                "could not install the window caption".into(),
            ));
        }
        CAPTION.set(Some(Caption {
            enabled: false,
            hovered: false,
            pressed: false,
        }));
    }

    window.set_decorations(!enabled)?;
    if let Some(mut caption) = CAPTION.get() {
        if !enabled && caption.pressed {
            let _ = unsafe { ReleaseCapture() };
            caption.pressed = false;
        }
        caption.enabled = enabled;
        caption.hovered = false;
        CAPTION.set(Some(caption));
        if enabled {
            unsafe { attach_children(hwnd) };
        }
    }
    Ok(())
}

unsafe fn attach_children(hwnd: HWND) {
    unsafe extern "system" fn visit(child: HWND, parent: LPARAM) -> BOOL {
        let parent = HWND(parent.0 as _);
        unsafe {
            if GetWindowThreadProcessId(child, None) == GetWindowThreadProcessId(parent, None) {
                let _ = SetWindowSubclass(child, Some(child_proc), SUBCLASS_ID, parent.0 as usize);
            }
        }
        BOOL(1)
    }

    let _ = unsafe { EnumChildWindows(Some(hwnd), Some(visit), LPARAM(hwnd.0 as isize)) };
}

fn hit_region(x: i32, y: i32, width: i32, scale: f64) -> u32 {
    let height = (32.0 * scale).round() as i32;
    let button = (44.0 * scale).round() as i32;
    if y < 0 || y >= height || x < 0 || x >= width {
        return HTCLIENT;
    }
    if x < width - button * 3 {
        HTCAPTION
    } else if x >= width - button * 2 && x < width - button {
        HTMAXBUTTON
    } else {
        HTCLIENT
    }
}

fn screen_point(position: LPARAM) -> POINT {
    POINT {
        x: position.0 as i16 as i32,
        y: (position.0 >> 16) as i16 as i32,
    }
}

unsafe fn hit(hwnd: HWND, position: LPARAM) -> u32 {
    let mut point = screen_point(position);
    let mut client = RECT::default();
    unsafe {
        if !ScreenToClient(hwnd, &mut point).as_bool() || GetClientRect(hwnd, &mut client).is_err()
        {
            return HTCLIENT;
        }
        let dpi = GetDpiForWindow(hwnd);
        hit_region(point.x, point.y, client.right, dpi as f64 / 96.0)
    }
}

unsafe extern "system" fn child_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    unsafe {
        if msg == WM_NCHITTEST {
            if CAPTION.get().is_some_and(|caption| caption.enabled) {
                let parent = HWND(data as _);
                if super_hit(parent, lparam) != HTCLIENT {
                    return LRESULT(HTTRANSPARENT as i32 as isize);
                }
            }
        } else if msg == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(hwnd, Some(child_proc), SUBCLASS_ID);
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }
}

unsafe fn super_hit(hwnd: HWND, position: LPARAM) -> u32 {
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::SendMessageW(
            hwnd,
            WM_NCHITTEST,
            Some(WPARAM(0)),
            Some(position),
        )
        .0 as u32
    }
}

fn update_button(window: &WebviewWindow, hovered: bool, pressed: bool) {
    if let Some(mut caption) = CAPTION.get() {
        if (caption.hovered, caption.pressed) != (hovered, pressed) {
            caption.hovered = hovered;
            caption.pressed = pressed;
            CAPTION.set(Some(caption));
            let _ = window.emit("window:caption-maximize", (hovered, pressed));
        }
    }
}

unsafe extern "system" fn parent_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    unsafe {
        if msg == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(hwnd, Some(parent_proc), SUBCLASS_ID);
            CAPTION.set(None);
            drop(Box::from_raw(data as *mut WebviewWindow));
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        let Some(caption) = CAPTION.get().filter(|caption| caption.enabled) else {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        };
        let window = &*(data as *const WebviewWindow);
        match msg {
            WM_NCHITTEST => {
                let native = DefSubclassProc(hwnd, msg, wparam, lparam);
                if native.0 == HTCLIENT as isize {
                    return LRESULT(hit(hwnd, lparam) as isize);
                }
                return native;
            }
            WM_NCMOUSEMOVE => {
                let hovered = wparam.0 == HTMAXBUTTON as usize;
                if hovered && !caption.hovered {
                    let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE | TME_NONCLIENT,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    });
                }
                update_button(window, hovered, caption.pressed);
            }
            WM_NCMOUSELEAVE => update_button(window, false, caption.pressed),
            WM_NCLBUTTONDOWN if wparam.0 == HTCAPTION as usize => {
                return DefSubclassProc(
                    hwnd,
                    WM_SYSCOMMAND,
                    WPARAM((SC_MOVE | HTCAPTION) as usize),
                    lparam,
                );
            }
            WM_NCRBUTTONDOWN if wparam.0 == HTCAPTION as usize => {
                let menu = GetSystemMenu(hwnd, false);
                let point = screen_point(lparam);
                let command = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    point.x,
                    point.y,
                    None,
                    hwnd,
                    None,
                );
                if command.0 != 0 {
                    let _ = PostMessageW(
                        Some(hwnd),
                        WM_SYSCOMMAND,
                        WPARAM(command.0 as usize),
                        lparam,
                    );
                }
                return LRESULT(0);
            }
            WM_NCLBUTTONDOWN if wparam.0 == HTMAXBUTTON as usize => {
                SetCapture(hwnd);
                update_button(window, true, true);
                return LRESULT(0);
            }
            WM_MOUSEMOVE | WM_LBUTTONUP if caption.pressed => {
                let mut point = POINT::default();
                let hovered = GetCursorPos(&mut point).is_ok()
                    && super_hit(
                        hwnd,
                        LPARAM(((point.y as u16 as u32) << 16 | point.x as u16 as u32) as isize),
                    ) == HTMAXBUTTON;
                if msg == WM_LBUTTONUP {
                    update_button(window, hovered, false);
                    let _ = ReleaseCapture();
                    if hovered {
                        let command = if IsZoomed(hwnd).as_bool() {
                            SC_RESTORE
                        } else {
                            SC_MAXIMIZE
                        };
                        let _ = PostMessageW(
                            Some(hwnd),
                            WM_SYSCOMMAND,
                            WPARAM(command as usize),
                            lparam,
                        );
                    }
                } else {
                    update_button(window, hovered, true);
                }
                return LRESULT(0);
            }
            WM_CANCELMODE | WM_CAPTURECHANGED => update_button(window, false, false),
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_caption_keeps_buttons_and_content_out_of_drag_region() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let button = (44.0_f64 * scale).round() as i32;
            let height = (32.0_f64 * scale).round() as i32;
            assert_eq!(hit_region(0, height - 1, 1000, scale), HTCAPTION);
            assert_eq!(hit_region(1000 - 3 * button, 10, 1000, scale), HTCLIENT);
            assert_eq!(hit_region(1000 - 2 * button, 10, 1000, scale), HTMAXBUTTON);
            assert_eq!(hit_region(1000 - button, 10, 1000, scale), HTCLIENT);
            assert_eq!(hit_region(0, height, 1000, scale), HTCLIENT);
        }
        let point = screen_point(LPARAM((0xfff6_u32 << 16 | 0xffec) as isize));
        assert_eq!((point.x, point.y), (-20, -10));
    }
}
