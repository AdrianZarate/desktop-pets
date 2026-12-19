use super::*;
use crate::behavior::BehaviorState;

const WHITE: Rgba = Rgba::new(252, 250, 247, 255);
const WHITE_SHADE: Rgba = Rgba::new(219, 220, 236, 255);
const COW_DARK: Rgba = Rgba::new(58, 54, 68, 255);
const COW_DARK_HI: Rgba = Rgba::new(92, 86, 106, 255);
const PINK_SNOUT: Rgba = Rgba::new(255, 174, 192, 255);
const PINK_SNOUT_DARK: Rgba = Rgba::new(224, 118, 148, 255);
const HORN: Rgba = Rgba::new(246, 228, 186, 255);
const HORN_DARK: Rgba = Rgba::new(204, 178, 128, 255);
const HOOF: Rgba = Rgba::new(76, 64, 72, 255);
const BELL: Rgba = Rgba::new(255, 208, 82, 255);
const BELL_DARK: Rgba = Rgba::new(208, 148, 40, 255);
const EAR_INNER: Rgba = Rgba::new(255, 190, 200, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => vec![idle(false), idle(true)],
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Sit => vec![sit(false), sit(true)],
        BehaviorState::Sleep => vec![sleep(false), sleep(true)],
        BehaviorState::Dragged => vec![dragged(false), dragged(true)],
        BehaviorState::Falling => (0..2).map(falling).collect(),
        _ => Vec::new(),
    }
}

fn draw_leg(canvas: &mut Canvas, x: i32, top: i32, hoof_y: i32, color: Rgba) {
    canvas.fill_rect(x - 1, top, x + 1, hoof_y - 1, color);
    canvas.fill_rect(x - 1, hoof_y, x + 1, hoof_y, HOOF);
    canvas.set(x - 1, hoof_y, OUTLINE);
}

fn draw_bell(canvas: &mut Canvas, cx: i32, cy: i32) {
    canvas.fill_ellipse(cx, cy, 2, 2, BELL_DARK);
    canvas.fill_ellipse(cx, cy, 1, 1, BELL);
    canvas.set(cx, cy, OUTLINE);
    canvas.set(cx, cy + 1, OUTLINE);
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, blink: bool, bell: bool) {
    for ear_x in [cx - 7, cx + 7] {
        canvas.fill_ellipse(ear_x, cy, 2, 3, WHITE);
        canvas.fill_ellipse(ear_x, cy, 1, 2, EAR_INNER);
    }

    for horn_x in [cx - 4, cx + 4] {
        canvas.fill_triangle_peak(horn_x, cy - 9, 5, 2, HORN);
        canvas.set(horn_x, cy - 8, HORN_DARK);
        canvas.set(horn_x, cy - 5, HORN_DARK);
    }

    canvas.fill_ellipse(cx, cy, 6, 5, WHITE);
    canvas.fill_ellipse(cx - 2, cy - 3, 3, 1, HIGHLIGHT);
    canvas.fill_ellipse(cx - 2, cy - 2, 2, 1, COW_DARK);

    if blink {
        closed_eye(canvas, cx - 2, cy - 1);
        closed_eye(canvas, cx + 2, cy - 1);
    } else {
        open_eye(canvas, cx - 2, cy - 1);
        open_eye(canvas, cx + 2, cy - 1);
    }

    let snout_x = cx + 4;
    let snout_y = cy + 4;
    canvas.fill_ellipse(snout_x, snout_y, 4, 3, PINK_SNOUT);
    canvas.fill_ellipse(snout_x, snout_y + 1, 3, 2, PINK_SNOUT);
    canvas.fill_ellipse(snout_x - 2, snout_y, 1, 1, PINK_SNOUT_DARK);
    canvas.fill_ellipse(snout_x + 2, snout_y, 1, 1, PINK_SNOUT_DARK);
    canvas.fill_rect(
        snout_x - 1,
        snout_y + 2,
        snout_x + 1,
        snout_y + 2,
        PINK_SNOUT_DARK,
    );

    if bell {
        draw_bell(canvas, cx - 3, cy + 6);
    }
}

