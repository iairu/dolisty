//! Windows only: give the frameless window the Dolisty icon in the sizes
//! Windows asks for, and the rounded corners of Windows 11.
//!
//! The icon comes from the exe's own icon resource (embedded by build.rs
//! from packaging/icons/icon.ico, which holds every size from 16 to 256 px),
//! so the title-bar-less window, the taskbar button and Alt+Tab show the
//! same crisp mark as Explorer and the Start menu.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    LoadImageW, SendMessageW, SetClassLongPtrW, GCLP_HICON, GCLP_HICONSM, ICON_BIG, ICON_SMALL,
    IMAGE_ICON, LR_DEFAULTCOLOR, SM_CXICON, SM_CXSMICON, WM_SETICON,
};

/// The resource id winresource gives the application icon.
const APP_ICON_ID: usize = 1;

/// Set the window's big and small icons, and round its corners.
pub fn decorate(window: &impl HasWindowHandle) {
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = win32.hwnd.get() as HWND;
    WINDOW.store(win32.hwnd.get(), std::sync::atomic::Ordering::Relaxed);
    // SAFETY: plain Win32 calls on a window this process owns; the icon
    // handles are loaded from this exe and stay alive with the process.
    unsafe {
        let dpi = GetDpiForWindow(hwnd).max(96);
        let module = GetModuleHandleW(std::ptr::null());
        for (which, class_slot, metric) in [
            (ICON_BIG, GCLP_HICON, SM_CXICON),
            (ICON_SMALL, GCLP_HICONSM, SM_CXSMICON),
        ] {
            let size = GetSystemMetricsForDpi(metric, dpi);
            let icon = LoadImageW(
                module,
                APP_ICON_ID as *const u16,
                IMAGE_ICON,
                size,
                size,
                LR_DEFAULTCOLOR,
            );
            if !icon.is_null() {
                SendMessageW(hwnd, WM_SETICON, which as usize, icon as isize);
                SetClassLongPtrW(hwnd, class_slot, icon as isize);
            }
        }
        // Windows 11 rounds frameless windows only when asked; Windows 10
        // does not know the attribute and ignores it.
        let round = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&raw const round).cast(),
            std::mem::size_of_val(&round) as u32,
        );
    }
}

/// Show a window that was made hidden, filled with one colour.
pub fn show_filled(
    window: &eframe::graphics::winit::window::Window,
    colour: eframe::egui::Color32,
) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{
        CreateSolidBrush, DeleteObject, FillRect, GdiFlush, GetDC, ReleaseDC,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, GCLP_HBRBACKGROUND};
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = win32.hwnd.get() as HWND;
    let [r, g, b, _] = colour.to_array();
    // SAFETY: plain Win32 calls on a window this thread owns. The brush is
    // taken off the window class again before it is deleted.
    unsafe {
        let brush = CreateSolidBrush(u32::from_le_bytes([r, g, b, 0]));
        // Windows itself fills the window with it as it appears.
        let before = SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, brush as isize);
        window.set_visible(true);
        let dc = GetDC(hwnd);
        if !dc.is_null() {
            let mut area: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut area);
            FillRect(dc, &area, brush);
            GdiFlush();
            ReleaseDC(hwnd, dc);
        }
        SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, before as isize);
        DeleteObject(brush);
    }
}

/// Look for libraries (.dll) that are loaded by name while Dolisty runs only
/// in Windows' own folder: not beside dolisty.exe, not in the folder it was
/// started from and not in PATH, where another program could have left one
/// with the right name. Graphics drivers and other parts of Windows that
/// load a library by its full path, or add their own folder, go on working.
/// The libraries dolisty.exe itself is linked to are loaded before this; all
/// of them are Windows' own.
pub fn only_system_libraries() {
    use windows_sys::Win32::System::LibraryLoader::{
        SetDefaultDllDirectories, SetDllDirectoryW, LOAD_LIBRARY_SEARCH_SYSTEM32,
        LOAD_LIBRARY_SEARCH_USER_DIRS,
    };
    let nowhere = [0u16];
    // SAFETY: both only set a flag of this process. The empty name takes the
    // current folder out of the search of programs Dolisty starts, too.
    unsafe {
        SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS);
        SetDllDirectoryW(nowhere.as_ptr());
    }
}

