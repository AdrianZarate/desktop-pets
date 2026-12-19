use super::*;
use crate::behavior::BehaviorState;

const BODY: Rgba = Rgba::new(255, 242, 204, 255);
const BODY_LIGHT: Rgba = Rgba::new(255, 252, 236, 255);
const BODY_SHADE: Rgba = Rgba::new(238, 200, 124, 255);
const WING: Rgba = Rgba::new(244, 214, 150, 255);
const COMB: Rgba = Rgba::new(232, 74, 78, 255);
const COMB_DARK: Rgba = Rgba::new(188, 48, 58, 255);
const BEAK: Rgba = Rgba::new(255, 170, 66, 255);
const BEAK_DARK: Rgba = Rgba::new(224, 124, 40, 255);
const LEG: Rgba = Rgba::new(250, 156, 58, 255);
const LEG_DARK: Rgba = Rgba::new(216, 116, 36, 255);
const BLUSH: Rgba = Rgba::new(255, 186, 188, 255);
const CORN: Rgba = Rgba::new(255, 214, 82, 255);
const CORN_LIGHT: Rgba = Rgba::new(255, 240, 160, 255);
const CORN_DARK: Rgba = Rgba::new(214, 158, 40, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => vec![idle(false), idle(true)],
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Sit => vec![sit(false), sit(true)],
        BehaviorState::PeckCorn => (0..5).map(peck_corn).collect(),
        BehaviorState::Dragged => vec![dragged(false), dragged(true)],
        BehaviorState::Falling => (0..2).map(falling).collect(),
        _ => Vec::new(),
    }
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, blink: bool) {
    for (dx, dy) in [(-3, -6), (0, -7), (3, -6)] {
        canvas.fill_ellipse(cx + dx, cy + dy, 2, 2, COMB);
        canvas.set(cx + dx, cy + dy + 1, COMB_DARK);
    }

    canvas.fill_ellipse(cx, cy, 5, 5, BODY);
    canvas.fill_ellipse(cx - 1, cy - 2, 3, 2, BODY_LIGHT);
    canvas.fill_ellipse(cx - 3, cy + 2, 2, 2, BODY_SHADE);

    if blink {
        closed_eye(canvas, cx + 2, cy - 1);
    } else {
        open_eye(canvas, cx + 2, cy - 1);
    }
    canvas.fill_rect(cx + 1, cy + 2, cx + 2, cy + 2, BLUSH);

    canvas.fill_triangle((cx + 4, cy - 1), (cx + 4, cy + 1), (cx + 8, cy), BEAK);
    canvas.fill_rect(cx + 5, cy + 1, cx + 6, cy + 1, BEAK_DARK);
    canvas.fill_ellipse(cx + 3, cy + 4, 2, 2, COMB);
    canvas.set(cx + 3, cy + 4, COMB_DARK);
}

fn draw_tail(canvas: &mut Canvas, dx: i32, dy: i32, droop: bool) {
    let points = if droop {
        [(6, 21), (3, 20), (2, 23)]
    } else {
        [(6, 17), (4, 14), (3, 11)]
    };
    for (index, &(x, y)) in points.iter().enumerate() {
        let color = if index == 1 { BODY } else { BODY_SHADE };
        canvas.fill_ellipse(x + dx, y + dy, 2, 2, color);
    }
    canvas.fill_ellipse(points[2].0 + dx, points[2].1 + dy, 1, 1, BODY_LIGHT);
    canvas.fill_ellipse(6 + dx, 20 + dy, 2, 2, BODY);
}

fn draw_body(canvas: &mut Canvas, cx: i32, cy: i32) {
    canvas.fill_ellipse(cx, cy, 7, 7, BODY);
    canvas.fill_ellipse(cx - 2, cy - 3, 4, 3, BODY_LIGHT);
    canvas.fill_ellipse(cx + 2, cy + 4, 4, 2, BODY_SHADE);
    canvas.fill_ellipse(cx - 1, cy + 1, 4, 3, WING);
    canvas.fill_ellipse(cx - 2, cy, 2, 1, BODY_LIGHT);
    canvas.fill_rect(cx - 2, cy + 3, cx + 1, cy + 3, BODY_SHADE);
}

fn draw_leg(canvas: &mut Canvas, x: i32, top: i32, foot_y: i32, dx: i32, lifted: bool) {
    let foot_y = if lifted { foot_y - 1 } else { foot_y };
    canvas.fill_rect(x + dx, top, x + dx, foot_y - 1, LEG);
    canvas.set(x + dx, foot_y - 1, LEG_DARK);
    canvas.fill_rect(x + dx - 2, foot_y, x + dx + 2, foot_y, LEG);
    canvas.set(x + dx, foot_y, LEG_DARK);
}

fn idle(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    draw_tail(&mut canvas, 0, 0, false);
    draw_body(&mut canvas, 13, 20);
    draw_leg(&mut canvas, 11, 25, 29, 0, false);
    draw_leg(&mut canvas, 16, 25, 29, 0, false);
    draw_head(&mut canvas, 21, 11, blink);
    finish(canvas)
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let phase = phase % 4;
    let bob = if phase % 2 == 1 { -1 } else { 0 };
    let (left_dx, left_lift, right_dx, right_lift) = match phase {
        0 => (1, false, -1, false),
        1 => (0, true, 0, false),
        2 => (-1, false, 1, false),
        _ => (0, false, 0, true),
    };
    draw_tail(&mut canvas, 0, bob, false);
    draw_body(&mut canvas, 13, 20 + bob);
    draw_leg(&mut canvas, 11, 25 + bob, 29, left_dx, left_lift);
    draw_leg(&mut canvas, 16, 25 + bob, 29, right_dx, right_lift);
    draw_head(&mut canvas, 21, 11 + bob, false);
    finish(canvas)
}

