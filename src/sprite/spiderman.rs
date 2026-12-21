//! Spiderman classic red-and-blue suit chibi pixel art.

use super::*;
use crate::behavior::BehaviorState;

pub(super) const SUIT_RED: Rgba = Rgba::new(214, 38, 44, 255);
pub(super) const SUIT_RED_LIGHT: Rgba = Rgba::new(246, 86, 74, 255);
pub(super) const SUIT_RED_DARK: Rgba = Rgba::new(148, 22, 34, 255);
pub(super) const SUIT_BLUE: Rgba = Rgba::new(38, 68, 178, 255);
pub(super) const SUIT_BLUE_LIGHT: Rgba = Rgba::new(72, 108, 224, 255);
pub(super) const SUIT_BLUE_DARK: Rgba = Rgba::new(22, 38, 116, 255);
pub(super) const BOOT_RED: Rgba = Rgba::new(198, 32, 40, 255);
pub(super) const BOOT_RED_LIGHT: Rgba = Rgba::new(240, 82, 74, 255);
pub(super) const BOOT_RED_DARK: Rgba = Rgba::new(128, 18, 28, 255);
/// Black web lines printed on the red parts of the suit.
pub(super) const WEB_LINE: Rgba = Rgba::new(26, 24, 34, 255);
/// Big white mask lenses and their black rims.
pub(super) const LENS: Rgba = Rgba::new(252, 250, 246, 255);
pub(super) const LENS_RIM: Rgba = Rgba::new(24, 22, 32, 255);
/// Black spider emblem on the chest (kept on the details layer).
pub(super) const EMBLEM: Rgba = Rgba::new(24, 22, 32, 255);
/// Silk web lines shot from his wrist or holding him up.
pub(super) const SILK: Rgba = Rgba::new(248, 250, 255, 255);
pub(super) const SILK_SHADE: Rgba = Rgba::new(188, 196, 214, 255);

const BASE_FEET_Y: i32 = 63;
const BODY_CX: i32 = 32;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Pose => (0..4).map(pose).collect(),
        BehaviorState::WebShoot => (0..WEBSHOOT_FRAME_WIDTHS.len()).map(web_shoot).collect(),
        BehaviorState::ClimbWall => (0..4).map(climb_wall).collect(),
        BehaviorState::WebSwing => (0..4).map(web_swing).collect(),
        BehaviorState::HangUpsideDown => (0..4).map(hang_upside_down).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lenses {
    Normal,
    Wide,
    Narrow,
}

#[derive(Clone, Copy)]
struct Leg {
    step: i32,
    lift: i32,
}

impl Leg {
    const fn stand() -> Self {
        Self { step: 0, lift: 0 }
    }

    const fn step(step: i32, lift: i32) -> Self {
        Self { step, lift }
    }
}

fn oy_of(feet_y: i32, bob: i32) -> i32 {
    feet_y - BASE_FEET_Y + bob
}

fn is_suit_red(pixel: Rgba) -> bool {
    matches!(pixel, SUIT_RED | SUIT_RED_LIGHT | SUIT_RED_DARK)
}

/// Paints a black web pixel only where the red suit is already drawn, so the
/// web pattern never leaks outside the body silhouette or over the blue parts
/// and the lenses.
fn web_dot(canvas: &mut Canvas, x: i32, y: i32) {
    if x < 0 || y < 0 || x >= canvas.width as i32 || y >= canvas.height as i32 {
        return;
    }
    let index = (y as u32 * canvas.width + x as u32) as usize;
    if is_suit_red(canvas.pixels[index]) {
        canvas.pixels[index] = WEB_LINE;
    }
}

/// Radial rays plus concentric rings: the classic black web pattern of the
/// red mask, clipped to the red pixels of the mask.
fn draw_web_mask(canvas: &mut Canvas, cx: i32, cy: i32, radius: i32) {
    let rays = 10;
    for k in 0..rays {
        let angle = std::f64::consts::TAU * (k as f64 + 0.5) / rays as f64;
        let (dx, dy) = (angle.cos(), angle.sin());
        for step in 0..=radius * 2 {
            let x = cx + (dx * step as f64 / 2.0).round() as i32;
            let y = cy + (dy * step as f64 / 2.0).round() as i32;
            web_dot(canvas, x, y);
        }
    }
    for ring in [0.42, 0.72, 1.0] {
        let rx = (radius as f64 * ring).round() as i32;
        let ry = ((radius - 1) as f64 * ring).round() as i32;
        if rx <= 1 || ry <= 1 {
            continue;
        }
        let steps = 120;
        for step in 0..steps {
            let angle = std::f64::consts::TAU * step as f64 / steps as f64;
            let x = cx + (angle.cos() * rx as f64).round() as i32;
            let y = cy + (angle.sin() * ry as f64).round() as i32;
            web_dot(canvas, x, y);
        }
    }
}

/// Web lines on the red chest: a vertical spine, curved arcs and short
/// diagonal rays, kept sparse so the black spider emblem still reads clearly.
fn draw_web_chest(canvas: &mut Canvas, cx: i32, top: i32, bottom: i32) {
    if bottom <= top {
        return;
    }
    let mid = (top + bottom) / 2;
    for y in top..=bottom {
        web_dot(canvas, cx, y);
    }
    for &row in &[top + 1, bottom - 1] {
        for dx in -8..=8i32 {
            let bow = (dx * dx) / 50;
            web_dot(canvas, cx + dx, row + bow);
        }
    }
    for step in [3, 4, 5, 6] {
        web_dot(canvas, cx - step, mid - step);
        web_dot(canvas, cx + step, mid - step);
        web_dot(canvas, cx - step, mid + step);
        web_dot(canvas, cx + step, mid + step);
    }
}

/// Narrower web pattern for the side-view climbing torso.
fn draw_web_chest_narrow(canvas: &mut Canvas, cx: i32, top: i32, bottom: i32) {
    if bottom <= top {
        return;
    }
    let mid = (top + bottom) / 2;
    for y in top..=bottom {
        web_dot(canvas, cx, y);
    }
    for &row in &[top + 1, mid + 3, bottom - 1] {
        for dx in -5..=5i32 {
            let bow = (dx * dx) / 30;
            web_dot(canvas, cx + dx, row + bow);
        }
    }
}

