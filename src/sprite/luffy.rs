use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(255, 205, 158, 255);
const SKIN_SHADOW: Rgba = Rgba::new(224, 158, 108, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 226, 188, 255);
const HAIR: Rgba = Rgba::new(54, 44, 50, 255);
const HAIR_LIGHT: Rgba = Rgba::new(80, 66, 74, 255);
const STRAW: Rgba = Rgba::new(240, 204, 112, 255);
const STRAW_LIGHT: Rgba = Rgba::new(252, 226, 152, 255);
const STRAW_DARK: Rgba = Rgba::new(202, 158, 74, 255);
const RED: Rgba = Rgba::new(214, 60, 54, 255);
const RED_DARK: Rgba = Rgba::new(166, 42, 44, 255);
const RED_LIGHT: Rgba = Rgba::new(238, 96, 78, 255);
const SHORTS: Rgba = Rgba::new(58, 110, 192, 255);
const SHORTS_DARK: Rgba = Rgba::new(38, 78, 146, 255);
const SHORTS_LIGHT: Rgba = Rgba::new(94, 148, 222, 255);
const SANDAL: Rgba = Rgba::new(150, 96, 58, 255);
const SANDAL_DARK: Rgba = Rgba::new(108, 66, 40, 255);
const MOUTH: Rgba = Rgba::new(110, 46, 44, 255);
const SCAR: Rgba = Rgba::new(154, 62, 56, 255);
const BLUSH: Rgba = Rgba::new(255, 170, 152, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => vec![idle(false), idle(true)],
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Sit => vec![sit(false), sit(true)],
        BehaviorState::Sleep => vec![sleep(false), sleep(true)],
        BehaviorState::Dragged => vec![dragged(false), dragged(true)],
        BehaviorState::Falling => (0..2).map(falling).collect(),
    }
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, blink: bool) {
    // Messy black hair peeking around the face and under the hat.
    canvas.fill_ellipse(cx, cy - 1, 10, 8, HAIR);
    canvas.fill_ellipse(cx - 6, cy - 8, 3, 2, HAIR);
    canvas.fill_ellipse(cx + 4, cy - 9, 3, 2, HAIR);
    // Ears.
    canvas.fill_ellipse(cx - 9, cy + 1, 1, 2, SKIN);
    canvas.fill_ellipse(cx + 9, cy + 1, 1, 2, SKIN);
    // Face.
    canvas.fill_ellipse(cx, cy + 1, 8, 7, SKIN);
    canvas.fill_ellipse(cx, cy + 4, 5, 3, SKIN_LIGHT);
    // Cheek blush.
    canvas.fill_rect(cx - 6, cy + 3, cx - 5, cy + 3, BLUSH);
    canvas.fill_rect(cx + 5, cy + 3, cx + 6, cy + 3, BLUSH);

    // Messy black locks framing the face and falling over the forehead.
    canvas.fill_triangle((cx - 3, cy - 4), (cx + 3, cy - 4), (cx, cy + 2), HAIR);
    canvas.fill_triangle((cx - 9, cy - 3), (cx - 6, cy - 3), (cx - 8, cy + 3), HAIR);
    canvas.fill_triangle((cx + 6, cy - 3), (cx + 9, cy - 3), (cx + 8, cy + 3), HAIR);
    canvas.fill_triangle((cx - 10, cy), (cx - 8, cy), (cx - 9, cy + 5), HAIR);
    canvas.fill_triangle((cx + 8, cy), (cx + 10, cy), (cx + 9, cy + 5), HAIR);
    canvas.fill_triangle((cx - 6, cy - 3), (cx - 4, cy - 3), (cx - 6, cy + 1), HAIR);
    canvas.fill_triangle((cx + 4, cy - 3), (cx + 6, cy - 3), (cx + 6, cy + 1), HAIR);
    canvas.set(cx - 5, cy - 2, HAIR_LIGHT);
    canvas.set(cx + 5, cy - 1, HAIR_LIGHT);

    // Eyes: Luffy has a big open expression; blink closes both.
    let eye_y = cy + 2;
    if blink {
        closed_eye(canvas, cx - 4, eye_y);
        closed_eye(canvas, cx + 4, eye_y);
    } else {
        open_eye(canvas, cx - 4, eye_y);
        open_eye(canvas, cx + 4, eye_y);
    }
    // Scar under his left eye (viewer's right).
    canvas.fill_rect(cx + 4, eye_y + 2, cx + 4, eye_y + 3, SCAR);
    canvas.set(cx + 3, eye_y + 2, SCAR);
    canvas.set(cx + 5, eye_y + 3, SCAR);

    // Big grin.
    canvas.fill_rect(cx - 5, cy + 6, cx + 5, cy + 7, MOUTH);
    canvas.fill_rect(cx - 4, cy + 6, cx + 4, cy + 6, HIGHLIGHT);
    canvas.set(cx - 5, cy + 5, MOUTH);
    canvas.set(cx + 5, cy + 5, MOUTH);
    canvas.set(cx, cy + 6, MOUTH);
    canvas.set(cx - 2, cy + 7, HIGHLIGHT);
    canvas.set(cx + 2, cy + 7, HIGHLIGHT);

    // Straw hat with a red band.
    canvas.fill_ellipse(cx, cy - 4, 12, 3, STRAW_DARK);
    canvas.fill_ellipse(cx, cy - 5, 12, 2, STRAW);
    canvas.fill_rect(cx - 11, cy - 5, cx - 8, cy - 5, STRAW_LIGHT);
    canvas.fill_ellipse(cx, cy - 8, 7, 4, STRAW);
    canvas.fill_ellipse(cx - 3, cy - 10, 3, 2, STRAW_LIGHT);
    canvas.fill_rect(cx - 6, cy - 6, cx + 6, cy - 6, RED);
    canvas.fill_rect(cx - 5, cy - 5, cx + 5, cy - 5, RED_DARK);
    canvas.set(cx + 5, cy - 6, RED_LIGHT);
}

