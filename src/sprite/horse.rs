use super::*;
use crate::behavior::BehaviorState;

const BODY: Rgba = Rgba::new(176, 112, 76, 255);
const BODY_DARK: Rgba = Rgba::new(128, 76, 54, 255);
const BODY_LIGHT: Rgba = Rgba::new(216, 154, 110, 255);
const MANE: Rgba = Rgba::new(74, 48, 46, 255);
const MANE_LIGHT: Rgba = Rgba::new(118, 78, 68, 255);
const MUZZLE: Rgba = Rgba::new(246, 224, 198, 255);
const MUZZLE_DARK: Rgba = Rgba::new(214, 178, 152, 255);
const HOOF: Rgba = Rgba::new(66, 54, 60, 255);
const GRASS: Rgba = Rgba::new(108, 184, 88, 255);
const GRASS_DARK: Rgba = Rgba::new(70, 138, 66, 255);
const GRASS_LIGHT: Rgba = Rgba::new(163, 220, 120, 255);
const MOUTH: Rgba = Rgba::new(112, 60, 58, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => vec![idle(false), idle(true)],
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Sit => vec![sit(false), sit(true)],
        BehaviorState::Graze => (0..5).map(graze).collect(),
        BehaviorState::Dragged => vec![dragged(false), dragged(true)],
        BehaviorState::Falling => (0..2).map(falling).collect(),
        _ => Vec::new(),
    }
}

fn draw_leg(canvas: &mut Canvas, x: i32, top: i32, hoof_y: i32, color: Rgba, sock: bool) {
    canvas.fill_rect(x - 1, top, x + 1, hoof_y - 2, color);
    if sock {
        canvas.fill_rect(x - 1, hoof_y - 2, x + 1, hoof_y - 2, MUZZLE);
    }
    canvas.fill_rect(x - 1, hoof_y - 1, x + 1, hoof_y, HOOF);
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, blink: bool) {
    for ear_x in [cx - 2, cx + 2] {
        canvas.fill_triangle_peak(ear_x, cy - 7, 4, 2, BODY);
        canvas.set(ear_x, cy - 5, PINK);
    }

    canvas.fill_ellipse(cx, cy, 4, 4, BODY);
    canvas.fill_ellipse(cx - 1, cy - 2, 2, 1, BODY_LIGHT);
    canvas.fill_rect(cx + 1, cy - 3, cx + 1, cy - 2, MUZZLE);

    let muzzle_x = cx + 3;
    let muzzle_y = cy + 4;
    canvas.fill_ellipse(muzzle_x, muzzle_y, 3, 2, MUZZLE);
    canvas.fill_ellipse(muzzle_x, muzzle_y + 1, 2, 1, MUZZLE_DARK);
    canvas.fill_rect(muzzle_x - 1, muzzle_y, muzzle_x - 1, muzzle_y + 1, OUTLINE);
    canvas.fill_rect(
        muzzle_x - 2,
        muzzle_y + 2,
        muzzle_x,
        muzzle_y + 2,
        MUZZLE_DARK,
    );

    if blink {
        closed_eye(canvas, cx, cy - 1);
    } else {
        open_eye(canvas, cx, cy - 1);
    }
}

fn draw_tail(canvas: &mut Canvas, dx: i32, dy: i32, wave: bool) {
    let tip_dx = if wave { -1 } else { 0 };
    let points = [(4, 17), (3, 20), (2, 23), (3 + tip_dx, 26)];
    for &(x, y) in &points {
        canvas.fill_ellipse(x + dx, y + dy, 2, 2, MANE);
    }
    canvas.fill_ellipse(4 + dx, 18 + dy, 1, 1, MANE_LIGHT);
    canvas.fill_ellipse(3 + dx, 22 + dy, 1, 1, MANE_LIGHT);
    canvas.fill_ellipse(3 + tip_dx + dx, 26 + dy, 1, 1, MANE_LIGHT);
}

fn draw_mane(canvas: &mut Canvas, top_x: i32, top_y: i32, lean: i32) {
    let points = [
        (top_x, top_y),
        (top_x + lean, top_y + 3),
        (top_x + lean * 2, top_y + 6),
        (top_x + lean * 2, top_y + 9),
    ];
    for &(x, y) in &points {
        canvas.fill_ellipse(x, y, 2, 2, MANE);
    }
    canvas.fill_ellipse(top_x, top_y, 1, 1, MANE_LIGHT);
    canvas.fill_ellipse(top_x + lean * 2, top_y + 7, 1, 1, MANE_LIGHT);
}

fn draw_body(canvas: &mut Canvas, cx: i32, cy: i32) {
    canvas.fill_ellipse(cx, cy, 9, 5, BODY);
    canvas.fill_ellipse(cx - 2, cy - 2, 4, 2, BODY_LIGHT);
    canvas.fill_ellipse(cx - 1, cy + 3, 5, 2, BODY_DARK);
}

