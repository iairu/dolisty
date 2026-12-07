//! Colours, fonts and the stock-widget styling. The default light and dark
//! palettes are the ones in the Dolisty brand book.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke,
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pal {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    /// Tick Red: the mark, primary buttons, the active view, priority 1.
    pub accent: Color32,
    /// Red at text sizes.
    pub accent_text: Color32,
    pub on_accent: Color32,
    /// Karma Violet: game mode only.
    pub karma: Color32,
    pub p2: Color32,
    pub p3: Color32,
}

pub const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// `#RRGGBB` → colour, for project colours kept in the data.
pub fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    u32::from_str_radix(s, 16).ok().map(hex)
}

impl Pal {
    pub const fn light() -> Pal {
        Pal {
            dark: false,
            bg: hex(0xFFFFFF),
            sidebar: hex(0xF6F3F3),
            hover: hex(0xEDE8E8),
            line: hex(0xE6E0E0),
            text: hex(0x1C1718),
            muted: hex(0x6B6163),
            accent: hex(0xE8321F),
            accent_text: hex(0xB8230F),
            on_accent: hex(0xFFFFFF),
            karma: hex(0x6D4AE8),
            p2: hex(0xE07B00),
            p3: hex(0x2468D8),
        }
    }
    pub const fn dark() -> Pal {
        Pal {
            dark: true,
            bg: hex(0x171313),
            sidebar: hex(0x211C1C),
            hover: hex(0x2D2626),
            line: hex(0x352D2D),
            text: hex(0xF4EEEE),
            muted: hex(0xA99E9F),
            accent: hex(0xFF5B47),
            accent_text: hex(0xFF7A68),
            on_accent: hex(0x1C1718),
            karma: hex(0x9B86FF),
            p2: hex(0xF59A2E),
            p3: hex(0x6BA2F5),
        }
    }
    #[allow(clippy::too_many_arguments)]
    const fn tinted(
        dark: bool,
        bg: u32,
        sidebar: u32,
        hover: u32,
        line: u32,
        text: u32,
        muted: u32,
        accent: u32,
        karma: u32,
    ) -> Pal {
        let base = if dark { Pal::dark() } else { Pal::light() };
        Pal {
            dark,
            bg: hex(bg),
            sidebar: hex(sidebar),
            hover: hex(hover),
            line: hex(line),
            text: hex(text),
            muted: hex(muted),
            accent: hex(accent),
            accent_text: hex(accent),
            on_accent: if dark { hex(bg) } else { hex(0xFFFFFF) },
            karma: hex(karma),
            p2: base.p2,
            p3: base.p3,
        }
    }
    pub fn priority(&self, p: u8) -> Color32 {
        match p {
            1 => self.accent,
            2 => self.p2,
            3 => self.p3,
            _ => self.muted,
        }
    }
    pub fn line_stroke(&self) -> Stroke {
        Stroke::new(1.0, self.line)
    }
}

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub pal: Pal,
}