fn draw_body(canvas: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32) {
    canvas.fill_ellipse(cx, cy, rx, ry, WHITE);
    canvas.fill_ellipse(cx - 2, cy, rx - 4, ry - 2, WHITE_SHADE);
    if rx >= 8 {
        canvas.fill_ellipse(cx - 3, cy - 2, 3, 2, COW_DARK);
        canvas.fill_ellipse(cx - 3, cy - 2, 1, 1, COW_DARK_HI);
        canvas.fill_ellipse(cx + 3, cy + 2, 3, 2, COW_DARK);
        canvas.fill_ellipse(cx + 3, cy + 2, 1, 1, COW_DARK_HI);
        canvas.fill_ellipse(cx + 5, cy - 3, 2, 1, COW_DARK);
    } else {
        canvas.fill_ellipse(cx + 2, cy, 2, 2, COW_DARK);
        canvas.fill_ellipse(cx - 2, cy + 1, 1, 2, COW_DARK);
    }
}

fn idle(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let tail_points = [(4, 18), (3, 21), (3, 24)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 1, 2, WHITE_SHADE);
    }
    canvas.fill_ellipse(3, 26, 2, 2, COW_DARK);
    canvas.set(2, 26, COW_DARK_HI);

    draw_leg(&mut canvas, 7, 22, 28, WHITE_SHADE);
    draw_leg(&mut canvas, 16, 22, 28, WHITE_SHADE);
    draw_body(&mut canvas, 12, 21, 9, 6);
    draw_leg(&mut canvas, 10, 23, 28, WHITE);
    draw_leg(&mut canvas, 19, 23, 28, WHITE);

    draw_head(&mut canvas, 20, 13, blink, true);
    finish(canvas)
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let phase = phase % 4;
    let bob = if phase % 2 == 1 { -1 } else { 0 };
    let (back_far, back_near, front_far, front_near) = match phase {
        0 => ((1, 0), (-1, 0), (1, 0), (-1, 0)),
        1 => ((0, -1), (0, 0), (0, 0), (0, -1)),
        2 => ((-1, 0), (1, 0), (-1, 0), (1, 0)),
        _ => ((0, 0), (0, -1), (0, -1), (0, 0)),
    };

    let sway = if phase % 2 == 1 { -1 } else { 1 };
    let tail_points = [(4, 18 + bob), (3 + sway, 21 + bob), (3 + sway, 24 + bob)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 1, 2, WHITE_SHADE);
    }
    canvas.fill_ellipse(3 + sway, 26 + bob, 2, 2, COW_DARK);
    canvas.set(2 + sway, 26 + bob, COW_DARK_HI);

    draw_leg(
        &mut canvas,
        7 + back_far.0,
        22 + bob,
        28 + back_far.1,
        WHITE_SHADE,
    );
    draw_leg(
        &mut canvas,
        16 + front_far.0,
        22 + bob,
        28 + front_far.1,
        WHITE_SHADE,
    );
    draw_body(&mut canvas, 12, 21 + bob, 9, 6);
    draw_leg(
        &mut canvas,
        10 + back_near.0,
        23 + bob,
        28 + back_near.1,
        WHITE,
    );
    draw_leg(
        &mut canvas,
        19 + front_near.0,
        23 + bob,
        28 + front_near.1,
        WHITE,
    );
    draw_head(&mut canvas, 20, 13 + bob, false, true);
    finish(canvas)
}

fn sit(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let tail_points = [(8, 27), (5, 25), (4, 22), (6, 19)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 1, 2, WHITE_SHADE);
    }
    canvas.fill_ellipse(6, 18, 2, 2, COW_DARK);
    canvas.set(5, 18, COW_DARK_HI);

    canvas.fill_ellipse(10, 24, 5, 4, WHITE);
    canvas.fill_ellipse(8, 24, 2, 2, COW_DARK);
    canvas.fill_rect(9, 28, 11, 28, HOOF);

    canvas.fill_ellipse(13, 20, 6, 6, WHITE);
    canvas.fill_ellipse(11, 23, 4, 2, WHITE_SHADE);
    canvas.fill_ellipse(15, 20, 2, 2, COW_DARK);
    canvas.set(15, 20, COW_DARK_HI);
    draw_leg(&mut canvas, 15, 22, 28, WHITE);
    draw_leg(&mut canvas, 18, 22, 28, WHITE);
    draw_head(&mut canvas, 20, 11, blink, true);
    finish(canvas)
}

