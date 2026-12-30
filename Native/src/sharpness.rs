//! Whether the window is drawn pixel for pixel, for Settings and for bug
//! reports. Windows can stretch the picture of a program that it takes for
//! an old one, or that a person set so in its Compatibility settings; then
//! everything in it is blurry.

/// How a window copes with screens of different scales.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aware {
    /// Always drawn at 100%.
    No,
    /// Drawn for the scale the main screen had at the sign-in.
    System,
    /// Drawn for the screen it is on.
    PerMonitor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sharpness {
    pub aware: Aware,
    /// The dots per inch the window is drawn for.
    pub window: u32,
    /// Those of the screen it is on.
    pub screen: u32,
}

impl Sharpness {
    /// Whether Windows makes the picture of the window larger or smaller.
    pub fn stretched(&self) -> bool {
        self.aware != Aware::PerMonitor && self.window != self.screen
    }
}

/// What the system says about the window. `None` where nothing stretches.
pub fn read() -> Option<Sharpness> {
    #[cfg(windows)]
    return crate::win::sharpness();
    #[cfg(not(windows))]
    None
}

/// One line for Settings, in English as bug reports are.
pub fn line(native: f32, zoom: u32, size: [f32; 2]) -> String {
    let mut out = format!(
        "{} x {} at {}%, zoom {zoom}%",
        size[0].round(),
        size[1].round(),
        (native * 100.0).round()
    );
    if let Some(s) = read() {
        out += &format!(", {} DPI", s.window);
        if s.stretched() {
            out += &format!(", stretched to {} DPI", s.screen);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stretched_only_when_windows_scales_the_picture() {
        let s = |aware, window, screen| Sharpness {
            aware,
            window,
            screen,
        };
        assert!(!s(Aware::PerMonitor, 144, 144).stretched());
        // On the way from one screen to the other.
        assert!(!s(Aware::PerMonitor, 96, 144).stretched());
        assert!(!s(Aware::No, 96, 96).stretched());
        assert!(s(Aware::No, 96, 144).stretched());
        assert!(s(Aware::System, 144, 96).stretched());
    }

    #[test]
    fn the_line_for_bug_reports() {
        let line = line(1.5, 110, [911.2, 472.0]);
        assert!(line.starts_with("911 x 472 at 150%, zoom 110%"), "{line}");
    }
}
