//! Guards the Chinese build: every character the interface can print must have
//! a glyph in one of the two bundled faces.
//!
//! The CJK font is subset to exactly the characters this build uses, so a new
//! Chinese string with a character outside the subset would silently turn into
//! tofu boxes. This test is the tripwire: add a string, run the subsetter
//! again, run `cargo test -p slot-ui`.

use slot_ui::{font, hand, quick_label_face, text, QuickRow, QuickValue, Toast};

/// Real Chinese titles off the card this build ships for: the shelf has to draw
/// these, not just the menus.
const TITLES: [&str; 6] = [
    "口袋妖怪 究极绿宝石 5.5内置作弊 不闪退",
    "口袋妖怪 漆黑的魅影 5.0EX 内置修改器版",
    "口袋妖怪-绿宝石386v2.1完美（作弊）",
    "口袋妖怪 最后的火红 汉化版(内置修改器)",
    "马里奥赛车 超级回路",
    "ポケットモンスター エメラルド",
];

fn glyphs_in(what: &str, text: &str) {
    for ch in text.chars() {
        assert!(
            font::has_glyph(ch),
            "{what}: {ch:?} (U+{:04X}) is in no bundled font — rerun the subset",
            ch as u32
        );
    }
}

#[test]
fn every_row_label_has_a_glyph() {
    for row in QuickRow::ALL {
        glyphs_in(row.label(), row.label());
    }
}

#[test]
fn every_value_has_a_glyph() {
    for value in QuickValue::ALL {
        glyphs_in("value", value.text());
    }
}

#[test]
fn every_toast_has_a_glyph() {
    for toast in Toast::all() {
        glyphs_in("toast", &toast.text());
        if let Some(detail) = toast.detail() {
            glyphs_in("toast detail", detail);
        }
    }
}

/// The whole point of the GB2312 subset: a Chinese ROM title must render on the
/// shelf, both through the printed label path and through the handwriting face.
#[test]
fn chinese_game_titles_have_every_glyph() {
    for title in TITLES {
        for ch in title.chars() {
            if ch == ' ' {
                continue;
            }
            assert!(
                font::has_glyph(ch),
                "{title}: {ch:?} (U+{:04X}) is in no bundled font — rerun the subset",
                ch as u32
            );
        }
    }
}

#[test]
fn a_chinese_game_title_wraps_and_inks() {
    let label = font::primary().expect("label face");
    for title in TITLES {
        let max_w = 200.0;
        let layout = text::fit(label, title, max_w, 3, 20.0, 10.0);
        assert!(!layout.lines.is_empty(), "{title} wrapped to nothing");
        for line in &layout.lines {
            let w = text::line_width(label, line, layout.px, layout.tracking);
            assert!(w <= max_w, "{title}: {line:?} is {w} wide, over {max_w}");
            for ch in line.chars() {
                assert!(font::has_glyph(ch), "{title}: {ch:?} has no glyph");
            }
        }
        // …and it has to put ink on the panel, not just measure.
        let cov = text::coverage(220, layout.lines.len() as u32 * 24 + 8, &layout);
        assert!(
            cov.iter().any(|a| *a > 0),
            "{title} drew no ink through the label face"
        );
    }
}

#[test]
fn a_chinese_game_title_falls_back_on_the_handwriting_face() {
    let Some(hand) = hand::hand_font() else {
        return;
    };
    let title = "口袋妖怪 漆黑的魅影";
    let (placed, width) = hand.shape(title, 40.0);
    assert!(width > 0.0, "the handwritten title has no width");
    // Every Chinese character falls back (the space is the writing face's own).
    let fallen_back = placed.iter().filter(|p| p.ch.is_some()).count();
    assert_eq!(
        fallen_back,
        title.chars().filter(|c| *c != ' ').count(),
        "the handwriting face claims to have some Chinese glyphs"
    );
    let cov = hand.coverage(360, 96, &[title.to_string()], 40.0);
    assert!(
        cov.iter().any(|a| *a > 0),
        "{title} drew no ink through the handwriting face"
    );
}

#[test]
fn a_chinese_label_draws_ink_and_fits_the_panel() {
    let face = quick_label_face(QuickRow::ResumePowerOn, true);
    assert!(face.w > 0 && face.h > 0, "the label face is empty");
    assert!(
        face.rgba.chunks(4).any(|px| px[3] > 0),
        "开机自动继续 drew nothing"
    );
    assert!(
        face.w <= slot_ui::OUT_W,
        "the label is {} wide, over the {}-pixel panel",
        face.w,
        slot_ui::OUT_W
    );
}