fn sit(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    draw_tail(&mut canvas, 0, 2, true);
    canvas.fill_ellipse(13, 23, 8, 5, BODY);
    canvas.fill_ellipse(11, 21, 4, 2, BODY_LIGHT);
    canvas.fill_ellipse(15, 26, 4, 2, BODY_SHADE);
    canvas.fill_ellipse(12, 24, 4, 3, WING);
    canvas.fill_ellipse(11, 23, 2, 1, BODY_LIGHT);
    // Feet tucked forward on the ground.
    canvas.fill_rect(17, 27, 20, 27, LEG);
    canvas.set(19, 27, LEG_DARK);
    canvas.fill_rect(12, 27, 15, 27, LEG);
    canvas.set(13, 27, LEG_DARK);
    // Short neck: body-coloured pixels that rise out of the body and overlap
    // it, so the head drawn on top stays joined with no outline seam.
    canvas.fill_ellipse(19, 19, 3, 4, BODY);
    canvas.fill_ellipse(18, 20, 2, 2, BODY_LIGHT);
    draw_head(&mut canvas, 20, 12, blink);
    finish(canvas)
}

fn draw_kernel(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.fill_rect(x, y, x + 1, y, CORN);
    canvas.set(x, y, CORN_LIGHT);
    canvas.set(x, y + 1, CORN);
    canvas.set(x + 1, y + 1, CORN_DARK);
}

fn peck_corn(index: usize) -> Sprite {
    let mut canvas = circle_canvas();
    // (head cx, head cy, body bob, tail droop, kernels still on the ground)
    let spec = [
        (21, 13, 0, false, 4),
        (22, 17, 0, false, 4),
        (23, 21, 1, true, 3),
        (23, 24, 1, true, 3),
        (21, 16, -1, false, 3),
    ];
    let (head_x, head_y, bob, droop, kernels) = spec[index % 5];
    draw_tail(&mut canvas, 0, bob, droop);
    draw_body(&mut canvas, 13, 20 + bob);
    draw_leg(&mut canvas, 11, 25 + bob, 29, 0, false);
    draw_leg(&mut canvas, 16, 25 + bob, 29, 0, false);
    // Yellow corn kernels scattered on the ground in front of the chicken.
    let spots = [(19, 29), (23, 29), (27, 29), (25, 30)];
    for &(x, y) in spots.iter().take(kernels) {
        draw_kernel(&mut canvas, x, y);
    }
    draw_head(&mut canvas, head_x, head_y, false);
    finish(canvas)
}

fn dragged(sway: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let dx = if sway { 1 } else { -1 };

    let tail_points = [(7, 17), (4, 15), (3, 12)];
    for (index, &(x, y)) in tail_points.iter().enumerate() {
        let color = if index == 1 { BODY } else { BODY_SHADE };
        canvas.fill_ellipse(x + dx, y, 2, 2, color);
    }
    canvas.fill_ellipse(3 + dx, 12, 1, 1, BODY_LIGHT);

    canvas.fill_ellipse(15 + dx, 19, 6, 7, BODY);
    canvas.fill_ellipse(13 + dx, 16, 3, 3, BODY_LIGHT);
    canvas.fill_ellipse(16 + dx, 23, 3, 2, BODY_SHADE);
    canvas.fill_ellipse(12 + dx, 18, 4, 2, WING);
    canvas.fill_ellipse(13 + dx, 23, 4, 2, WING);
    canvas.fill_ellipse(12 + dx, 22, 2, 1, BODY_LIGHT);

    draw_leg(&mut canvas, 13, 24, 29, dx, false);
    draw_leg(&mut canvas, 18, 24, 29, dx, true);
    draw_head(&mut canvas, 18 + dx, 9, false);
    finish(canvas)
}

fn falling(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let flip = phase % 2 == 1;

    let tail_points = if flip {
        [(6, 18), (3, 17), (2, 14)]
    } else {
        [(6, 17), (3, 15), (2, 12)]
    };
    for (index, &(x, y)) in tail_points.iter().enumerate() {
        let color = if index == 1 { BODY } else { BODY_SHADE };
        canvas.fill_ellipse(x, y, 2, 2, color);
    }
    canvas.fill_ellipse(tail_points[2].0, tail_points[2].1, 1, 1, BODY_LIGHT);

    canvas.fill_ellipse(14, 20, 7, 6, BODY);
    canvas.fill_ellipse(12, 17, 3, 2, BODY_LIGHT);
    canvas.fill_ellipse(15, 24, 4, 2, BODY_SHADE);
    if flip {
        canvas.fill_ellipse(9, 22, 4, 2, WING);
        canvas.fill_ellipse(8, 16, 3, 2, BODY_SHADE);
    } else {
        canvas.fill_ellipse(9, 16, 4, 2, WING);
        canvas.fill_ellipse(8, 22, 3, 2, BODY_SHADE);
    }
    canvas.fill_ellipse(10, 20, 2, 1, BODY_LIGHT);

    let (left_foot, right_foot) = if flip { (28, 26) } else { (27, 28) };
    draw_leg(&mut canvas, 11, 24, left_foot, 0, false);
    draw_leg(&mut canvas, 17, 24, right_foot, 0, false);
    draw_head(&mut canvas, 21, 12, false);
    finish(canvas)
}