pub const THEMES: [Theme; 12] = [
    Theme {
        id: "light",
        name: "Dolisty Light",
        pal: Pal::light(),
    },
    Theme {
        id: "dark",
        name: "Dolisty Dark",
        pal: Pal::dark(),
    },
    Theme {
        id: "nord",
        name: "Nord",
        pal: Pal::tinted(
            true, 0x2E3440, 0x3B4252, 0x434C5E, 0x4C566A, 0xECEFF4, 0xB5BECD, 0x88C0D0, 0xB48EAD,
        ),
    },
    Theme {
        id: "dracula",
        name: "Dracula",
        pal: Pal::tinted(
            true, 0x282A36, 0x21222C, 0x343746, 0x44475A, 0xF8F8F2, 0xA7ABC4, 0xFF79C6, 0xBD93F9,
        ),
    },
    Theme {
        id: "solarized",
        name: "Solarized",
        pal: Pal::tinted(
            false, 0xFDF6E3, 0xEEE8D5, 0xE4DDC8, 0xD9D2BD, 0x073642, 0x586E75, 0xB5490F, 0x5B60B8,
        ),
    },
    Theme {
        id: "sepia",
        name: "Sepia",
        pal: Pal::tinted(
            false, 0xF8F1E3, 0xEFE5D0, 0xE5D9C0, 0xD8CBB0, 0x3B2F25, 0x6F5F4F, 0x9A4A1F, 0x6D4AE8,
        ),
    },
    Theme {
        id: "ocean",
        name: "Ocean",
        pal: Pal::tinted(
            true, 0x0F1C2E, 0x14253B, 0x1C3350, 0x25405F, 0xE6F1FF, 0x9DB2CC, 0x4FC3F7, 0x9B86FF,
        ),
    },
    Theme {
        id: "forest",
        name: "Forest",
        pal: Pal::tinted(
            true, 0x141F17, 0x1A2A1F, 0x23382A, 0x2D4635, 0xE8F3EA, 0xA3B8A8, 0x7BD88F, 0xC5A3FF,
        ),
    },
    Theme {
        id: "sakura",
        name: "Sakura",
        pal: Pal::tinted(
            false, 0xFFF7FA, 0xFFE9F0, 0xFFDCE7, 0xF7CAD8, 0x3A2630, 0x7A5967, 0xC2376E, 0x7A4AE8,
        ),
    },
    Theme {
        id: "midnight",
        name: "Midnight",
        pal: Pal::tinted(
            true, 0x0B0B14, 0x12121F, 0x1B1B2E, 0x26263D, 0xEDEDF7, 0xA0A0BC, 0x8C7BFF, 0x4FD1C5,
        ),
    },
    Theme {
        id: "matrix",
        name: "Matrix",
        pal: Pal::tinted(
            true, 0x030A04, 0x061208, 0x0B1F0E, 0x123317, 0xC8FACC, 0x6FBF78, 0x00FF41, 0x00FF41,
        ),
    },
    Theme {
        id: "arctic",
        name: "Arctic",
        pal: Pal::tinted(
            false, 0xF7FAFC, 0xEAF1F6, 0xDDE8F0, 0xCFDCE7, 0x18242E, 0x54687A, 0x1767B0, 0x6D4AE8,
        ),
    },
];

/// The palette for a settings value. `system` follows the desktop.
pub fn palette(id: &str, system_dark: bool) -> Pal {
    match id {
        "system" => {
            if system_dark {
                Pal::dark()
            } else {
                Pal::light()
            }
        }
        other => THEMES
            .iter()
            .find(|t| t.id == other)
            .map(|t| t.pal)
            .unwrap_or(Pal::light()),
    }
}

pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        "body",
        include_bytes!("../../assets/fonts/InstrumentSans-Regular.ttf"),
    );
    add(
        "body-ext",
        include_bytes!("../../assets/fonts/InstrumentSans-Regular-ext.ttf"),
    );
    add(
        "semi",
        include_bytes!("../../assets/fonts/InstrumentSans-SemiBold.ttf"),
    );
    add(
        "semi-ext",
        include_bytes!("../../assets/fonts/InstrumentSans-SemiBold-ext.ttf"),
    );
    add(
        "display",
        include_bytes!("../../assets/fonts/BricolageGrotesque-Bold.ttf"),
    );
    add(
        "display-ext",
        include_bytes!("../../assets/fonts/BricolageGrotesque-Bold-ext.ttf"),
    );
    add(
        "mono",
        include_bytes!("../../assets/fonts/JetBrainsMono-Medium.ttf"),
    );
    let fallback_prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let fallback_mono = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    let chain = |first: &[&str], rest: &[String]| -> Vec<String> {
        first
            .iter()
            .map(|s| s.to_string())
            .chain(rest.iter().cloned())
            .collect()
    };
    fonts.families.insert(
        FontFamily::Proportional,
        chain(&["body", "body-ext"], &fallback_prop),
    );
    fonts.families.insert(
        FontFamily::Name("semibold".into()),
        chain(&["semi", "semi-ext"], &fallback_prop),
    );
    fonts.families.insert(
        FontFamily::Name("display".into()),
        chain(&["display", "display-ext"], &fallback_prop),
    );
    let mut mono_rest = fallback_mono;
    mono_rest.extend(fallback_prop.iter().cloned());
    fonts
        .families
        .insert(FontFamily::Monospace, chain(&["mono"], &mono_rest));
    ctx.set_fonts(fonts);
}

