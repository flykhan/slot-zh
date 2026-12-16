//! One place that decides which font draws a character.
//!
//! The interface font (`assets/label.ttf`) is a tiny custom face: 1150 glyphs,
//! no CJK at all, and a `cmap` that lies about covering everything up to
//! U+FFFF. So every rasterise call has to ask *this* module, which checks the
//! label face first and falls back to the bundled Noto Sans SC subset for
//! anything the label face does not have.
//!
//! Measuring and rasterising must agree, or Chinese text wraps wrong: always
//! use `advance()` / `metrics()` for widths and `rasterize()` for ink. Never
//! call `font.metrics` or `font.rasterize` on the label face directly.

use std::sync::OnceLock;

use fontdue::{Font, FontSettings, Metrics};

const LABEL_TTF: &[u8] = include_bytes!("../assets/label.ttf");
/// Subset of Noto Sans SC (SIL OFL 1.1) with only the characters this build
/// uses. See `ZH-NOTES.md` for the exact `pyftsubset` command line.
const CJK_TTF: &[u8] = include_bytes!("../assets/NotoSansSC-Subset.ttf");

pub fn primary() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(LABEL_TTF, FontSettings::default()).ok())
        .as_ref()
}

pub fn cjk() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(CJK_TTF, FontSettings::default()).ok())
        .as_ref()
}

/// Which face actually owns a character.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Face {
    /// Glyph index in `label.ttf`.
    Label(u16),
    /// Glyph index in the Noto Sans SC subset.
    Cjk(u16),
    /// Neither face has it; the label face's .notdef is drawn.
    Missing,
}

pub fn glyph(ch: char) -> Face {
    if let Some(font) = primary() {
        let index = font.lookup_glyph_index(ch);
        if index != 0 {
            return Face::Label(index);
        }
    }
    if let Some(font) = cjk() {
        let index = font.lookup_glyph_index(ch);
        if index != 0 {
            return Face::Cjk(index);
        }
    }
    Face::Missing
}

pub fn has_glyph(ch: char) -> bool {
    !matches!(glyph(ch), Face::Missing)
}

/// Rasterise through the fallback chain.
pub fn rasterize(ch: char, px: f32) -> (Metrics, Vec<u8>) {
    match glyph(ch) {
        Face::Label(_) => primary().map_or_else(|| empty_pair(px), |f| f.rasterize(ch, px)),
        Face::Cjk(_) => cjk().map_or_else(|| empty_pair(px), |f| f.rasterize(ch, px)),
        // No face has it: draw the label face's .notdef, so a stray character
        // shows the same tofu box it always did.
        Face::Missing => primary().map_or_else(|| empty_pair(px), |f| f.rasterize(ch, px)),
    }
}

/// Rasterise with a specific face.
///
/// The symbol faces (Nerd Font icons, the mono guide face) never draw text, so
/// they bypass the fallback; passing the label face here still goes through the
/// chain, which keeps every `rasterize` call in the crate going through this
/// module.
pub fn rasterize_in(font: &Font, ch: char, px: f32) -> (Metrics, Vec<u8>) {
    match primary() {
        Some(label) if std::ptr::eq(label, font) => rasterize(ch, px),
        _ => font.rasterize(ch, px),
    }
}

/// Rasterise with `font`, falling back to the CJK subset when that face has no
/// glyph for the character.
///
/// The guide draws monospace text with a face of its own; Chinese characters in
/// a guide are the one case where that face needs the fallback.
pub fn rasterize_in_or_cjk(font: &Font, ch: char, px: f32) -> (Metrics, Vec<u8>) {
    if font.lookup_glyph_index(ch) != 0 {
        font.rasterize(ch, px)
    } else {
        rasterize(ch, px)
    }
}

/// Rasterise a glyph index in any face.
///
/// `hand.rs` shapes text itself and gets indices back, so it needs this; any
/// character the handwriting face does not have is rasterised through
/// [`rasterize`] instead (see `Hand::place`).
pub fn rasterize_index(font: &Font, index: u16, px: f32) -> (Metrics, Vec<u8>) {
    font.rasterize_indexed(index, px)
}

/// Rasterise a glyph index that came from the label face (see `hand.rs`, which
/// shapes text with rustybuzz and gets indices back).
pub fn rasterize_label_index(index: u16, px: f32) -> (Metrics, Vec<u8>) {
    primary().map_or_else(|| empty_pair(px), |f| f.rasterize_indexed(index, px))
}

pub fn metrics(ch: char, px: f32) -> Metrics {
    match glyph(ch) {
        Face::Label(_) => primary().map_or(empty(px), |f| f.metrics(ch, px)),
        Face::Cjk(_) => cjk().map_or(empty(px), |f| f.metrics(ch, px)),
        Face::Missing => primary().map_or(empty(px), |f| f.metrics(ch, px)),
    }
}

pub fn advance(ch: char, px: f32) -> f32 {
    metrics(ch, px).advance_width
}

fn empty_pair(px: f32) -> (Metrics, Vec<u8>) {
    (empty(px), Vec::new())
}

fn empty(px: f32) -> Metrics {
    Metrics {
        xmin: 0,
        ymin: 0,
        width: 0,
        height: 0,
        advance_width: px * 0.5,
        advance_height: px,
        bounds: fontdue::OutlineBounds {
            xmin: 0.0,
            ymin: 0.0,
            width: 0.0,
            height: 0.0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin_comes_from_the_label_face() {
        assert!(matches!(glyph('A'), Face::Label(_)));
    }

    #[test]
    fn han_comes_from_the_subset() {
        match glyph('设') {
            Face::Cjk(_) => {}
            other => panic!("设 should fall back to the CJK subset, got {other:?}"),
        }
    }

    #[test]
    fn han_rasterises_with_ink() {
        let (m, cov) = rasterize('设', 16.0);
        assert!(m.width > 0 && m.height > 0, "no bitmap: {m:?}");
        assert!(
            cov.iter().any(|a| *a > 0),
            "coverage is empty: the glyph did not draw"
        );
        assert_eq!(cov.len(), m.width * m.height);
    }

    #[test]
    fn han_advances_are_square() {
        let a = advance('设', 16.0);
        assert!(
            a > 12.0 && a <= 17.0,
            "advance {a} does not look like a CJK em"
        );
    }
}
