//! Right-to-left text (a Dolisty patch to epaint, see `DOLISTY.md`).
//!
//! epaint shapes text in runs of one font face and places the runs left to
//! right. Arabic and Hebrew need the Unicode Bidirectional Algorithm on top:
//!
//! 1. Shaping (`text_layout::layout_shaped_run`) keeps the glyphs of a
//!    right-to-left run in logical order, one per `char`, like every other
//!    run, so wrapping, cursors and selection keep working on logical text.
//! 2. Brackets inside right-to-left text are mirrored before shaping
//!    ([`mirror_for_shaping`]).
//! 3. Once the rows are wrapped and aligned, [`reorder_rows`] moves the
//!    glyphs of each row to their visual places.
//!
//! Text without right-to-left letters is never touched.

use core::cell::Cell;

use unicode_bidi::{BidiInfo, Level};

use super::{Glyph, PlacedRow};

std::thread_local! {
    static RTL_INTERFACE: Cell<bool> = const { Cell::new(false) };
}

/// Lay out text that holds right-to-left letters as right-to-left
/// paragraphs, even when it starts with a left-to-right word (as in
/// "Dolisty שומר את המשימות"). Set it when the interface itself is in a
/// right-to-left language. Otherwise each paragraph takes the direction of
/// its first strong letter, as the Unicode algorithm says.
///
/// The setting is per thread (text is laid out on the thread that runs the
/// interface). Laid-out text is cached: set this before laying out, or clear
/// the cache (for example by setting the fonts again).
pub fn set_rtl_interface(rtl: bool) {
    RTL_INTERFACE.with(|c| c.set(rtl));
}

/// See [`set_rtl_interface`].
pub fn rtl_interface() -> bool {
    RTL_INTERFACE.with(Cell::get)
}

/// A letter of a right-to-left script: Hebrew, Arabic, Syriac, Thaana, NKo,
/// Samaritan, Mandaic, their presentation forms, and the historic scripts in
/// the supplementary planes.
#[inline]
pub fn is_rtl_char(c: char) -> bool {
    matches!(
        c as u32,
        0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x1_0800..=0x1_0FFF | 0x1_E800..=0x1_EFFF
    )
}

/// Whether `text` needs the bidirectional algorithm at all.
#[inline]
pub fn has_rtl(text: &str) -> bool {
    // Every right-to-left letter is at least two bytes long.
    !text.is_ascii() && text.chars().any(is_rtl_char)
}

fn base_level() -> Option<Level> {
    rtl_interface().then(Level::rtl)
}

/// The mirror image of a bracket or quote, which a right-to-left line shows
/// in place of it. Each pair is the same length in UTF-8, so byte offsets
/// keep matching the original text.
fn mirrored(c: char) -> Option<char> {
    Some(match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        '‹' => '›',
        '›' => '‹',
        '⟨' => '⟩',
        '⟩' => '⟨',
        '≤' => '≥',
        '≥' => '≤',
        _ => return None,
    })
}

/// The bidi levels of a paragraph of text (one line, without `\n`), per byte,
/// or `None` when it has no right-to-left letters.
pub(crate) fn levels(paragraph: &str) -> Option<Vec<Level>> {
    if !has_rtl(paragraph) {
        return None;
    }
    Some(BidiInfo::new(paragraph, base_level()).levels)
}

/// `run` (bytes `start..` of a paragraph whose `levels` are given) with the
/// brackets that sit in right-to-left text mirrored, or `None` if there are
/// none. A run of right-to-left letters is left alone: the shaper mirrors
/// inside it itself.
pub(crate) fn mirror_for_shaping(run: &str, start: usize, levels: &[Level]) -> Option<String> {
    if has_rtl(run) {
        return None;
    }
    let needs = run.char_indices().any(|(i, c)| {
        mirrored(c).is_some() && levels.get(start + i).is_some_and(|l| l.is_rtl())
    });
    if !needs {
        return None;
    }
    Some(
        run.char_indices()
            .map(|(i, c)| {
                if levels.get(start + i).is_some_and(|l| l.is_rtl()) {
                    mirrored(c).unwrap_or(c)
                } else {
                    c
                }
            })
            .collect(),
    )
}