/// Font scale for the `small` / `medium` / `large` setting.
pub fn scale(font_size: &str) -> f32 {
    match font_size {
        "small" => 0.9,
        "large" => 1.15,
        _ => 1.0,
    }
}

/// Apply the palette to the stock widgets (text fields, combo boxes, menus).
pub fn apply(ctx: &egui::Context, p: &Pal) {
    let mut visuals = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.override_text_color = Some(p.text);
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.bg;
    visuals.window_stroke = Stroke::new(1.0, p.line);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(8);
    visuals.extreme_bg_color = p.sidebar;
    visuals.faint_bg_color = p.sidebar;
    visuals.hyperlink_color = p.accent_text;
    visuals.selection.bg_fill = p.accent.gamma_multiply(0.28);
    visuals.selection.stroke = Stroke::new(1.0, p.accent);
    visuals.text_cursor.stroke = Stroke::new(2.0, p.accent);
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if p.dark { 110 } else { 40 }),
    };
    visuals.window_shadow = visuals.popup_shadow;
    let w = &mut visuals.widgets;
    for (state, fill, stroke, fg) in [
        (&mut w.noninteractive, p.bg, p.line, p.muted),
        (&mut w.inactive, p.sidebar, p.line, p.text),
        (&mut w.hovered, p.hover, p.muted, p.text),
        (&mut w.active, p.hover, p.accent, p.text),
        (&mut w.open, p.hover, p.muted, p.text),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, stroke);
        state.fg_stroke = Stroke::new(1.0, fg);
        state.corner_radius = CornerRadius::same(6);
        state.expansion = 0.0;
    }
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;
        style.text_styles.insert(egui::TextStyle::Body, body(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, body(14.0));
        style.text_styles.insert(egui::TextStyle::Small, body(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, display(22.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, mono(13.0));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color32) -> f32 {
        let f = |v: u8| {
            let x = v as f32 / 255.0;
            if x <= 0.03928 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }
    fn contrast(a: Color32, b: Color32) -> f32 {
        let (hi, lo) = if luminance(a) > luminance(b) {
            (luminance(a), luminance(b))
        } else {
            (luminance(b), luminance(a))
        };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn text_is_readable_in_every_theme() {
        for t in &THEMES {
            let p = t.pal;
            assert!(
                contrast(p.text, p.bg) >= 7.0,
                "{}: text on background {:.1}",
                t.id,
                contrast(p.text, p.bg)
            );
            assert!(
                contrast(p.muted, p.bg) >= 4.5,
                "{}: muted on background {:.1}",
                t.id,
                contrast(p.muted, p.bg)
            );
            assert!(
                contrast(p.muted, p.sidebar) >= 4.0,
                "{}: muted on sidebar {:.1}",
                t.id,
                contrast(p.muted, p.sidebar)
            );
            assert!(
                contrast(p.accent_text, p.bg) >= 4.5,
                "{}: accent text {:.1}",
                t.id,
                contrast(p.accent_text, p.bg)
            );
            assert!(
                contrast(p.on_accent, p.accent) >= 4.0,
                "{}: text on accent {:.1}",
                t.id,
                contrast(p.on_accent, p.accent)
            );
        }
    }

    #[test]
    fn theme_lookup() {
        assert_eq!(palette("system", true), Pal::dark());
        assert_eq!(palette("system", false), Pal::light());
        assert_eq!(palette("nord", false).bg, hex(0x2E3440));
        assert_eq!(palette("gone", true), Pal::light());
        assert_eq!(parse_hex("#E8321F"), Some(hex(0xE8321F)));
        assert_eq!(parse_hex("red"), None);
    }
}
