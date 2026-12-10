//! Colours, fonts and the stock-widget styling. The default light and dark
//! palettes are the ones in the Dolisty brand book.

use crate::i18n::{mark, Script};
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
    /// How widgets are drawn: rounded and flat, or in an older style.
    pub look: Look,
    /// The title bar's own colours (start, end of a gradient), if it has any.
    pub bar: Option<[Color32; 2]>,
    /// Text and controls on a coloured title bar.
    pub bar_text: Color32,
}

/// The drawing style of a theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Rounded and flat: the Dolisty brand.
    Modern,
    /// Windows 98: grey, square, raised and sunken edges.
    Retro98,
    /// Windows XP: blue title bar, rounded buttons.
    Xp,
    /// A 2012 social network: blue bar, paper noise, blue checkmarks.
    Classic2012,
    /// Pink and very round.
    Pony,
}

impl Look {
    /// Corner radius of buttons and fields.
    pub fn radius(self) -> u8 {
        match self {
            Look::Retro98 => 0,
            Look::Xp | Look::Classic2012 => 3,
            Look::Pony => 10,
            Look::Modern => 6,
        }
    }
    /// Corner radius of dialogs and the task window.
    pub fn window_radius(self) -> u8 {
        match self {
            Look::Retro98 => 0,
            Look::Xp => 8,
            Look::Classic2012 => 4,
            Look::Pony => 16,
            Look::Modern => 12,
        }
    }
    /// Square checkboxes instead of the round ring.
    pub fn square_checkbox(self) -> bool {
        matches!(self, Look::Retro98 | Look::Xp)
    }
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
            look: Look::Modern,
            bar: None,
            bar_text: hex(0x1C1718),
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
            look: Look::Modern,
            bar: None,
            bar_text: hex(0xF4EEEE),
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
            look: Look::Modern,
            bar: None,
            bar_text: hex(text),
        }
    }
    /// A tinted palette with its own drawing style and title bar.
    const fn styled(
        base: Pal,
        look: Look,
        p3: u32,
        bar_from: u32,
        bar_to: u32,
        bar_text: u32,
    ) -> Pal {
        Pal {
            look,
            p3: hex(p3),
            bar: Some([hex(bar_from), hex(bar_to)]),
            bar_text: hex(bar_text),
            ..base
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

pub const THEMES: &[Theme] = &[
    Theme {
        id: "light",
        name: mark("Dolisty Light"),
        pal: Pal::light(),
    },
    Theme {
        id: "dark",
        name: mark("Dolisty Dark"),
        pal: Pal::dark(),
    },
    Theme {
        id: "nord",
        name: mark("Nord"),
        pal: Pal::tinted(
            true, 0x2E3440, 0x3B4252, 0x434C5E, 0x4C566A, 0xECEFF4, 0xB5BECD, 0x88C0D0, 0xB48EAD,
        ),
    },
    Theme {
        id: "dracula",
        name: mark("Dracula"),
        pal: Pal::tinted(
            true, 0x282A36, 0x21222C, 0x343746, 0x44475A, 0xF8F8F2, 0xA7ABC4, 0xFF79C6, 0xBD93F9,
        ),
    },
    Theme {
        id: "solarized",
        name: mark("Solarized"),
        pal: Pal::tinted(
            false, 0xFDF6E3, 0xEEE8D5, 0xE4DDC8, 0xD9D2BD, 0x073642, 0x586E75, 0xB5490F, 0x5B60B8,
        ),
    },
    Theme {
        id: "sepia",
        name: mark("Sepia"),
        pal: Pal::tinted(
            false, 0xF8F1E3, 0xEFE5D0, 0xE5D9C0, 0xD8CBB0, 0x3B2F25, 0x6F5F4F, 0x9A4A1F, 0x6D4AE8,
        ),
    },
    Theme {
        id: "ocean",
        name: mark("Ocean"),
        pal: Pal::tinted(
            true, 0x0F1C2E, 0x14253B, 0x1C3350, 0x25405F, 0xE6F1FF, 0x9DB2CC, 0x4FC3F7, 0x9B86FF,
        ),
    },
    Theme {
        id: "forest",
        name: mark("Forest"),
        pal: Pal::tinted(
            true, 0x141F17, 0x1A2A1F, 0x23382A, 0x2D4635, 0xE8F3EA, 0xA3B8A8, 0x7BD88F, 0xC5A3FF,
        ),
    },
    Theme {
        id: "sakura",
        name: mark("Sakura"),
        pal: Pal::tinted(
            false, 0xFFF7FA, 0xFFE9F0, 0xFFDCE7, 0xF7CAD8, 0x3A2630, 0x7A5967, 0xC2376E, 0x7A4AE8,
        ),
    },
    Theme {
        id: "midnight",
        name: mark("Midnight"),
        pal: Pal::tinted(
            true, 0x0B0B14, 0x12121F, 0x1B1B2E, 0x26263D, 0xEDEDF7, 0xA0A0BC, 0x8C7BFF, 0x4FD1C5,
        ),
    },
    Theme {
        id: "matrix",
        name: mark("Matrix"),
        pal: Pal::tinted(
            true, 0x030A04, 0x061208, 0x0B1F0E, 0x123317, 0xC8FACC, 0x6FBF78, 0x00FF41, 0x00FF41,
        ),
    },
    Theme {
        id: "arctic",
        name: mark("Arctic"),
        pal: Pal::tinted(
            false, 0xF7FAFC, 0xEAF1F6, 0xDDE8F0, 0xCFDCE7, 0x18242E, 0x54687A, 0x1767B0, 0x6D4AE8,
        ),
    },
    Theme {
        id: "cyberpunk",
        name: mark("Cyberpunk"),
        pal: Pal::tinted(
            true, 0x0D0D12, 0x15151E, 0x1F1F2B, 0x2B2B3B, 0xF2F2F2, 0xA8A8B8, 0xFCEE0A, 0x00F0FF,
        ),
    },
    Theme {
        id: "pastel",
        name: mark("Pastel"),
        pal: Pal::tinted(
            false, 0xFBF8FF, 0xF1EAFB, 0xE7DDF7, 0xDCCFF0, 0x2E2640, 0x62577A, 0x7E44CF, 0xC4458A,
        ),
    },
    Theme {
        id: "sunset",
        name: mark("Sunset"),
        pal: Pal::tinted(
            true, 0x1E1214, 0x281719, 0x351E21, 0x44262A, 0xFBEDE6, 0xC2A39B, 0xFF8A4C, 0xFF5C8A,
        ),
    },
    Theme {
        id: "space",
        name: mark("Deep Space"),
        pal: Pal::tinted(
            true, 0x0A0E1A, 0x10162A, 0x182036, 0x222C48, 0xE8ECFF, 0x9CA6C8, 0x7AA2FF, 0xC38BFF,
        ),
    },
    Theme {
        id: "retro98",
        name: mark("Retro 98"),
        pal: Pal::styled(
            Pal::tinted(
                false, 0xC0C0C0, 0xC0C0C0, 0xD4D4D4, 0x808080, 0x000000, 0x303030, 0x000080,
                0x800080,
            ),
            Look::Retro98,
            0x006060,
            0x000080,
            0x1084D0,
            0xFFFFFF,
        ),
    },
    Theme {
        id: "retroXP",
        name: mark("Retro XP"),
        pal: Pal::styled(
            Pal::tinted(
                false, 0xFFFFFF, 0xD6DFF7, 0xC1D2EE, 0x7F9DB9, 0x000000, 0x3D4F6E, 0x1C4FC4,
                0x6D4AE8,
            ),
            Look::Xp,
            0x2E7D32,
            0x2C7BF5,
            0x0048CC,
            0xFFFFFF,
        ),
    },
    Theme {
        id: "classic2012",
        name: mark("Classic 2012"),
        pal: Pal::styled(
            Pal::tinted(
                false, 0xE9EBEE, 0xDFE3EE, 0xD3DAE8, 0xBDC7D8, 0x1D2129, 0x4B4F56, 0x3B5998,
                0x6D4AE8,
            ),
            Look::Classic2012,
            0x2E7D32,
            0x5470AD,
            0x3B5998,
            0xFFFFFF,
        ),
    },
    Theme {
        id: "ponyhoof",
        name: mark("Ponyhoof"),
        pal: Pal::styled(
            Pal::tinted(
                false, 0xFFF6FB, 0xFDE6F3, 0xF9D3EA, 0xF0BCDD, 0x3A1F33, 0x74496A, 0xB0368A,
                0x6D4AE8,
            ),
            Look::Pony,
            0x2468D8,
            0xC2549F,
            0xE07FC0,
            0xFFFFFF,
        ),
    },
];

/// The palette for a settings value. `system` follows the desktop.
pub fn palette(id: &str, system_dark: bool) -> Pal {
    palette_with(id, system_dark, "light", "dark")
}

/// Like [`palette`], with `system` switching between the light and dark
/// themes the person picked last.
pub fn palette_with(id: &str, system_dark: bool, light: &str, dark: &str) -> Pal {
    let find = |id: &str| THEMES.iter().find(|t| t.id == id).map(|t| t.pal);
    match id {
        "system" => {
            if system_dark {
                find(dark).filter(|p| p.dark).unwrap_or(Pal::dark())
            } else {
                find(light).filter(|p| !p.dark).unwrap_or(Pal::light())
            }
        }
        other => find(other).unwrap_or(Pal::light()),
    }
}

/// Whether a theme id is a dark theme.
pub fn is_dark(id: &str) -> bool {
    THEMES.iter().any(|t| t.id == id && t.pal.dark)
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
    install_fonts_with(ctx, &[]);
}

/// Font files that cover a script, from the computer's own fonts: Dolisty
/// bundles Latin, Cyrillic and Greek only. Each is a path and the face
/// index inside a font collection.
fn system_fonts(script: Script) -> &'static [(&'static str, u32)] {
    match script {
        Script::Bundled => &[],
        Script::Japanese => &[
            ("C:\\Windows\\Fonts\\YuGothM.ttc", 0),
            ("C:\\Windows\\Fonts\\meiryo.ttc", 0),
            ("C:\\Windows\\Fonts\\msgothic.ttc", 0),
            ("/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc", 0),
            ("/System/Library/Fonts/Hiragino Sans GB.ttc", 0),
            ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0),
            ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 0),
            (
                "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
                0,
            ),
            ("/usr/share/fonts/truetype/fonts-japanese-gothic.ttf", 0),
        ],
        Script::Korean => &[
            ("C:\\Windows\\Fonts\\malgun.ttf", 0),
            ("/System/Library/Fonts/AppleSDGothicNeo.ttc", 0),
            ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 1),
            ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 1),
            (
                "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
                1,
            ),
            ("/usr/share/fonts/truetype/nanum/NanumGothic.ttf", 0),
        ],
        Script::ChineseSimplified => &[
            ("C:\\Windows\\Fonts\\msyh.ttc", 0),
            ("C:\\Windows\\Fonts\\simsun.ttc", 0),
            ("/System/Library/Fonts/PingFang.ttc", 0),
            ("/System/Library/Fonts/Hiragino Sans GB.ttc", 0),
            ("/System/Library/Fonts/STHeiti Light.ttc", 0),
            ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
            ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 2),
            (
                "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
                2,
            ),
            ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
            (
                "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
                0,
            ),
        ],
        Script::ChineseTraditional => &[
            ("C:\\Windows\\Fonts\\msjh.ttc", 0),
            ("C:\\Windows\\Fonts\\mingliu.ttc", 0),
            ("/System/Library/Fonts/PingFang.ttc", 2),
            ("/System/Library/Fonts/STHeiti Light.ttc", 0),
            ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 3),
            ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 3),
            (
                "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
                3,
            ),
            ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
            (
                "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
                0,
            ),
        ],
        Script::Devanagari => &[
            ("C:\\Windows\\Fonts\\Nirmala.ttc", 0),
            ("C:\\Windows\\Fonts\\Nirmala.ttf", 0),
            ("C:\\Windows\\Fonts\\mangal.ttf", 0),
            ("/System/Library/Fonts/Kohinoor.ttc", 0),
            ("/System/Library/Fonts/Supplemental/ITFDevanagari.ttc", 0),
            ("/System/Library/Fonts/Supplemental/DevanagariMT.ttc", 0),
            (
                "/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf",
                0,
            ),
            ("/usr/share/fonts/noto/NotoSansDevanagari-Regular.ttf", 0),
            (
                "/usr/share/fonts/google-noto/NotoSansDevanagari-Regular.ttf",
                0,
            ),
            (
                "/usr/share/fonts/truetype/lohit-devanagari/Lohit-Devanagari.ttf",
                0,
            ),
        ],
    }
}

