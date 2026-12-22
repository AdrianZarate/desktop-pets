//! Tiny procedural pixel font and speech bubbles for character reactions.

use super::{Canvas, Rgba, EYE, HIGHLIGHT, OUTLINE};

pub(super) const GLYPH_HEIGHT: i32 = 5;
const GLYPH_WIDTH: i32 = 3;
const GLYPH_GAP: i32 = 1;
const BUBBLE_PAD_X: i32 = 10;
const BUBBLE_PAD_Y: i32 = 4;

/// Rows and column width of `ch`'s glyph. Most glyphs are 3 columns wide;
/// `M`, `N` and `B` get wider shapes so they cannot be confused with another
/// letter at this size (`N` vs `M`, `B` vs `E`).
fn glyph(ch: char) -> Option<([u8; 5], i32)> {
    match ch {
        'M' => Some(([0b10001, 0b11011, 0b10101, 0b10001, 0b10001], 5)),
        'N' => Some(([0b1001, 0b1101, 0b1011, 0b1001, 0b1001], 4)),
        // Two closed bowls with the right side indented.
        'B' => Some(([0b1110, 0b1001, 0b1110, 0b1001, 0b1110], 4)),
        other => narrow_glyph(other).map(|rows| (rows, GLYPH_WIDTH)),
    }
}

