use super::*;
use crate::behavior::BehaviorState;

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

fn draw_tail(canvas: &mut Canvas, dx: i32, dy: i32) {
    let tail_points = [(22, 25), (25, 23), (27, 20), (27, 17), (25, 14)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x + dx, y + dy, 2, 2, ORANGE_DARK);
    }
    let stripes = [(24, 22), (27, 18), (26, 15)];
    canvas.fill_ellipse(25 + dx, 14 + dy, 1, 1, ORANGE_LIGHT);
    for &(x, y) in &stripes {
        canvas.set(x + dx, y + dy, ORANGE);
    }
}

fn draw_paw(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.fill_ellipse(x, y, 2, 1, CREAM);
    canvas.set(x, y, PINK);
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, blink: bool) {
    for ear_x in [cx - 7, cx + 7] {
        canvas.fill_triangle_peak(ear_x, cy - 9, 7, 3, ORANGE);
        canvas.fill_ellipse(ear_x, cy - 5, 1, 2, PINK);
    }

    canvas.fill_ellipse(cx, cy, 9, 7, ORANGE);
    canvas.fill_ellipse(cx - 4, cy - 4, 3, 1, ORANGE_LIGHT);
    // Forehead stripes (kept off the centre pixel used by pixel art tests).
    canvas.fill_rect(cx - 3, cy - 6, cx - 3, cy - 5, ORANGE_DARK);
    canvas.fill_rect(cx - 1, cy - 6, cx - 1, cy - 5, ORANGE_DARK);
    canvas.fill_rect(cx + 2, cy - 6, cx + 2, cy - 5, ORANGE_DARK);

    canvas.fill_ellipse(cx, cy + 4, 4, 3, CREAM_SHADOW);
    canvas.fill_ellipse(cx, cy + 4, 3, 2, CREAM);

    if blink {
        canvas.fill_rect(cx - 6, cy, cx - 3, cy, EYE);
        canvas.fill_rect(cx + 2, cy, cx + 5, cy, EYE);
    } else {
        canvas.fill_ellipse(cx - 4, cy - 1, 2, 2, EYE);
        canvas.fill_ellipse(cx + 4, cy - 1, 2, 2, EYE);
        canvas.set(cx - 5, cy - 2, HIGHLIGHT);
        canvas.set(cx + 3, cy - 2, HIGHLIGHT);
    }

    canvas.fill_rect(cx - 1, cy + 2, cx, cy + 2, PINK);
    canvas.fill_rect(cx - 1, cy + 4, cx + 1, cy + 4, EYE);
    // Cheek tufts.
    canvas.fill_triangle_peak(cx - 9, cy + 2, 3, 2, ORANGE);
    canvas.fill_triangle_peak(cx + 9, cy + 2, 3, 2, ORANGE);
}

fn draw_body(canvas: &mut Canvas, cy: i32) {
    canvas.fill_ellipse(16, cy, 7, 7, ORANGE);
    canvas.fill_ellipse(20, cy + 2, 4, 5, ORANGE_DARK);
    canvas.fill_ellipse(16, cy + 1, 4, 5, CREAM);
    // Back stripes.
    canvas.fill_rect(10, cy - 2, 11, cy - 1, ORANGE_DARK);
    canvas.fill_rect(9, cy + 2, 10, cy + 3, ORANGE_DARK);
}

fn idle(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    draw_tail(&mut canvas, 0, 0);
    draw_body(&mut canvas, 22);
    draw_paw(&mut canvas, 12, 28);
    draw_paw(&mut canvas, 20, 28);
    draw_head(&mut canvas, 16, 12, blink);
    finish(canvas)
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let (bob, left_paw, right_paw): (i32, (i32, i32), (i32, i32)) = match phase % 4 {
        0 => (0, (-1, 0), (2, -2)),
        1 => (-1, (-2, -1), (1, 0)),
        2 => (0, (1, -2), (-2, 0)),
        _ => (-1, (2, -1), (-1, 0)),
    };
    draw_tail(&mut canvas, 0, bob);
    draw_body(&mut canvas, 22 + bob);
    draw_paw(&mut canvas, 12 + left_paw.0, 28 + bob + left_paw.1);
    draw_paw(&mut canvas, 20 + right_paw.0, 28 + bob + right_paw.1);
    draw_head(&mut canvas, 16, 12 + bob, false);
    finish(canvas)
}

fn sit(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let tail_points = [(22, 27), (25, 26), (27, 23), (27, 20)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 2, 2, ORANGE_DARK);
    }
    canvas.fill_ellipse(27, 20, 1, 1, ORANGE_LIGHT);

    canvas.fill_ellipse(16, 23, 7, 6, ORANGE);
    canvas.fill_ellipse(19, 24, 4, 5, ORANGE_DARK);
    canvas.fill_ellipse(16, 23, 4, 5, CREAM);
    draw_paw(&mut canvas, 12, 28);
    draw_paw(&mut canvas, 20, 28);
    draw_head(&mut canvas, 16, 11, blink);
    finish(canvas)
}

fn sleep(show_z: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let tail_points = [(24, 23), (27, 25), (26, 28), (22, 28)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 2, 2, ORANGE_DARK);
    }
    canvas.fill_ellipse(27, 25, 1, 1, ORANGE_LIGHT);

    canvas.fill_ellipse(18, 24, 9, 5, ORANGE);
    canvas.fill_ellipse(22, 26, 5, 4, ORANGE_DARK);
    canvas.fill_ellipse(15, 25, 5, 3, CREAM);
    draw_head(&mut canvas, 11, 20, true);

    if show_z {
        draw_sleep_z(&mut canvas, 26, 7);
    }
    finish(canvas)
}

fn dragged(sway: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let dx = if sway { 1 } else { -1 };

    let tail_points = [(22, 20), (26, 22), (28, 25), (27, 28)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x + dx, y, 2, 2, ORANGE_DARK);
    }
    canvas.fill_ellipse(27 + dx, 28, 1, 1, ORANGE_LIGHT);

    canvas.fill_ellipse(16, 19, 6, 8, ORANGE);
    canvas.fill_ellipse(19, 21, 3, 6, ORANGE_DARK);
    canvas.fill_ellipse(16, 19, 3, 6, CREAM);
    draw_paw(&mut canvas, 12 + dx, 29);
    draw_paw(&mut canvas, 20 + dx, 29);
    draw_head(&mut canvas, 16, 9, false);
    finish(canvas)
}

fn falling(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let (left_paw, right_paw): ((i32, i32), (i32, i32)) = match phase % 2 {
        0 => ((10, 24), (22, 26)),
        _ => ((11, 26), (21, 24)),
    };

    let tail_points = [(22, 22), (25, 19), (27, 15), (27, 12)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 2, 2, ORANGE_DARK);
    }
    canvas.fill_ellipse(27, 12, 1, 1, ORANGE_LIGHT);

    canvas.fill_ellipse(16, 20, 7, 7, ORANGE);
    canvas.fill_ellipse(20, 22, 4, 5, ORANGE_DARK);
    canvas.fill_ellipse(16, 21, 4, 5, CREAM);
    draw_paw(&mut canvas, left_paw.0, left_paw.1);
    draw_paw(&mut canvas, right_paw.0, right_paw.1);
    draw_head(&mut canvas, 16, 11, false);
    finish(canvas)
}