fn idle(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    draw_tail(&mut canvas, 0, 0, false);
    draw_leg(&mut canvas, 8, 21, 29, BODY_DARK, false);
    draw_leg(&mut canvas, 18, 21, 29, BODY_DARK, false);
    draw_body(&mut canvas, 12, 20);
    draw_leg(&mut canvas, 11, 22, 29, BODY, true);
    draw_leg(&mut canvas, 20, 22, 29, BODY, false);

    canvas.fill_ellipse(20, 16, 3, 5, BODY);
    canvas.fill_ellipse(19, 17, 1, 3, BODY_DARK);
    draw_mane(&mut canvas, 18, 6, -1);
    draw_head(&mut canvas, 23, 11, blink);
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
    draw_tail(&mut canvas, 0, bob, phase % 2 == 1);
    draw_leg(
        &mut canvas,
        8 + back_far.0,
        21 + bob,
        29 + back_far.1,
        BODY_DARK,
        false,
    );
    draw_leg(
        &mut canvas,
        18 + front_far.0,
        21 + bob,
        29 + front_far.1,
        BODY_DARK,
        false,
    );
    draw_body(&mut canvas, 12, 20 + bob);
    draw_leg(
        &mut canvas,
        11 + back_near.0,
        22 + bob,
        29 + back_near.1,
        BODY,
        true,
    );
    draw_leg(
        &mut canvas,
        20 + front_near.0,
        22 + bob,
        29 + front_near.1,
        BODY,
        false,
    );

    canvas.fill_ellipse(20, 16 + bob, 3, 5, BODY);
    canvas.fill_ellipse(19, 17 + bob, 1, 3, BODY_DARK);
    draw_mane(&mut canvas, 18, 6 + bob, -1);
    draw_head(&mut canvas, 23, 11 + bob, false);
    finish(canvas)
}

fn sit(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let tail_points = [(6, 27), (3, 25), (3, 22), (5, 19)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 2, 2, MANE);
    }
    canvas.fill_ellipse(5, 19, 1, 1, MANE_LIGHT);
    canvas.fill_ellipse(3, 22, 1, 1, MANE_LIGHT);

    canvas.fill_ellipse(10, 24, 5, 5, BODY_DARK);
    canvas.fill_ellipse(13, 20, 6, 7, BODY);
    canvas.fill_ellipse(11, 18, 3, 3, BODY_LIGHT);
    canvas.fill_ellipse(10, 26, 3, 2, BODY_DARK);
    canvas.fill_rect(9, 28, 11, 29, HOOF);
    draw_leg(&mut canvas, 15, 21, 29, BODY, true);
    draw_leg(&mut canvas, 18, 21, 29, BODY, false);

    canvas.fill_ellipse(18, 16, 3, 5, BODY);
    canvas.fill_ellipse(17, 17, 1, 3, BODY_DARK);
    draw_mane(&mut canvas, 16, 7, -1);
    draw_head(&mut canvas, 21, 10, blink);
    finish(canvas)
}

fn draw_grass(canvas: &mut Canvas, x: i32, base_y: i32, height: i32) {
    canvas.fill_rect(x, base_y - height, x, base_y, GRASS);
    canvas.fill_rect(x - 2, base_y - height + 1, x - 2, base_y, GRASS_DARK);
    canvas.fill_rect(x + 2, base_y - height + 2, x + 2, base_y, GRASS_LIGHT);
    canvas.set(x, base_y - height, GRASS_LIGHT);
    canvas.set(x - 1, base_y, GRASS_DARK);
    canvas.set(x + 1, base_y, GRASS_DARK);
    canvas.set(x + 2, base_y - height + 2, GRASS);
}

fn graze(index: usize) -> Sprite {
    let mut canvas = circle_canvas();
    // (head dy, chew phase, tail wave)
    let spec = [
        (0, 0, false),
        (0, 1, true),
        (1, 0, false),
        (0, 2, true),
        (0, 1, false),
    ];
    let (head_dy, chew, wave) = spec[index % 5];

    draw_tail(&mut canvas, 0, 0, wave);
    draw_leg(&mut canvas, 8, 21, 29, BODY_DARK, false);
    draw_leg(&mut canvas, 18, 21, 29, BODY_DARK, false);
    draw_body(&mut canvas, 12, 20);
    draw_leg(&mut canvas, 11, 22, 29, BODY, true);
    draw_leg(&mut canvas, 20, 22, 29, BODY, false);

    // Neck drops to the grass with the head and mane hanging down.
    canvas.fill_ellipse(20, 20, 3, 5, BODY);
    canvas.fill_ellipse(19, 21, 1, 4, BODY_DARK);
    for (x, y) in [(16, 17), (15, 19), (15, 22), (16, 25)] {
        canvas.fill_ellipse(x, y, 2, 2, MANE);
    }
    canvas.fill_ellipse(16, 17, 1, 1, MANE_LIGHT);
    canvas.fill_ellipse(15, 22, 1, 1, MANE_LIGHT);
    draw_graze_head(&mut canvas, 23, 23 + head_dy, chew);
    // Grass tufts at the hooves, in front of them and of the muzzle.
    draw_grass(&mut canvas, 8, 29, 4);
    draw_grass(&mut canvas, 23, 29, 5);
    draw_grass(&mut canvas, 28, 29, 3);
    finish(canvas)
}

