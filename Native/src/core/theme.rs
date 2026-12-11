//! The colour themes, as plain `0xRRGGBB` numbers: one table for every
//! Dolisty. The desktop window turns them into egui colours
//! (`ui/theme.rs`); the phone and Apple apps read them through the phone
//! core (`Mobile/core`), so a theme added or changed here reaches them all.

use crate::i18n::mark;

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
    /// The style's name, for the phone apps.
    pub fn id(self) -> &'static str {
        match self {
            Look::Modern => "modern",
            Look::Retro98 => "retro98",
            Look::Xp => "xp",
            Look::Classic2012 => "classic2012",
            Look::Pony => "pony",
        }
    }
}

/// A theme's colours, each `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colours {
    pub dark: bool,
    pub bg: u32,
    pub sidebar: u32,
    pub hover: u32,
    pub line: u32,
    pub text: u32,
    pub muted: u32,
    /// Tick Red: the mark, primary buttons, the active view, priority 1.
    pub accent: u32,
    /// Red at text sizes.
    pub accent_text: u32,
    pub on_accent: u32,
    /// Karma Violet: game mode only.
    pub karma: u32,
    pub p2: u32,
    pub p3: u32,
    /// How widgets are drawn: rounded and flat, or in an older style.
    pub look: Look,
    /// The title bar's own colours (start, end of a gradient), if it has any.
    pub bar: Option<[u32; 2]>,
    /// Text and controls on a coloured title bar.
    pub bar_text: u32,
}