/// 3-column glyph rows, most significant bit is the leftmost column.
fn narrow_glyph(ch: char) -> Option<[u8; 5]> {
    Some(match ch {
        // Rounded top-left and bottom-right corners, unlike the flat bars of '5'.
        'S' => [0b011, 0b100, 0b111, 0b001, 0b110],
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
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'm' => [0b000, 0b111, 0b101, 0b101, 0b101],
        'p' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        ' ' => [0b000, 0b000, 0b000, 0b000, 0b000],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        // Closed bowl on top, open below.
        'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        'F' => [0b111, 0b100, 0b100, 0b100, 0b100],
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
        'Q' => [0b111, 0b101, 0b101, 0b111, 0b011],
        // Accents are painted one row above the letter by `draw_text`.
        'É' => [0b111, 0b100, 0b111, 0b100, 0b111],
        'Á' => [0b010, 0b101, 0b111, 0b101, 0b101],
        '¿' => [0b010, 0b000, 0b011, 0b001, 0b111],
        '…' => [0b000, 0b000, 0b000, 0b000, 0b101],
        // Letters and symbols used by the duck health reminders.
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b111],
        // Diagonals meeting at a point at the bottom (unlike U's flat base).
        'V' => [0b101, 0b101, 0b101, 0b010, 0b010],
        '+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        '0' => [0b110, 0b101, 0b101, 0b101, 0b011],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        // Flat top and bottom bars with a left vertical, unlike the rounded S.
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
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
        glyph(ch).map(|(_, width)| width).unwrap_or(GLYPH_WIDTH)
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
        } else if let Some((rows, width)) = glyph(ch) {
            if ch == 'É' || ch == 'Á' {
                canvas.set(cursor + 1, y - 1, color);
            }
            for (row, bits) in rows.iter().enumerate() {
                for col in 0..width {
                    if bits & (1 << (width - 1 - col)) != 0 {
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

fn draw_bubble_shell(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    width: i32,
    with_tail: bool,
) -> (i32, i32) {
    let (_, height) = bubble_size(width - BUBBLE_PAD_X);
    let x1 = x0 + width - 1;
    let y1 = y0 + height - 1;
    fill_rounded(canvas, x0, y0, x1, y1, OUTLINE);
    fill_rounded(canvas, x0 + 1, y0 + 1, x1 - 1, y1 - 1, HIGHLIGHT);
    if with_tail {
        // Small tail pointing down from the lower-left part of the bubble.
        for step in 1..=4 {
            let x = x0 + 7 - step;
            canvas.fill_rect(x, y1 + step, x + 1, y1 + step, OUTLINE);
        }
    }
    (x1, y1)
}

fn draw_bubble_body(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    text: &str,
    with_tail: bool,
) -> (i32, i32, i32, i32) {
    let (width, _) = bubble_size(text_width(text));
    let (x1, y1) = draw_bubble_shell(canvas, x0, y0, width, with_tail);
    draw_text(canvas, x0 + 5, y0 + 2, text, EYE);
    (x0, y0, x1, y1)
}

/// Draws a rounded speech bubble with `text` and returns its bounding box
/// `(x0, y0, x1, y1)`.
pub(super) fn draw_bubble(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    text: &str,
) -> (i32, i32, i32, i32) {
    draw_bubble_body(canvas, x0, y0, text, true)
}

/// Draws the same rounded speech bubble without the pointing tail. The duck
/// uses it because its side-view body makes a fixed lower-left tail point
/// away from the duck instead of at it.
pub(super) fn draw_bubble_without_tail(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    text: &str,
) -> (i32, i32, i32, i32) {
    draw_bubble_body(canvas, x0, y0, text, false)
}

/// Fixed-size "..." bubble that shows `shown` dots (out of three), used by
/// Zoro's meditation loop without the bubble changing size.
pub(super) fn draw_dots_bubble(canvas: &mut Canvas, x0: i32, y0: i32, shown: usize) {
    let text_width = text_width("...");
    let (width, _) = bubble_size(text_width);
    let _ = draw_bubble_shell(canvas, x0, y0, width, true);
    let dots: String = "...".chars().take(shown.min(3)).collect();
    draw_text(canvas, x0 + 5, y0 + 2, &dots, EYE);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered(ch: char) -> crate::sprite::Sprite {
        let mut canvas = Canvas::new(8, 8);
        draw_text(&mut canvas, 0, 1, &ch.to_string(), EYE);
        canvas.into_sprite()
    }

    fn filled(sprite: &crate::sprite::Sprite, col: i32, row: i32) -> bool {
        sprite.pixel(col as u32, 1 + row as u32).a != 0
    }

    #[test]
    fn reminder_texts_have_defined_glyphs_and_n_does_not_read_as_m() {
        for text in [
            "TOMATE UN AGUA",
            "PARATE Y ESTIRATE",
            "MIRÁ LEJOS 20 S",
            "SENTATE BIEN",
            "AGUA + ESTIRATE + VISTA + POSTURA",
        ] {
            for ch in text.chars() {
                assert!(supports(ch), "missing glyph for {ch:?} in {text:?}");
            }
        }
        // N is a 4-column glyph and M a 5-column one: at 3 columns the N
        // read like an M ("UN AGUA" looked like "UM AGUA").
        assert_eq!(glyph_width('N'), 4, "N needs its own 4-column shape");
        assert_eq!(glyph_width('M'), 5, "M stays wider than N");
        assert_ne!(glyph('N'), glyph('M'));
        assert_eq!(text_width("N"), 4);
        assert_eq!(text_width("M"), 5);

        let mut canvas = Canvas::new(16, 8);
        draw_text(&mut canvas, 0, 1, "N", EYE);
        let sprite = canvas.into_sprite();
        let expected: [[bool; 4]; 5] = [
            [true, false, false, true],
            [true, true, false, true],
            [true, false, true, true],
            [true, false, false, true],
            [true, false, false, true],
        ];
        for (row, columns) in expected.iter().enumerate() {
            for (col, filled) in columns.iter().enumerate() {
                let pixel = sprite.pixel(col as u32, 1 + row as u32);
                assert_eq!(
                    pixel.a != 0,
                    *filled,
                    "N pixel ({col},{row}) filled={filled}"
                );
            }
        }
        for row in 0..5 {
            assert_eq!(
                sprite.pixel(4, 1 + row).a,
                0,
                "N must not spill into a fifth column like M"
            );
        }
    }

    #[test]
    fn ambiguous_letters_have_distinct_pixel_shapes() {
        for ch in ['V', 'U', 'P', 'F', 'B', 'E', 'S', '5'] {
            assert!(supports(ch), "missing glyph for {ch:?}");
        }
        assert_ne!(glyph('V'), glyph('U'));
        assert_ne!(glyph('P'), glyph('F'));
        assert_ne!(glyph('B'), glyph('E'));
        assert_ne!(glyph('S'), glyph('5'));

        // V: the diagonals meet at a single bottom point (no full-width base
        // like U).
        let v = rendered('V');
        let u = rendered('U');
        for col in 0..3 {
            assert_eq!(filled(&v, col, 3), col == 1, "V row 3 col {col}");
            assert_eq!(filled(&u, col, 3), col != 1, "U row 3 col {col}");
        }
        assert!(filled(&v, 1, 4) && !filled(&v, 0, 4) && !filled(&v, 2, 4));
        assert!(filled(&u, 0, 4) && filled(&u, 1, 4) && filled(&u, 2, 4));

        // P: closed bowl on rows 0-2 (right side present), open below.
        let p = rendered('P');
        let f = rendered('F');
        assert!(
            filled(&p, 2, 1) && filled(&p, 2, 2),
            "P bowl must close on the right"
        );
        assert!(
            filled(&p, 0, 4) && !filled(&p, 2, 4),
            "P is open below the bowl"
        );
        assert!(!filled(&f, 2, 1) && !filled(&f, 1, 2), "F has no bowl");
        assert!(filled(&f, 0, 0) && filled(&f, 0, 4));

        // B: two closed bowls with the right side indented; E has no right
        // column at all.
        let b = rendered('B');
        let e = rendered('E');
        assert_eq!(glyph_width('B'), 4);
        assert_eq!(glyph_width('E'), 3);
        for row in [1, 3] {
            assert!(filled(&b, 3, row), "B right side at row {row}");
            assert!(filled(&b, 0, row), "B left side at row {row}");
        }
        for row in [0, 2, 4] {
            assert!(
                filled(&b, 0, row)
                    && filled(&b, 1, row)
                    && filled(&b, 2, row)
                    && !filled(&b, 3, row),
                "B bowl row {row}"
            );
        }
        assert!(!filled(&e, 3, 1), "E is only 3 columns wide");
        assert!(filled(&e, 0, 1) && !filled(&e, 1, 1) && !filled(&e, 2, 1));

        // S: rounded top-left and bottom-right corners; 5 keeps its flat top
        // and bottom bars with a left vertical, so they no longer look alike.
        let s = rendered('S');
        let five = rendered('5');
        assert!(!filled(&s, 0, 0) && filled(&s, 2, 0), "S has a rounded top");
        assert!(
            filled(&five, 0, 0) && filled(&five, 1, 0) && filled(&five, 2, 0),
            "5 has a flat top"
        );
        assert!(
            !filled(&s, 2, 4) && filled(&s, 0, 4),
            "S has a rounded bottom"
        );
        assert!(
            filled(&five, 0, 4) && filled(&five, 1, 4) && filled(&five, 2, 4),
            "5 has a flat bottom"
        );
        assert!(
            filled(&five, 0, 1),
            "5 keeps the left vertical under the flat top"
        );
    }

    #[test]
    fn accented_a_is_painted_one_row_above_the_glyph() {
        assert!(supports('Á'));
        let mut canvas = Canvas::new(8, 8);
        draw_text(&mut canvas, 1, 2, "Á", EYE);
        let sprite = canvas.into_sprite();
        assert_ne!(sprite.pixel(2, 1).a, 0, "accent pixel above the A");
        assert_ne!(sprite.pixel(2, 2).a, 0, "A glyph drawn at y");
    }
}
