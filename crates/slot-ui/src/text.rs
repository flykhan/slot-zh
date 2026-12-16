use fontdue::Font;

use crate::font;

#[derive(Debug, Clone)]
pub struct Layout {
    pub lines: Vec<String>,
    pub px: f32,
    pub tracking: f32,
}

/// The interface face. Layout (line height, ascent) comes from this font even
/// when individual glyphs fall back to the CJK subset; see [`crate::font`].
pub fn label_font() -> Option<&'static Font> {
    font::primary()
}

pub fn fit(
    font: &Font,
    text: &str,
    max_w: f32,
    max_lines: usize,
    max_px: f32,
    min_px: f32,
) -> Layout {
    fit_box(font, text, max_w, f32::INFINITY, max_lines, max_px, min_px)
}

#[allow(clippy::too_many_arguments)]
pub fn fit_box(
    font: &Font,
    text: &str,
    max_w: f32,
    max_h: f32,
    max_lines: usize,
    max_px: f32,
    min_px: f32,
) -> Layout {
    let upper = text.to_uppercase();
    let mut px = max_px;
    while px > min_px {
        let tracking = tracking_for(px);
        let lines = wrap(font, &upper, px, tracking, max_w, false);
        if lines.len() <= max_lines
            && lines
                .iter()
                .all(|l| line_width(font, l, px, tracking) <= max_w)
            && block_height(font, px, lines.len()) <= max_h
        {
            return Layout {
                lines,
                px,
                tracking,
            };
        }
        px -= 1.0;
    }
    let tracking = tracking_for(min_px);
    Layout {
        lines: wrap(font, &upper, min_px, tracking, max_w, true)
            .into_iter()
            .take(max_lines)
            .collect(),
        px: min_px,
        tracking,
    }
}

pub fn fit_even(font: &Font, text: &str, max_w: f32, max_px: f32, min_px: f32) -> Layout {
    let upper = text.to_uppercase();
    let words: Vec<&str> = upper.split_whitespace().collect();
    let mut px = max_px;
    while px >= min_px {
        let tracking = tracking_for(px);
        let width = |ws: &[&str]| line_width(font, &ws.join(" "), px, tracking);
        if width(&words) <= max_w {
            return Layout {
                lines: vec![words.join(" ")],
                px,
                tracking,
            };
        }
        let alone = |i: usize| words.len() > 2 && i == words.len() - 1;
        let split = (1..words.len())
            .filter(|&i| width(&words[..i]) <= max_w && width(&words[i..]) <= max_w)
            .min_by(|&a, &b| {
                let longer = |i: usize| width(&words[..i]).max(width(&words[i..]));
                (alone(a), longer(a))
                    .partial_cmp(&(alone(b), longer(b)))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        if let Some(i) = split {
            return Layout {
                lines: vec![words[..i].join(" "), words[i..].join(" ")],
                px,
                tracking,
            };
        }
        px -= 1.0;
    }
    fit(font, text, max_w, 2, min_px, min_px)
}

pub fn draw_centred(dst: &mut [u8], dst_w: u32, dst_h: u32, layout: &Layout, colour: [u8; 3]) {
    for (i, a) in coverage(dst_w, dst_h, layout).into_iter().enumerate() {
        if a > 0 {
            blend(&mut dst[i * 4..i * 4 + 4], a as u32, colour);
        }
    }
}

pub fn draw_left(
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    layout: &Layout,
    pen: f32,
    colour: [u8; 3],
) {
    for (i, a) in coverage_left(dst_w, dst_h, layout, pen)
        .into_iter()
        .enumerate()
    {
        if a > 0 {
            blend(&mut dst[i * 4..i * 4 + 4], a as u32, colour);
        }
    }
}

pub fn coverage(dst_w: u32, dst_h: u32, layout: &Layout) -> Vec<u8> {
    coverage_from(dst_w, dst_h, layout, None)
}

pub fn coverage_left(dst_w: u32, dst_h: u32, layout: &Layout, pen: f32) -> Vec<u8> {
    coverage_from(dst_w, dst_h, layout, Some(pen))
}

fn coverage_from(dst_w: u32, dst_h: u32, layout: &Layout, left: Option<f32>) -> Vec<u8> {
    let mut out = vec![0u8; (dst_w * dst_h) as usize];
    let Some(font) = label_font() else { return out };
    let Some(vm) = font.horizontal_line_metrics(layout.px) else {
        return out;
    };
    let line_h = vm.new_line_size;
    let block_h = line_h * layout.lines.len() as f32;
    let mut baseline = (dst_h as f32 - block_h) / 2.0 + vm.ascent;

    for line in &layout.lines {
        let mut pen = left.unwrap_or_else(|| {
            (dst_w as f32 - line_width(font, line, layout.px, layout.tracking)) / 2.0
        });
        for ch in line.chars() {
            let (m, cov) = font::rasterize(ch, layout.px);
            stamp(
                &mut out,
                dst_w,
                dst_h,
                (pen + m.xmin as f32).round() as i32,
                (baseline - (m.height as f32 + m.ymin as f32)).round() as i32,
                &cov,
                m.width as u32,
                m.height as u32,
            );
            pen += m.advance_width + layout.tracking;
        }
        baseline += line_h;
    }
    out
}

fn block_height(font: &Font, px: f32, lines: usize) -> f32 {
    match font.horizontal_line_metrics(px) {
        Some(vm) => vm.new_line_size * lines as f32,
        None => 0.0,
    }
}

/// Width of one line, measured through the same fallback chain that draws it.
///
/// The `font` argument is kept for the call sites that already hold the label
/// face; measurements always go through [`crate::font`] so that a character
/// taken from the CJK subset is as wide here as it is on screen.
pub fn line_width(_font: &Font, line: &str, px: f32, tracking: f32) -> f32 {
    let mut w = 0.0;
    let mut n = 0;
    for ch in line.chars() {
        w += font::advance(ch, px);
        n += 1;
    }
    w + tracking * (n as f32 - 1.0).max(0.0)
}

pub(crate) fn tracking_for(px: f32) -> f32 {
    (px * 0.10).round()
}

/// Characters that should not begin a line (Chinese line-breaking rules).
const NO_START: &str = "，。、：；！？）》」』】〕〉·…—ー,.!?:;)]}%”’";
/// Characters that should not end a line.
const NO_END: &str = "（《「『【〔〈([{“‘";

/// True for characters that may be broken between (Han, kana, CJK punctuation
/// and full-width forms). Used to decide whether a space-less run needs
/// per-character wrapping.
pub fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x1100..=0x11FF     // Hangul Jamo
        | 0x2E80..=0x303F   // CJK radicals, punctuation
        | 0x3040..=0x30FF   // kana
        | 0x3400..=0x4DBF   // CJK ext A
        | 0x4E00..=0x9FFF   // CJK unified
        | 0xAC00..=0xD7AF   // Hangul syllables
        | 0xF900..=0xFAFF   // compatibility ideographs
        | 0xFF00..=0xFFEF   // full-width forms
        | 0x20000..=0x2FA1F // ext B..F
    )
}