impl Colours {
    /// Dolisty Light, from the brand book.
    pub const fn light() -> Colours {
        Colours {
            dark: false,
            bg: 0xFFFFFF,
            sidebar: 0xF6F3F3,
            hover: 0xEDE8E8,
            line: 0xE6E0E0,
            text: 0x1C1718,
            muted: 0x6B6163,
            accent: 0xE8321F,
            accent_text: 0xB8230F,
            on_accent: 0xFFFFFF,
            karma: 0x6D4AE8,
            p2: 0xE07B00,
            p3: 0x2468D8,
            look: Look::Modern,
            bar: None,
            bar_text: 0x1C1718,
        }
    }
    /// Dolisty Dark, from the brand book.
    pub const fn dark() -> Colours {
        Colours {
            dark: true,
            bg: 0x171313,
            sidebar: 0x211C1C,
            hover: 0x2D2626,
            line: 0x352D2D,
            text: 0xF4EEEE,
            muted: 0xA99E9F,
            accent: 0xFF5B47,
            accent_text: 0xFF7A68,
            on_accent: 0x1C1718,
            karma: 0x9B86FF,
            p2: 0xF59A2E,
            p3: 0x6BA2F5,
            look: Look::Modern,
            bar: None,
            bar_text: 0xF4EEEE,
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
    ) -> Colours {
        let base = if dark {
            Colours::dark()
        } else {
            Colours::light()
        };
        Colours {
            dark,
            bg,
            sidebar,
            hover,
            line,
            text,
            muted,
            accent,
            accent_text: accent,
            on_accent: if dark { bg } else { 0xFFFFFF },
            karma,
            p2: base.p2,
            p3: base.p3,
            look: Look::Modern,
            bar: None,
            bar_text: text,
        }
    }
    /// A tinted palette with its own drawing style and title bar.
    const fn styled(
        base: Colours,
        look: Look,
        p3: u32,
        bar_from: u32,
        bar_to: u32,
        bar_text: u32,
    ) -> Colours {
        Colours {
            look,
            p3,
            bar: Some([bar_from, bar_to]),
            bar_text,
            ..base
        }
    }
    /// A priority's colour (4 and none: muted).
    pub fn priority(&self, p: u8) -> u32 {
        match p {
            1 => self.accent,
            2 => self.p2,
            3 => self.p3,
            _ => self.muted,
        }
    }
}

pub struct ThemeDef {
    pub id: &'static str,
    /// The English name; translate it for display.
    pub name: &'static str,
    pub colours: Colours,
}

pub const THEMES: &[ThemeDef] = &[
    ThemeDef {
        id: "light",
        name: mark("Dolisty Light"),
        colours: Colours::light(),
    },
    ThemeDef {
        id: "dark",
        name: mark("Dolisty Dark"),
        colours: Colours::dark(),
    },
    ThemeDef {
        id: "nord",
        name: mark("Nord"),
        colours: Colours::tinted(
            true, 0x2E3440, 0x3B4252, 0x434C5E, 0x4C566A, 0xECEFF4, 0xB5BECD, 0x88C0D0, 0xB48EAD,
        ),
    },
    ThemeDef {
        id: "dracula",
        name: mark("Dracula"),
        colours: Colours::tinted(
            true, 0x282A36, 0x21222C, 0x343746, 0x44475A, 0xF8F8F2, 0xA7ABC4, 0xFF79C6, 0xBD93F9,
        ),
    },
    ThemeDef {
        id: "solarized",
        name: mark("Solarized"),
        colours: Colours::tinted(
            false, 0xFDF6E3, 0xEEE8D5, 0xE4DDC8, 0xD9D2BD, 0x073642, 0x586E75, 0xB5490F, 0x5B60B8,
        ),
    },
    ThemeDef {
        id: "sepia",
        name: mark("Sepia"),
        colours: Colours::tinted(
            false, 0xF8F1E3, 0xEFE5D0, 0xE5D9C0, 0xD8CBB0, 0x3B2F25, 0x6F5F4F, 0x9A4A1F, 0x6D4AE8,
        ),
    },
    ThemeDef {
        id: "ocean",
        name: mark("Ocean"),
        colours: Colours::tinted(
            true, 0x0F1C2E, 0x14253B, 0x1C3350, 0x25405F, 0xE6F1FF, 0x9DB2CC, 0x4FC3F7, 0x9B86FF,
        ),
    },
    ThemeDef {
        id: "forest",
        name: mark("Forest"),
        colours: Colours::tinted(
            true, 0x141F17, 0x1A2A1F, 0x23382A, 0x2D4635, 0xE8F3EA, 0xA3B8A8, 0x7BD88F, 0xC5A3FF,
        ),
    },
    ThemeDef {
        id: "sakura",
        name: mark("Sakura"),
        colours: Colours::tinted(
            false, 0xFFF7FA, 0xFFE9F0, 0xFFDCE7, 0xF7CAD8, 0x3A2630, 0x7A5967, 0xC2376E, 0x7A4AE8,
        ),
    },
    ThemeDef {
        id: "midnight",
        name: mark("Midnight"),
        colours: Colours::tinted(
            true, 0x0B0B14, 0x12121F, 0x1B1B2E, 0x26263D, 0xEDEDF7, 0xA0A0BC, 0x8C7BFF, 0x4FD1C5,
        ),
    },
    ThemeDef {
        id: "matrix",
        name: mark("Matrix"),
        colours: Colours::tinted(
            true, 0x030A04, 0x061208, 0x0B1F0E, 0x123317, 0xC8FACC, 0x6FBF78, 0x00FF41, 0x00FF41,
        ),
    },
    ThemeDef {
        id: "arctic",
        name: mark("Arctic"),
        colours: Colours::tinted(
            false, 0xF7FAFC, 0xEAF1F6, 0xDDE8F0, 0xCFDCE7, 0x18242E, 0x54687A, 0x1767B0, 0x6D4AE8,
        ),
    },
    ThemeDef {
        id: "cyberpunk",
        name: mark("Cyberpunk"),
        colours: Colours::tinted(
            true, 0x0D0D12, 0x15151E, 0x1F1F2B, 0x2B2B3B, 0xF2F2F2, 0xA8A8B8, 0xFCEE0A, 0x00F0FF,
        ),
    },
    ThemeDef {
        id: "pastel",
        name: mark("Pastel"),
        colours: Colours::tinted(
            false, 0xFBF8FF, 0xF1EAFB, 0xE7DDF7, 0xDCCFF0, 0x2E2640, 0x62577A, 0x7E44CF, 0xC4458A,
        ),
    },
    ThemeDef {
        id: "sunset",
        name: mark("Sunset"),
        colours: Colours::tinted(
            true, 0x1E1214, 0x281719, 0x351E21, 0x44262A, 0xFBEDE6, 0xC2A39B, 0xFF8A4C, 0xFF5C8A,
        ),
    },
    ThemeDef {
        id: "space",
        name: mark("Deep Space"),
        colours: Colours::tinted(
            true, 0x0A0E1A, 0x10162A, 0x182036, 0x222C48, 0xE8ECFF, 0x9CA6C8, 0x7AA2FF, 0xC38BFF,
        ),
    },
    ThemeDef {
        id: "retro98",
        name: mark("Retro 98"),
        colours: Colours::styled(
            Colours::tinted(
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
    ThemeDef {
        id: "retroXP",
        name: mark("Retro XP"),
        colours: Colours::styled(
            Colours::tinted(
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
    ThemeDef {
        id: "classic2012",
        name: mark("Classic 2012"),
        colours: Colours::styled(
            Colours::tinted(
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
    ThemeDef {
        id: "ponyhoof",
        name: mark("Ponyhoof"),
        colours: Colours::styled(
            Colours::tinted(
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

/// A theme by its id.
pub fn find(id: &str) -> Option<&'static ThemeDef> {
    THEMES.iter().find(|t| t.id == id)
}

/// The colours for a settings value. `system` switches between the light
/// and dark themes the person picked last (`light`, `dark`); an unknown id
/// is Dolisty Light.
pub fn colours_for(id: &str, system_dark: bool, light: &str, dark: &str) -> Colours {
    let pick = |id: &str| find(id).map(|t| t.colours);
    match id {
        "system" => {
            if system_dark {
                pick(dark).filter(|c| c.dark).unwrap_or(Colours::dark())
            } else {
                pick(light).filter(|c| !c.dark).unwrap_or(Colours::light())
            }
        }
        other => pick(other).unwrap_or(Colours::light()),
    }
}

/// Whether a theme id is a dark theme.
pub fn is_dark(id: &str) -> bool {
    find(id).is_some_and(|t| t.colours.dark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique() {
        for (i, t) in THEMES.iter().enumerate() {
            assert!(
                THEMES[i + 1..].iter().all(|o| o.id != t.id),
                "{} twice",
                t.id
            );
        }
    }

    #[test]
    fn system_follows_the_picked_pair() {
        assert_eq!(colours_for("system", true, "light", "nord").bg, 0x2E3440);
        assert_eq!(colours_for("system", false, "sakura", "nord").bg, 0xFFF7FA);
        // A light theme picked as the dark one falls back to Dolisty Dark.
        assert_eq!(
            colours_for("system", true, "light", "sakura"),
            Colours::dark()
        );
        assert_eq!(colours_for("gone", true, "light", "dark"), Colours::light());
        assert!(is_dark("dracula") && !is_dark("sepia") && !is_dark("gone"));
    }
}