/// Ask Explorer to drop the icons it cached for Dolisty. An exe at the same
/// path from an older install (one without an icon) otherwise keeps its
/// blank icon in the taskbar, the Start menu and search until the cache is
/// rebuilt. Runs once per installed version; `marker` is the file that
/// remembers it ran.
pub fn refresh_shell_icons(marker: &std::path::Path) {
    use windows_sys::Win32::UI::Shell::{
        SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNE_UPDATEITEM, SHCNF_FLUSH, SHCNF_IDLIST,
        SHCNF_PATHW,
    };
    if marker.exists() {
        return;
    }
    let marker = marker.to_path_buf();
    std::thread::spawn(move || {
        if let Ok(exe) = std::env::current_exe() {
            use std::os::windows::ffi::OsStrExt;
            let wide: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
            unsafe {
                SHChangeNotify(
                    SHCNE_UPDATEITEM as i32,
                    SHCNF_PATHW | SHCNF_FLUSH,
                    wide.as_ptr().cast(),
                    std::ptr::null(),
                );
            }
        }
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST | SHCNF_FLUSH,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
        if let Some(dir) = marker.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&marker, env!("CARGO_PKG_VERSION"));
    });
}

/// Whether Windows is set to draw letters with smooth edges.
pub fn smooths_fonts() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETFONTSMOOTHING,
    };
    static SMOOTH: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // Asked once: the setting takes a new sign-in to reach every program.
    *SMOOTH.get_or_init(|| {
        let mut on: i32 = 1;
        // SAFETY: the call writes one BOOL to the address it is given.
        let ok = unsafe { SystemParametersInfoW(SPI_GETFONTSMOOTHING, 0, (&raw mut on).cast(), 0) };
        ok == 0 || on != 0
    })
}

/// Dolisty's window, for [`sharpness`].
static WINDOW: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Say once more that this thread's windows are drawn for the screen they
/// are on. The manifest (build.rs) and winit say so for the whole program,
/// but that fails without a word when a driver or an overlay came first.
/// Call it before the window is made.
pub fn aware_thread() {
    use windows_sys::Win32::UI::HiDpi::{
        SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE,
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    // SAFETY: only sets a property of the calling thread.
    unsafe {
        if SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_null() {
            // Windows 10 before version 1703.
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE);
        }
    }
}

/// How Windows draws Dolisty's window.
pub fn sharpness() -> Option<crate::sharpness::Sharpness> {
    use crate::sharpness::{Aware, Sharpness};
    use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::UI::HiDpi::{
        GetAwarenessFromDpiAwarenessContext, GetDpiForMonitor, GetWindowDpiAwarenessContext,
        SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        DPI_AWARENESS_PER_MONITOR_AWARE, DPI_AWARENESS_SYSTEM_AWARE, MDT_EFFECTIVE_DPI,
    };
    let hwnd = WINDOW.load(std::sync::atomic::Ordering::Relaxed) as HWND;
    if hwnd.is_null() {
        return None;
    }
    // SAFETY: questions about a window of this process; the thread gets its
    // own awareness back at the end.
    unsafe {
        let aware = match GetAwarenessFromDpiAwarenessContext(GetWindowDpiAwarenessContext(hwnd)) {
            DPI_AWARENESS_PER_MONITOR_AWARE => Aware::PerMonitor,
            DPI_AWARENESS_SYSTEM_AWARE => Aware::System,
            _ => Aware::No,
        };
        let window = GetDpiForWindow(hwnd);
        // A stretched program is told the DPI it is stretched from; one that
        // is aware of screens gets the real ones.
        let before = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let (mut x, mut y) = (0u32, 0u32);
        let known = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) == 0;
        if !before.is_null() {
            SetThreadDpiAwarenessContext(before);
        }
        (window != 0 && known).then_some(Sharpness {
            aware,
            window,
            screen: x,
        })
    }
}

/// The part of the screen at `screen` (in pixels) that the taskbar leaves
/// free.
pub fn work_area(screen: eframe::egui::Rect) -> Option<eframe::egui::Rect> {
    use eframe::egui::{pos2, Rect};
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONULL,
    };
    let middle = screen.center();
    let point = POINT {
        x: middle.x as i32,
        y: middle.y as i32,
    };
    // SAFETY: MONITORINFO is plain numbers, and cbSize says how large it is.
    let work = unsafe {
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONULL);
        if monitor.is_null() {
            return None;
        }
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        info.rcWork
    };
    Some(Rect::from_min_max(
        pos2(work.left as f32, work.top as f32),
        pos2(work.right as f32, work.bottom as f32),
    ))
}
