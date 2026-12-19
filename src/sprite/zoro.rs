use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(246, 200, 152, 255);
const SKIN_SHADOW: Rgba = Rgba::new(210, 150, 104, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 224, 186, 255);
const HAIR: Rgba = Rgba::new(84, 168, 92, 255);
const HAIR_DARK: Rgba = Rgba::new(48, 116, 66, 255);
const HAIR_LIGHT: Rgba = Rgba::new(132, 206, 114, 255);
const SHIRT: Rgba = Rgba::new(246, 244, 236, 255);
const SHIRT_SHADOW: Rgba = Rgba::new(208, 206, 198, 255);
const HARAMAKI: Rgba = Rgba::new(62, 132, 76, 255);
const HARAMAKI_DARK: Rgba = Rgba::new(40, 98, 58, 255);
const HARAMAKI_LIGHT: Rgba = Rgba::new(98, 168, 100, 255);
const PANTS: Rgba = Rgba::new(52, 56, 74, 255);
const PANTS_DARK: Rgba = Rgba::new(34, 36, 52, 255);
const PANTS_LIGHT: Rgba = Rgba::new(78, 84, 108, 255);
const BOOT: Rgba = Rgba::new(74, 54, 44, 255);
const BOOT_DARK: Rgba = Rgba::new(46, 34, 30, 255);
const BOOT_LIGHT: Rgba = Rgba::new(106, 82, 66, 255);
const GOLD: Rgba = Rgba::new(246, 204, 84, 255);
const GOLD_DARK: Rgba = Rgba::new(196, 148, 48, 255);
const SWORD_DARK: Rgba = Rgba::new(52, 46, 56, 255);
const SWORD_LIGHT: Rgba = Rgba::new(88, 80, 94, 255);
const HILT_WHITE: Rgba = Rgba::new(240, 236, 224, 255);
const HILT_RED: Rgba = Rgba::new(190, 60, 54, 255);
const HILT_GOLD: Rgba = Rgba::new(224, 178, 72, 255);
const SCAR: Rgba = Rgba::new(176, 92, 84, 255);
const MOUTH: Rgba = Rgba::new(112, 56, 54, 255);
const BLUSH: Rgba = Rgba::new(255, 168, 146, 255);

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
    // Short spiky green hair.
    canvas.fill_ellipse(cx, cy - 1, 10, 8, HAIR);
    canvas.fill_triangle((cx - 7, cy - 5), (cx - 3, cy - 5), (cx - 6, cy - 10), HAIR);
    canvas.fill_triangle((cx - 2, cy - 6), (cx + 2, cy - 6), (cx, cy - 11), HAIR);
    canvas.fill_triangle((cx + 3, cy - 5), (cx + 7, cy - 5), (cx + 6, cy - 10), HAIR);
    canvas.fill_triangle(
        (cx - 10, cy - 1),
        (cx - 10, cy + 3),
        (cx - 7, cy + 1),
        HAIR_DARK,
    );
    canvas.fill_triangle(
        (cx + 10, cy - 1),
        (cx + 10, cy + 3),
        (cx + 7, cy + 1),
        HAIR_DARK,
    );
    canvas.fill_rect(cx - 5, cy - 6, cx - 3, cy - 5, HAIR_LIGHT);
    canvas.fill_rect(cx + 2, cy - 5, cx + 3, cy - 4, HAIR_LIGHT);

    // Ears.
    canvas.fill_ellipse(cx - 9, cy + 1, 1, 2, SKIN);
    canvas.fill_ellipse(cx + 9, cy + 1, 1, 2, SKIN);
    // Face.
    canvas.fill_ellipse(cx, cy + 1, 8, 7, SKIN);
    canvas.fill_ellipse(cx, cy + 4, 5, 3, SKIN_LIGHT);
    canvas.fill_rect(cx - 6, cy + 3, cx - 5, cy + 3, BLUSH);
    canvas.fill_rect(cx + 5, cy + 3, cx + 6, cy + 3, BLUSH);

    // Green fringe spikes over the forehead.
    canvas.fill_triangle((cx - 7, cy - 4), (cx - 4, cy - 4), (cx - 6, cy), HAIR_DARK);
    canvas.fill_triangle((cx - 2, cy - 5), (cx + 1, cy - 5), (cx - 1, cy - 1), HAIR);
    canvas.fill_triangle((cx + 3, cy - 4), (cx + 6, cy - 4), (cx + 5, cy), HAIR_DARK);

    let eye_y = cy + 2;
    // Scarred, closed left eye (viewer's right).
    canvas.fill_rect(cx + 4, cy, cx + 4, cy + 4, SCAR);
    closed_eye(canvas, cx + 4, eye_y);
    if blink {
        closed_eye(canvas, cx - 4, eye_y);
    } else {
        open_eye(canvas, cx - 4, eye_y);
    }

    // Confident small smile.
    canvas.fill_rect(cx - 2, cy + 6, cx + 2, cy + 6, MOUTH);
    canvas.set(cx + 2, cy + 5, MOUTH);

    // Three gold earrings on the left ear (viewer's left): three separate drops.
    for dx in [-11, -9, -7] {
        canvas.set(cx + dx, cy + 4, GOLD);
        canvas.set(cx + dx, cy + 5, GOLD_DARK);
    }
}