/// Move the glyphs of each row that holds right-to-left letters to their
/// visual places, keeping the row where it was. The glyphs stay in logical
/// order in [`super::Row::glyphs`]; only their x positions change.
pub(crate) fn reorder_rows(rows: &mut [PlacedRow], round_to_pixel: impl Fn(f32) -> f32) {
    // Rows of one paragraph are consecutive; the last one ends with a newline
    // (or is the last row).
    let mut start = 0;
    while start < rows.len() {
        let mut end = start;
        while end + 1 < rows.len() && !rows[end].ends_with_newline {
            end += 1;
        }
        reorder_paragraph(&mut rows[start..=end], &round_to_pixel);
        start = end + 1;
    }
}

fn reorder_paragraph(rows: &mut [PlacedRow], round_to_pixel: &impl Fn(f32) -> f32) {
    if !rows
        .iter()
        .any(|r| r.row.glyphs.iter().any(|g| is_rtl_char(g.chr)))
    {
        return;
    }
    // The paragraph's text, from its glyphs (one per char).
    let mut text = String::new();
    let mut row_ranges = Vec::with_capacity(rows.len());
    for placed in rows.iter() {
        let from = text.len();
        text.extend(placed.row.glyphs.iter().map(|g| g.chr));
        row_ranges.push(from..text.len());
    }
    let bidi = BidiInfo::new(&text, base_level());
    for (placed, range) in rows.iter_mut().zip(row_ranges) {
        if range.is_empty() {
            continue;
        }
        let Some(para) = bidi
            .paragraphs
            .iter()
            .find(|p| p.range.start <= range.start && range.start < p.range.end.max(range.start + 1))
        else {
            continue;
        };
        let line = range.start..range.end.min(para.range.end);
        // The levels of the whole paragraph, with this line's resolved for
        // display; keep this line's.
        let skip = text[para.range.start..line.start].chars().count();
        let levels: Vec<Level> = bidi
            .reordered_levels_per_char(para, line.clone())
            .into_iter()
            .skip(skip)
            .take(text[line].chars().count())
            .collect();
        if levels.len() != placed.row.glyphs.len() || levels.iter().all(|l| l.is_ltr()) {
            continue;
        }
        let visual = BidiInfo::reorder_visual(&levels);
        let row = std::sync::Arc::make_mut(&mut placed.row);
        place_visually(&mut row.glyphs, &visual, round_to_pixel);
    }
}