fn draw_standing_body(
    canvas: &mut Canvas,
    bob: i32,
    left_arm_dy: i32,
    right_arm_dy: i32,
    left_leg: (i32, i32),
    right_leg: (i32, i32),
) {
    let cx = 16;

    // Bare torso.
    canvas.fill_ellipse(cx, 24 + bob, 6, 4, SKIN);
    canvas.fill_rect(cx - 2, 22 + bob, cx + 2, 26 + bob, SKIN);
    // Open red vest.
    canvas.fill_ellipse(cx - 5, 24 + bob, 2, 4, RED);
    canvas.fill_ellipse(cx + 5, 24 + bob, 2, 4, RED);
    canvas.fill_rect(cx - 7, 24 + bob, cx - 7, 26 + bob, RED_DARK);
    canvas.fill_rect(cx + 7, 24 + bob, cx + 7, 26 + bob, RED_DARK);
    canvas.fill_rect(cx - 5, 21 + bob, cx - 5, 23 + bob, RED_LIGHT);
    canvas.fill_rect(cx + 4, 21 + bob, cx + 4, 23 + bob, RED_LIGHT);
    // Collar.
    canvas.set(cx - 3, 21 + bob, RED_DARK);
    canvas.set(cx + 3, 21 + bob, RED_DARK);

    // Blue shorts.
    canvas.fill_rect(cx - 5, 27 + bob, cx + 5, 28 + bob, SHORTS);
    canvas.fill_rect(cx - 5, 28 + bob, cx - 1, 28 + bob, SHORTS);
    canvas.fill_rect(cx + 1, 28 + bob, cx + 5, 28 + bob, SHORTS);
    canvas.fill_rect(cx - 4, 27 + bob, cx - 2, 27 + bob, SHORTS_LIGHT);
    canvas.set(cx, 27 + bob, SHORTS_DARK);
    canvas.fill_rect(cx - 5, 28 + bob, cx - 5, 28 + bob, SHORTS_DARK);
    canvas.fill_rect(cx + 5, 28 + bob, cx + 5, 28 + bob, SHORTS_DARK);

    // Legs and sandals.
    let (ldx, ldy) = left_leg;
    let (rdx, rdy) = right_leg;
    canvas.fill_rect(
        cx - 4 + ldx,
        29 + bob + ldy,
        cx - 3 + ldx,
        29 + bob + ldy,
        SKIN,
    );
    canvas.fill_rect(
        cx + 2 + rdx,
        29 + bob + rdy,
        cx + 3 + rdx,
        29 + bob + rdy,
        SKIN,
    );
    canvas.fill_rect(
        cx - 5 + ldx,
        30 + bob + ldy,
        cx - 2 + ldx,
        30 + bob + ldy,
        SANDAL,
    );
    canvas.fill_rect(
        cx + 1 + rdx,
        30 + bob + rdy,
        cx + 4 + rdx,
        30 + bob + rdy,
        SANDAL,
    );
    canvas.set(cx - 5 + ldx, 30 + bob + ldy, SANDAL_DARK);
    canvas.set(cx + 4 + rdx, 30 + bob + rdy, SANDAL_DARK);

    // Dangling bare arms.
    let base_y = 24 + bob;
    canvas.fill_ellipse(cx - 8, base_y + left_arm_dy, 1, 3, SKIN_SHADOW);
    canvas.fill_ellipse(cx - 8, base_y + 3 + left_arm_dy, 1, 1, SKIN);
    canvas.fill_ellipse(cx + 8, base_y + right_arm_dy, 1, 3, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 8, base_y + 3 + right_arm_dy, 1, 1, SKIN);
}

