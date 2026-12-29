//! Windows API integration: window enumeration, tiling placement, focus,
//! global hotkeys and desktop (explorer.exe) safety helpers.
//! Every function has a no-op fallback on non-Windows targets.

use crate::types::Rect;

/// A top-level, visible, titled application window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawWindow {
    pub hwnd: i64,
    pub title: String,
    pub pid: u32,
    pub process: String,
    pub rect: Rect,
    pub minimized: bool,
}

#[cfg(windows)]
mod imp {
    use super::RawWindow;
    use crate::types::Rect;
    use std::collections::HashMap;
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL,
    };
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect, GetWindowTextLengthW,
        GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, PostMessageW,
        SetForegroundWindow, SetWindowPos, ShowWindow, GWL_EXSTYLE, SWP_NOACTIVATE, SWP_NOOWNERZORDER,
        SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNA, WM_CLOSE, WS_EX_TOOLWINDOW,
    };

    fn process_map() -> HashMap<u32, String> {
        let mut map = HashMap::new();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
                return map;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                    let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_ascii_lowercase();
                    map.insert(entry.th32ProcessID, name);
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        map
    }

    fn window_class(hwnd: HWND) -> String {
        let mut buf = [0u16; 128];
        let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if len <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..len as usize])
    }

    fn window_title(hwnd: HWND) -> String {
        let len = unsafe { GetWindowTextLengthW(hwnd) };
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if copied <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..copied as usize])
    }

    fn is_cloaked(hwnd: HWND) -> bool {
        let mut cloaked: u32 = 0;
        let hr = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED as u32,
                &mut cloaked as *mut u32 as *mut c_void,
                std::mem::size_of::<u32>() as u32,
            )
        };
        hr == 0 && cloaked != 0
    }

    fn window_rect(hwnd: HWND) -> Rect {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe {
            GetWindowRect(hwnd, &mut r);
        }
        Rect::new(r.left, r.top, r.right - r.left, r.bottom - r.top)
    }

    const EXCLUDED_CLASSES: [&str; 5] =
        ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "ApplicationFrameWindow"];

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> i32 {
        let out = &mut *(lparam as *mut Vec<HWND>);
        if IsWindowVisible(hwnd) != 0 {
            out.push(hwnd);
        }
        1
    }

    /// List visible, titled, non-cloaked application windows, top of z-order first.
    pub fn enumerate_windows() -> Vec<RawWindow> {
        let processes = process_map();
        let own_pid = std::process::id();
        let mut handles: Vec<HWND> = Vec::new();
        unsafe {
            EnumWindows(Some(enum_proc), &mut handles as *mut Vec<HWND> as LPARAM);
        }
        let mut out = Vec::with_capacity(handles.len());
        for hwnd in handles {
            let class = window_class(hwnd);
            if EXCLUDED_CLASSES.contains(&class.as_str()) {
                continue;
            }
            let exstyle = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32;
            if exstyle & WS_EX_TOOLWINDOW != 0 || is_cloaked(hwnd) {
                continue;
            }
            let title = window_title(hwnd);
            if title.trim().is_empty() {
                continue;
            }
            let mut pid: u32 = 0;
            unsafe {
                GetWindowThreadProcessId(hwnd, &mut pid);
            }
            if pid == own_pid {
                continue;
            }
            let process = processes.get(&pid).cloned().unwrap_or_else(|| "unknown".into());
            out.push(RawWindow {
                hwnd: hwnd as isize as i64,
                title,
                pid,
                process,
                rect: window_rect(hwnd),
                minimized: unsafe { IsIconic(hwnd) != 0 },
            });
        }
        out
    }

    fn hwnd_of(id: i64) -> HWND {
        id as isize as HWND
    }

    pub fn set_rect(id: i64, rect: Rect) -> bool {
        let hwnd = hwnd_of(id);
        unsafe {
            if IsWindow(hwnd) == 0 {
                return false;
            }
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                rect.x,
                rect.y,
                rect.w.max(1),
                rect.h.max(1),
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            ) != 0
        }
    }

    pub fn focus_window(id: i64) -> bool {
        let hwnd = hwnd_of(id);
        unsafe {
            if IsWindow(hwnd) == 0 {
                return false;
            }
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd) != 0
        }
    }

    pub fn close_window(id: i64) -> bool {
        let hwnd = hwnd_of(id);
        unsafe {
            if IsWindow(hwnd) == 0 {
                return false;
            }
            PostMessageW(hwnd, WM_CLOSE, 0, 0) != 0
        }
    }

    pub fn show_window(id: i64, visible: bool) -> bool {
        let hwnd = hwnd_of(id);
        unsafe {
            if IsWindow(hwnd) == 0 {
                return false;
            }
            ShowWindow(hwnd, if visible { SW_SHOWNA } else { SW_HIDE });
            true
        }
    }

    /// Work area (screen minus taskbar) of the monitor that holds `id`, or the primary monitor.
    pub fn work_area(id: Option<i64>) -> Rect {
        unsafe {
            let monitor = match id {
                Some(id) => {
                    let hwnd = hwnd_of(id);
                    let m = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                    if m.is_null() {
                        MonitorFromWindow(std::ptr::null_mut(), 1)
                    } else {
                        m
                    }
                }
                None => {
                    let fg = GetForegroundWindow();
                    let m = if fg.is_null() {
                        MonitorFromWindow(std::ptr::null_mut(), 1)
                    } else {
                        MonitorFromWindow(fg, MONITOR_DEFAULTTONULL)
                    };
                    if m.is_null() {
                        MonitorFromWindow(std::ptr::null_mut(), 1)
                    } else {
                        m
                    }
                }
            };
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT { left: 0, top: 0, right: 0, bottom: 0 },
                rcWork: RECT { left: 0, top: 0, right: 1920, bottom: 1080 },
                dwFlags: 0,
            };
            if !monitor.is_null() && GetMonitorInfoW(monitor, &mut info) != 0 {
                let r = info.rcWork;
                return Rect::new(r.left, r.top, r.right - r.left, r.bottom - r.top);
            }
            Rect::new(0, 0, 1920, 1080)
        }
    }

    pub fn foreground() -> Option<i64> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            None
        } else {
            Some(hwnd as isize as i64)
        }
    }

    pub fn process_running(exe_name: &str) -> bool {
        process_map().values().any(|name| name.eq_ignore_ascii_case(exe_name))
    }

    /// Start explorer.exe when it is not running (restores the default Windows desktop).
    pub fn ensure_explorer() {
        if !process_running("explorer.exe") {
            let _ = std::process::Command::new("explorer.exe").spawn();
        }
    }
}