/// Lay `glyphs` out left to right in the order `visual` (visual index ->
/// logical index), over the same span as before. A glyph without width (a
/// combining mark, or the rest of a ligature) moves with the glyph before
/// it. Spaces at the start and end of the row stay outside the span, where
/// alignment put them.
fn place_visually(glyphs: &mut [Glyph], visual: &[usize], round_to_pixel: &impl Fn(f32) -> f32) {
    let n = glyphs.len();
    let lead = glyphs.iter().take_while(|g| g.chr.is_whitespace()).count();
    if lead == n {
        return;
    }
    let trail = glyphs.iter().rev().take_while(|g| g.chr.is_whitespace()).count();
    let content = lead..n - trail;
    // The group (a glyph with width, and the widthless ones after it) of each glyph.
    let mut group_of = vec![0usize; n];
    let mut group = 0;
    for i in 0..n {
        if i > 0 && glyphs[i].advance_width > 0.0 {
            group += 1;
        }
        group_of[i] = group;
    }
    let mut group_start = vec![usize::MAX; group + 1];
    for i in (0..n).rev() {
        group_start[group_of[i]] = i;
    }
    let old_x: Vec<f32> = glyphs.iter().map(|g| g.pos.x).collect();
    let mut x = old_x[lead];
    let mut placed = vec![false; group + 1];
    let place = |glyphs: &mut [Glyph], g: usize, x: &mut f32| {
        let first = group_start[g];
        let mut i = first;
        while i < n && group_of[i] == g {
            glyphs[i].pos.x = round_to_pixel(*x + (old_x[i] - old_x[first]));
            *x += glyphs[i].advance_width;
            i += 1;
        }
    };
    for &logical in visual {
        let g = group_of[logical];
        if !content.contains(&group_start[g]) || placed[g] {
            continue;
        }
        placed[g] = true;
        place(glyphs, g, &mut x);
    }
    // The spaces at the end of the row after the text, those at the start before it.
    for i in content.end..n {
        if !placed[group_of[i]] {
            placed[group_of[i]] = true;
            place(glyphs, group_of[i], &mut x);
        }
    }
    let mut x = old_x[lead] - glyphs[..lead].iter().map(|g| g.advance_width).sum::<f32>();
    for i in 0..lead {
        if !placed[group_of[i]] {
            placed[group_of[i]] = true;
            place(glyphs, group_of[i], &mut x);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_rtl() {
        assert!(has_rtl("שלום"));
        assert!(has_rtl("Dolisty مرحبا"));
        assert!(!has_rtl("Dolisty"));
        assert!(!has_rtl("Příliš žluťoučký"));
    }

    #[test]
    fn mirrors_brackets_in_rtl_text() {
        let text = "משימה (חדשה)";
        let lv = levels(text).unwrap();
        // The run of the brackets alone, as the shaper would see it.
        let open = text.find('(').unwrap();
        assert_eq!(
            mirror_for_shaping("(", open, &lv).as_deref(),
            Some(")")
        );
        assert_eq!(mirror_for_shaping("(x)", 0, &levels("x (y)").unwrap_or_default()), None);
    }
}

#[cfg(test)]
mod layout_tests {
    use crate::text::{FontData, FontDefinitions, FontFamily, FontId, Fonts, TextOptions};
    use crate::Color32;
    use std::sync::Arc;

    pub(crate) fn fonts() -> Option<Fonts> {
        let mut defs = FontDefinitions::default();
        for (name, path) in [
            ("he", "/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf"),
            ("ar", "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf"),
        ] {
            let bytes = std::fs::read(path).ok()?;
            defs.font_data.insert(name.into(), Arc::new(FontData::from_owned(bytes)));
            defs.families.get_mut(&FontFamily::Proportional).unwrap().push(name.into());
        }
        Some(Fonts::new(TextOptions::default(), defs))
    }

    pub(crate) fn visual(fonts: &mut Fonts, text: &str) -> String {
        let galley = fonts.with_pixels_per_point(1.0).layout_no_wrap(
            text.to_owned(),
            FontId::proportional(14.0),
            Color32::WHITE,
        );
        let mut out = String::new();
        for row in &galley.rows {
            let mut g: Vec<_> = row.glyphs.iter().map(|g| (g.pos.x, g.chr)).collect();
            g.sort_by(|a, b| a.0.total_cmp(&b.0));
            out.extend(g.iter().map(|(_, c)| *c));
        }
        out
    }

    #[test]
    fn hebrew_reads_right_to_left() {
        let Some(mut fonts) = fonts() else { return };
        assert_eq!(visual(&mut fonts, "שלום עולם"), "םלוע םולש");
        // The chars in visual order; the brackets are drawn mirrored.
        assert_eq!(visual(&mut fonts, "משימה (חדשה)"), ")השדח( המישמ");
        assert_eq!(visual(&mut fonts, "עוד 12 משימות"), "תומישמ 12 דוע");
        assert_eq!(visual(&mut fonts, "Hello"), "Hello");
        assert_eq!(visual(&mut fonts, "مرحبا بالعالم"), "ملاعلاب ابحرم");
    }

    #[test]
    fn wrapped_rows_read_right_to_left() {
        let Some(mut fonts) = fonts() else { return };
        let job = crate::text::LayoutJob::simple(
            "אחת שתיים שלוש ארבע חמש שש שבע".to_owned(),
            FontId::proportional(14.0),
            Color32::WHITE,
            60.0,
        );
        let galley = fonts.with_pixels_per_point(1.0).layout_job(job);
        let rows: Vec<String> = galley
            .rows
            .iter()
            .map(|row| {
                let mut g: Vec<_> = row.glyphs.iter().map(|g| (g.pos.x, g.chr)).collect();
                g.sort_by(|a, b| a.0.total_cmp(&b.0));
                g.iter().map(|(_, c)| *c).collect::<String>().trim().to_owned()
            })
            .collect();
        assert!(rows.len() > 1, "{rows:?}");
        assert_eq!(rows[0], "תחא", "{rows:?}");
        assert_eq!(rows[4], "שש שמח", "{rows:?}");
    }
}
