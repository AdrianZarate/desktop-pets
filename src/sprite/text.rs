//! Tiny procedural pixel font and speech bubbles for character reactions.

use super::{Canvas, Rgba, EYE, HIGHLIGHT, OUTLINE};

pub(super) const GLYPH_HEIGHT: i32 = 5;
const GLYPH_WIDTH: i32 = 3;
const GLYPH_GAP: i32 = 1;
const BUBBLE_PAD_X: i32 = 10;
const BUBBLE_PAD_Y: i32 = 4;

/// 3x5 glyph rows, most significant bit is the leftmost column.
fn glyph(ch: char) -> Option<[u8; 5]> {
    Some(match ch {
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'h' => [0b100, 0b100, 0b110, 0b101, 0b101],
        'i' => [0b010, 0b000, 0b010, 0b010, 0b010],
        's' => [0b011, 0b100, 0b010, 0b001, 0b110],
        '?' => [0b111, 0b001, 0b011, 0b000, 0b010],
        '.' => [0b000, 0b000, 0b000, 0b110, 0b110],
        '!' => [0b010, 0b010, 0b010, 0b000, 0b010],
        '¡' => [0b010, 0b000, 0b010, 0b010, 0b010],
        'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        'a' => [0b011, 0b101, 0b111, 0b101, 0b101],
        'u' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'm' => [0b000, 0b111, 0b101, 0b101, 0b101],
        'p' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        ' ' => [0b000, 0b000, 0b000, 0b000, 0b000],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'c' => [0b011, 0b100, 0b100, 0b100, 0b011],
        'e' => [0b011, 0b101, 0b111, 0b100, 0b011],
        'g' => [0b011, 0b101, 0b111, 0b001, 0b110],
        'n' => [0b111, 0b101, 0b101, 0b101, 0b101],
        'o' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'r' => [0b100, 0b101, 0b110, 0b100, 0b100],
        't' => [0b010, 0b111, 0b010, 0b010, 0b011],
        'q' => [0b111, 0b101, 0b111, 0b001, 0b001],
        'é' => [0b010, 0b011, 0b101, 0b111, 0b011],
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'E' => [0b111, 0b100, 0b111, 0b100, 0b111],
        'N' => [0b101, 0b111, 0b101, 0b101, 0b101],
        'Q' => [0b111, 0b101, 0b101, 0b111, 0b011],
        // Accent is painted one row above the E glyph by `draw_text`.
        'É' => [0b111, 0b100, 0b111, 0b100, 0b111],
        '¿' => [0b010, 0b000, 0b011, 0b001, 0b111],
        '…' => [0b000, 0b000, 0b000, 0b000, 0b101],
        _ => return None,
    })
}

#[cfg(test)]
pub(super) fn supports(ch: char) -> bool {
    glyph(ch).is_some()
}

const ELLIPSIS_WIDTH: i32 = 5;

fn glyph_width(ch: char) -> i32 {
    if ch == '…' {
        ELLIPSIS_WIDTH
    } else {
        GLYPH_WIDTH
    }
}

pub(super) fn text_width(text: &str) -> i32 {
    let count = text.chars().count() as i32;
    if count == 0 {
        return 0;
    }
    let glyphs: i32 = text.chars().map(glyph_width).sum();
    glyphs + (count - 1) * GLYPH_GAP
}

pub(super) fn draw_text(canvas: &mut Canvas, x: i32, y: i32, text: &str, color: Rgba) {
    let mut cursor = x;
    for ch in text.chars() {
        if ch == '…' {
            for col in [0, 2, 4] {
                canvas.set(cursor + col, y + GLYPH_HEIGHT - 1, color);
            }
        } else if let Some(rows) = glyph(ch) {
            if ch == 'É' {
                canvas.set(cursor + 1, y - 1, color);
            }
            for (row, bits) in rows.iter().enumerate() {
                for col in 0..GLYPH_WIDTH {
                    if bits & (1 << (GLYPH_WIDTH - 1 - col)) != 0 {
                        canvas.set(cursor + col, y + row as i32, color);
                    }
                }
            }
        }
        cursor += glyph_width(ch) + GLYPH_GAP;
    }
}

fn bubble_size(text_width: i32) -> (i32, i32) {
    (text_width + BUBBLE_PAD_X, GLYPH_HEIGHT + BUBBLE_PAD_Y)
}

pub(super) fn bubble_width(text: &str) -> i32 {
    bubble_size(text_width(text)).0
}

fn fill_rounded(canvas: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba) {
    let radius = ((y1 - y0) / 2).max(1);
    canvas.fill_rect(x0 + radius, y0, x1 - radius, y1, color);
    canvas.fill_ellipse(x0 + radius, y0 + radius, radius, radius, color);
    canvas.fill_ellipse(x1 - radius, y0 + radius, radius, radius, color);
}

fn draw_bubble_shell(canvas: &mut Canvas, x0: i32, y0: i32, width: i32) -> (i32, i32) {
    let (_, height) = bubble_size(width - BUBBLE_PAD_X);
    let x1 = x0 + width - 1;
    let y1 = y0 + height - 1;
    fill_rounded(canvas, x0, y0, x1, y1, OUTLINE);
    fill_rounded(canvas, x0 + 1, y0 + 1, x1 - 1, y1 - 1, HIGHLIGHT);
    // Small tail pointing down from the lower-left part of the bubble.
    for step in 1..=4 {
        let x = x0 + 7 - step;
        canvas.fill_rect(x, y1 + step, x + 1, y1 + step, OUTLINE);
    }
    (x1, y1)
}

/// Draws a rounded speech bubble with `text` and returns its bounding box
/// `(x0, y0, x1, y1)`.
pub(super) fn draw_bubble(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    text: &str,
) -> (i32, i32, i32, i32) {
    let (width, _) = bubble_size(text_width(text));
    let (x1, y1) = draw_bubble_shell(canvas, x0, y0, width);
    draw_text(canvas, x0 + 5, y0 + 2, text, EYE);
    (x0, y0, x1, y1)
}

/// Fixed-size "..." bubble that shows `shown` dots (out of three), used by
/// Zoro's meditation loop without the bubble changing size.
pub(super) fn draw_dots_bubble(canvas: &mut Canvas, x0: i32, y0: i32, shown: usize) {
    let text_width = text_width("...");
    let (width, _) = bubble_size(text_width);
    let _ = draw_bubble_shell(canvas, x0, y0, width);
    let dots: String = "...".chars().take(shown.min(3)).collect();
    draw_text(canvas, x0 + 5, y0 + 2, &dots, EYE);
}