/// The first font for `script` found on this computer, read once.
fn system_font(script: Script) -> Option<FontData> {
    use std::sync::{Mutex, OnceLock};
    type Cache = Mutex<Vec<(Script, Option<(egui::epaint::text::Blob, u32)>)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let mut cache = cache.lock().ok()?;
    if let Some((_, found)) = cache.iter().find(|(s, _)| *s == script) {
        return found
            .clone()
            .map(|(blob, index)| FontData::from_blob(blob, index));
    }
    let found = system_fonts(script).iter().find_map(|(path, index)| {
        let bytes = std::fs::read(path).ok()?;
        let blob: egui::epaint::text::Blob = Arc::new(bytes);
        Some((blob, *index))
    });
    cache.push((script, found.clone()));
    found.map(|(blob, index)| FontData::from_blob(blob, index))
}

/// The scripts beyond the bundled fonts, `first` ahead of the others:
/// Chinese, Japanese and Korean share characters drawn differently.
pub fn scripts_for(first: Script, all: bool) -> Vec<Script> {
    let mut out = vec![first];
    if all {
        out.extend([
            Script::Japanese,
            Script::Korean,
            Script::ChineseSimplified,
            Script::ChineseTraditional,
            Script::Devanagari,
        ]);
    }
    out.retain(|s| *s != Script::Bundled);
    let mut seen = Vec::new();
    out.retain(|s| {
        let new = !seen.contains(s);
        seen.push(*s);
        new
    });
    out
}