fn sleep(show_z: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let tail_points = [(7, 27), (4, 25), (3, 22)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 1, 2, WHITE_SHADE);
    }
    canvas.fill_ellipse(3, 21, 2, 2, COW_DARK);
    canvas.set(2, 21, COW_DARK_HI);

    canvas.fill_ellipse(14, 23, 10, 5, WHITE);
    canvas.fill_ellipse(11, 25, 5, 2, WHITE_SHADE);
    canvas.fill_ellipse(10, 22, 3, 2, COW_DARK);
    canvas.fill_ellipse(10, 22, 1, 1, COW_DARK_HI);
    canvas.fill_ellipse(18, 25, 2, 2, COW_DARK);
    canvas.fill_ellipse(9, 28, 2, 1, HOOF);
    canvas.fill_ellipse(13, 28, 2, 1, HOOF);

    draw_head(&mut canvas, 21, 22, true, false);
    if show_z {
        draw_sleep_z(&mut canvas, 6, 7);
    }
    finish(canvas)
}

fn dragged(sway: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let dx = if sway { 1 } else { -1 };

    let tail_points = [(22, 19), (25, 22), (26, 25)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x + dx, y, 1, 2, WHITE_SHADE);
    }
    canvas.fill_ellipse(26 + dx, 27, 2, 2, COW_DARK);

    draw_leg(&mut canvas, 12 + dx, 22, 28, WHITE_SHADE);
    draw_leg(&mut canvas, 20 + dx, 22, 28, WHITE_SHADE);
    canvas.fill_ellipse(16 + dx, 19, 6, 7, WHITE);
    canvas.fill_ellipse(14 + dx, 22, 4, 3, WHITE_SHADE);
    canvas.fill_ellipse(17 + dx, 18, 2, 2, COW_DARK);
    canvas.set(17 + dx, 18, COW_DARK_HI);
    canvas.fill_ellipse(14 + dx, 23, 2, 2, COW_DARK);
    draw_leg(&mut canvas, 15 + dx, 23, 30, WHITE);
    draw_leg(&mut canvas, 18 + dx, 23, 30, WHITE);

    draw_head(&mut canvas, 17 + dx, 10, false, true);
    finish(canvas)
}

fn falling(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let flip = phase % 2 == 1;
    let tail_points = if flip {
        [(6, 17), (3, 15), (2, 12)]
    } else {
        [(6, 16), (4, 13), (3, 10)]
    };
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 1, 2, WHITE_SHADE);
    }
    canvas.fill_ellipse(tail_points[2].0, tail_points[2].1 - 1, 2, 2, COW_DARK);

    let (back_a, back_b, front_a, front_b) = if flip {
        ((8, 24), (11, 27), (19, 27), (22, 25))
    } else {
        ((9, 26), (12, 28), (20, 26), (22, 23))
    };
    draw_leg(&mut canvas, back_a.0, back_a.1, 28, WHITE_SHADE);
    draw_leg(&mut canvas, front_a.0, front_a.1, 28, WHITE_SHADE);
    canvas.fill_ellipse(15, 20, 9, 5, WHITE);
    canvas.fill_ellipse(12, 22, 5, 3, WHITE_SHADE);
    canvas.fill_ellipse(12, 18, 3, 2, COW_DARK);
    canvas.fill_ellipse(12, 18, 1, 1, COW_DARK_HI);
    canvas.fill_ellipse(19, 21, 3, 2, COW_DARK);
    draw_leg(&mut canvas, back_b.0, back_b.1, 30, WHITE);
    draw_leg(&mut canvas, front_b.0, front_b.1, 30, WHITE);

    draw_head(&mut canvas, 21, 13, false, true);
    finish(canvas)
}