/// Spiderman's mask: a red head with black web lines and two big white
/// teardrop lenses ringed in black. `inverted` shifts the lenses down so the
/// face reads as upside down when hanging from his feet.
fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, lenses: Lenses, inverted: bool) {
    canvas.fill_ellipse(cx, cy, 12, 11, SUIT_RED);
    canvas.fill_ellipse(cx - 3, cy - 4, 7, 5, SUIT_RED_LIGHT);
    canvas.fill_ellipse(cx + 4, cy + 5, 6, 4, SUIT_RED_DARK);
    let web_cy = if inverted { cy - 3 } else { cy + 3 };
    draw_web_mask(canvas, cx, web_cy, 12);
    let eye_y = if inverted { cy + 2 } else { cy - 1 };
    draw_lens(canvas, cx - 6, eye_y, -1, lenses);
    draw_lens(canvas, cx + 6, eye_y, 1, lenses);
}

/// Side-view mask used while climbing: a narrower red head with one big white
/// lens facing the wall.
fn draw_side_head(canvas: &mut Canvas, cx: i32, cy: i32) {
    canvas.fill_ellipse(cx, cy, 10, 11, SUIT_RED);
    canvas.fill_ellipse(cx - 2, cy - 4, 6, 5, SUIT_RED_LIGHT);
    canvas.fill_ellipse(cx + 3, cy + 5, 5, 4, SUIT_RED_DARK);
    draw_web_mask(canvas, cx + 1, cy + 2, 10);
    canvas.fill_ellipse(cx + 4, cy - 1, 4, 6, LENS_RIM);
    canvas.fill_ellipse(cx + 5, cy - 1, 2, 4, LENS);
}

fn draw_lens(canvas: &mut Canvas, ex: i32, ey: i32, side: i32, lenses: Lenses) {
    let (rim_rx, rim_ry, white_rx, white_ry) = match lenses {
        Lenses::Normal => (5, 6, 3, 4),
        Lenses::Wide => (5, 6, 3, 5),
        Lenses::Narrow => (4, 4, 3, 2),
    };
    canvas.fill_ellipse(ex, ey, rim_rx, rim_ry, LENS_RIM);
    canvas.fill_ellipse(ex + side, ey, white_rx, white_ry, LENS);
}

fn draw_boot(canvas: &mut Canvas, foot_x: i32, bottom_y: i32) {
    let top = bottom_y - 6;
    canvas.fill_rect(foot_x - 3, top, foot_x + 3, top, BOOT_RED_LIGHT);
    canvas.fill_rect(foot_x - 3, top + 1, foot_x + 3, bottom_y - 1, BOOT_RED);
    canvas.fill_rect(
        foot_x - 3,
        bottom_y - 1,
        foot_x + 3,
        bottom_y,
        BOOT_RED_DARK,
    );
    canvas.fill_rect(foot_x + 2, top + 1, foot_x + 3, bottom_y - 2, BOOT_RED_DARK);
    canvas.set(foot_x - 2, top + 2, BOOT_RED_LIGHT);
    // Black web lines across the red boot.
    canvas.fill_rect(foot_x - 3, top + 3, foot_x + 3, top + 3, WEB_LINE);
    canvas.fill_rect(foot_x, top + 1, foot_x, top + 2, WEB_LINE);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip = (cx + side * 5, 50 + oy);
        let foot_x = cx + side * 5 + leg.step;
        let bottom = feet_y - leg.lift;
        canvas.capsule_shaded(
            hip,
            (foot_x, bottom - 6),
            3,
            SUIT_BLUE,
            SUIT_BLUE_LIGHT,
            SUIT_BLUE_DARK,
        );
        draw_boot(canvas, foot_x, bottom);
    }
}

fn draw_torso(canvas: &mut Canvas, cx: i32, top: i32, bottom: i32) {
    let mid = (top + bottom) / 2;
    let ry = ((bottom - top) / 2).max(3);
    // Blue flanks and waist form the outer torso silhouette.
    canvas.fill_rect(cx - 10, top + 2, cx + 10, bottom - 2, SUIT_BLUE);
    canvas.fill_ellipse(cx, mid, 10, ry, SUIT_BLUE);
    canvas.fill_rect(cx - 10, top + 3, cx - 9, bottom - 2, SUIT_BLUE_LIGHT);
    canvas.fill_rect(cx + 9, top + 3, cx + 10, bottom - 2, SUIT_BLUE_DARK);
    // Red chest panel with rounded shoulders.
    canvas.fill_rect(cx - 8, top + 1, cx + 8, bottom - 1, SUIT_RED);
    canvas.fill_ellipse(cx, mid, 8, (ry - 1).max(2), SUIT_RED);
    canvas.fill_rect(cx - 6, top + 2, cx - 3, top + 3, SUIT_RED_LIGHT);
    canvas.fill_ellipse(cx + 5, mid + 1, 2, (ry - 3).max(1), SUIT_RED_DARK);
    canvas.fill_rect(cx - 8, bottom - 1, cx + 8, bottom - 1, SUIT_RED_DARK);
    draw_web_chest(canvas, cx, top + 2, bottom - 2);
}

fn draw_arm(canvas: &mut Canvas, shoulder: (i32, i32), elbow: (i32, i32), hand: (i32, i32)) {
    canvas.capsule_shaded(shoulder, elbow, 2, SUIT_RED, SUIT_RED_LIGHT, SUIT_RED_DARK);
    canvas.capsule_shaded(elbow, hand, 2, SUIT_RED, SUIT_RED_LIGHT, SUIT_RED_DARK);
    draw_hand(canvas, hand);
}

/// Slimmer arm for the long reaching poses (climbing and swinging), so the
/// limbs read as arms instead of thick blobs next to the head.
fn draw_slim_arm(canvas: &mut Canvas, shoulder: (i32, i32), elbow: (i32, i32), hand: (i32, i32)) {
    canvas.capsule_shaded(shoulder, elbow, 1, SUIT_RED, SUIT_RED_LIGHT, SUIT_RED_DARK);
    canvas.capsule_shaded(elbow, hand, 1, SUIT_RED, SUIT_RED_LIGHT, SUIT_RED_DARK);
    draw_hand(canvas, hand);
}