fn draw_swords(canvas: &mut Canvas, cx: i32, base_y: i32) {
    let swords = [
        (cx + 4, base_y - 1, HILT_WHITE),
        (cx + 7, base_y, HILT_RED),
        (cx + 10, base_y + 1, HILT_GOLD),
    ];
    for (gx, gy, hilt) in swords {
        // Scabbard slanting down-left from the guard.
        for i in 1..=4 {
            canvas.set(gx - i, gy + i, SWORD_DARK);
        }
        canvas.set(gx - 4, gy + 4, SWORD_LIGHT);
        // Gold guard.
        canvas.fill_rect(gx - 1, gy, gx + 1, gy, GOLD);
        canvas.set(gx, gy, GOLD_DARK);
        canvas.set(gx, gy - 1, GOLD_DARK);
        // Hilt pointing up-right, each in its own color.
        for i in 1..=4 {
            canvas.set(gx + i, gy - i, hilt);
        }
        canvas.set(gx + 4, gy - 4, GOLD_DARK);
    }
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
    // White shirt.
    canvas.fill_ellipse(cx, 24 + bob, 6, 4, SHIRT);
    canvas.fill_ellipse(cx + 2, 25 + bob, 3, 3, SHIRT_SHADOW);
    canvas.fill_rect(cx - 4, 21 + bob, cx - 2, 22 + bob, HIGHLIGHT);
    // Collar.
    canvas.set(cx - 2, 21 + bob, SHIRT_SHADOW);
    canvas.set(cx + 2, 21 + bob, SHIRT_SHADOW);

    // Green haramaki belly band.
    canvas.fill_rect(cx - 5, 25 + bob, cx + 5, 26 + bob, HARAMAKI);
    canvas.fill_rect(cx - 5, 25 + bob, cx + 5, 25 + bob, HARAMAKI_LIGHT);
    canvas.fill_rect(cx - 5, 26 + bob, cx + 5, 26 + bob, HARAMAKI_DARK);
    canvas.set(cx - 5, 26 + bob, HARAMAKI_DARK);
    canvas.set(cx + 5, 26 + bob, HARAMAKI_DARK);

    // Dark pants.
    canvas.fill_rect(cx - 5, 27 + bob, cx + 5, 28 + bob, PANTS);
    canvas.fill_rect(cx - 4, 27 + bob, cx - 2, 27 + bob, PANTS_LIGHT);
    canvas.set(cx, 28 + bob, PANTS_DARK);

    // Boots.
    let (ldx, ldy) = left_leg;
    let (rdx, rdy) = right_leg;
    canvas.fill_rect(
        cx - 5 + ldx,
        29 + bob + ldy,
        cx - 2 + ldx,
        30 + bob + ldy,
        BOOT,
    );
    canvas.fill_rect(
        cx + 1 + rdx,
        29 + bob + rdy,
        cx + 4 + rdx,
        30 + bob + rdy,
        BOOT,
    );
    canvas.fill_rect(
        cx - 5 + ldx,
        29 + bob + ldy,
        cx - 2 + ldx,
        29 + bob + ldy,
        BOOT_LIGHT,
    );
    canvas.fill_rect(
        cx + 1 + rdx,
        29 + bob + rdy,
        cx + 4 + rdx,
        29 + bob + rdy,
        BOOT_LIGHT,
    );
    canvas.fill_rect(
        cx - 5 + ldx,
        30 + bob + ldy,
        cx - 2 + ldx,
        30 + bob + ldy,
        BOOT_DARK,
    );
    canvas.fill_rect(
        cx + 1 + rdx,
        30 + bob + rdy,
        cx + 4 + rdx,
        30 + bob + rdy,
        BOOT_DARK,
    );

    // Short white sleeves and bare arms.
    let base_y = 24 + bob;
    canvas.fill_ellipse(cx - 7, 22 + bob, 2, 2, SHIRT);
    canvas.fill_ellipse(cx + 7, 22 + bob, 2, 2, SHIRT);
    canvas.fill_ellipse(cx - 8, base_y + left_arm_dy, 1, 3, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 8, base_y + right_arm_dy, 1, 3, SKIN_SHADOW);
    canvas.fill_ellipse(cx - 8, base_y + 3 + left_arm_dy, 1, 1, SKIN);
    canvas.fill_ellipse(cx + 8, base_y + 3 + right_arm_dy, 1, 1, SKIN);

    draw_swords(canvas, cx, 25 + bob);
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
    canvas.fill_ellipse(cx, 25, 6, 4, SHIRT);
    canvas.fill_ellipse(cx + 2, 26, 3, 3, SHIRT_SHADOW);
    canvas.fill_rect(cx - 5, 25, cx + 5, 26, HARAMAKI);
    canvas.fill_rect(cx - 5, 25, cx + 5, 25, HARAMAKI_LIGHT);
    canvas.fill_rect(cx - 5, 26, cx + 5, 26, HARAMAKI_DARK);
    canvas.fill_rect(cx - 6, 27, cx + 6, 28, PANTS);
    canvas.fill_rect(cx - 4, 27, cx - 2, 27, PANTS_LIGHT);
    canvas.set(cx, 28, PANTS_DARK);
    canvas.fill_rect(cx - 6, 29, cx - 3, 30, BOOT);
    canvas.fill_rect(cx + 3, 29, cx + 6, 30, BOOT);
    canvas.fill_rect(cx - 6, 29, cx - 3, 29, BOOT_LIGHT);
    canvas.fill_rect(cx + 3, 29, cx + 6, 29, BOOT_LIGHT);
    canvas.fill_ellipse(cx - 7, 22, 2, 2, SHIRT);
    canvas.fill_ellipse(cx + 7, 22, 2, 2, SHIRT);
    canvas.fill_ellipse(cx - 8, 26, 1, 3, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 8, 26, 1, 3, SKIN_SHADOW);
    canvas.fill_ellipse(cx - 7, 28, 1, 1, SKIN);
    canvas.fill_ellipse(cx + 7, 28, 1, 1, SKIN);
    draw_swords(&mut canvas, cx, 24);
    draw_head(&mut canvas, cx, 14, blink);
    finish(canvas)
}

