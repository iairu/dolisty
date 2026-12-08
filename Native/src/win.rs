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