fn draw_hand(canvas: &mut Canvas, hand: (i32, i32)) {
    canvas.fill_circle(hand.0, hand.1, 2, SUIT_RED);
    canvas.set(hand.0 - 1, hand.1 - 1, SUIT_RED_LIGHT);
    canvas.set(hand.0 + 1, hand.1 + 1, SUIT_RED_DARK);
}

fn standard_arms(canvas: &mut Canvas, cx: i32, shoulder_y: i32, swing_left: i32, swing_right: i32) {
    draw_arm(
        canvas,
        (cx - 10, shoulder_y),
        (cx - 14, shoulder_y + 5),
        (cx - 13, shoulder_y + 11 + swing_left),
    );
    draw_arm(
        canvas,
        (cx + 10, shoulder_y),
        (cx + 14, shoulder_y + 5),
        (cx + 13, shoulder_y + 11 + swing_right),
    );
}

/// Black spider emblem painted on the details layer so it stays unmirrored and
/// keeps its side on the chest when the sprite flips.
fn draw_spider_emblem(details: &mut Canvas, cx: i32, cy: i32) {
    details.fill_rect(cx - 1, cy - 1, cx + 1, cy + 1, EMBLEM);
    details.set(cx, cy - 2, EMBLEM);
    details.set(cx, cy + 2, EMBLEM);
    for side in [-1, 1] {
        details.set(cx + side * 2, cy - 2, EMBLEM);
        details.set(cx + side * 3, cy - 3, EMBLEM);
        details.set(cx + side * 2, cy - 1, EMBLEM);
        details.set(cx + side * 3, cy, EMBLEM);
        details.set(cx + side * 2, cy + 1, EMBLEM);
        details.set(cx + side * 3, cy + 2, EMBLEM);
        details.set(cx + side * 2, cy + 2, EMBLEM);
        details.set(cx + side * 3, cy + 3, EMBLEM);
    }
}

fn draw_body(
    canvas: &mut Canvas,
    details: &mut Canvas,
    feet_y: i32,
    bob: i32,
    legs: [Leg; 2],
    lenses: Lenses,
) {
    let oy = oy_of(feet_y, bob);
    draw_legs(canvas, BODY_CX, feet_y, oy, legs);
    let top = 36 + oy;
    let bottom = 48 + oy;
    draw_torso(canvas, BODY_CX, top, bottom);
    canvas.fill_rect(BODY_CX - 3, 33 + oy, BODY_CX + 3, 36 + oy, SUIT_RED_DARK);
    draw_head(canvas, BODY_CX, 25 + oy, lenses, false);
    draw_spider_emblem(details, BODY_CX, (top + bottom) / 2);
}

fn draw_silk_line(canvas: &mut Canvas, a: (i32, i32), b: (i32, i32)) {
    canvas.capsule(a, b, 1, SILK_SHADE);
    canvas.capsule(a, b, 0, SILK);
}

fn draw_web_splat(canvas: &mut Canvas, cx: i32, cy: i32, r: i32) {
    canvas.fill_circle(cx, cy, r, SILK_SHADE);
    canvas.fill_circle(cx, cy, (r - 1).max(1), SILK);
    let reach = r + 1;
    for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
        canvas.capsule((cx, cy), (cx + dx * reach, cy + dy * reach), 0, SILK);
    }
}

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, lenses, swing_left, swing_right) = match index % 3 {
        0 => (0, Lenses::Normal, 0, 0),
        1 => (-1, Lenses::Normal, 1, -1),
        _ => (0, Lenses::Narrow, 0, 0),
    };
    draw_body(
        &mut canvas,
        &mut details,
        feet_y,
        bob,
        [Leg::stand(), Leg::stand()],
        lenses,
    );
    let oy = oy_of(feet_y, bob);
    standard_arms(&mut canvas, BODY_CX, 38 + oy, swing_left, swing_right);
    finish_layered(canvas, None, Some((details, BODY_CX)), |_| {})
}

fn walk(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs, swing_left, swing_right) = match index % 4 {
        0 => (-1, [Leg::step(-2, 2), Leg::step(2, 0)], 2, -2),
        1 => (0, [Leg::step(-2, 0), Leg::step(2, 2)], -1, 1),
        2 => (-1, [Leg::step(-3, 2), Leg::step(3, 0)], -2, 2),
        _ => (0, [Leg::step(-3, 0), Leg::step(3, 2)], 1, -1),
    };
    draw_body(&mut canvas, &mut details, feet_y, bob, legs, Lenses::Normal);
    let oy = oy_of(feet_y, bob);
    standard_arms(&mut canvas, BODY_CX, 38 + oy, swing_left, swing_right);
    finish_layered(canvas, None, Some((details, BODY_CX)), |_| {})
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs) = match index % 3 {
        0 => (-1, [Leg::step(-2, 1), Leg::step(2, 2)]),
        1 => (0, [Leg::step(-1, 1), Leg::step(1, 1)]),
        _ => (1, [Leg::step(1, 2), Leg::step(-2, 1)]),
    };
    draw_body(&mut canvas, &mut details, feet_y, bob, legs, Lenses::Wide);
    let oy = oy_of(feet_y, bob);
    let shoulder_y = 38 + oy;
    let lift = (index as i32 % 3) - 1;
    draw_arm(
        &mut canvas,
        (22, shoulder_y),
        (16, shoulder_y - 5 + lift),
        (18, shoulder_y - 11 + lift),
    );
    draw_arm(
        &mut canvas,
        (42, shoulder_y),
        (48, shoulder_y - 5 - lift),
        (46, shoulder_y - 11 - lift),
    );
    finish_layered(canvas, None, Some((details, BODY_CX)), |_| {})
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs, left_hand, right_hand, lenses) = match index % 3 {
        0 => (
            -1,
            [Leg::step(-2, 2), Leg::step(2, 0)],
            (15, 22),
            (49, 38),
            Lenses::Wide,
        ),
        1 => (
            0,
            [Leg::step(2, 0), Leg::step(-3, 2)],
            (15, 38),
            (49, 22),
            Lenses::Wide,
        ),
        _ => (
            -1,
            [Leg::step(-3, 1), Leg::step(3, 1)],
            (15, 24),
            (49, 26),
            Lenses::Normal,
        ),
    };
    draw_body(&mut canvas, &mut details, feet_y, bob, legs, lenses);
    let oy = oy_of(feet_y, bob);
    let shoulder_y = 38 + oy;
    draw_arm(
        &mut canvas,
        (22, shoulder_y),
        (16, shoulder_y + 3),
        (left_hand.0, left_hand.1 + oy),
    );
    draw_arm(
        &mut canvas,
        (42, shoulder_y),
        (48, shoulder_y + 3),
        (right_hand.0, right_hand.1 + oy),
    );
    finish_layered(canvas, None, Some((details, BODY_CX)), |_| {})
}