fn draw_graze_head(canvas: &mut Canvas, cx: i32, cy: i32, chew: i32) {
    for ear_x in [cx - 2, cx + 2] {
        canvas.fill_triangle_peak(ear_x, cy - 7, 4, 2, BODY);
        canvas.set(ear_x, cy - 5, PINK);
    }
    canvas.fill_ellipse(cx, cy, 4, 4, BODY);
    canvas.fill_ellipse(cx - 1, cy - 2, 2, 1, BODY_LIGHT);
    canvas.fill_rect(cx + 1, cy - 3, cx + 1, cy - 2, MUZZLE);
    open_eye(canvas, cx, cy - 1);

    let muzzle_x = cx + 3;
    let muzzle_y = cy + 4;
    canvas.fill_ellipse(muzzle_x, muzzle_y, 3, 2, MUZZLE);
    canvas.fill_ellipse(muzzle_x, muzzle_y + 1, 2, 1, MUZZLE_DARK);
    canvas.fill_rect(muzzle_x - 1, muzzle_y, muzzle_x - 1, muzzle_y + 1, OUTLINE);
    if chew == 0 {
        canvas.fill_rect(
            muzzle_x - 2,
            muzzle_y + 1,
            muzzle_x,
            muzzle_y + 1,
            MUZZLE_DARK,
        );
    } else {
        // Chewing: the mouth opens inside the muzzle and a grass blade moves.
        canvas.fill_rect(
            muzzle_x - 2,
            muzzle_y + 1,
            muzzle_x,
            muzzle_y + 1,
            MUZZLE_DARK,
        );
        canvas.set(muzzle_x - 2, muzzle_y + 1 + chew, MOUTH);
        canvas.set(muzzle_x - 1, muzzle_y + 1 + chew, MOUTH);
        canvas.set(muzzle_x - 3, muzzle_y + 1 + chew, GRASS);
        canvas.set(muzzle_x - 4, muzzle_y + chew, GRASS_DARK);
    }
}

fn dragged(sway: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let dx = if sway { 1 } else { -1 };

    let tail_points = [(22, 19), (25, 22), (26, 25), (25, 27)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x + dx, y, 2, 2, MANE);
    }
    canvas.fill_ellipse(25 + dx, 27, 1, 1, MANE_LIGHT);
    canvas.fill_ellipse(25 + dx, 22, 1, 1, MANE_LIGHT);

    canvas.fill_ellipse(16 + dx, 19, 5, 7, BODY);
    canvas.fill_ellipse(16 + dx, 21, 2, 4, BODY_DARK);
    canvas.fill_ellipse(15 + dx, 17, 2, 2, BODY_LIGHT);
    draw_leg(&mut canvas, 12 + dx, 23, 29, BODY_DARK, false);
    draw_leg(&mut canvas, 20 + dx, 23, 29, BODY_DARK, false);
    draw_leg(&mut canvas, 15 + dx, 24, 30, BODY, true);
    draw_leg(&mut canvas, 18 + dx, 24, 30, BODY, false);

    canvas.fill_ellipse(17 + dx, 12, 2, 4, BODY);
    draw_mane(&mut canvas, 15 + dx, 8, -1);
    draw_head(&mut canvas, 19 + dx, 8, false);
    finish(canvas)
}

fn falling(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let flip = phase % 2 == 1;
    let tail_points = if flip {
        [(6, 17), (3, 15), (2, 12), (3, 10)]
    } else {
        [(6, 16), (3, 13), (2, 10), (3, 8)]
    };
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 2, 2, MANE);
    }
    canvas.fill_ellipse(tail_points[2].0, tail_points[2].1, 1, 1, MANE_LIGHT);

    let (back_a, back_b, front_a, front_b) = if flip {
        ((8, 23), (11, 26), (19, 26), (22, 23))
    } else {
        ((9, 25), (12, 27), (20, 25), (22, 22))
    };
    draw_leg(&mut canvas, back_a.0, back_a.1, 28, BODY_DARK, false);
    draw_leg(&mut canvas, front_a.0, front_a.1, 28, BODY_DARK, false);
    draw_body(&mut canvas, 15, 20);
    draw_leg(&mut canvas, back_b.0, back_b.1, 30, BODY, true);
    draw_leg(&mut canvas, front_b.0, front_b.1, 30, BODY, false);

    canvas.fill_ellipse(22, 15, 3, 4, BODY);
    canvas.fill_ellipse(21, 16, 1, 3, BODY_DARK);
    draw_mane(&mut canvas, 20, 9, -1);
    draw_head(&mut canvas, 23, 12, false);
    finish(canvas)
}
