//! Where the window is: it opens where it was closed, as large as it was.
//! The place is kept in `window.json` beside the data, as it belongs to this
//! computer and its screens. Full screen and minimized are not kept.
//!
//! A new window fits the screen: a laptop with 1366 x 768 pixels at 150%
//! has 911 x 472 points above the taskbar.

use eframe::egui::{self, vec2, Pos2, Rect, Vec2, ViewportCommand};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const FILE: &str = "window.json";
/// The first size on a screen with room for it, in the system's points
/// (without Dolisty's own zoom).
pub const FIRST_SIZE: Vec2 = vec2(1240.0, 800.0);
/// The smallest size, in Dolisty's points.
pub const MIN_SIZE: Vec2 = vec2(400.0, 420.0);
/// Moving and resizing is over when nothing changed for this long.
const SETTLED: Duration = Duration::from_millis(800);
/// How much of the title bar must be on a screen to drag the window by, in
/// points.
const GRIP: Vec2 = vec2(120.0, 24.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// The top left corner in pixels. Wayland tells no position.
    pub pos: Option<(i32, i32)>,
    /// The system's scale there.
    pub scale: f32,
    /// The size without the maximized state, in the system's points.
    pub size: (f32, f32),
    pub maximized: bool,
}

impl Place {
    pub fn read(file: &Path) -> Option<Place> {
        let place: Place = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
        let (w, h) = place.size;
        let sane = |v: f32| v.is_finite() && (50.0..50_000.0).contains(&v);
        (sane(w) && sane(h) && (0.2..20.0).contains(&place.scale)).then_some(place)
    }

    fn write(&self, file: &Path) {
        // Without the file the window opens at its first size: no harm.
        if let Ok(text) = serde_json::to_vec(self) {
            if let Some(dir) = file.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(file, text);
        }
    }
}

/// A screen, in pixels of all screens together.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    /// The part windows may cover, without the taskbar where that is known.
    pub area: Rect,
    pub scale: f32,
    /// `area` may still have the system's bars in it.
    pub bars: bool,
}

/// Where to put the window, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub pos: Option<(i32, i32)>,
    pub size: (u32, u32),
}

/// The kept place on the screens there are now, the main one first. With
/// nothing kept, or its screen gone: the middle of the main screen.
pub fn fit(kept: Option<&Place>, screens: &[Screen]) -> Option<Fit> {
    let main = screens.first()?;
    let size = kept.map_or(FIRST_SIZE, |p| Vec2::from(p.size));
    if let Some((x, y)) = kept.and_then(|p| p.pos) {
        let corner = Pos2::new(x as f32, y as f32);
        let on = screens
            .iter()
            .map(|s| {
                let window = Rect::from_min_size(corner, size * s.scale);
                (s, window.intersect(s.area))
            })
            .filter(|(_, seen)| seen.is_positive())
            .max_by(|(_, a), (_, b)| a.area().total_cmp(&b.area()));
        if let Some((screen, _)) = on {
            let size = (size * screen.scale).min(screen.area.size());
            let title = Rect::from_min_size(corner, vec2(size.x, GRIP.y * screen.scale));
            let grip = title.intersect(screen.area);
            if grip.width() >= GRIP.x * screen.scale && grip.height() >= title.height() - 1.0 {
                return Some(Fit {
                    pos: Some((x, y)),
                    size: pixels(size),
                });
            }
        }
    }
    let room = if main.bars {
        // A panel or a menu bar, and a dock.
        (main.area.size() - vec2(0.0, 90.0 * main.scale)).max(Vec2::splat(100.0))
    } else {
        main.area.size()
    };
    let size = (size * main.scale).min(room);
    let corner = main.area.center() - size / 2.0;
    Some(Fit {
        pos: Some((corner.x.round() as i32, corner.y.round() as i32)),
        size: pixels(size),
    })
}

fn pixels(size: Vec2) -> (u32, u32) {
    (size.x.round() as u32, size.y.round() as u32)
}

/// The smallest size the window may get, in Dolisty's points, on a screen of
/// `screen` points: a large zoom must not make it larger than the screen.
pub fn min_size(screen: Option<Vec2>) -> Vec2 {
    match screen {
        Some(s) if s.x > 1.0 && s.y > 1.0 => MIN_SIZE.min(s * vec2(0.9, 0.8)),
        _ => MIN_SIZE,
    }
}