#[cfg(windows)]
pub use imp::*;

#[cfg(not(windows))]
mod stub {
    use super::RawWindow;

    pub fn enumerate_windows() -> Vec<RawWindow> {
        Vec::new()
    }
    pub fn set_rect(_id: i64, _rect: crate::types::Rect) -> bool {
        false
    }
    pub fn focus_window(_id: i64) -> bool {
        false
    }
    pub fn close_window(_id: i64) -> bool {
        false
    }
    pub fn show_window(_id: i64, _visible: bool) -> bool {
        false
    }
    pub fn work_area(_id: Option<i64>) -> crate::types::Rect {
        crate::types::Rect::new(0, 0, 1920, 1080)
    }
    pub fn foreground() -> Option<i64> {
        None
    }
    pub fn process_running(_exe_name: &str) -> bool {
        true
    }
    pub fn ensure_explorer() {}
}

#[cfg(not(windows))]
pub use stub::*;

/// Parse a window rule entry against a process name or title (case-insensitive substring).
pub fn rule_matches(rule: &str, process: &str, title: &str) -> bool {
    let needle = rule.trim().to_lowercase();
    if needle.is_empty() {
        return false;
    }
    process.to_lowercase().contains(&needle) || title.to_lowercase().contains(&needle)
}

/// Hotkey thread: registers global hotkeys from the config and dispatches actions to the state.
/// IDs: 1 reload, 2 launcher, 3 cycle layout, 4 toggle tiling, 10..19 workspace 1..10.
#[cfg(windows)]
pub fn run_hotkey_loop(state: std::sync::Arc<crate::state::AppState>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, TranslateMessage, MSG, WM_HOTKEY};

    state.set_hotkey_thread_id(unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() });
    let mut registered = false;
    loop {
        if !registered {
            let cfg = state.config();
            register_bindings(&cfg);
            registered = true;
        }
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        let r = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
        if r <= 0 {
            break;
        }
        if msg.message == WM_HOTKEY {
            let id = msg.wParam as i32;
            match id {
                1 => state.handle_hotkey("reload"),
                2 => state.handle_hotkey("launcher"),
                3 => state.handle_hotkey("cycle_layout"),
                4 => state.handle_hotkey("toggle_tiling"),
                11..=20 => state.handle_hotkey(&format!("workspace:{}", id - 10)),
                _ => {}
            }
        } else if msg.message == HOTKEY_RELOAD_MESSAGE {
            // Re-register after a configuration hot reload.
            registered = false;
        } else {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

/// Custom window message posted to the hotkey thread to re-register hotkeys.
pub const HOTKEY_RELOAD_MESSAGE: u32 = 0x8000 + 1;

#[cfg(windows)]
fn register_bindings(cfg: &crate::config::Config) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
    let mut bindings: Vec<(i32, String)> = vec![
        (1, cfg.hotkeys.reload.clone()),
        (2, cfg.hotkeys.launcher.clone()),
        (3, cfg.hotkeys.cycle_layout.clone()),
        (4, cfg.hotkeys.toggle_tiling.clone()),
    ];
    if let Some(prefix) = cfg.hotkeys.workspace_prefix.strip_suffix('+') {
        for n in 1..=10u32 {
            bindings.push((10 + n as i32, format!("{prefix}+{}", n % 10)));
        }
    }
    for (id, accel) in bindings {
        unsafe {
            UnregisterHotKey(std::ptr::null_mut() as windows_sys::Win32::Foundation::HWND, id);
        }
        if let Some((mods, vk)) = crate::hotkeys::parse(&accel) {
            unsafe {
                RegisterHotKey(
                    std::ptr::null_mut() as windows_sys::Win32::Foundation::HWND,
                    id,
                    mods,
                    vk,
                );
            }
        }
    }
}

/// Ask the hotkey thread to re-register its bindings (no-op on other platforms).
#[cfg(windows)]
pub fn request_hotkey_reload(state: &crate::state::AppState) {
    if let Some(tid) = state.hotkey_thread_id() {
        if tid != 0 {
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                    tid,
                    HOTKEY_RELOAD_MESSAGE,
                    0,
                    0,
                );
            }
        }
    }
}

#[cfg(not(windows))]
pub fn request_hotkey_reload(_state: &crate::state::AppState) {}

#[cfg(not(windows))]
pub fn run_hotkey_loop(_state: std::sync::Arc<crate::state::AppState>) {}

#[cfg(test)]
mod tests {
    use super::rule_matches;

    #[test]
    fn float_rules_match_process_or_title() {
        assert!(rule_matches("Settings", "SystemSettings.exe", "Settings"));
        assert!(rule_matches("notepad", "notepad.exe", "Untitled - Notepad"));
        assert!(rule_matches("Calculator", "ApplicationFrameHost.exe", "Calculator"));
        assert!(!rule_matches("", "notepad.exe", "Notepad"));
        assert!(!rule_matches("chrome", "notepad.exe", "Notepad"));
    }
}