/// Classic low crouch: knees bent wide, torso low and one hand planted on the
/// floor. One-shot sequence: half crouch, full crouch, head up, settle.
fn pose(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let (head_x, head_y, top, bottom, hand, lenses) = match index % 4 {
        0 => (31, 33, 41, 53, (18, 55), Lenses::Normal),
        1 => (31, 40, 46, 57, (15, 62), Lenses::Normal),
        2 => (33, 39, 46, 57, (15, 62), Lenses::Wide),
        _ => (29, 40, 46, 57, (15, 62), Lenses::Normal),
    };
    let left_boot = (26, 63);
    let right_boot = (40, 63);
    draw_crouch_leg(&mut canvas, (27, top + 8), (21, 57), left_boot);
    draw_crouch_leg(&mut canvas, (37, top + 8), (45, 57), right_boot);
    draw_torso(&mut canvas, BODY_CX, top, bottom);
    canvas.fill_rect(
        BODY_CX - 3,
        head_y + 10,
        BODY_CX + 3,
        top + 1,
        SUIT_RED_DARK,
    );
    draw_head(&mut canvas, head_x, head_y, lenses, false);
    draw_spider_emblem(&mut details, BODY_CX, (top + bottom) / 2);
    let shoulder_y = top + 2;
    // Supporting left arm reaching down to the floor, palm planted flat.
    draw_arm(&mut canvas, (22, shoulder_y), (17, shoulder_y + 6), hand);
    if hand.1 >= 60 {
        canvas.fill_rect(hand.0 - 2, hand.1 - 1, hand.0 + 2, 63, SUIT_RED);
        canvas.fill_rect(hand.0 - 2, 63, hand.0 + 2, 63, SUIT_RED_DARK);
        canvas.set(hand.0 - 1, hand.1, SUIT_RED_LIGHT);
    }
    // Right arm resting on the knee.
    draw_arm(
        &mut canvas,
        (42, shoulder_y),
        (46, shoulder_y + 5),
        (41, top + 11),
    );
    finish_layered(canvas, None, Some((details, BODY_CX)), |_| {})
}

fn draw_crouch_leg(canvas: &mut Canvas, hip: (i32, i32), knee: (i32, i32), foot: (i32, i32)) {
    canvas.capsule_shaded(hip, knee, 3, SUIT_BLUE, SUIT_BLUE_LIGHT, SUIT_BLUE_DARK);
    canvas.capsule_shaded(
        knee,
        (foot.0, foot.1 - 5),
        2,
        SUIT_BLUE,
        SUIT_BLUE_LIGHT,
        SUIT_BLUE_DARK,
    );
    draw_boot(canvas, foot.0, foot.1);
}

const WEBSHOOT_FRAME_WIDTHS: [u32; 4] = [64, 76, 92, 96];

/// Wrist out, thwip: the web line shoots forward with wider frames for the
/// far reach and holds at full extension.
fn web_shoot(index: usize) -> Sprite {
    let index = index % WEBSHOOT_FRAME_WIDTHS.len();
    let width = WEBSHOOT_FRAME_WIDTHS[index];
    let mut canvas = Canvas::new(width, 64);
    let mut details = Canvas::new(width, 64);
    let feet_y = BASE_FEET_Y;
    let bob = match index {
        0 => 0,
        1 => -1,
        _ => 0,
    };
    let lenses = match index {
        2 => Lenses::Wide,
        _ => Lenses::Normal,
    };
    let legs = match index {
        0 => [Leg::stand(), Leg::stand()],
        1 => [Leg::step(-2, 0), Leg::step(2, 0)],
        _ => [Leg::step(-3, 0), Leg::step(3, 0)],
    };
    draw_body(&mut canvas, &mut details, feet_y, bob, legs, lenses);
    let oy = oy_of(feet_y, bob);
    let shoulder_y = 38 + oy;
    // Braced left arm.
    draw_arm(
        &mut canvas,
        (22, shoulder_y),
        (17, shoulder_y + 5),
        (19, shoulder_y + 10),
    );
    let right_shoulder = (42, shoulder_y);
    match index {
        0 => {
            draw_arm(
                &mut canvas,
                right_shoulder,
                (48, shoulder_y + 4),
                (45, shoulder_y - 2),
            );
            let wrist = (45, shoulder_y - 2);
            draw_silk_line(&mut canvas, wrist, (57, shoulder_y - 6));
            draw_web_splat(&mut canvas, 58, shoulder_y - 6, 2);
        }
        1 => {
            draw_arm(
                &mut canvas,
                right_shoulder,
                (52, shoulder_y + 2),
                (59, shoulder_y - 1),
            );
            let wrist = (59, shoulder_y - 1);
            draw_silk_line(&mut canvas, wrist, (69, shoulder_y - 4));
            draw_web_splat(&mut canvas, 70, shoulder_y - 4, 2);
        }
        2 => {
            draw_arm(
                &mut canvas,
                right_shoulder,
                (53, shoulder_y + 1),
                (62, shoulder_y - 2),
            );
            let wrist = (62, shoulder_y - 2);
            draw_silk_line(&mut canvas, wrist, (84, shoulder_y - 5));
            draw_web_splat(&mut canvas, 85, shoulder_y - 5, 3);
        }
        _ => {
            draw_arm(
                &mut canvas,
                right_shoulder,
                (53, shoulder_y + 1),
                (62, shoulder_y - 2),
            );
            let wrist = (62, shoulder_y - 2);
            draw_silk_line(&mut canvas, wrist, (88, shoulder_y - 6));
            draw_web_splat(&mut canvas, 89, shoulder_y - 6, 3);
        }
    }
    finish_layered(canvas, None, Some((details, BODY_CX)), |_| {})
}