/// What egui says about the window: its place, unless it is minimized, full
/// screen or not told.
fn now(ctx: &egui::Context) -> Option<Place> {
    let points = ctx.pixels_per_point();
    ctx.input(|i| {
        let v = i.viewport();
        if v.minimized == Some(true) || v.fullscreen == Some(true) {
            return None;
        }
        let scale = v.native_pixels_per_point.unwrap_or(1.0);
        let size = v.inner_rect?.size() * points / scale;
        Some(Place {
            pos: v.outer_rect.map(|r| {
                let corner = r.min.to_vec2() * points;
                (corner.x.round() as i32, corner.y.round() as i32)
            }),
            scale,
            size: (size.x.round(), size.y.round()),
            maximized: v.maximized == Some(true),
        })
    })
}

/// Watches the window and keeps its place.
pub struct Keeper {
    /// `None` for demo data and screenshots.
    file: Option<PathBuf>,
    kept: Option<Place>,
    seen: Option<Place>,
    since: Instant,
    min: Vec2,
    /// Maximize once the window is on the screen (X11).
    maximize: bool,
    frames: u32,
}

impl Keeper {
    pub fn new(file: Option<PathBuf>, kept: Option<Place>) -> Keeper {
        Keeper {
            file,
            maximize: cfg!(target_os = "linux") && kept.is_some_and(|p| p.maximized),
            kept,
            seen: None,
            since: Instant::now(),
            min: Vec2::ZERO,
            frames: 0,
        }
    }

    /// Once per frame of a window that is in sight.
    pub fn tick(&mut self, ctx: &egui::Context) {
        let screen = ctx.input(|i| i.viewport().monitor_size);
        let min = min_size(screen);
        if (min - self.min).abs().max_elem() > 0.5 {
            self.min = min;
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(min));
        }
        self.frames = self.frames.saturating_add(1);
        if self.maximize {
            // X11 leaves out what is asked of a window it does not show yet.
            if self.frames >= 2 {
                self.maximize = false;
                ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
            }
            ctx.request_repaint();
            return;
        }
        if self.file.is_none() {
            return;
        }
        let Some(place) = now(ctx) else {
            self.seen = None;
            return;
        };
        if self.seen != Some(place) {
            self.seen = Some(place);
            self.since = Instant::now();
        }
        if self.unkept().is_some() {
            if self.since.elapsed() >= SETTLED {
                self.keep();
            } else {
                ctx.request_repaint_after(SETTLED);
            }
        }
    }

    /// The seen place where it differs from the kept one. A maximized window
    /// keeps the size and corner it goes back to.
    fn unkept(&self) -> Option<Place> {
        let mut place = self.seen?;
        if let (true, Some(before)) = (place.maximized, self.kept) {
            place = Place {
                maximized: true,
                ..before
            };
        } else if place.maximized {
            place.size = FIRST_SIZE.into();
            place.pos = None;
        }
        (self.kept != Some(place)).then_some(place)
    }

    /// Write the place now; also when Dolisty closes.
    pub fn keep(&mut self) {
        if let (Some(place), Some(file)) = (self.unkept(), &self.file) {
            place.write(file);
            self.kept = Some(place);
        }
    }
}

/// Put the new window, which is not shown yet, where it was.
pub fn restore(window: &egui_winit::winit::window::Window, kept: Option<&Place>) {
    use egui_winit::winit::dpi::{LogicalPosition, PhysicalPosition, PhysicalSize};
    let main = window.primary_monitor();
    let screens: Vec<Screen> = main
        .iter()
        .cloned()
        .chain(
            window
                .available_monitors()
                .filter(|m| Some(m) != main.as_ref()),
        )
        .map(|m| {
            let (at, size) = (m.position(), m.size());
            let full = Rect::from_min_size(
                Pos2::new(at.x as f32, at.y as f32),
                vec2(size.width as f32, size.height as f32),
            );
            let work = work_area(full);
            Screen {
                area: work.unwrap_or(full),
                scale: m.scale_factor() as f32,
                bars: work.is_none(),
            }
        })
        .filter(|s| s.area.is_positive())
        .collect();
    let Some(fit) = fit(kept, &screens) else {
        return;
    };
    if let Some((x, y)) = fit.pos {
        if cfg!(target_os = "macos") {
            // macOS counts in points of its own.
            let scale = kept.map_or(screens[0].scale, |p| p.scale) as f64;
            window.set_outer_position(LogicalPosition::new(x as f64 / scale, y as f64 / scale));
        } else {
            window.set_outer_position(PhysicalPosition::new(x, y));
        }
    }
    let (width, height) = fit.size;
    if window.inner_size() != PhysicalSize::new(width, height) {
        let _ = window.request_inner_size(PhysicalSize::new(width, height));
    }
    // On Linux the window is built maximized, or told once it is shown.
    if !cfg!(target_os = "linux") && kept.is_some_and(|p| p.maximized) {
        window.set_maximized(true);
    }
}