/// True when the string holds any character that can break without a space.
pub fn has_cjk(text: &str) -> bool {
    text.chars().any(is_cjk)
}

fn wrap(
    font: &Font,
    text: &str,
    px: f32,
    tracking: f32,
    max_w: f32,
    break_words: bool,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        // A run with no spaces still needs breaking when it is Chinese: the
        // whole sentence would otherwise count as one unbreakable word.
        let wide = has_cjk(word);
        let parts = if break_words || wide {
            break_word(font, word, px, tracking, max_w)
        } else {
            vec![word.to_string()]
        };
        if wide {
            for (i, part) in parts.into_iter().enumerate() {
                if i == 0 && !line.is_empty() {
                    let joined = format!("{line} {part}");
                    if line_width(font, &joined, px, tracking) <= max_w {
                        line = joined;
                        continue;
                    }
                    lines.push(std::mem::take(&mut line));
                } else if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                line = part;
            }
            continue;
        }
        for part in parts {
            let joined = if line.is_empty() {
                part.clone()
            } else {
                format!("{line} {part}")
            };
            if line.is_empty() || line_width(font, &joined, px, tracking) <= max_w {
                line = joined;
            } else {
                lines.push(std::mem::take(&mut line));
                line = part;
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn break_word(font: &Font, word: &str, px: f32, tracking: f32, max_w: f32) -> Vec<String> {
    if line_width(font, word, px, tracking) <= max_w {
        return vec![word.to_string()];
    }
    let chars: Vec<char> = word.chars().collect();
    let advances: Vec<f32> = chars.iter().map(|&ch| font::advance(ch, px)).collect();
    let width = |from: usize, to: usize| -> f32 {
        advances[from..to].iter().sum::<f32>() + tracking * ((to - from) as f32 - 1.0).max(0.0)
    };
    let mut parts = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let mut end = start + 1;
        while end < chars.len() && width(start, end + 1) <= max_w {
            end += 1;
        }
        // 禁则处理：行首不能是逗号句号，把它前面一个字一起带到下一行，
        // 这样标点就不会孤零零地挂在行首，同时也不会为了塞下它而超出 max_w。
        while end < chars.len() && end > start + 1 && NO_START.contains(chars[end]) {
            end -= 1;
        }
        // 行尾不能是左括号，把它推到下一行。
        while end > start + 1 && NO_END.contains(chars[end - 1]) {
            end -= 1;
        }
        parts.push(chars[start..end].iter().collect());
        start = end;
    }
    parts
}

#[allow(clippy::too_many_arguments)]
fn stamp(dst: &mut [u8], dst_w: u32, dst_h: u32, x: i32, y: i32, cov: &[u8], gw: u32, gh: u32) {
    for gy in 0..gh {
        let dy = y + gy as i32;
        if dy < 0 || dy >= dst_h as i32 {
            continue;
        }
        for gx in 0..gw {
            let dx = x + gx as i32;
            if dx < 0 || dx >= dst_w as i32 {
                continue;
            }
            let i = (dy as u32 * dst_w + dx as u32) as usize;
            dst[i] = dst[i].max(cov[(gy * gw + gx) as usize]);
        }
    }
}

fn blend(px: &mut [u8], a: u32, colour: [u8; 3]) {
    let under = px[3] as u32 * (255 - a) / 255;
    let out = a + under;
    for c in 0..3 {
        px[c] = ((colour[c] as u32 * a + px[c] as u32 * under + out / 2) / out) as u8;
    }
    px[3] = out as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label() -> &'static Font {
        font::primary().expect("label.ttf loads")
    }

    /// Chinese has no spaces, so a 12+ character label used to be one
    /// unbreakable word and ran straight off the panel. Every wrapped line has
    /// to stay inside the box at both panel widths.
    #[test]
    fn chinese_wraps_inside_the_box() {
        let text = "开机自动继续并保存上次的进度到 SD 卡里";
        // 640x480 and 720x480 panels, with the menu's own side margins.
        for max_w in [640.0f32 - 2.0 * 32.0, 720.0 - 2.0 * 32.0, 220.0] {
            let layout = fit_box(label(), text, max_w, 480.0, 4, 20.0, 12.0);
            if max_w < 300.0 {
                assert!(layout.lines.len() > 1, "should have wrapped: {layout:?}");
            }
            for line in &layout.lines {
                let w = line_width(label(), line, layout.px, layout.tracking);
                assert!(
                    w <= max_w,
                    "{line:?} is {w} wide, over the {max_w} box at px {}",
                    layout.px
                );
            }
        }
    }

    #[test]
    fn chinese_label_fits_one_line_in_the_menu() {
        let label = label();
        let layout = fit(label, "开机自动继续", 400.0, 1, 30.0, 18.0);
        assert_eq!(layout.lines.len(), 1);
        assert!(line_width(label, &layout.lines[0], layout.px, layout.tracking) <= 400.0);
    }

    /// No line may start with a comma or full stop if it can be avoided.
    #[test]
    fn punctuation_does_not_start_a_line() {
        let text = "这是一段很长的中文说明文字，用来检查标点符号不会跑到下一行的开头。";
        let layout = fit_box(label(), text, 200.0, 480.0, 6, 20.0, 12.0);
        for line in &layout.lines {
            let first = line.chars().next().unwrap();
            assert!(!NO_START.contains(first), "{line:?} starts with {first:?}");
        }
    }

    /// Prints the numbers used in ZH-NOTES.md: a 13 character Chinese label
    /// inside the 640x480 and 720x480 panels at the menu's own type size.
    #[test]
    fn chinese_label_metrics_are_reported() {
        let text = "插卡后自动继续上次的游戏进度";
        for panel in [640.0f32, 720.0, 264.0] {
            let max_w = panel - 2.0 * 32.0;
            let layout = fit_box(label(), text, max_w, 480.0, 2, 20.0, 12.0);
            let widest = layout
                .lines
                .iter()
                .map(|l| line_width(label(), l, layout.px, layout.tracking))
                .fold(0.0, f32::max);
            eprintln!(
                "panel {panel}x480: px={} lines={} widest={widest:.1} max_w={max_w:.1} lines={:?}",
                layout.px,
                layout.lines.len(),
                layout.lines
            );
            assert!(widest <= max_w);
        }
    }

    #[test]
    fn latin_still_wraps_on_spaces() {
        let layout = fit_box(label(), "Fast Forward Sound", 120.0, 480.0, 3, 20.0, 12.0);
        assert!(layout.lines.len() >= 2, "{layout:?}");
        // No character breaking: every line is made of whole words.
        for line in &layout.lines {
            assert!(
                "FAST FORWARD SOUND".contains(line.as_str()),
                "{line:?} is not whole words"
            );
        }
    }
}