fn idle(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    draw_standing_body(&mut canvas, 0, 0, 0, (0, 0), (0, 0));
    draw_head(&mut canvas, 16, 13, blink);
    finish(canvas)
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let (bob, left_arm, right_arm, left_leg, right_leg) = match phase % 4 {
        0 => (0, 1, -1, (-1, 0), (2, -1)),
        1 => (-1, -1, 1, (-2, -1), (1, 0)),
        2 => (0, 1, -1, (1, 0), (-2, -1)),
        _ => (-1, -1, 1, (2, -1), (-1, 0)),
    };
    draw_standing_body(&mut canvas, bob, left_arm, right_arm, left_leg, right_leg);
    draw_head(&mut canvas, 16, 13 + bob, false);
    finish(canvas)
}

fn sit(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let cx = 16;
    // Sitting torso, slightly lower.
    canvas.fill_ellipse(cx, 25, 6, 4, SKIN);
    canvas.fill_ellipse(cx - 5, 25, 2, 4, RED);
    canvas.fill_ellipse(cx + 5, 25, 2, 4, RED);
    canvas.fill_rect(cx - 7, 25, cx - 7, 27, RED_DARK);
    canvas.fill_rect(cx + 7, 25, cx + 7, 27, RED_DARK);
    canvas.set(cx - 3, 22, RED_DARK);
    canvas.set(cx + 3, 22, RED_DARK);
    // Shorts and bent legs stretched forward.
    canvas.fill_rect(cx - 6, 27, cx + 6, 29, SHORTS);
    canvas.fill_rect(cx - 6, 27, cx - 2, 27, SHORTS_LIGHT);
    canvas.set(cx, 28, SHORTS_DARK);
    canvas.fill_rect(cx - 6, 29, cx - 3, 29, SANDAL);
    canvas.fill_rect(cx + 3, 29, cx + 6, 29, SANDAL);
    canvas.set(cx - 6, 29, SANDAL_DARK);
    canvas.set(cx + 6, 29, SANDAL_DARK);
    // Arms resting at the knees.
    canvas.fill_ellipse(cx - 8, 26, 1, 3, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 8, 26, 1, 3, SKIN_SHADOW);
    canvas.fill_ellipse(cx - 7, 28, 1, 1, SKIN);
    canvas.fill_ellipse(cx + 7, 28, 1, 1, SKIN);
    draw_head(&mut canvas, cx, 14, blink);
    finish(canvas)
}

fn sleep(show_z: bool) -> Sprite {
    let mut canvas = circle_canvas();
    // Lying body to the right.
    canvas.fill_ellipse(20, 25, 7, 4, SKIN);
    canvas.fill_ellipse(20, 25, 7, 4, RED);
    canvas.fill_ellipse(20, 24, 3, 2, SKIN);
    canvas.fill_rect(23, 27, 29, 29, SHORTS);
    canvas.fill_rect(24, 27, 27, 27, SHORTS_LIGHT);
    canvas.fill_rect(28, 28, 30, 29, SANDAL);
    canvas.set(30, 29, SANDAL_DARK);
    canvas.fill_ellipse(17, 28, 2, 1, SKIN_SHADOW);
    draw_head(&mut canvas, 11, 18, true);
    if show_z {
        draw_sleep_z(&mut canvas, 26, 7);
    }
    finish(canvas)
}

