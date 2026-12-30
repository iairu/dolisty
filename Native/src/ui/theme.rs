//! Colours, fonts and the stock-widget styling. The default light and dark
//! palettes are the ones in the Dolisty brand book.

use crate::i18n::Script;
use eframe::egui::epaint::text::{
    FallbackRequest, FontInsert, FontPriority, FontProvider, HintingTarget, InsertFontFamily,
    SmoothHinting,
};
use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke,
};
use std::sync::Arc;

/// The theme table itself (ids, names and colours) is in `core/theme.rs`,
/// shared with the phone and Apple apps; this is its egui form.
pub use crate::core::theme::Look;
use crate::core::theme::{self as table, Colours};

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
    /// The egui colours of a theme from the shared table.
    pub const fn from_colours(c: Colours) -> Pal {
        Pal {
            dark: c.dark,
            bg: hex(c.bg),
            sidebar: hex(c.sidebar),
            hover: hex(c.hover),
            line: hex(c.line),
            text: hex(c.text),
            muted: hex(c.muted),
            accent: hex(c.accent),
            accent_text: hex(c.accent_text),
            on_accent: hex(c.on_accent),
            karma: hex(c.karma),
            p2: hex(c.p2),
            p3: hex(c.p3),
            look: c.look,
            bar: match c.bar {
                Some([a, b]) => Some([hex(a), hex(b)]),
                None => None,
            },
            bar_text: hex(c.bar_text),
        }
    }
    pub const fn light() -> Pal {
        Pal::from_colours(Colours::light())
    }
    pub const fn dark() -> Pal {
        Pal::from_colours(Colours::dark())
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

const THEME_COUNT: usize = table::THEMES.len();

const THEME_ARRAY: [Theme; THEME_COUNT] = {
    let mut out = [const {
        Theme {
            id: "",
            name: "",
            pal: Pal::light(),
        }
    }; THEME_COUNT];
    let mut i = 0;
    while i < THEME_COUNT {
        let t = &table::THEMES[i];
        out[i] = Theme {
            id: t.id,
            name: t.name,
            pal: Pal::from_colours(t.colours),
        };
        i += 1;
    }
    out
};

/// Every theme, in the order of the settings.
pub const THEMES: &[Theme] = &THEME_ARRAY;

/// The palette for a settings value. `system` follows the desktop.
pub fn palette(id: &str, system_dark: bool) -> Pal {
    palette_with(id, system_dark, "light", "dark")
}

/// Like [`palette`], with `system` switching between the light and dark
/// themes the person picked last.
pub fn palette_with(id: &str, system_dark: bool, light: &str, dark: &str) -> Pal {
    Pal::from_colours(table::colours_for(id, system_dark, light, dark))
}

/// Whether a theme id is a dark theme.
pub fn is_dark(id: &str) -> bool {
    table::is_dark(id)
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
    install_fonts_with(ctx, &[], &Letters::default());
}

/// How the edges of letters are drawn (Settings > Appearance > Smooth font).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Smooth {
    /// The letters' own shapes, in between pixels if need be, as macOS
    /// draws them.
    #[default]
    Soft,
    /// Smooth, with stems and letters on whole pixels: sharp at 100%.
    Crisp,
    /// No grey edges at all.
    Off,
}

impl Smooth {
    /// The settings value `system`, `on` or `off`.
    pub fn from_setting(value: &str) -> Smooth {
        match value {
            "off" => Smooth::Off,
            "on" => Smooth::Crisp,
            _ => Smooth::system(),
        }
    }

    /// As the system draws its own text.
    fn system() -> Smooth {
        #[cfg(windows)]
        if !crate::win::smooths_fonts() {
            return Smooth::Off;
        }
        if cfg!(target_os = "macos") {
            Smooth::Soft
        } else {
            Smooth::Crisp
        }
    }

    fn hinting(self) -> HintingTarget {
        match self {
            Smooth::Soft => HintingTarget::default(),
            Smooth::Crisp => HintingTarget::Smooth(SmoothHinting {
                preserve_linear_metrics: false,
                ..Default::default()
            }),
            Smooth::Off => HintingTarget::Mono,
        }
    }
}

/// What the letters of the interface look like: its font, and their edges.
#[derive(Clone, Default, PartialEq)]
pub struct Letters {
    pub smooth: Smooth,
    /// A font of the computer in place of Dolisty's own.
    #[cfg(not(target_arch = "wasm32"))]
    pub faces: Option<Arc<crate::fonts::Faces>>,
}

/// Arabic and Hebrew in text of any other language, from the bundled fonts:
/// egui asks for them at the first such letter.
pub struct BundledScripts;