/// The part of a screen without the taskbar, where the system tells it.
fn work_area(screen: Rect) -> Option<Rect> {
    #[cfg(windows)]
    return crate::win::work_area(screen);
    #[cfg(not(windows))]
    {
        let _ = screen;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(x: f32, y: f32, w: f32, h: f32, scale: f32) -> Screen {
        Screen {
            area: Rect::from_min_size(Pos2::new(x, y), vec2(w, h)),
            scale,
            bars: false,
        }
    }

    fn place(x: i32, y: i32, w: f32, h: f32) -> Place {
        Place {
            pos: Some((x, y)),
            scale: 1.0,
            size: (w, h),
            maximized: false,
        }
    }

    #[test]
    fn the_first_window_fits_a_small_laptop() {
        // 1366 x 768 at 150%, the taskbar takes 60 pixels.
        let fit = fit(None, &[screen(0.0, 0.0, 1366.0, 708.0, 1.5)]).unwrap();
        assert_eq!(fit.size, (1366, 708));
        assert_eq!(fit.pos, Some((0, 0)));
        const { assert!(MIN_SIZE.y * 1.5 <= 708.0) };
    }

    #[test]
    fn the_first_window_is_in_the_middle() {
        let fit = fit(None, &[screen(0.0, 0.0, 1920.0, 1040.0, 1.0)]).unwrap();
        assert_eq!(fit.size, (1240, 800));
        assert_eq!(fit.pos, Some((340, 120)));
        // Bars that are not known are left room for.
        let mut linux = screen(0.0, 0.0, 1280.0, 800.0, 1.0);
        linux.bars = true;
        assert_eq!(super::fit(None, &[linux]).unwrap().size, (1240, 710));
    }

    #[test]
    fn the_window_opens_where_it_was() {
        let two = [
            screen(0.0, 0.0, 1920.0, 1040.0, 1.0),
            screen(-2560.0, 0.0, 2560.0, 1400.0, 1.25),
        ];
        let kept = place(-2400, 100, 1000.0, 700.0);
        let there = fit(Some(&kept), &two).unwrap();
        assert_eq!(there.pos, Some((-2400, 100)));
        // The size in points, on the screen it is on.
        assert_eq!(there.size, (1250, 875));
        // That monitor is gone: the middle of the main one.
        let gone = fit(Some(&kept), &two[..1]).unwrap();
        assert_eq!(gone.pos, Some((460, 170)));
        assert_eq!(gone.size, (1000, 700));
    }

    #[test]
    fn a_title_bar_out_of_reach_comes_back() {
        let one = [screen(0.0, 0.0, 1920.0, 1040.0, 1.0)];
        // Partly over the edge, but the title bar can be dragged.
        let kept = place(1500, 300, 1000.0, 700.0);
        assert_eq!(fit(Some(&kept), &one).unwrap().pos, kept.pos);
        // Above the screen, and only a sliver at the right.
        for kept in [place(100, -60, 1000.0, 700.0), place(1880, 300, 1000.0, 700.0)] {
            assert_eq!(fit(Some(&kept), &one).unwrap().pos, Some((460, 170)));
        }
    }

    #[test]
    fn a_large_zoom_leaves_the_window_smaller_than_the_screen() {
        assert_eq!(min_size(Some(vec2(1920.0, 1080.0))), MIN_SIZE);
        // 1366 x 768 at 150%, zoomed to 300%.
        let min = min_size(Some(vec2(303.0, 170.0)));
        assert!(min.x < 303.0 && min.y < 170.0);
    }

    #[test]
    fn maximized_keeps_the_size_to_go_back_to() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(FILE);
        let normal = place(10, 20, 900.0, 600.0);
        let mut keeper = Keeper::new(Some(file.clone()), None);
        keeper.seen = Some(normal);
        keeper.keep();
        assert_eq!(Place::read(&file), Some(normal));
        keeper.seen = Some(Place {
            maximized: true,
            ..place(0, 0, 1920.0, 1040.0)
        });
        keeper.keep();
        let kept = Place::read(&file).unwrap();
        assert!(kept.maximized);
        assert_eq!((kept.pos, kept.size), (normal.pos, normal.size));
        std::fs::write(&file, b"{\"size\":[0,0]}").unwrap();
        assert_eq!(Place::read(&file), None);
    }
}
