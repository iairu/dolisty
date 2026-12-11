//! The colour themes, from the desktop app's own table
//! (`Native/src/core/theme.rs`), so every Dolisty has the same 20 themes
//! with the same colours.

use dolisty::core::theme::{self, Colours};

/// A theme's colours, each `0xRRGGBB`.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ThemeColours {
    pub id: String,
    /// The English name; translate it with `translate`.
    pub name: String,
    pub dark: bool,
    pub bg: u32,
    /// Cards, the drawer and grouped rows.
    pub sidebar: u32,
    pub hover: u32,
    pub line: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    /// The accent at text sizes.
    pub accent_text: u32,
    /// Text on the accent.
    pub on_accent: u32,
    pub karma: u32,
    pub p2: u32,
    pub p3: u32,
    /// `modern`, `retro98`, `xp`, `classic2012` or `pony`.
    pub look: String,
}

fn record(id: &str, name: &str, c: Colours) -> ThemeColours {
    ThemeColours {
        id: id.into(),
        name: name.into(),
        dark: c.dark,
        bg: c.bg,
        sidebar: c.sidebar,
        hover: c.hover,
        line: c.line,
        text: c.text,
        muted: c.muted,
        accent: c.accent,
        accent_text: c.accent_text,
        on_accent: c.on_accent,
        karma: c.karma,
        p2: c.p2,
        p3: c.p3,
        look: c.look.id().into(),
    }
}

/// Every theme, in the order of the settings.
#[uniffi::export]
pub fn theme_list() -> Vec<ThemeColours> {
    theme::THEMES
        .iter()
        .map(|t| record(t.id, t.name, t.colours))
        .collect()
}

/// The theme on screen for the settings: `id` is the theme setting
/// (`system` follows the device between the `light` and `dark` themes
/// picked last).
#[uniffi::export]
pub fn theme_for(id: String, system_dark: bool, light: String, dark: String) -> ThemeColours {
    let c = theme::colours_for(&id, system_dark, &light, &dark);
    let shown = if id == "system" {
        if system_dark {
            dark
        } else {
            light
        }
    } else {
        id
    };
    match theme::find(&shown).filter(|t| t.colours == c) {
        Some(t) => record(t.id, t.name, c),
        None if c.dark => record("dark", "Dolisty Dark", c),
        None => record("light", "Dolisty Light", c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phones_get_the_desktop_themes() {
        let all = theme_list();
        assert_eq!(all.len(), theme::THEMES.len());
        let nord = all.iter().find(|t| t.id == "nord").unwrap();
        assert!(nord.dark);
        assert_eq!(nord.text, 0xECEFF4);
        assert_eq!(
            all.iter().find(|t| t.id == "retro98").unwrap().look,
            "retro98"
        );
    }

    #[test]
    fn system_picks_the_light_or_dark_favourite() {
        let t = theme_for("system".into(), true, "sakura".into(), "nord".into());
        assert_eq!(t.id, "nord");
        let t = theme_for("system".into(), false, "sakura".into(), "nord".into());
        assert_eq!(t.id, "sakura");
        // A light theme set as the dark favourite: Dolisty Dark instead.
        let t = theme_for("system".into(), true, "light".into(), "sepia".into());
        assert_eq!(t.id, "dark");
        assert_eq!(
            theme_for("gone".into(), false, "light".into(), "dark".into()).id,
            "light"
        );
    }
}