/// The bundled fonts, followed by the computer's fonts for `scripts`.
pub fn install_fonts_with(ctx: &egui::Context, scripts: &[Script]) {
    let mut fonts = FontDefinitions::default();
    let mut extra: Vec<String> = Vec::new();
    for script in scripts {
        if let Some(data) = system_font(*script) {
            let name = format!("system-{script:?}");
            fonts.font_data.insert(name.clone(), Arc::new(data));
            extra.push(name);
        }
    }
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
    let mut fallback_prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fallback_prop.extend(extra);
    // The Mac's key symbols (⌘ ⇧ ⌥ ⌃) in hints and messages: the bundled
    // monospace font has them, the text fonts do not.
    fallback_prop.push("mono".into());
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
    visuals.window_corner_radius = CornerRadius::same(p.look.window_radius());
    visuals.menu_corner_radius = CornerRadius::same(p.look.radius().min(8));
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
        state.corner_radius = CornerRadius::same(p.look.radius());
        state.expansion = 0.0;
    }
    match p.look {
        Look::Retro98 => {
            // Sunken white fields, black outlines, no soft shadows.
            visuals.extreme_bg_color = Color32::WHITE;
            visuals.window_stroke = Stroke::new(1.0, Color32::BLACK);
            visuals.popup_shadow = egui::Shadow {
                offset: [2, 2],
                blur: 0,
                spread: 0,
                color: Color32::from_black_alpha(160),
            };
            visuals.window_shadow = visuals.popup_shadow;
            visuals.widgets.inactive.bg_fill = hex(0xC0C0C0);
            visuals.widgets.inactive.weak_bg_fill = hex(0xC0C0C0);
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, hex(0x404040));
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::BLACK);
            visuals.selection.bg_fill = hex(0x000080);
            visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        }
        Look::Xp => {
            visuals.extreme_bg_color = Color32::WHITE;
            visuals.widgets.inactive.bg_fill = hex(0xF4F3EE);
            visuals.widgets.inactive.weak_bg_fill = hex(0xF4F3EE);
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, hex(0x003C74));
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.5, hex(0xF8B636));
            visuals.window_stroke = Stroke::new(1.0, hex(0x0048CC));
        }
        Look::Classic2012 => {
            visuals.extreme_bg_color = Color32::WHITE;
            visuals.window_fill = Color32::WHITE;
            visuals.widgets.inactive.bg_fill = hex(0xF6F7F9);
            visuals.widgets.inactive.weak_bg_fill = hex(0xF6F7F9);
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, hex(0xCED0D4));
        }
        Look::Pony => {
            visuals.extreme_bg_color = Color32::WHITE;
        }
        Look::Modern => {}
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