impl FontProvider for BundledScripts {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let script = match request.cluster.chars().next()? as u32 {
            0x0590..=0x05FF | 0xFB1D..=0xFB4F => Script::Hebrew,
            0x0600..=0x06FF
            | 0x0750..=0x077F
            | 0x08A0..=0x08FF
            | 0xFB50..=0xFDFF
            | 0xFE70..=0xFEFE => Script::Arabic,
            _ => return None,
        };
        Some(FontInsert::new(
            &format!("system-{script:?}"),
            bundled_font(script)?,
            vec![InsertFontFamily {
                family: request.family.clone(),
                priority: FontPriority::Lowest,
            }],
        ))
    }
}

/// Font files that cover a script, from the computer's own fonts: Dolisty
/// bundles Latin, Cyrillic and Greek only. Each is a path and the face
/// index inside a font collection.
fn system_fonts(script: Script) -> &'static [(&'static str, u32)] {
    match script {
        // Bundled, see `bundled_font`.
        Script::Bundled | Script::Arabic | Script::Hebrew => &[],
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

/// Arabic and Hebrew fonts ship with Dolisty, so that they look the same on
/// every computer and in the web app, and their letters are complete.
fn bundled_font(script: Script) -> Option<FontData> {
    let bytes: &'static [u8] = match script {
        Script::Arabic => include_bytes!("../../assets/fonts/NotoSansArabic-Regular.ttf"),
        Script::Hebrew => include_bytes!("../../assets/fonts/NotoSansHebrew-Regular.ttf"),
        _ => return None,
    };
    Some(FontData::from_static(bytes))
}

/// The bundled fonts, followed by the computer's fonts for `scripts`, drawn
/// as `letters` says. Any other script is found when its first letter shows
/// up (`crate::fonts` on the desktop, `crate::web::fonts` in the browser).
pub fn install_fonts_with(ctx: &egui::Context, scripts: &[Script], letters: &Letters) {
    let hinting = letters.smooth.hinting();
    let mut fonts = FontDefinitions::default();
    let mut extra: Vec<String> = Vec::new();
    for script in scripts {
        if let Some(mut data) = system_font(*script).or_else(|| bundled_font(*script)) {
            data.tweak.hinting_target = hinting;
            let name = format!("system-{script:?}");
            fonts.font_data.insert(name.clone(), Arc::new(data));
            extra.push(name);
        }
    }
    let mut add = |name: &str, bytes: &'static [u8]| {
        let mut data = FontData::from_static(bytes);
        data.tweak.hinting_target = hinting;
        fonts.font_data.insert(name.to_string(), Arc::new(data));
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
    // The font picked in Settings goes first; Dolisty's own fonts after it
    // have the letters it lacks.
    #[cfg(not(target_arch = "wasm32"))]
    let own = letters.faces.is_some();
    #[cfg(target_arch = "wasm32")]
    let own = false;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(faces) = &letters.faces {
        for (name, face) in [
            ("own-body", &faces.regular),
            ("own-semi", &faces.semibold),
            ("own-display", &faces.bold),
        ] {
            fonts
                .font_data
                .insert(name.to_string(), Arc::new(face.data(hinting)));
        }
    }
    let chain = |first: &[&str], rest: &[String]| -> Vec<String> {
        first
            .iter()
            .filter(|s| own || !s.starts_with("own-"))
            .map(|s| s.to_string())
            .chain(rest.iter().cloned())
            .collect()
    };
    fonts.families.insert(
        FontFamily::Proportional,
        chain(&["own-body", "body", "body-ext"], &fallback_prop),
    );
    fonts.families.insert(
        FontFamily::Name("semibold".into()),
        chain(&["own-semi", "semi", "semi-ext"], &fallback_prop),
    );
    fonts.families.insert(
        FontFamily::Name("display".into()),
        chain(&["own-display", "display", "display-ext"], &fallback_prop),
    );
    let mut mono_rest = fallback_mono;
    mono_rest.extend(fallback_prop.iter().cloned());
    fonts
        .families
        .insert(FontFamily::Monospace, chain(&["mono"], &mono_rest));
    ctx.set_fonts(fonts);
}

/// Apply the palette to the stock widgets (text fields, combo boxes, menus).
pub fn apply(ctx: &egui::Context, p: &Pal, smooth: Smooth) {
    let mut visuals = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    // Letters between pixels are blurry; these two keep them on the grid.
    visuals.text_options.subpixel_binning = smooth == Smooth::Soft;
    if smooth == Smooth::Off {
        visuals.text_options.color_transfer_function = egui::epaint::FontColorTransferFunction::Threshold;
    }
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