/// Side view of Spiderman climbing a vertical wall drawn on the right edge of
/// the frame (flipping the sprite puts it on the left wall). His limbs grip
/// the wall side in a four-frame alternating cycle; the frame uses the base
/// 64x64 box at full height, anchored to the wall side rather than the floor.
fn climb_wall(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let (up_hand, low_hand, up_foot, low_foot) = match index % 4 {
        0 => (18, 32, 42, 56),
        1 => (22, 30, 45, 54),
        2 => (20, 34, 43, 57),
        _ => (24, 31, 47, 55),
    };
    let wall_x = 58;
    let cx = 24;
    draw_wall_leg(
        &mut canvas,
        (cx + 4, 46),
        (44, up_foot - 3),
        (wall_x, up_foot),
    );
    draw_wall_leg(
        &mut canvas,
        (cx + 4, 48),
        (44, low_foot - 3),
        (wall_x, low_foot),
    );
    let top = 28;
    let bottom = 50;
    draw_climb_torso(&mut canvas, cx, top, bottom);
    canvas.fill_rect(cx - 3, 24, cx + 3, 30, SUIT_RED_DARK);
    draw_side_head(&mut canvas, cx, 19);
    draw_spider_emblem(&mut details, cx, (top + bottom) / 2);
    draw_slim_arm(
        &mut canvas,
        (cx + 4, 30),
        (44, up_hand + 4),
        (wall_x, up_hand),
    );
    draw_slim_arm(
        &mut canvas,
        (cx + 4, 35),
        (44, low_hand + 4),
        (wall_x, low_hand),
    );
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

/// Narrow side-view torso for the climbing pose.
fn draw_climb_torso(canvas: &mut Canvas, cx: i32, top: i32, bottom: i32) {
    let mid = (top + bottom) / 2;
    let ry = ((bottom - top) / 2).max(3);
    canvas.fill_rect(cx - 8, top + 1, cx + 8, bottom - 1, SUIT_BLUE);
    canvas.fill_ellipse(cx, mid, 8, ry, SUIT_BLUE);
    canvas.fill_rect(cx - 8, top + 2, cx - 7, bottom - 2, SUIT_BLUE_LIGHT);
    canvas.fill_rect(cx + 7, top + 2, cx + 8, bottom - 2, SUIT_BLUE_DARK);
    canvas.fill_rect(cx - 6, top, cx + 6, bottom, SUIT_RED);
    canvas.fill_ellipse(cx, mid, 6, (ry - 1).max(2), SUIT_RED);
    canvas.fill_rect(cx - 5, top + 2, cx - 3, top + 3, SUIT_RED_LIGHT);
    canvas.fill_rect(cx + 4, top + 1, cx + 5, bottom - 1, SUIT_RED_DARK);
    draw_web_chest_narrow(canvas, cx, top + 2, bottom - 2);
}

fn draw_wall_leg(canvas: &mut Canvas, hip: (i32, i32), knee: (i32, i32), foot: (i32, i32)) {
    canvas.capsule_shaded(hip, knee, 3, SUIT_BLUE, SUIT_BLUE_LIGHT, SUIT_BLUE_DARK);
    canvas.capsule_shaded(knee, foot, 2, SUIT_BLUE, SUIT_BLUE_LIGHT, SUIT_BLUE_DARK);
    canvas.fill_rect(foot.0 - 2, foot.1 - 4, foot.0 + 3, foot.1, BOOT_RED);
    canvas.fill_rect(
        foot.0 - 2,
        foot.1 - 4,
        foot.0 + 3,
        foot.1 - 4,
        BOOT_RED_LIGHT,
    );
    canvas.fill_rect(foot.0 - 2, foot.1, foot.0 + 3, foot.1, BOOT_RED_DARK);
    canvas.fill_rect(foot.0 - 2, foot.1 - 1, foot.0 + 3, foot.1 - 1, WEB_LINE);
    canvas.fill_rect(
        foot.0 + 2,
        foot.1 - 3,
        foot.0 + 3,
        foot.1 - 2,
        BOOT_RED_DARK,
    );
}

/// Hanging from a web line above his hand, body arcing side to side. The web
/// stub leaves the frame through the top edge; the full line up to the anchor
/// point is drawn at runtime by the swing movement.
fn web_swing(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let (hand_x, hand_y, lean, trail) = match index % 4 {
        0 => (30, 5, -8, 4),
        1 => (31, 7, -3, 1),
        2 => (33, 7, 3, -1),
        _ => (34, 5, 8, -4),
    };
    draw_silk_line(&mut canvas, (32, 0), (hand_x, hand_y));
    let head_x = hand_x + lean / 2;
    let head_y = hand_y + 16;
    let shoulder_y = head_y + 6;
    let hip_x = hand_x + lean;
    let hip_y = head_y + 21;
    // Legs trailing behind the swing arc with red boots.
    for side in [-1, 1] {
        let hip = (hip_x + side * 4, hip_y);
        let foot = (hip_x - trail + side * 5, hip_y + 15);
        canvas.capsule_shaded(
            hip,
            (foot.0, foot.1 - 5),
            2,
            SUIT_BLUE,
            SUIT_BLUE_LIGHT,
            SUIT_BLUE_DARK,
        );
        draw_boot(&mut canvas, foot.0, foot.1);
    }
    // Torso hanging under the web line, leaning with the arc.
    let torso_top = (head_x, head_y + 7);
    canvas.capsule_shaded(
        torso_top,
        (hip_x, hip_y),
        7,
        SUIT_BLUE,
        SUIT_BLUE_LIGHT,
        SUIT_BLUE_DARK,
    );
    canvas.capsule_shaded(
        (torso_top.0, torso_top.1 + 1),
        (hip_x, hip_y),
        5,
        SUIT_RED,
        SUIT_RED_LIGHT,
        SUIT_RED_DARK,
    );
    // Both arms reach up from behind the head to grip the web line.
    draw_slim_arm(
        &mut canvas,
        (head_x - 9, shoulder_y),
        (hand_x - 7, hand_y + 3),
        (hand_x - 1, hand_y + 1),
    );
    draw_slim_arm(
        &mut canvas,
        (head_x + 9, shoulder_y),
        (hand_x + 7, hand_y + 3),
        (hand_x + 1, hand_y + 1),
    );
    draw_head(&mut canvas, head_x, head_y, Lenses::Normal, false);
    let torso_cx = (torso_top.0 + hip_x) / 2;
    let torso_cy = (torso_top.1 + hip_y) / 2;
    draw_spider_emblem(&mut details, torso_cx, torso_cy);
    finish_layered(canvas, None, Some((details, torso_cx)), |_| {})
}

/// Upside down, hanging from a web line attached to his feet, with a small
/// sway. The web stub leaves the frame through the top edge; the full line up
/// to the anchor point is drawn at runtime.
fn hang_upside_down(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let (feet_dx, hip_dx, head_dx) = match index % 4 {
        0 => (-2, -1, 2),
        1 => (-1, 0, 1),
        2 => (1, 0, -1),
        _ => (2, 1, -2),
    };
    let feet_x = 32 + feet_dx;
    let hip_x = 32 + hip_dx;
    let head_x = 32 + head_dx;
    draw_silk_line(&mut canvas, (32, 0), (feet_x, 11));
    // Two separate red boots held up on the web line.
    for side in [-1, 1] {
        let foot_x = feet_x + side * 5;
        draw_upside_boot(&mut canvas, foot_x, 11);
        canvas.capsule_shaded(
            (foot_x, 16),
            (hip_x + side * 4, 28),
            2,
            SUIT_BLUE,
            SUIT_BLUE_LIGHT,
            SUIT_BLUE_DARK,
        );
    }
    // Torso hanging down from the hips to the shoulders.
    canvas.capsule_shaded(
        (hip_x, 28),
        (hip_x, 40),
        7,
        SUIT_BLUE,
        SUIT_BLUE_LIGHT,
        SUIT_BLUE_DARK,
    );
    canvas.capsule_shaded(
        (hip_x, 29),
        (hip_x, 41),
        5,
        SUIT_RED,
        SUIT_RED_LIGHT,
        SUIT_RED_DARK,
    );
    draw_spider_emblem(&mut details, hip_x, 34);
    // Arms dangle down beside the upside-down mask.
    draw_slim_arm(
        &mut canvas,
        (hip_x - 8, 41),
        (head_x - 15, 47),
        (head_x - 16, 54),
    );
    draw_slim_arm(
        &mut canvas,
        (hip_x + 8, 41),
        (head_x + 15, 47),
        (head_x + 16, 54),
    );
    draw_head(&mut canvas, head_x, 51, Lenses::Normal, true);
    finish_layered(canvas, None, Some((details, hip_x)), |_| {})
}

fn draw_upside_boot(canvas: &mut Canvas, cx: i32, top_y: i32) {
    canvas.fill_rect(cx - 2, top_y, cx + 2, top_y + 5, BOOT_RED);
    canvas.fill_rect(cx - 2, top_y, cx + 2, top_y, BOOT_RED_LIGHT);
    canvas.fill_rect(cx - 2, top_y + 5, cx + 2, top_y + 5, BOOT_RED_DARK);
    canvas.fill_rect(cx + 1, top_y + 1, cx + 2, top_y + 5, BOOT_RED_DARK);
    canvas.fill_rect(cx - 2, top_y + 3, cx + 2, top_y + 3, WEB_LINE);
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATES: &[(BehaviorState, usize)] = &[
        (BehaviorState::Idle, 3),
        (BehaviorState::Walk, 4),
        (BehaviorState::Pose, 4),
        (BehaviorState::WebShoot, 4),
        (BehaviorState::ClimbWall, 4),
        (BehaviorState::WebSwing, 4),
        (BehaviorState::HangUpsideDown, 4),
        (BehaviorState::Dragged, 3),
        (BehaviorState::Falling, 3),
    ];

    fn count_colors(frame: &Sprite, colors: &[Rgba]) -> usize {
        (0..frame.height())
            .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let pixel = frame.pixel(x, y);
                pixel.a > 0 && colors.contains(&pixel)
            })
            .count()
    }

    fn detail_signature(frame: &Sprite) -> Vec<(i32, u32, Rgba)> {
        let anchor = frame.detail_anchor().expect("details layer");
        let mut pixels = Vec::new();
        for y in 0..frame.height() {
            for x in 0..frame.width() {
                let pixel = frame.detail_pixel(x, y);
                if pixel.a != 0 {
                    pixels.push((x as i32 - anchor, y, pixel));
                }
            }
        }
        pixels.sort_by_key(|&(dx, y, p)| (dx, y, (p.r, p.g, p.b, p.a)));
        pixels
    }

    fn top_of(frame: &Sprite) -> u32 {
        for y in 0..frame.height() {
            if (0..frame.width()).any(|x| frame.pixel(x, y).a == 255) {
                return y;
            }
        }
        frame.height()
    }

    fn bottom_of(frame: &Sprite) -> u32 {
        for y in (0..frame.height()).rev() {
            if (0..frame.width()).any(|x| frame.pixel(x, y).a == 255) {
                return y;
            }
        }
        0
    }

    fn top_row_has_silk(frame: &Sprite) -> bool {
        (0..frame.width()).any(|x| matches!(frame.pixel(x, 0), SILK | SILK_SHADE))
    }

    fn bottom_row_has_opaque(frame: &Sprite) -> bool {
        let row = frame.height() - 1;
        (0..frame.width()).any(|x| frame.pixel(x, row).a == 255)
    }

    #[test]
    fn frames_follow_the_module_contract() {
        for &(state, count) in STATES {
            let state_frames = frames(state);
            assert_eq!(state_frames.len(), count, "{state:?} frame count");
            for (index, frame) in state_frames.iter().enumerate() {
                assert!(
                    frame.width() >= 64,
                    "{state:?} frame {index} must keep at least the base width"
                );
                assert_eq!(frame.height(), 64, "{state:?} frame {index} height");
                let opaque = frame.pixels.iter().filter(|p| p.a == 255).count();
                assert!(
                    opaque >= 100,
                    "{state:?} frame {index} has only {opaque} opaque pixels"
                );
                for (x, y) in [
                    (0, 0),
                    (frame.width() - 1, 0),
                    (0, frame.height() - 1),
                    (frame.width() - 1, frame.height() - 1),
                ] {
                    assert_eq!(
                        frame.pixel(x, y).a,
                        0,
                        "{state:?} frame {index} corner ({x},{y}) must be transparent"
                    );
                }
            }
        }
        for absent in [
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::Hiken,
            BehaviorState::GomuPistol,
            BehaviorState::Room,
            BehaviorState::Drive,
            BehaviorState::Squash,
        ] {
            assert!(
                frames(absent).is_empty(),
                "Spiderman does not own {absent:?}"
            );
        }
    }

    #[test]
    fn every_state_animates_with_distinct_frames() {
        for &(state, _) in STATES {
            let state_frames = frames(state);
            for first in 0..state_frames.len() {
                for second in (first + 1)..state_frames.len() {
                    assert_ne!(
                        state_frames[first], state_frames[second],
                        "{state:?} frames {first} and {second} duplicate"
                    );
                }
            }
        }
        let walk = frames(BehaviorState::Walk);
        assert_eq!(walk.len(), 4, "Spiderman needs a 4-frame walk cycle");
        assert_ne!(walk[0], walk[2], "opposite walk steps");
    }

    /// Grounded states stand on the bottom row. The wall/swing/hang movement
    /// frames are the documented exceptions: ClimbWall grips the wall side of
    /// the box, and WebSwing/HangUpsideDown hang from a web stub that reaches
    /// the top edge of the frame.
    #[test]
    fn grounded_states_stand_on_the_bottom_row_and_movement_states_anchor_themselves() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Pose,
            BehaviorState::WebShoot,
        ] {
            for (index, frame) in frames(state).iter().enumerate() {
                assert!(
                    bottom_row_has_opaque(frame),
                    "{state:?} frame {index} floats above the floor"
                );
            }
        }
        // ClimbWall draws the wall on the right edge: every frame has limbs
        // touching the wall side and a vertical body spanning the box.
        for (index, frame) in frames(BehaviorState::ClimbWall).iter().enumerate() {
            assert!(
                (0..frame.height())
                    .any(|y| (56..frame.width()).any(|x| frame.pixel(x, y).a == 255)),
                "ClimbWall frame {index} must grip the right wall side"
            );
            assert!(
                top_of(frame) <= 20 && bottom_of(frame) >= 48,
                "ClimbWall frame {index} must draw a vertical body spanning the box"
            );
        }
        // WebSwing and HangUpsideDown hang from a web stub that leaves the
        // frame through the top edge (the full line is drawn at runtime).
        for state in [BehaviorState::WebSwing, BehaviorState::HangUpsideDown] {
            for (index, frame) in frames(state).iter().enumerate() {
                assert!(
                    top_row_has_silk(frame),
                    "{state:?} frame {index} must attach its web stub to the top edge"
                );
            }
        }
    }

    #[test]
    fn spiderman_suit_details_are_visible_in_idle_and_walk() {
        let reds = [SUIT_RED, SUIT_RED_LIGHT, SUIT_RED_DARK];
        let blues = [SUIT_BLUE, SUIT_BLUE_LIGHT, SUIT_BLUE_DARK];
        let boots = [BOOT_RED, BOOT_RED_LIGHT, BOOT_RED_DARK];
        for state in [BehaviorState::Idle, BehaviorState::Walk] {
            for (index, frame) in frames(state).iter().enumerate() {
                assert!(
                    count_colors(frame, &reds) >= 300,
                    "{state:?} frame {index} needs a red suit"
                );
                assert!(
                    count_colors(frame, &blues) >= 120,
                    "{state:?} frame {index} needs blue sides and legs"
                );
                assert!(
                    count_colors(frame, &[WEB_LINE]) >= 30,
                    "{state:?} frame {index} needs black web lines on the red parts"
                );
                assert!(
                    count_colors(frame, &[LENS]) >= 20,
                    "{state:?} frame {index} needs big white eye lenses"
                );
                assert!(
                    count_colors(frame, &[LENS_RIM]) >= 10,
                    "{state:?} frame {index} needs black rims around the lenses"
                );
                assert!(
                    count_colors(frame, &boots) >= 20,
                    "{state:?} frame {index} needs red boots"
                );
                assert!(
                    count_colors(frame, &[EMBLEM]) >= 8,
                    "{state:?} frame {index} needs the chest spider emblem"
                );
            }
        }
    }

    #[test]
    fn big_white_lenses_sit_on_the_red_mask_with_black_rims() {
        let idle = frames(BehaviorState::Idle);
        let frame = &idle[0];
        let lens_pixels: Vec<(u32, u32)> = (0..frame.height())
            .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| frame.pixel(x, y) == LENS)
            .collect();
        assert!(
            lens_pixels.len() >= 24,
            "two big white lenses need at least 24 pixels, got {}",
            lens_pixels.len()
        );
        // Lenses on both sides of the face centre.
        assert!(lens_pixels.iter().any(|&(x, _)| x < 28));
        assert!(lens_pixels.iter().any(|&(x, _)| x > 36));
        // Each lens is ringed in black: a rim pixel touches it.
        for &(x, y) in &lens_pixels {
            let mut rim = false;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx >= 0
                    && ny >= 0
                    && nx < frame.width() as i32
                    && ny < frame.height() as i32
                    && frame.pixel(nx as u32, ny as u32) == LENS_RIM
                {
                    rim = true;
                    break;
                }
            }
            if !rim {
                // Interior lens pixels are surrounded by other lens pixels;
                // only the outer ring must touch the black rim.
                let interior = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(dx, dy)| {
                    frame.pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32) == LENS
                });
                assert!(interior, "lens pixel ({x},{y}) needs a black rim");
            }
        }
    }

    #[test]
    fn spider_emblem_lives_on_details_layer_and_keeps_its_side_when_flipped() {
        for &(state, _) in STATES {
            for (index, frame) in frames(state).iter().enumerate() {
                let anchor = frame.detail_anchor().unwrap_or_else(|| {
                    panic!("{state:?} frame {index} needs a details layer for the emblem")
                });
                let mut emblem_pixels = 0;
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        let pixel = frame.detail_pixel(x, y);
                        if pixel.a != 0 {
                            assert_eq!(
                                pixel, EMBLEM,
                                "{state:?} frame {index} details should be the spider emblem"
                            );
                            emblem_pixels += 1;
                        }
                    }
                }
                assert!(
                    emblem_pixels >= 8,
                    "{state:?} frame {index} needs the chest emblem, got {emblem_pixels}"
                );
                assert!(
                    (0..frame.width()).any(|x| {
                        (0..frame.height())
                            .any(|y| frame.detail_pixel(x, y).a != 0 && x as i32 != anchor)
                    }),
                    "{state:?} frame {index} emblem must have a shape"
                );
                let flipped = frame.flip_horizontal();
                assert_eq!(
                    detail_signature(&flipped),
                    detail_signature(frame),
                    "{state:?} frame {index} emblem must keep its side when flipped"
                );
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        assert_eq!(
                            flipped.base_pixel(x, y),
                            frame.base_pixel(frame.width() - 1 - x, y),
                            "{state:?} frame {index} body must still mirror at ({x},{y})"
                        );
                    }
                }
                assert_eq!(flipped.flip_horizontal(), *frame);
            }
        }
    }

    #[test]
    fn pose_is_a_low_crouch_with_one_hand_on_the_floor() {
        let idle = frames(BehaviorState::Idle);
        let idle_top = top_of(&idle[0]);
        let pose = frames(BehaviorState::Pose);
        assert_eq!(pose.len(), 4, "Pose needs a 4-frame one-shot");
        for (index, frame) in pose.iter().enumerate() {
            assert!(
                bottom_row_has_opaque(frame),
                "Pose frame {index} must stay anchored on the floor"
            );
        }
        for (index, frame) in pose.iter().enumerate().skip(1) {
            let top = top_of(frame);
            assert!(
                top >= idle_top + 4,
                "Pose frame {index} must crouch clearly lower than idle: top {top} vs {idle_top}"
            );
        }
        // The supporting hand is a red glove planted on the bottom row, well
        // away from the feet cluster around the body centre.
        let hand_on_floor = (0..pose[1].width())
            .filter(|&x| {
                matches!(
                    pose[1].pixel(x, pose[1].height() - 1),
                    SUIT_RED
                        | SUIT_RED_LIGHT
                        | SUIT_RED_DARK
                        | BOOT_RED
                        | BOOT_RED_LIGHT
                        | BOOT_RED_DARK
                ) && !(20..=44).contains(&x)
            })
            .count();
        assert!(
            hand_on_floor >= 3,
            "Pose must plant one hand on the floor away from the feet, got {hand_on_floor} pixels"
        );
    }

    #[test]
    fn web_shoot_throws_a_web_line_forward() {
        let shoot = frames(BehaviorState::WebShoot);
        assert_eq!(shoot.len(), 4, "WebShoot needs a 4-frame one-shot");
        let widest = shoot
            .iter()
            .max_by_key(|frame| frame.width())
            .expect("WebShoot frames");
        assert!(
            widest.width() >= 88,
            "WebShoot needs wide frames for the web line, widest {}",
            widest.width()
        );
        assert!(
            shoot.iter().all(|frame| frame.width() % 2 == 0),
            "WebShoot widths must stay even for the integer 2x scale"
        );
        for (index, frame) in shoot.iter().enumerate() {
            assert!(
                bottom_row_has_opaque(frame),
                "WebShoot frame {index} must keep his feet on the floor"
            );
            assert!(
                count_colors(frame, &[SILK, SILK_SHADE]) >= 10,
                "WebShoot frame {index} needs a visible silk web line"
            );
        }
        // The widest frame shoots the web line out beyond the base box.
        let far_silk = (0..widest.height())
            .flat_map(|y| (64..widest.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| matches!(widest.pixel(x, y), SILK | SILK_SHADE))
            .count();
        assert!(
            far_silk >= 12,
            "WebShoot widest frame must shoot silk beyond the base box, got {far_silk} pixels"
        );
        // The web line is a long horizontal strand, not just a blob.
        let silk_span = (0..widest.height())
            .flat_map(|y| (0..widest.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| matches!(widest.pixel(x, y), SILK | SILK_SHADE))
            .map(|(x, _)| x)
            .fold((u32::MAX, 0), |(lo, hi), x| (lo.min(x), hi.max(x)));
        assert!(
            silk_span.1 - silk_span.0 >= 30,
            "WebShoot must reach far with the web line: {silk_span:?}"
        );
    }

    #[test]
    fn web_swing_hangs_from_the_top_edge_and_arcs_side_to_side() {
        let swing = frames(BehaviorState::WebSwing);
        assert_eq!(swing.len(), 4, "WebSwing needs a 4-frame swing cycle");
        let mut centres = Vec::new();
        for (index, frame) in swing.iter().enumerate() {
            assert!(
                top_row_has_silk(frame),
                "WebSwing frame {index} must draw its web stub out of the frame top"
            );
            // The hand grips the line near the top and the body hangs below.
            let body_bottom = bottom_of(frame);
            assert!(
                body_bottom >= 46,
                "WebSwing frame {index} body must hang below the line, bottom {body_bottom}"
            );
            // Body centre of mass sways across the arc.
            let mut sum_x = 0u32;
            let mut count = 0u32;
            for y in 24..frame.height() {
                for x in 0..frame.width() {
                    if frame.pixel(x, y).a == 255 {
                        sum_x += x;
                        count += 1;
                    }
                }
            }
            assert!(count > 0);
            centres.push(sum_x as f32 / count as f32);
        }
        let spread = centres.iter().cloned().fold(f32::MIN, f32::max)
            - centres.iter().cloned().fold(f32::MAX, f32::min);
        assert!(
            spread >= 4.0,
            "WebSwing frames must arc side to side, centres {centres:?}"
        );
    }

    #[test]
    fn hang_upside_down_holds_his_feet_up_and_his_head_down() {
        let hang = frames(BehaviorState::HangUpsideDown);
        assert_eq!(hang.len(), 4, "HangUpsideDown needs a 4-frame sway cycle");
        for (index, frame) in hang.iter().enumerate() {
            assert!(
                top_row_has_silk(frame),
                "HangUpsideDown frame {index} must attach its web stub to the top edge"
            );
            let boots_up = (0..24)
                .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    matches!(frame.pixel(x, y), BOOT_RED | BOOT_RED_LIGHT | BOOT_RED_DARK)
                })
                .count();
            assert!(
                boots_up >= 12,
                "HangUpsideDown frame {index} must hold his red boots up near the web, got {boots_up}"
            );
            let lenses_down = (36..frame.height())
                .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
                .filter(|&(x, y)| frame.pixel(x, y) == LENS)
                .count();
            assert!(
                lenses_down >= 16,
                "HangUpsideDown frame {index} must hang his mask upside down, got {lenses_down} lens pixels low"
            );
        }
    }
}