/// Fill `rect` with a two-colour gradient, left to right or top to bottom.
pub fn paint_gradient(
    painter: &egui::Painter,
    rect: egui::Rect,
    from: Color32,
    to: Color32,
    horizontal: bool,
) {
    let (tl, tr, bl, br) = if horizontal {
        (from, to, from, to)
    } else {
        (from, from, to, to)
    };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), tl);
    mesh.colored_vertex(rect.right_top(), tr);
    mesh.colored_vertex(rect.left_bottom(), bl);
    mesh.colored_vertex(rect.right_bottom(), br);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(mesh);
}

/// A Windows 98 edge: light on the top left and dark on the bottom right
/// when raised, the other way round when pressed or sunken.
pub fn paint_bevel(painter: &egui::Painter, rect: egui::Rect, raised: bool) {
    let r = rect.shrink(0.5);
    let (light, dark, shade) = (Color32::WHITE, hex(0x0A0A0A), hex(0x808080));
    let (tl_outer, br_outer, br_inner) = if raised {
        (light, dark, shade)
    } else {
        (shade, light, hex(0xDFDFDF))
    };
    let line = |a: egui::Pos2, b: egui::Pos2, c: Color32| {
        painter.line_segment([a, b], Stroke::new(1.0, c));
    };
    line(r.left_bottom(), r.left_top(), tl_outer);
    line(r.left_top(), r.right_top(), tl_outer);
    line(r.right_top(), r.right_bottom(), br_outer);
    line(
        r.left_bottom(),
        r.right_bottom() + egui::vec2(0.5, 0.0),
        br_outer,
    );
    let i = r.shrink(1.0);
    line(i.right_top(), i.right_bottom(), br_inner);
    line(i.left_bottom(), i.right_bottom(), br_inner);
    if !raised {
        line(i.left_bottom(), i.left_top(), dark);
        line(i.left_top(), i.right_top(), dark);
    }
}

/// Faint paper grain over `rect`, for the Classic 2012 theme.
pub fn paint_noise(painter: &egui::Painter, rect: egui::Rect) {
    const SIZE: usize = 96;
    let ctx = painter.ctx();
    let id = egui::Id::unique("paper-noise");
    let texture = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id));
    let texture = texture.unwrap_or_else(|| {
        let mut seed: u32 = 0x2012_0B0E;
        let pixels = (0..SIZE * SIZE)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let v = (seed >> 24) as u8;
                if v & 1 == 0 {
                    Color32::from_black_alpha(v / 22)
                } else {
                    Color32::from_white_alpha(v / 14)
                }
            })
            .collect();
        let image = egui::ColorImage::new([SIZE, SIZE], pixels);
        let handle = ctx.load_texture("paper-noise", image, egui::TextureOptions::NEAREST_REPEAT);
        ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
        handle
    });
    let uv = egui::Rect::from_min_max(
        egui::pos2(rect.left() / SIZE as f32, rect.top() / SIZE as f32),
        egui::pos2(rect.right() / SIZE as f32, rect.bottom() / SIZE as f32),
    );
    painter.image(texture.id(), rect, uv, Color32::WHITE);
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
        for t in THEMES {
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
