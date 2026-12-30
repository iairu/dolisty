//! Where the desktop leaves room for windows: the screen Dolisty is on,
//! without the taskbar, the dock or the menu bar, wherever that screen lies
//! among the others.

use eframe::egui::{pos2, vec2, Pos2, Rect, Vec2};

/// The free part of a screen, in the units the system places windows in:
/// pixels, or points on a Mac.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkArea(pub Rect);

impl WorkArea {
    /// The work area of the screen Dolisty's window is on. `None` where the
    /// system does not tell (Wayland, the browser).
    pub fn of(frame: &eframe::Frame) -> Option<WorkArea> {
        let area = imp::work_area(frame)?;
        (area.width() > 0.0 && area.height() > 0.0).then_some(WorkArea(area))
    }

    /// The system's units in one of egui's points.
    pub fn units(native_pixels_per_point: f32, zoom: f32) -> f32 {
        if cfg!(target_os = "macos") {
            zoom
        } else {
            native_pixels_per_point * zoom
        }
    }

    /// Where a window of `size` goes to sit in the lower right corner,
    /// `margin` from the edges; never beyond the upper left one.
    pub fn corner(&self, size: Vec2, margin: f32) -> Pos2 {
        let at = self.0.max - size - vec2(margin, margin);
        pos2(at.x.max(self.0.min.x), at.y.max(self.0.min.y))
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };

    pub fn work_area(frame: &eframe::Frame) -> Option<Rect> {
        let RawWindowHandle::Win32(handle) = frame.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: plain Win32 calls on a window this process owns, with a
        // structure of the size it says.
        unsafe {
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            let monitor = MonitorFromWindow(handle.hwnd.get() as _, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return None;
            }
            let r = info.rcWork;
            Some(Rect::from_min_max(
                pos2(r.left as f32, r.top as f32),
                pos2(r.right as f32, r.bottom as f32),
            ))
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSScreen, NSView};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    pub fn work_area(frame: &eframe::Frame) -> Option<Rect> {
        let main = MainThreadMarker::new()?;
        let RawWindowHandle::AppKit(handle) = frame.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: the handle holds the window's living NSView, and this is
        // the main thread.
        let view = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
        let screen = view
            .window()
            .and_then(|w| w.screen())
            .or_else(|| NSScreen::mainScreen(main))?;
        // macOS counts upwards from the lower left corner of the first
        // screen, windows are placed downwards from its upper left one.
        let first = NSScreen::screens(main).firstObject()?.frame();
        let r = screen.visibleFrame();
        let top = first.size.height - (r.origin.y + r.size.height);
        Some(Rect::from_min_size(
            pos2(r.origin.x as f32, top as f32),
            vec2(r.size.width as f32, r.size.height as f32),
        ))
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};

    pub fn work_area(frame: &eframe::Frame) -> Option<Rect> {
        // Wayland neither tells where windows are nor lets them choose.
        if crate::hotkey::wayland() {
            return None;
        }
        let monitor = frame.winit_window()?.current_monitor()?;
        let (at, size) = (monitor.position(), monitor.size());
        let screen = Rect::from_min_size(
            pos2(at.x as f32, at.y as f32),
            vec2(size.width as f32, size.height as f32),
        );
        // What the panels leave free spans all monitors: take its part on
        // this one, unless that is next to nothing.
        let free = desktop_area().map(|area| area.intersect(screen));
        Some(match free {
            Some(r) if r.width() > screen.width() / 2.0 && r.height() > screen.height() / 2.0 => r,
            _ => screen,
        })
    }

    /// `_NET_WORKAREA` of the desktop in view, as the window manager says.
    fn desktop_area() -> Option<Rect> {
        let (x, screen) = x11rb::connect(None).ok()?;
        let root = x.setup().roots.get(screen)?.root;
        let numbers = |name: &[u8]| -> Option<Vec<u32>> {
            let atom = x.intern_atom(true, name).ok()?.reply().ok()?.atom;
            let reply = x
                .get_property(false, root, atom, AtomEnum::CARDINAL, 0, 256)
                .ok()?
                .reply()
                .ok()?;
            let values = reply.value32()?.collect();
            Some(values)
        };
        let desktop = numbers(b"_NET_CURRENT_DESKTOP")
            .and_then(|v| v.first().copied())
            .unwrap_or(0) as usize;
        let areas = numbers(b"_NET_WORKAREA")?;
        let (areas, _) = areas.as_chunks::<4>();
        let area = areas.get(desktop).or(areas.first())?;
        Some(Rect::from_min_size(
            pos2(area[0] as f32, area[1] as f32),
            vec2(area[2] as f32, area[3] as f32),
        ))
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
mod imp {
    use super::*;

    pub fn work_area(_frame: &eframe::Frame) -> Option<Rect> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corner_is_on_the_right_monitor_above_the_taskbar() {
        // A second monitor to the left, its taskbar 48 pixels high.
        let area = WorkArea(Rect::from_min_max(pos2(-1920.0, 200.0), pos2(0.0, 1232.0)));
        assert_eq!(area.corner(vec2(380.0, 172.0), 16.0), pos2(-396.0, 1044.0));
        // Too small for the window: its upper left corner stays in sight.
        let tiny = WorkArea(Rect::from_min_max(pos2(100.0, 50.0), pos2(300.0, 150.0)));
        assert_eq!(tiny.corner(vec2(380.0, 172.0), 16.0), pos2(100.0, 50.0));
    }
}
