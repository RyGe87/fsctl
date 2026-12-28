//! How wide a string draws.
//!
//! `term.rs` came from sshctl, where every string on screen was a host name:
//! ASCII, one cell per character. File names are not so polite. One emoji in a
//! folder name and every column to its right slides out of place, so we need to
//! know which characters take two cells.
//!
//! This is a compact table, not the full Unicode width database — the ranges
//! that actually turn up in file names, and nothing else. A character we guess
//! wrong costs one cell of alignment, never correctness.

/// Cells a single character occupies, ignoring what follows it.
///
/// A control character counts as one: `Frame::set` draws a picture in its place.
pub fn char_width(c: char) -> usize {
    let cp = c as u32;
    // Combining marks and zero-width joiners ride along with the character
    // before them.
    const ZERO: &[(u32, u32)] = &[
        (0x0300, 0x036F), // combining diacritics — "é" typed as e + accent
        (0x200B, 0x200F), // zero-width space through the direction marks
        (0xFE00, 0xFE0F), // variation selectors
        (0x1AB0, 0x1AFF),
        (0x20D0, 0x20FF),
    ];
    // Anything that a terminal draws across two cells.
    const WIDE: &[(u32, u32)] = &[
        (0x1100, 0x115F), // Hangul Jamo
        (0x2E80, 0x303E), // CJK radicals, Kangxi, punctuation
        (0x3041, 0x33FF), // kana through CJK compatibility
        (0x3400, 0x4DBF), // CJK extension A
        (0x4E00, 0x9FFF), // CJK unified
        (0xA000, 0xA4CF), // Yi
        (0xAC00, 0xD7A3), // Hangul syllables
        (0xF900, 0xFAFF), // CJK compatibility ideographs
        (0xFE30, 0xFE6F), // CJK compatibility forms
        (0xFF00, 0xFF60), // fullwidth forms
        (0xFFE0, 0xFFE6),
        (0x1F300, 0x1F5FF), // symbols and pictographs
        (0x1F600, 0x1F64F), // emoticons
        (0x1F680, 0x1F6FF), // transport
        (0x1F900, 0x1F9FF), // supplemental symbols
        (0x1FA70, 0x1FAFF), // extended-A
        (0x26A1, 0x26A1),   // ⚡
        (0x2705, 0x2705),   // ✅
        (0x274C, 0x274C),   // ❌
        (0x2B50, 0x2B50),   // ⭐
        (0x1F7E0, 0x1F7EB), // coloured circles and squares
        (0x20000, 0x2FFFD), // CJK extension B and beyond
    ];
    if ZERO.iter().any(|(lo, hi)| (*lo..=*hi).contains(&cp)) {
        return 0;
    }
    if WIDE.iter().any(|(lo, hi)| (*lo..=*hi).contains(&cp)) {
        2
    } else {
        1
    }
}

/// A string in the pieces a cut must leave whole: a character with the marks
/// that ride on it, and the cells they take together.
///
/// A variation selector after a symbol is what turns "✂" into an emoji, and
/// with it the terminal switches to two cells — so the selector is not merely
/// zero width, it widens what came before.
fn glyphs(s: &str) -> impl Iterator<Item = (&str, usize)> {
    let mut rest = s;
    std::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let after = &rest[first.len_utf8()..];
        let marks = after.find(|c| char_width(c) != 0).unwrap_or(after.len());
        let mut width = char_width(first);
        if width == 1 && after.starts_with('\u{FE0F}') {
            width = 2;
        }
        let (glyph, next) = rest.split_at(first.len_utf8() + marks);
        rest = next;
        Some((glyph, width))
    })
}

/// Cells a string occupies.
pub fn str_width(s: &str) -> usize {
    glyphs(s).map(|(_, w)| w).sum()
}

/// Cuts a string to at most `width` cells, marking the cut with an ellipsis.
pub fn truncate(s: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if str_width(s) <= width {
        return s.to_string();
    }
    if width == 1 {
        return "…".to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for (glyph, w) in glyphs(s) {
        if used + w > width - 1 {
            break;
        }
        out.push_str(glyph);
        used += w;
    }
    out.push('…');
    out
}

/// Cuts from the front instead, keeping the end.
///
/// For a path the tail is what tells you where you are: `…/products/fsctl`
/// says more than `~/Development/pro…`.
pub fn truncate_start(s: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if str_width(s) <= width {
        return s.to_string();
    }
    let mut kept = "";
    let mut used = 1; // the ellipsis
    for (glyph, w) in glyphs(s).collect::<Vec<_>>().into_iter().rev() {
        if used + w > width {
            break;
        }
        kept = &s[s.len() - kept.len() - glyph.len()..];
        used += w;
    }
    format!("…{kept}")
}

/// A window onto a line: skip `start` cells, then keep at most `width`.
///
/// A double-width character straddling the left edge is dropped rather than
/// half-drawn — half a glyph is not a thing a terminal can show.
pub fn window(s: &str, start: usize, width: usize) -> String {
    if start == 0 {
        return truncate(s, width);
    }
    let mut skipped = 0;
    let mut out = String::new();
    let mut used = 0;
    for (glyph, w) in glyphs(s) {
        if skipped < start {
            skipped += w;
            continue;
        }
        if used + w > width {
            break;
        }
        out.push_str(glyph);
        used += w;
    }
    out
}

/// Cuts to `width` cells and pads with spaces to exactly that many.
pub fn fit(s: &str, width: usize) -> String {
    let mut out = truncate(s, width);
    let pad = width.saturating_sub(str_width(&out));
    out.push_str(&" ".repeat(pad));
    out
}

/// Pads on the left instead, for numbers.
pub fn fit_right(s: &str, width: usize) -> String {
    let out = truncate(s, width);
    let pad = width.saturating_sub(str_width(&out));
    format!("{}{}", " ".repeat(pad), out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "✂" with an emoji selector takes two cells, and a cut has to count it
    /// that way too — or the columns after it slide.
    #[test]
    fn a_cut_counts_an_emoji_selector_with_its_symbol() {
        let scissors = "✂\u{fe0f}✂\u{fe0f}✂\u{fe0f}✂\u{fe0f}";
        assert_eq!(truncate(scissors, 4), "✂\u{fe0f}…");
        assert_eq!(truncate_start(scissors, 4), "…✂\u{fe0f}");
        assert_eq!(window(scissors, 2, 3), "✂\u{fe0f}");
        for width in 0..10 {
            assert_eq!(str_width(&fit(scissors, width)), width);
            assert_eq!(str_width(&fit_right(scissors, width)), width);
        }
    }

    /// macOS spells "é" as e plus accent. Losing the e takes the accent along;
    /// left behind it would sit on the ellipsis.
    #[test]
    fn a_cut_never_leaves_an_accent_without_its_letter() {
        assert_eq!(truncate_start("cafe\u{301}bar", 4), "…bar");
        assert_eq!(truncate_start("cafe\u{301}bar", 5), "…e\u{301}bar");
        assert_eq!(window("cafe\u{301}bar", 4, 9), "bar");
        assert_eq!(truncate("cafe\u{301}bar", 5), "cafe\u{301}…");
    }

    #[test]
    fn the_symbols_of_a_checklist_are_two_cells() {
        for c in ['✅', '❌', '⭐', '⚡', '🟢', '🟥'] {
            assert_eq!(char_width(c), 2, "{c}");
        }
        assert_eq!(str_width("⚡\u{fe0f}"), 2);
        assert_eq!(char_width('✓'), 1);
    }
}
