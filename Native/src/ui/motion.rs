//! "No animations": one answer to whether anything may move, from the
//! choice in Settings and the system's own setting.

use super::app::App;
use eframe::egui::{self, style::ScrollAnimation};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// What the system says about animations, read again when the window comes
/// to the front: the setting is changed in another window.
#[derive(Default)]
pub struct Motion {
    /// The system asks for less motion.
    less: Arc<AtomicBool>,
    /// The window had the keyboard when last looked; `None` before that.
    focused: Option<bool>,
    /// What the style was last set to.
    applied: Option<bool>,
}

impl App {
    /// Whether things may move.
    pub fn animate(&self) -> bool {
        let s = &self.data.settings;
        s.animations && (s.animations_always || !self.motion.less.load(Ordering::Relaxed))
    }

    /// Reads the system's setting and passes the answer on to egui: menus,
    /// scrolling to a place, switches and the blinking caret. `restyled`
    /// says the theme has just been set again.
    pub(crate) fn motion_tick(&mut self, ctx: &egui::Context, restyled: bool) {
        // Tests and screenshots look the same on every computer.
        if self.fixed_now.is_none() {
            let focused = ctx.input(|i| i.focused);
            if self.motion.focused != Some(focused) {
                if focused || self.motion.focused.is_none() {
                    read_system(self.motion.less.clone(), ctx.clone());
                }
                self.motion.focused = Some(focused);
            }
        }
        let animate = self.animate();
        if !restyled && self.motion.applied == Some(animate) {
            return;
        }
        self.motion.applied = Some(animate);
        let usual = egui::Style::default();
        ctx.all_styles_mut(|style| {
            if animate {
                style.animation_time = usual.animation_time;
                style.scroll_animation = usual.scroll_animation;
            } else {
                style.animation_time = 0.0;
                style.scroll_animation = ScrollAnimation::none();
            }
            style.visuals.text_cursor.blink = animate;
        });
    }

    /// Something is being worked on: a spinner, or a still sign where
    /// nothing may move.
    pub(crate) fn busy(ui: &mut egui::Ui) {
        if ui.style().animation_time > 0.0 {
            ui.spinner();
        } else {
            ui.label("…");
        }
    }
}

/// Windows: Settings > Accessibility > Visual effects > Animation effects.
#[cfg(windows)]
fn read_system(less: Arc<AtomicBool>, _ctx: egui::Context) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION,
    };
    let mut on: i32 = 1;
    // SAFETY: this asks for one BOOL, written to `on`.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut on as *mut i32).cast(),
            0,
        )
    };
    less.store(ok != 0 && on == 0, Ordering::Relaxed);
}

/// macOS: System Settings > Accessibility > Display > Reduce motion.
#[cfg(target_os = "macos")]
fn read_system(less: Arc<AtomicBool>, _ctx: egui::Context) {
    use objc2::{class, msg_send, runtime::AnyObject};
    // SAFETY: both are plain getters of NSWorkspace (macOS 10.12 and later),
    // with the types given here.
    let on: bool = unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        !workspace.is_null() && msg_send![workspace, accessibilityDisplayShouldReduceMotion]
    };
    less.store(on, Ordering::Relaxed);
}

/// The browser's `prefers-reduced-motion`.
#[cfg(target_arch = "wasm32")]
fn read_system(less: Arc<AtomicBool>, _ctx: egui::Context) {
    let on = web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok()?)
        .is_some_and(|m| m.matches());
    less.store(on, Ordering::Relaxed);
}

/// Linux: GNOME's switch (also read by Cinnamon, MATE and others through
/// GSettings), or KDE's animation speed set to "instant". Asked on another
/// thread, as it starts a program.
#[cfg(all(unix, not(target_os = "macos"), not(target_arch = "wasm32")))]
fn read_system(less: Arc<AtomicBool>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let on = if desktop.to_uppercase().contains("KDE") {
            dirs::config_dir()
                .and_then(|d| std::fs::read_to_string(d.join("kdeglobals")).ok())
                .is_some_and(|text| kde_is_still(&text))
        } else {
            std::process::Command::new("gsettings")
                .args(["get", "org.gnome.desktop.interface", "enable-animations"])
                .output()
                .is_ok_and(|o| o.status.success() && o.stdout.starts_with(b"false"))
        };
        if less.swap(on, Ordering::Relaxed) != on {
            ctx.request_repaint();
        }
    });
}

/// `AnimationDurationFactor=0` in the `[KDE]` group.
#[cfg(any(
    test,
    all(unix, not(target_os = "macos"), not(target_arch = "wasm32"))
))]
fn kde_is_still(kdeglobals: &str) -> bool {
    kdeglobals
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != "[KDE]")
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .filter_map(|l| l.strip_prefix("AnimationDurationFactor="))
        .any(|v| v.trim().parse::<f32>() == Ok(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kde_says_instant_with_a_factor_of_zero() {
        assert!(kde_is_still("[General]\nx=1\n[KDE]\nAnimationDurationFactor=0\n"));
        assert!(!kde_is_still("[KDE]\nAnimationDurationFactor=0.5\n"));
        assert!(!kde_is_still("[Other]\nAnimationDurationFactor=0\n[KDE]\n"));
        assert!(!kde_is_still(""));
    }

    #[test]
    fn the_switch_in_settings_comes_before_the_system() {
        let mut app = App::new(Default::default(), None);
        assert!(app.animate());
        app.motion.less.store(true, Ordering::Relaxed);
        assert!(!app.animate(), "follows the system by default");
        app.data.settings.animations_always = true;
        assert!(app.animate());
        app.data.settings.animations = false;
        assert!(!app.animate());
    }
}
