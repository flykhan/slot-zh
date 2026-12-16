//! Guards the Chinese build: every character the interface can print must have
//! a glyph in one of the two bundled faces.
//!
//! The CJK font is subset to exactly the characters this build uses, so a new
//! Chinese string with a character outside the subset would silently turn into
//! tofu boxes. This test is the tripwire: add a string, run the subsetter
//! again, run `cargo test -p slot-ui`.

use slot_ui::{font, quick_label_face, QuickRow, QuickValue, Toast};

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