fn sleep(show_z: bool) -> Sprite {
    let mut canvas = circle_canvas();
    // Lying body.
    canvas.fill_ellipse(20, 25, 7, 4, SHIRT);
    canvas.fill_ellipse(21, 26, 5, 3, SHIRT_SHADOW);
    canvas.fill_rect(19, 25, 29, 27, HARAMAKI);
    canvas.fill_rect(19, 25, 29, 25, HARAMAKI_LIGHT);
    canvas.fill_rect(19, 27, 29, 27, HARAMAKI_DARK);
    canvas.fill_rect(24, 28, 29, 29, PANTS);
    canvas.fill_rect(27, 28, 29, 29, BOOT);
    canvas.fill_rect(27, 28, 29, 28, BOOT_LIGHT);
    canvas.fill_ellipse(17, 28, 2, 1, SKIN_SHADOW);
    draw_swords(&mut canvas, 15, 23);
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
    canvas.fill_ellipse(cx, 21, 6, 6, SHIRT);
    canvas.fill_ellipse(cx + 2, 22, 3, 4, SHIRT_SHADOW);
    canvas.fill_rect(cx - 5, 22, cx - 4, 23, HIGHLIGHT);
    canvas.fill_rect(cx - 5, 24, cx + 5, 25, HARAMAKI);
    canvas.fill_rect(cx - 5, 24, cx + 5, 24, HARAMAKI_LIGHT);
    canvas.fill_rect(cx - 5, 25, cx + 5, 25, HARAMAKI_DARK);
    canvas.fill_rect(cx - 5, 26, cx + 5, 28, PANTS);
    canvas.fill_rect(cx - 4, 26, cx - 2, 26, PANTS_LIGHT);
    canvas.set(cx, 28, PANTS_DARK);
    canvas.fill_rect(cx - 4, 29, cx - 2, 30, BOOT);
    canvas.fill_rect(cx + 2, 29, cx + 4, 30, BOOT);
    canvas.fill_rect(cx - 4, 29, cx - 2, 29, BOOT_LIGHT);
    canvas.fill_rect(cx + 2, 29, cx + 4, 29, BOOT_LIGHT);
    canvas.fill_ellipse(cx - 7, 17, 2, 2, SHIRT);
    canvas.fill_ellipse(cx + 7, 17, 2, 2, SHIRT);
    canvas.fill_ellipse(cx - 8, 21, 1, 4, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 8, 21, 1, 4, SKIN_SHADOW);
    canvas.fill_ellipse(cx - 8, 25, 1, 1, SKIN);
    canvas.fill_ellipse(cx + 8, 25, 1, 1, SKIN);
    draw_swords(&mut canvas, 15 + dx, 22);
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
    canvas.fill_ellipse(cx, 22, 6, 4, SHIRT);
    canvas.fill_ellipse(cx + 2, 23, 3, 3, SHIRT_SHADOW);
    canvas.fill_rect(cx - 5, 23, cx - 4, 24, HIGHLIGHT);
    canvas.fill_rect(cx - 5, 24, cx + 5, 26, HARAMAKI);
    canvas.fill_rect(cx - 5, 24, cx + 5, 24, HARAMAKI_LIGHT);
    canvas.fill_rect(cx - 5, 26, cx + 5, 26, HARAMAKI_DARK);
    canvas.fill_rect(cx - 5, 27, cx + 5, 28, PANTS);
    canvas.fill_rect(cx - 4, 27, cx - 2, 27, PANTS_LIGHT);
    canvas.set(cx, 28, PANTS_DARK);
    let (ldx, ldy) = left_leg;
    let (rdx, rdy) = right_leg;
    canvas.fill_rect(cx - 5 + ldx, 29 + ldy, cx - 2 + ldx, 30 + ldy, BOOT);
    canvas.fill_rect(cx + 1 + rdx, 29 + rdy, cx + 4 + rdx, 30 + rdy, BOOT);
    canvas.fill_rect(cx - 5 + ldx, 29 + ldy, cx - 2 + ldx, 29 + ldy, BOOT_LIGHT);
    canvas.fill_rect(cx + 1 + rdx, 29 + rdy, cx + 4 + rdx, 29 + rdy, BOOT_LIGHT);
    let (lax, lay) = left_arm;
    let (rax, ray) = right_arm;
    canvas.fill_ellipse(cx - 7 + lax, 19 + lay, 2, 2, SHIRT);
    canvas.fill_ellipse(cx + 7 + rax, 19 + ray, 2, 2, SHIRT);
    canvas.fill_ellipse(cx - 8 + lax, 22 + lay, 1, 4, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 8 + rax, 22 + ray, 1, 4, SKIN_SHADOW);
    canvas.fill_ellipse(cx - 8 + lax, 26 + lay, 1, 1, SKIN);
    canvas.fill_ellipse(cx + 8 + rax, 26 + ray, 1, 1, SKIN);
    draw_swords(&mut canvas, cx, 23);
    draw_head(&mut canvas, cx, 11, false);
    finish(canvas)
}