fn dragged(sway: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let dx = if sway { 1 } else { -1 };
    let cx = 16 + dx;
    canvas.fill_ellipse(cx, 21, 6, 6, SKIN);
    canvas.fill_ellipse(cx - 5, 21, 2, 5, RED);
    canvas.fill_ellipse(cx + 5, 21, 2, 5, RED);
    canvas.fill_rect(cx - 7, 21, cx - 7, 24, RED_DARK);
    canvas.fill_rect(cx + 7, 21, cx + 7, 24, RED_DARK);
    canvas.set(cx - 3, 18, RED_DARK);
    canvas.set(cx + 3, 18, RED_DARK);
    canvas.fill_rect(cx - 5, 26, cx + 5, 28, SHORTS);
    canvas.fill_rect(cx - 5, 26, cx - 2, 26, SHORTS_LIGHT);
    canvas.set(cx, 27, SHORTS_DARK);
    canvas.fill_rect(cx - 4, 29, cx - 3, 30, SKIN);
    canvas.fill_rect(cx + 2, 29, cx + 3, 30, SKIN);
    canvas.fill_rect(cx - 5, 30, cx - 2, 30, SANDAL);
    canvas.fill_rect(cx + 1, 30, cx + 4, 30, SANDAL);
    canvas.fill_ellipse(cx - 8, 24, 1, 4, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 8, 24, 1, 4, SKIN_SHADOW);
    canvas.fill_ellipse(cx - 8, 28, 1, 1, SKIN);
    canvas.fill_ellipse(cx + 8, 28, 1, 1, SKIN);
    draw_head(&mut canvas, cx, 10, false);
    finish(canvas)
}

fn falling(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let cx = 16;
    let (left_arm, right_arm, left_leg, right_leg) = match phase % 2 {
        0 => ((-2, -4), (3, -1), (-1, -1), (1, 0)),
        _ => ((-1, -1), (2, -4), (-1, 0), (1, -1)),
    };
    canvas.fill_ellipse(cx, 22, 6, 4, SKIN);
    canvas.fill_ellipse(cx - 5, 22, 2, 4, RED);
    canvas.fill_ellipse(cx + 5, 22, 2, 4, RED);
    canvas.fill_rect(cx - 7, 22, cx - 7, 24, RED_DARK);
    canvas.fill_rect(cx + 7, 22, cx + 7, 24, RED_DARK);
    canvas.set(cx - 3, 19, RED_DARK);
    canvas.set(cx + 3, 19, RED_DARK);
    canvas.fill_rect(cx - 5, 25, cx + 5, 27, SHORTS);
    canvas.fill_rect(cx - 4, 25, cx - 2, 25, SHORTS_LIGHT);
    canvas.set(cx, 26, SHORTS_DARK);
    let (ldx, ldy) = left_leg;
    let (rdx, rdy) = right_leg;
    canvas.fill_rect(cx - 4 + ldx, 28 + ldy, cx - 3 + ldx, 29 + ldy, SKIN);
    canvas.fill_rect(cx + 2 + rdx, 28 + rdy, cx + 3 + rdx, 29 + rdy, SKIN);
    canvas.fill_rect(cx - 5 + ldx, 30 + ldy, cx - 2 + ldx, 30 + ldy, SANDAL);
    canvas.fill_rect(cx + 1 + rdx, 30 + rdy, cx + 4 + rdx, 30 + rdy, SANDAL);
    let (lax, lay) = left_arm;
    let (rax, ray) = right_arm;
    canvas.fill_ellipse(cx - 8 + lax, 22 + lay, 1, 4, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 8 + rax, 22 + ray, 1, 4, SKIN_SHADOW);
    canvas.fill_ellipse(cx - 8 + lax, 26 + lay, 1, 1, SKIN);
    canvas.fill_ellipse(cx + 8 + rax, 26 + ray, 1, 1, SKIN);
    draw_head(&mut canvas, cx, 11, false);
    finish(canvas)
}
