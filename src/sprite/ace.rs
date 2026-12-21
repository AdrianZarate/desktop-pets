//! Portgas D. Ace (One Piece) chibi pixel art.

use super::*;
use crate::behavior::BehaviorState;

pub(super) const HAT: Rgba = Rgba::new(242, 132, 44, 255);
pub(super) const HAT_LIGHT: Rgba = Rgba::new(255, 178, 82, 255);
pub(super) const HAT_DARK: Rgba = Rgba::new(186, 84, 28, 255);
const HAT_BAND: Rgba = Rgba::new(104, 52, 36, 255);
pub(super) const HAIR: Rgba = Rgba::new(38, 34, 42, 255);
pub(super) const HAIR_LIGHT: Rgba = Rgba::new(72, 64, 78, 255);
pub(super) const SKIN: Rgba = Rgba::new(244, 194, 148, 255);
pub(super) const SKIN_LIGHT: Rgba = Rgba::new(255, 224, 190, 255);
pub(super) const SKIN_SHADOW: Rgba = Rgba::new(204, 148, 106, 255);
pub(super) const FRECKLE: Rgba = Rgba::new(166, 104, 72, 255);
pub(super) const BEAD: Rgba = Rgba::new(206, 44, 48, 255);
pub(super) const BEAD_LIGHT: Rgba = Rgba::new(248, 104, 92, 255);
pub(super) const SHORTS: Rgba = Rgba::new(42, 40, 50, 255);
pub(super) const SHORTS_LIGHT: Rgba = Rgba::new(78, 74, 88, 255);
pub(super) const SHORTS_DARK: Rgba = Rgba::new(26, 24, 32, 255);
pub(super) const BELT: Rgba = Rgba::new(92, 66, 48, 255);
pub(super) const POUCH: Rgba = Rgba::new(236, 138, 48, 255);
pub(super) const POUCH_LIGHT: Rgba = Rgba::new(255, 188, 102, 255);
const POUCH_DARK: Rgba = Rgba::new(172, 88, 30, 255);
pub(super) const BOOT: Rgba = Rgba::new(46, 40, 48, 255);
pub(super) const BOOT_DARK: Rgba = Rgba::new(28, 24, 32, 255);
pub(super) const BOOT_LIGHT: Rgba = Rgba::new(96, 86, 100, 255);
/// Muted dark navy/indigo for the ASCE tattoo so it sits quietly on the skin.
pub(super) const TATTOO: Rgba = Rgba::new(44, 50, 88, 255);
/// Muted red slash crossing out the S of the tattoo.
pub(super) const TATTOO_CROSS: Rgba = Rgba::new(156, 52, 48, 255);
pub(super) const FACE_BADGE: Rgba = Rgba::new(255, 248, 226, 255);
pub(super) const FACE_BADGE_SHADE: Rgba = Rgba::new(210, 190, 158, 255);
pub(super) const FACE_BADGE_INK: Rgba = Rgba::new(44, 34, 36, 255);
pub(super) const FLAME_RED: Rgba = Rgba::new(226, 64, 38, 255);
pub(super) const FLAME_ORANGE: Rgba = Rgba::new(248, 132, 40, 255);
pub(super) const FLAME_YELLOW: Rgba = Rgba::new(255, 214, 92, 255);
pub(super) const FLAME_PALE: Rgba = Rgba::new(255, 244, 190, 255);
const MOUTH_LINE: Rgba = Rgba::new(132, 74, 74, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(120, 54, 60, 255);
const EYE_WHITE: Rgba = Rgba::new(250, 246, 238, 255);

const BASE_FEET_Y: i32 = 63;
const BODY_CX: i32 = 32;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Hiken => (0..GOMU_HIKEN_FRAMES).map(hiken).collect(),
        BehaviorState::MeraMera => (0..4).map(meramera).collect(),
        BehaviorState::HatBow => (0..4).map(hat_bow).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    Open,
    Blink,
    Fierce,
    Closed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Smile,
    Grin,
    Open,
    Soft,
}

#[derive(Clone, Copy)]
struct Face {
    eyes: Eyes,
    mouth: Mouth,
}

impl Face {
    fn new(eyes: Eyes, mouth: Mouth) -> Self {
        Self { eyes, mouth }
    }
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

fn set_over_empty(canvas: &mut Canvas, x: i32, y: i32, color: Rgba) {
    if x < 0 || y < 0 || x >= canvas.width as i32 || y >= canvas.height as i32 {
        return;
    }
    let index = (y as u32 * canvas.width + x as u32) as usize;
    if canvas.pixels[index].a != 0 {
        return;
    }
    canvas.set(x, y, color);
}

fn draw_boot(canvas: &mut Canvas, foot_x: i32, bottom_y: i32) {
    let top = bottom_y - 6;
    canvas.fill_rect(foot_x - 3, top, foot_x + 3, top, BOOT_LIGHT);
    canvas.fill_rect(foot_x - 3, top + 1, foot_x + 3, bottom_y - 1, BOOT);
    canvas.fill_rect(foot_x - 3, bottom_y - 1, foot_x + 3, bottom_y, BOOT_DARK);
    canvas.fill_rect(foot_x + 2, top + 1, foot_x + 3, bottom_y - 2, BOOT_DARK);
    canvas.set(foot_x - 2, top + 2, BOOT_LIGHT);
    canvas.set(foot_x - 1, top + 3, BOOT_LIGHT);
    canvas.fill_rect(foot_x - 3, top + 4, foot_x + 3, top + 4, BOOT_DARK);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip = (cx + side * 4, 54 + oy);
        let foot_x = cx + side * 4 + leg.step;
        let bottom = feet_y - leg.lift;
        canvas.capsule_shaded(hip, (foot_x, bottom - 5), 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
        draw_boot(canvas, foot_x, bottom);
    }
}

fn draw_shorts(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 46 + oy;
    let split = 50 + oy;
    let bottom = 54 + oy;
    canvas.fill_rect(cx - 8, top, cx + 8, split, SHORTS);
    canvas.fill_rect(cx - 8, split + 1, cx - 2, bottom, SHORTS);
    canvas.fill_rect(cx + 2, split + 1, cx + 8, bottom, SHORTS);
    canvas.fill_rect(cx - 8, top, cx - 5, top + 2, SHORTS_LIGHT);
    canvas.fill_rect(cx + 6, top, cx + 8, bottom, SHORTS_DARK);
    canvas.fill_rect(cx - 8, split, cx + 8, split, SHORTS_DARK);
    canvas.fill_rect(cx - 1, top + 1, cx, split, SHORTS_DARK);
    canvas.fill_rect(cx - 8, bottom, cx - 2, bottom, SHORTS_DARK);
    canvas.fill_rect(cx + 2, bottom, cx + 8, bottom, SHORTS_DARK);
    // Belt across the waist with a bright buckle.
    canvas.fill_rect(cx - 8, top, cx + 8, top, BELT);
    canvas.fill_rect(cx - 1, top, cx + 1, top, POUCH_LIGHT);
}

/// The orange belt pouch hanging from the belt on his right hip (screen-left).
/// It lives on the unmirrored details layer so it stays on the screen-left
/// side of his body in both facings.
fn draw_pouch(details: &mut Canvas, cx: i32, oy: i32) {
    let top = 46 + oy;
    details.fill_rect(cx - 12, top + 1, cx - 7, top + 5, POUCH);
    details.fill_rect(cx - 12, top + 1, cx - 7, top + 2, POUCH_LIGHT);
    details.fill_rect(cx - 12, top + 5, cx - 7, top + 5, POUCH_DARK);
    details.set(cx - 9, top + 3, POUCH_LIGHT);
}

/// Keeps the pouch behind the art the base draws in front of that hip: his
/// arms and hands, and the hat when he holds it in front of his belly.
fn mask_pouch(details: &mut Canvas, base: &Canvas) {
    for (index, pixel) in details.pixels.iter_mut().enumerate() {
        if !matches!(*pixel, POUCH | POUCH_LIGHT | POUCH_DARK) {
            continue;
        }
        if matches!(
            base.pixels[index],
            SKIN | SKIN_LIGHT | SKIN_SHADOW | HAT | HAT_LIGHT | HAT_DARK | HAT_BAND
        ) {
            *pixel = Rgba::transparent();
        }
    }
}

/// Gives the pouch its dark outline on the details layer wherever the mirrored
/// base silhouette leaves a gap, without painting over base art.
fn outline_pouch(details: &mut Canvas, base: &Canvas) {
    let source = details.pixels.clone();
    let width = details.width as i32;
    let height = details.height as i32;
    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) as usize;
            if source[index].a != 0 || base.pixels[index].a != 0 {
                continue;
            }
            let touches_pouch = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let nx = x + dx;
                let ny = y + dy;
                if nx < 0 || ny < 0 || nx >= width || ny >= height {
                    return false;
                }
                matches!(
                    source[(ny * width + nx) as usize],
                    POUCH | POUCH_LIGHT | POUCH_DARK
                )
            });
            if touches_pouch {
                details.pixels[index] = OUTLINE;
            }
        }
    }
}

/// Finalizes an Ace frame with its unmirrored details layer (tattoo, pouch and
/// hat badges) anchored to the body centre.
fn finish_ace(canvas: Canvas, mut details: Canvas, anchor_x: i32) -> Sprite {
    mask_pouch(&mut details, &canvas);
    outline_pouch(&mut details, &canvas);
    finish_layered(canvas, None, Some((details, anchor_x)), |_| {})
}

fn draw_torso(canvas: &mut Canvas, cx: i32, top: i32, bottom: i32) {
    let mid = (top + bottom) / 2;
    let ry = ((bottom - top) / 2).max(2);
    // Slim bare chest and stomach.
    canvas.fill_ellipse(cx, mid, 8, ry, SKIN);
    canvas.fill_rect(cx - 7, top, cx + 7, bottom, SKIN);
    canvas.fill_rect(cx - 7, top + 1, cx - 5, top + 3, SKIN_LIGHT);
    canvas.fill_rect(cx + 5, top + 1, cx + 7, bottom - 1, SKIN_SHADOW);
    canvas.fill_ellipse(cx + 7, mid, 1, 4, SKIN_SHADOW);
    // Collarbones and subtle pec/ab shading.
    canvas.fill_rect(cx - 4, top + 2, cx - 1, top + 2, SKIN_SHADOW);
    canvas.fill_rect(cx + 1, top + 2, cx + 4, top + 2, SKIN_SHADOW);
    canvas.set(cx - 4, top + 4, SKIN_SHADOW);
    canvas.set(cx + 4, top + 4, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top + 3, cx + 1, top + 4, SKIN_LIGHT);
    if bottom - top >= 8 {
        canvas.fill_rect(cx, top + 5, cx, bottom - 2, SKIN_SHADOW);
        canvas.set(cx - 2, top + 5, SKIN_SHADOW);
        canvas.set(cx + 2, top + 5, SKIN_SHADOW);
        canvas.set(cx - 3, top + 7, SKIN_SHADOW);
        canvas.set(cx + 3, top + 7, SKIN_SHADOW);
    }
    // Neck joining the head to the bare shoulders.
    canvas.fill_rect(cx - 2, top - 4, cx + 2, top, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 4, cx + 1, top - 1, SKIN);
}

fn draw_upper_arms(canvas: &mut Canvas, cx: i32, shoulder_y: i32) {
    // Slim upper arms angled down from the shoulders, close to the torso.
    for side in [-1, 1] {
        let shoulder = (cx + side * 8, shoulder_y);
        let elbow = (cx + side * 16, shoulder_y + 5);
        canvas.capsule_shaded(shoulder, elbow, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    }
}

fn draw_forearm(canvas: &mut Canvas, elbow: (i32, i32), hand: (i32, i32)) {
    canvas.capsule_shaded(elbow, hand, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    canvas.fill_circle(hand.0, hand.1, 2, SKIN);
    canvas.set(hand.0 - 1, hand.1 - 1, SKIN_LIGHT);
    canvas.set(hand.0 + 1, hand.1 + 1, SKIN_SHADOW);
}

fn standard_forearms(
    canvas: &mut Canvas,
    cx: i32,
    shoulder_y: i32,
    swing_left: i32,
    swing_right: i32,
) {
    let l_elbow = (cx - 16, shoulder_y + 5);
    let r_elbow = (cx + 16, shoulder_y + 5);
    let l_hand = (cx - 14, shoulder_y + 11 + swing_left);
    let r_hand = (cx + 14, shoulder_y + 11 + swing_right);
    draw_forearm(canvas, l_elbow, l_hand);
    draw_forearm(canvas, r_elbow, r_hand);
}

fn raised_forearms(canvas: &mut Canvas, cx: i32, shoulder_y: i32, lift: i32) {
    let l_elbow = (cx - 16, shoulder_y + 5);
    let r_elbow = (cx + 16, shoulder_y + 5);
    let l_hand = (cx - 18, shoulder_y - 20 + lift);
    let r_hand = (cx + 18, shoulder_y - 20 + lift);
    draw_forearm(canvas, l_elbow, l_hand);
    draw_forearm(canvas, r_elbow, r_hand);
}

fn draw_beads(canvas: &mut Canvas, cx: i32, top: i32) {
    let beads = [
        (-7, 2),
        (-5, 3),
        (-3, 4),
        (-1, 5),
        (1, 5),
        (3, 4),
        (5, 3),
        (7, 2),
    ];
    for (dx, dy) in beads {
        let x = cx + dx;
        let y = top + dy;
        canvas.fill_circle(x, y, 1, BEAD);
        canvas.set(x - 1, y - 1, BEAD_LIGHT);
        canvas.set(x, y + 1, SHORTS_DARK);
    }
}

const BADGE_ROWS: [i32; 7] = [3, 5, 7, 7, 7, 5, 3];

/// A 7x7 round light disc with either a curved smile or a curved frown.
fn draw_badge(canvas: &mut Canvas, hx: i32, hy: i32, smiling: bool) {
    for (row, width) in BADGE_ROWS.iter().enumerate() {
        let half = width / 2;
        let y = hy - 3 + row as i32;
        canvas.fill_rect(hx - half, y, hx + half, y, FACE_BADGE);
    }
    canvas.fill_rect(hx - 1, hy + 3, hx + 1, hy + 3, FACE_BADGE_SHADE);
    canvas.set(hx - 1, hy - 1, FACE_BADGE_INK);
    canvas.set(hx + 1, hy - 1, FACE_BADGE_INK);
    if smiling {
        canvas.set(hx - 2, hy + 1, FACE_BADGE_INK);
        canvas.set(hx - 1, hy + 2, FACE_BADGE_INK);
        canvas.set(hx, hy + 2, FACE_BADGE_INK);
        canvas.set(hx + 1, hy + 2, FACE_BADGE_INK);
        canvas.set(hx + 2, hy + 1, FACE_BADGE_INK);
    } else {
        canvas.set(hx - 2, hy + 2, FACE_BADGE_INK);
        canvas.set(hx - 1, hy + 1, FACE_BADGE_INK);
        canvas.set(hx, hy + 1, FACE_BADGE_INK);
        canvas.set(hx + 1, hy + 1, FACE_BADGE_INK);
        canvas.set(hx + 2, hy + 2, FACE_BADGE_INK);
    }
}

fn draw_hat(canvas: &mut Canvas, hx: i32, y0: i32) {
    // Brim underside and top.
    canvas.fill_ellipse(hx, y0 + 2, 17, 4, HAT_DARK);
    canvas.fill_ellipse(hx, y0, 17, 4, HAT);
    // Curled-up cowboy sides.
    canvas.fill_ellipse(hx - 13, y0 - 2, 4, 3, HAT_LIGHT);
    canvas.fill_ellipse(hx + 13, y0 - 2, 4, 3, HAT);
    canvas.fill_ellipse(hx + 14, y0 + 1, 3, 2, HAT_DARK);
    canvas.fill_rect(hx - 16, y0 - 3, hx - 14, y0 - 2, HAT_LIGHT);
    canvas.fill_rect(hx + 14, y0 - 3, hx + 16, y0 - 2, HAT);
    // Rounded crown with a bright top and shaded right side.
    canvas.fill_ellipse(hx, y0 - 6, 10, 7, HAT);
    canvas.fill_rect(hx - 9, y0 - 6, hx + 9, y0 - 2, HAT);
    canvas.fill_ellipse(hx, y0 - 12, 8, 3, HAT_LIGHT);
    canvas.fill_ellipse(hx + 6, y0 - 7, 4, 5, HAT_DARK);
    canvas.fill_rect(hx - 5, y0 - 8, hx - 3, y0 - 5, HAT_LIGHT);
    // Dark band around the base of the crown, above the brim.
    canvas.fill_rect(hx - 9, y0 - 4, hx + 9, y0 - 4, HAT_BAND);
    canvas.fill_rect(hx - 8, y0 - 3, hx + 8, y0 - 3, HAT_BAND);
}

/// The two round face badges on the front of the crown: the happy one always
/// on the screen-left, the sad one always on the screen-right. They live on
/// the details layer so they keep their screen side when the sprite flips and
/// follow the hat wherever it moves.
fn draw_hat_badges(details: &mut Canvas, hx: i32, y0: i32) {
    draw_badge(details, hx - 5, y0 - 8, true);
    draw_badge(details, hx + 5, y0 - 8, false);
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Black wavy hair mass with curls framing the face.
    canvas.fill_ellipse(cx, cy - 2, 12, 10, HAIR);
    for (dx, dy, rx, ry) in [
        (-12, 0, 3, 4),
        (-13, 5, 2, 4),
        (-10, 9, 2, 3),
        (-9, 12, 2, 2),
        (12, 0, 3, 4),
        (13, 5, 2, 4),
        (10, 9, 2, 3),
        (9, 12, 2, 2),
        (-11, -5, 3, 3),
        (11, -5, 3, 3),
    ] {
        canvas.fill_ellipse(cx + dx, cy + dy, rx, ry, HAIR);
    }
    for (dx, dy) in [(-12, 1), (-13, 6), (12, 0), (13, 6), (-10, 8), (10, 9)] {
        canvas.set(cx + dx, cy + dy, HAIR_LIGHT);
    }
    // Ears peeking through the hair.
    for side in [-1, 1] {
        canvas.fill_ellipse(cx + side * 10, cy + 1, 2, 3, SKIN);
        canvas.set(cx + side * 10, cy + 2, SKIN_SHADOW);
    }
    // Face with a light chin.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 6, 6, 3, SKIN_LIGHT);
    for side in [-1, 1] {
        canvas.set(cx + side * 8, cy, SKIN_SHADOW);
        canvas.set(cx + side * 7, cy + 5, SKIN_SHADOW);
    }
    // Wavy fringe under the hat brim.
    canvas.fill_triangle((cx - 8, cy - 6), (cx - 4, cy - 7), (cx - 6, cy - 2), HAIR);
    canvas.fill_triangle((cx - 3, cy - 7), (cx + 1, cy - 8), (cx - 1, cy - 3), HAIR);
    canvas.fill_triangle((cx + 2, cy - 7), (cx + 6, cy - 7), (cx + 4, cy - 2), HAIR);
    canvas.fill_triangle((cx + 6, cy - 6), (cx + 9, cy - 4), (cx + 7, cy - 1), HAIR);
    canvas.set(cx - 5, cy - 4, HAIR_LIGHT);
    canvas.set(cx + 5, cy - 4, HAIR_LIGHT);
    draw_face(canvas, cx, cy, face);
}

fn draw_face(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    for side in [-1, 1] {
        let ex = cx + side * 4;
        match face.eyes {
            Eyes::Open => {
                canvas.fill_rect(ex - 2, cy - 1, ex + 2, cy + 1, EYE_WHITE);
                canvas.fill_rect(ex - 1, cy - 1, ex + 1, cy + 1, EYE);
                canvas.set(ex - 1, cy - 1, HIGHLIGHT);
                canvas.fill_rect(ex - 2, cy - 3, ex + 2, cy - 3, HAIR);
            }
            Eyes::Blink => {
                canvas.fill_rect(ex - 2, cy + 1, ex + 2, cy + 1, EYE);
                canvas.set(ex - 3, cy, EYE);
                canvas.set(ex + 3, cy, EYE);
                canvas.fill_rect(ex - 2, cy - 3, ex + 2, cy - 3, HAIR);
            }
            Eyes::Fierce => {
                canvas.fill_rect(ex - 2, cy - 1, ex + 2, cy + 1, EYE_WHITE);
                canvas.fill_rect(ex - 1, cy - 1, ex + 1, cy + 1, EYE);
                canvas.set(ex - 1, cy - 1, HIGHLIGHT);
                canvas.set(ex - side * 3, cy - 3, HAIR);
                canvas.set(ex - side * 2, cy - 2, HAIR);
                canvas.fill_rect(ex - 1, cy - 3, ex + 1, cy - 3, HAIR);
                canvas.set(ex + side * 2, cy - 4, HAIR);
            }
            Eyes::Closed => {
                canvas.fill_rect(ex - 2, cy + 1, ex + 2, cy + 1, EYE);
                canvas.set(ex - 3, cy, EYE);
                canvas.set(ex + 3, cy, EYE);
                canvas.fill_rect(ex - 2, cy - 3, ex + 2, cy - 3, HAIR);
            }
        }
    }
    // Small nose and three freckles on each cheek.
    canvas.set(cx, cy + 3, SKIN_SHADOW);
    for side in [-1, 1] {
        canvas.set(cx + side * 5, cy + 2, FRECKLE);
        canvas.set(cx + side * 6, cy + 3, FRECKLE);
        canvas.set(cx + side * 7, cy + 2, FRECKLE);
    }
    draw_mouth(canvas, cx, cy, face.mouth);
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: Mouth) {
    let my = cy + 6;
    match mouth {
        Mouth::Smile => {
            // Relaxed confident closed smile with a slightly lifted corner.
            canvas.fill_rect(cx - 2, my, cx + 1, my, MOUTH_LINE);
            canvas.set(cx - 3, my - 1, MOUTH_LINE);
            canvas.set(cx + 2, my - 1, MOUTH_LINE);
            canvas.set(cx + 3, my - 2, MOUTH_LINE);
            canvas.set(cx, my + 1, SKIN_SHADOW);
        }
        Mouth::Grin => {
            // Open happy grin, used only for the action gestures.
            canvas.fill_ellipse(cx, my, 5, 2, EYE);
            canvas.fill_ellipse(cx, my, 4, 1, EYE_WHITE);
            canvas.set(cx - 1, my + 1, EYE);
            canvas.set(cx + 1, my + 1, EYE);
            canvas.set(cx - 5, my - 1, EYE);
            canvas.set(cx + 5, my - 1, EYE);
        }
        Mouth::Open => {
            canvas.fill_ellipse(cx, my, 4, 3, EYE);
            canvas.fill_ellipse(cx, my + 1, 3, 2, MOUTH_INSIDE);
            canvas.fill_rect(cx - 2, my - 2, cx + 2, my - 2, EYE_WHITE);
        }
        Mouth::Soft => {
            canvas.fill_rect(cx - 2, my, cx + 2, my, MOUTH_LINE);
            canvas.set(cx - 2, my - 1, MOUTH_LINE);
            canvas.set(cx + 2, my - 1, MOUTH_LINE);
        }
    }
}

/// Four tiny navy glyph marks along the left upper arm (screen-right); the
/// second mark is crossed by a muted red slash. All pixels sit on the arm
/// outside the torso and stay on that side through the DetailLayer flip.
fn draw_tattoo(details: &mut Canvas, cx: i32, shoulder_y: i32) {
    for k in 0..4 {
        let gx = cx + 10 + k * 2;
        let gy = shoulder_y + 1 + k;
        for dy in 0..2 {
            for dx in 0..2 {
                details.set(gx + dx, gy + dy, TATTOO);
            }
        }
    }
    // Red slash crossing out the S (second mark).
    details.set(cx + 11, shoulder_y + 4, TATTOO_CROSS);
    details.set(cx + 12, shoulder_y + 3, TATTOO_CROSS);
    details.set(cx + 13, shoulder_y + 2, TATTOO_CROSS);
}

fn draw_body(
    canvas: &mut Canvas,
    details: &mut Canvas,
    feet_y: i32,
    bob: i32,
    bend: i32,
    legs: [Leg; 2],
    face: &Face,
) {
    let oy = oy_of(feet_y, bob);
    let shoulder_y = 38 + oy + bend;
    let top = 35 + oy + bend;
    let bottom = 45 + oy;
    draw_legs(canvas, BODY_CX, feet_y, oy, legs);
    draw_shorts(canvas, BODY_CX, oy);
    draw_pouch(details, BODY_CX, oy);
    draw_torso(canvas, BODY_CX, top, bottom);
    draw_upper_arms(canvas, BODY_CX, shoulder_y);
    draw_beads(canvas, BODY_CX, top);
    draw_head(canvas, BODY_CX, 26 + oy + bend, face);
    draw_tattoo(details, BODY_CX, shoulder_y);
}

fn draw_fire_ball(canvas: &mut Canvas, cx: i32, cy: i32, radius: i32) {
    canvas.fill_circle(cx, cy, radius, FLAME_RED);
    canvas.fill_circle(cx, cy, (radius - 1).max(1), FLAME_ORANGE);
    canvas.fill_circle(cx - 1, cy - 1, (radius - 2).max(1), FLAME_YELLOW);
    canvas.fill_circle(cx - 1, cy - 1, (radius - 4).max(1), FLAME_PALE);
}

fn draw_fist(canvas: &mut Canvas, cx: i32, cy: i32, r: i32) {
    canvas.fill_circle(cx, cy, r, SKIN);
    canvas.fill_circle(
        cx - (r / 3).max(1),
        cy - (r / 3).max(1),
        (r - 2).max(2),
        SKIN_LIGHT,
    );
    if r >= 4 {
        canvas.fill_circle(
            cx + (r / 3).max(1),
            cy + (r / 3).max(1),
            (r - 3).max(1),
            SKIN_SHADOW,
        );
    }
    for i in [-1, 0, 1] {
        let x = cx + i * 2;
        let top = if i == 0 { cy - r + 1 } else { cy - r + 2 };
        canvas.fill_rect(x, top, x, cy - 1, SKIN_SHADOW);
    }
}

/// A billowing cone/blob of fire from `base` to the front at `fist`, built from
/// layered red/orange/yellow/pale blobs with irregular flame tongues.
fn draw_fire_burst(
    canvas: &mut Canvas,
    base: (i32, i32),
    fist: (i32, i32),
    front_radius: i32,
    phase: usize,
) {
    let bx = base.0 as f32;
    let by = base.1 as f32;
    let dx = fist.0 as f32 - bx;
    let dy = fist.1 as f32 - by;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let ux = dx / len;
    let uy = dy / len;
    let nx = -uy;
    let ny = ux;
    let front = front_radius as f32;

    // Layered cone that widens from the arm toward the fist.
    let layers = [
        (1.0_f32, FLAME_RED),
        (0.76, FLAME_ORANGE),
        (0.52, FLAME_YELLOW),
        (0.30, FLAME_PALE),
    ];
    let steps = ((len / 2.0).ceil() as i32).max(3);
    for (scale, color) in layers {
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let radius = ((2.0 + (front - 2.0) * t) * scale).round().max(1.0) as i32;
            let cx = (bx + dx * t).round() as i32;
            let cy = (by + dy * t).round() as i32;
            canvas.fill_circle(cx, cy, radius, color);
        }
    }

    // Irregular flame tongues licking above and below the cone.
    let lobes = 5 + phase % 2;
    for k in 0..lobes {
        let t = 0.22 + 0.60 * ((k as f32 + 0.5) / lobes as f32);
        let cx = bx + dx * t;
        let cy = by + dy * t;
        let r = 2.0 + (front - 2.0) * t;
        let side = if (k + phase).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let tongue = 2.0 + ((k * 3 + phase * 2) % 4) as f32;
        let base_x = (cx + nx * side * r * 0.55).round() as i32;
        let base_y = (cy + ny * side * r * 0.55).round() as i32;
        let tip_x = (cx + nx * side * (r + tongue) + ux * 2.0).round() as i32;
        let tip_y = (cy + ny * side * (r + tongue) + uy * 2.0).round() as i32;
        canvas.capsule((base_x, base_y), (tip_x, tip_y), 2, FLAME_RED);
        canvas.fill_circle(tip_x, tip_y, 2, FLAME_RED);
        let inner_x = (base_x as f32 + nx * side * (r + tongue * 0.45)).round() as i32;
        let inner_y = (base_y as f32 + ny * side * (r + tongue * 0.45)).round() as i32;
        canvas.capsule((base_x, base_y), (inner_x, inner_y), 1, FLAME_ORANGE);
        canvas.fill_circle(inner_x, inner_y, 1, FLAME_YELLOW);
    }

    // Billowing puffs around and in front of the fist.
    let puffs = [
        (0.95_f32, 0.0_f32, 0.55_f32),
        (0.55, 0.75, 0.45),
        (0.55, -0.75, 0.45),
        (0.25, 1.0, 0.35),
        (0.25, -1.0, 0.35),
        (0.80, 0.45, 0.30),
    ];
    let fx = fist.0 as f32;
    let fy = fist.1 as f32;
    for (along, lateral, size) in puffs {
        let px = (fx + ux * along * front + nx * lateral * front).round() as i32;
        let py = (fy + uy * along * front + ny * lateral * front).round() as i32;
        let r = (front * size).round().max(2.0) as i32;
        canvas.fill_circle(px, py, r, FLAME_RED);
        canvas.fill_circle(px, py, (r - 1).max(1), FLAME_ORANGE);
        canvas.fill_circle(px - 1, py - 1, (r - 2).max(1), FLAME_YELLOW);
        if r >= 4 {
            canvas.fill_circle(px - 1, py - 1, 1, FLAME_PALE);
        }
    }
    draw_fire_ball(canvas, fist.0, fist.1, front_radius.max(3) / 2 + 1);
}

const GOMU_HIKEN_FRAMES: usize = 10;
const HIKEN_FRAME_WIDTHS: [u32; GOMU_HIKEN_FRAMES] = [64, 72, 80, 88, 96, 96, 92, 84, 76, 64];
const HIKEN_FIST_X: [i32; GOMU_HIKEN_FRAMES] = [0, 52, 59, 66, 73, 76, 73, 66, 58, 0];
const HIKEN_FIST_R: [i32; GOMU_HIKEN_FRAMES] = [4, 5, 6, 6, 7, 7, 7, 6, 5, 4];
const HIKEN_FRONT_R: [i32; GOMU_HIKEN_FRAMES] = [5, 5, 7, 8, 9, 10, 9, 8, 6, 5];

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, face, swing_left, swing_right) = match index % 3 {
        0 => (0, Face::new(Eyes::Open, Mouth::Smile), 0, 0),
        1 => (-1, Face::new(Eyes::Open, Mouth::Smile), 1, -1),
        _ => (0, Face::new(Eyes::Blink, Mouth::Smile), 0, 0),
    };
    draw_body(
        &mut canvas,
        &mut details,
        feet_y,
        bob,
        0,
        [Leg::stand(), Leg::stand()],
        &face,
    );
    let oy = oy_of(feet_y, bob);
    standard_forearms(&mut canvas, 32, 38 + oy, swing_left, swing_right);
    draw_hat(&mut canvas, 32, 17 + oy);
    draw_hat_badges(&mut details, 32, 17 + oy);
    finish_ace(canvas, details, 32)
}

fn walk(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs, face, swing_left, swing_right) = match index % 4 {
        0 => (
            -1,
            [Leg::step(-2, 2), Leg::step(2, 0)],
            Face::new(Eyes::Open, Mouth::Smile),
            2,
            -2,
        ),
        1 => (
            0,
            [Leg::step(-2, 0), Leg::step(2, 2)],
            Face::new(Eyes::Open, Mouth::Smile),
            -1,
            1,
        ),
        2 => (
            -1,
            [Leg::step(-3, 2), Leg::step(3, 0)],
            Face::new(Eyes::Open, Mouth::Smile),
            -2,
            2,
        ),
        _ => (
            0,
            [Leg::step(-3, 0), Leg::step(3, 2)],
            Face::new(Eyes::Open, Mouth::Smile),
            1,
            -1,
        ),
    };
    draw_body(&mut canvas, &mut details, feet_y, bob, 0, legs, &face);
    let oy = oy_of(feet_y, bob);
    standard_forearms(&mut canvas, 32, 38 + oy, swing_left, swing_right);
    draw_hat(&mut canvas, 32, 17 + oy);
    draw_hat_badges(&mut details, 32, 17 + oy);
    finish_ace(canvas, details, 32)
}

fn hiken(index: usize) -> Sprite {
    let width = HIKEN_FRAME_WIDTHS[index];
    let mut canvas = Canvas::new(width, 64);
    let mut details = Canvas::new(width, 64);
    let feet_y = BASE_FEET_Y;
    let bob = if index == 0 || index == 9 { 0 } else { -1 };
    let bend = match index {
        0 | 9 => 1,
        1..=3 => 2,
        _ => 2,
    };
    let legs = if index == 0 || index == 9 {
        [Leg::step(-2, 0), Leg::step(2, 0)]
    } else {
        [Leg::step(-4, 0), Leg::step(4, 0)]
    };
    let face = match index {
        0 | 9 => Face::new(Eyes::Fierce, Mouth::Grin),
        1..=3 => Face::new(Eyes::Fierce, Mouth::Open),
        _ => Face::new(Eyes::Open, Mouth::Open),
    };
    draw_body(&mut canvas, &mut details, feet_y, bob, bend, legs, &face);
    let oy = oy_of(feet_y, bob);
    let shoulder_y = 38 + oy + bend;
    // Braced right arm (viewer's left), curled close to the chest.
    let guard_hand = if index == 0 || index == 9 {
        (22, shoulder_y + 7)
    } else {
        (24, shoulder_y + 6)
    };
    draw_forearm(&mut canvas, (16, shoulder_y + 5), guard_hand);
    let fist_x = HIKEN_FIST_X[index];
    if fist_x == 0 {
        let hand = (49, shoulder_y + 8);
        draw_forearm(&mut canvas, (48, shoulder_y + 5), hand);
        draw_fire_burst(&mut canvas, (45, shoulder_y + 8), hand, 5, index);
        draw_fist(&mut canvas, hand.0, hand.1, HIKEN_FIST_R[index]);
    } else {
        let fist_y = shoulder_y + 2;
        let fist_r = HIKEN_FIST_R[index];
        let front_r = HIKEN_FRONT_R[index];
        draw_fire_burst(
            &mut canvas,
            (51, shoulder_y + 4),
            (fist_x, fist_y),
            front_r,
            index,
        );
        draw_fist(&mut canvas, fist_x, fist_y, fist_r);
    }
    draw_hat(&mut canvas, 32, 17 + oy + bend);
    draw_hat_badges(&mut details, 32, 17 + oy + bend);
    finish_ace(canvas, details, 32)
}

fn draw_flame_tongue(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    height: i32,
    max_half: i32,
    phase: i32,
) {
    if height <= 0 {
        return;
    }
    for i in 0..=height {
        let y = base_y - i;
        let t = i as f32 / height as f32;
        let wobble = if ((i + phase) / 5) % 2 == 0 {
            0
        } else if phase % 2 == 0 {
            1
        } else {
            -1
        };
        let taper = (1.0 - t).powf(0.8);
        let half = ((max_half as f32 * taper).round() as i32 + 1).max(1);
        let center = cx + wobble;
        for x in (center - half)..=(center + half) {
            let a = (x - center).abs();
            let color = if a == half {
                FLAME_RED
            } else if a == half - 1 {
                FLAME_ORANGE
            } else if a == 0 {
                FLAME_PALE
            } else {
                FLAME_YELLOW
            };
            set_over_empty(canvas, x, y, color);
        }
    }
}

fn draw_aura(canvas: &mut Canvas, cx: i32, index: usize) {
    let p = index as i32;
    let shift = p % 2;
    draw_flame_tongue(canvas, cx - 20 - shift, 60, 46, 5, p);
    draw_flame_tongue(canvas, cx - 16, 60, 30, 4, p + 1);
    draw_flame_tongue(canvas, cx - 24 + shift, 57, 38, 4, p + 2);
    draw_flame_tongue(canvas, cx + 20 + shift, 60, 48, 5, p + 3);
    draw_flame_tongue(canvas, cx + 16, 60, 32, 4, p + 4);
    draw_flame_tongue(canvas, cx + 23 - shift, 57, 40, 4, p + 5);
    draw_flame_tongue(canvas, cx - 10, 54, 18, 3, p + 6);
    draw_flame_tongue(canvas, cx + 10, 54, 20, 3, p + 7);
}

fn meramera(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let bob = match index {
        0 => -1,
        1 => -2,
        2 => -1,
        _ => 0,
    };
    let face = match index {
        0 | 1 => Face::new(Eyes::Fierce, Mouth::Grin),
        _ => Face::new(Eyes::Open, Mouth::Grin),
    };
    draw_body(
        &mut canvas,
        &mut details,
        feet_y,
        bob,
        0,
        [Leg::stand(), Leg::stand()],
        &face,
    );
    let oy = oy_of(feet_y, bob);
    raised_forearms(&mut canvas, 32, 38 + oy, index as i32);
    draw_hat(&mut canvas, 32, 17 + oy);
    draw_hat_badges(&mut details, 32, 17 + oy);
    draw_aura(&mut canvas, 32, index);
    finish_ace(canvas, details, 32)
}

fn hat_bow(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    // The hat stays centred on the body in every frame so its unmirrored
    // DetailLayer badges keep sitting on its crown in both facings; the lift
    // and the bow are conveyed vertically, with his hand under the brim.
    let (bend, face, hat_pos, left_hand) = match index {
        0 => (
            0,
            Face::new(Eyes::Open, Mouth::Smile),
            Some((32, 17)),
            (24, 29),
        ),
        1 => (
            1,
            Face::new(Eyes::Open, Mouth::Grin),
            Some((32, 16)),
            (19, 21),
        ),
        2 => (
            5,
            Face::new(Eyes::Closed, Mouth::Soft),
            Some((32, 50)),
            (23, 49),
        ),
        _ => (
            0,
            Face::new(Eyes::Open, Mouth::Smile),
            Some((32, 17)),
            (26, 30),
        ),
    };
    draw_body(
        &mut canvas,
        &mut details,
        feet_y,
        0,
        bend,
        [Leg::stand(), Leg::stand()],
        &face,
    );
    let oy = 0;
    let shoulder_y = 38 + oy + bend;
    if let Some((hx, y0)) = hat_pos {
        draw_hat(&mut canvas, hx, y0 + oy);
        draw_hat_badges(&mut details, hx, y0 + oy);
    }
    draw_forearm(&mut canvas, (16, shoulder_y + 5), left_hand);
    draw_forearm(&mut canvas, (48, shoulder_y + 5), (46, shoulder_y + 11));
    finish_ace(canvas, details, 32)
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs, face) = match index % 3 {
        0 => (
            -1,
            [Leg::step(-2, 0), Leg::step(2, 1)],
            Face::new(Eyes::Open, Mouth::Open),
        ),
        1 => (
            0,
            [Leg::step(-1, 0), Leg::step(1, 0)],
            Face::new(Eyes::Open, Mouth::Open),
        ),
        _ => (
            1,
            [Leg::step(1, 0), Leg::step(-2, 1)],
            Face::new(Eyes::Fierce, Mouth::Open),
        ),
    };
    draw_body(&mut canvas, &mut details, feet_y, bob, 0, legs, &face);
    let oy = oy_of(feet_y, bob);
    let shoulder_y = 38 + oy;
    let lift = (index as i32 % 3) - 1;
    draw_forearm(
        &mut canvas,
        (16, shoulder_y + 5),
        (16, shoulder_y - 3 + lift),
    );
    draw_forearm(
        &mut canvas,
        (48, shoulder_y + 5),
        (48, shoulder_y - 3 - lift),
    );
    draw_hat(&mut canvas, 32, 17 + oy);
    draw_hat_badges(&mut details, 32, 17 + oy);
    finish_ace(canvas, details, 32)
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs, face, left_hand, right_hand) = match index % 3 {
        0 => (
            -1,
            [Leg::step(-2, 2), Leg::step(2, 0)],
            Face::new(Eyes::Open, Mouth::Open),
            (16, 22),
            (48, 40),
        ),
        1 => (
            0,
            [Leg::step(2, 0), Leg::step(-3, 2)],
            Face::new(Eyes::Open, Mouth::Open),
            (16, 38),
            (48, 22),
        ),
        _ => (
            -1,
            [Leg::step(-3, 1), Leg::step(3, 1)],
            Face::new(Eyes::Fierce, Mouth::Open),
            (16, 24),
            (48, 26),
        ),
    };
    draw_body(&mut canvas, &mut details, feet_y, bob, 0, legs, &face);
    let oy = oy_of(feet_y, bob);
    let shoulder_y = 38 + oy;
    draw_forearm(
        &mut canvas,
        (16, shoulder_y + 5),
        (left_hand.0, left_hand.1 + oy),
    );
    draw_forearm(
        &mut canvas,
        (48, shoulder_y + 5),
        (right_hand.0, right_hand.1 + oy),
    );
    draw_hat(&mut canvas, 32, 17 + oy);
    draw_hat_badges(&mut details, 32, 17 + oy);
    finish_ace(canvas, details, 32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATES: &[(BehaviorState, usize)] = &[
        (BehaviorState::Idle, 3),
        (BehaviorState::Walk, 4),
        (BehaviorState::Hiken, 10),
        (BehaviorState::MeraMera, 4),
        (BehaviorState::HatBow, 4),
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
            BehaviorState::GomuPistol,
            BehaviorState::Room,
            BehaviorState::Drive,
            BehaviorState::Squash,
        ] {
            assert!(frames(absent).is_empty(), "Ace does not own {absent:?}");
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
        assert_ne!(walk[0], walk[2], "opposite walk steps");
    }

    #[test]
    fn grounded_states_stand_on_the_bottom_row() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Hiken,
            BehaviorState::MeraMera,
            BehaviorState::HatBow,
        ] {
            for (index, frame) in frames(state).iter().enumerate() {
                let row = frame.height() - 1;
                assert!(
                    (0..frame.width()).any(|x| frame.pixel(x, row).a == 255),
                    "{state:?} frame {index} floats above the floor"
                );
            }
        }
    }

    #[test]
    fn ace_outfit_details_are_visible_in_idle() {
        let idle = frames(BehaviorState::Idle);
        assert!(!idle.is_empty(), "idle frames required");
        let hat: Vec<Rgba> = vec![HAT, HAT_LIGHT, HAT_DARK];
        let hair = [HAIR, HAIR_LIGHT];
        let skin_marks = [FRECKLE];
        let beads = [BEAD, BEAD_LIGHT];
        let shorts = [SHORTS, SHORTS_LIGHT, SHORTS_DARK];
        let pouch = [POUCH, POUCH_LIGHT];
        let boots = [BOOT, BOOT_DARK, BOOT_LIGHT];
        let badges = [FACE_BADGE, FACE_BADGE_SHADE, FACE_BADGE_INK];
        for (index, frame) in idle.iter().enumerate() {
            assert!(
                count_colors(frame, &hat) >= 100,
                "idle {index} orange cowboy hat"
            );
            assert!(count_colors(frame, &hair) >= 40, "idle {index} black hair");
            assert!(
                count_colors(frame, &skin_marks) >= 4,
                "idle {index} freckles"
            );
            assert!(
                count_colors(frame, &beads) >= 12,
                "idle {index} red bead necklace"
            );
            assert!(
                count_colors(frame, &shorts) >= 40,
                "idle {index} black shorts"
            );
            assert!(
                count_colors(frame, &pouch) >= 8,
                "idle {index} orange belt pouch"
            );
            assert!(count_colors(frame, &boots) >= 30, "idle {index} boots");
            assert!(
                count_colors(frame, &badges) >= 20,
                "idle {index} hat badges"
            );
            assert!(
                count_colors(frame, &[TATTOO, TATTOO_CROSS]) >= 10,
                "idle {index} ASCE tattoo details"
            );
        }
    }

    const HAT_COLORS: [Rgba; 4] = [HAT, HAT_LIGHT, HAT_DARK, HAT_BAND];

    /// Connected clusters of badge pixels (light disc, shade and ink).
    fn badge_clusters(frame: &Sprite) -> Vec<Vec<(u32, u32, Rgba)>> {
        let badges = [FACE_BADGE, FACE_BADGE_SHADE, FACE_BADGE_INK];
        let mut seen = vec![false; (frame.width() * frame.height()) as usize];
        let mut clusters = Vec::new();
        for y in 0..frame.height() {
            for x in 0..frame.width() {
                let start = (y * frame.width() + x) as usize;
                if seen[start] || !badges.contains(&frame.pixel(x, y)) {
                    continue;
                }
                seen[start] = true;
                let mut stack = vec![(x, y)];
                let mut cluster = Vec::new();
                while let Some((cx, cy)) = stack.pop() {
                    cluster.push((cx, cy, frame.pixel(cx, cy)));
                    for (dx, dy) in [(1_i32, 0_i32), (-1, 0), (0, 1), (0, -1)] {
                        let nx = cx as i32 + dx;
                        let ny = cy as i32 + dy;
                        if nx < 0 || ny < 0 {
                            continue;
                        }
                        let (nx, ny) = (nx as u32, ny as u32);
                        if nx >= frame.width() || ny >= frame.height() {
                            continue;
                        }
                        let index = (ny * frame.width() + nx) as usize;
                        if seen[index] || !badges.contains(&frame.pixel(nx, ny)) {
                            continue;
                        }
                        seen[index] = true;
                        stack.push((nx, ny));
                    }
                }
                clusters.push(cluster);
            }
        }
        clusters
    }

    /// A badge mouth is a U when its widest row is its lowest row (happy)
    /// and a frown when its widest row is its highest row (sad).
    fn badge_is_happy(cluster: &[(u32, u32, Rgba)]) -> bool {
        let ink: Vec<(u32, u32)> = cluster
            .iter()
            .filter(|&&(_, _, pixel)| pixel == FACE_BADGE_INK)
            .map(|&(x, y, _)| (x, y))
            .collect();
        let eye_y = ink.iter().map(|&(_, y)| y).min().expect("badge eyes");
        let mouth: Vec<(u32, u32)> = ink.iter().copied().filter(|&(_, y)| y > eye_y).collect();
        let lowest = mouth.iter().map(|&(_, y)| y).max().expect("badge mouth");
        mouth.iter().filter(|&&(_, y)| y == lowest).count() == 3
    }

    #[test]
    fn pouch_hangs_on_the_belt_at_the_screen_left_in_every_state_and_facing() {
        for &(state, _) in STATES {
            for (index, frame) in frames(state).iter().enumerate() {
                let flipped = frame.flip_horizontal();
                for (facing, sprite) in [("right", frame), ("left", &flipped)] {
                    let anchor = sprite
                        .detail_anchor()
                        .unwrap_or_else(|| panic!("{state:?} frame {index} needs a details layer"));
                    let belt_y = (0..sprite.height())
                        .find(|&y| (0..sprite.width()).any(|x| sprite.pixel(x, y) == BELT));
                    let mut pouch = Vec::new();
                    for y in 0..sprite.height() {
                        for x in 0..sprite.width() {
                            let pixel = sprite.pixel(x, y);
                            // The belt buckle reuses the bright pouch color on
                            // the belt row itself, so it is not pouch.
                            if pixel == POUCH
                                || pixel == POUCH_DARK
                                || (pixel == POUCH_LIGHT && belt_y.is_some_and(|belt_y| y > belt_y))
                            {
                                pouch.push((x, y));
                            }
                        }
                    }
                    let Some(belt_y) = belt_y else {
                        assert!(
                            pouch.is_empty(),
                            "{state:?} frame {index} facing {facing} has no visible belt, so the pouch must stay hidden too, got {} pouch pixels",
                            pouch.len()
                        );
                        continue;
                    };
                    // The braced arm hides part of the pouch in the Hiken
                    // frames, so only a sound part of it has to show.
                    assert!(
                        pouch.len() >= 18,
                        "{state:?} frame {index} facing {facing} needs the orange belt pouch, got {} pixels",
                        pouch.len()
                    );
                    for &(x, y) in &pouch {
                        let dx = x as i32 - anchor;
                        assert!(
                            dx < 0,
                            "{state:?} frame {index} facing {facing} pouch pixel ({x},{y}) must sit on the screen-left of the body centre {anchor}"
                        );
                        assert!(
                            (-12..=-7).contains(&dx),
                            "{state:?} frame {index} facing {facing} pouch pixel ({x},{y}) must stay in the pouch column at his hip, dx={dx}"
                        );
                        assert!(
                            (belt_y + 1..=belt_y + 5).contains(&y),
                            "{state:?} frame {index} facing {facing} pouch pixel ({x},{y}) must hang from the belt row {belt_y}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn hat_badges_stay_on_the_hat_happy_left_and_sad_right_in_every_facing() {
        for &(state, _) in STATES {
            for (index, frame) in frames(state).iter().enumerate() {
                let flipped = frame.flip_horizontal();
                for (facing, sprite) in [("right", frame), ("left", &flipped)] {
                    let clusters = badge_clusters(sprite);
                    assert_eq!(
                        clusters.len(),
                        2,
                        "{state:?} frame {index} facing {facing} must show exactly two hat badges, got {}",
                        clusters.len()
                    );
                    let mut badges = Vec::new();
                    for cluster in &clusters {
                        for &(x, y, _) in cluster {
                            let under = sprite.base_pixel(x, y);
                            assert!(
                                HAT_COLORS.contains(&under),
                                "{state:?} frame {index} facing {facing} badge pixel ({x},{y}) must sit on the hat crown, base pixel is {under:?}"
                            );
                        }
                        let ink = cluster
                            .iter()
                            .filter(|&&(_, _, pixel)| pixel == FACE_BADGE_INK)
                            .count();
                        assert!(
                            ink >= 7,
                            "{state:?} frame {index} facing {facing} badge needs two eyes and a mouth"
                        );
                        let centre_x =
                            cluster.iter().map(|&(x, _, _)| x).sum::<u32>() / cluster.len() as u32;
                        badges.push((centre_x, badge_is_happy(cluster)));
                    }
                    badges.sort_by_key(|&(centre_x, _)| centre_x);
                    assert!(
                        badges[0].1,
                        "{state:?} frame {index} facing {facing} screen-left badge must be the happy U-mouth face"
                    );
                    assert!(
                        !badges[1].1,
                        "{state:?} frame {index} facing {facing} screen-right badge must be the sad frown face"
                    );
                }
            }
        }
    }

    #[test]
    fn hat_badges_are_two_round_faces_one_smiling_one_sad() {
        let frame = &frames(BehaviorState::Idle)[0];
        // Inspect the two badge discs around the crown centre.
        let mut badge_ink_rows = Vec::new();
        for badge_cx in [27, 37] {
            let mut rows = Vec::new();
            for y in 4..=14 {
                let mut row = String::new();
                for x in (badge_cx - 4)..=(badge_cx + 4) {
                    row.push(match frame.pixel(x as u32, y) {
                        FACE_BADGE => 'o',
                        FACE_BADGE_SHADE => '.',
                        FACE_BADGE_INK => '#',
                        _ => ' ',
                    });
                }
                rows.push(row);
            }
            badge_ink_rows.push(rows);
        }
        // Same disc and eye row, different mouth curvature.
        assert_ne!(badge_ink_rows[0], badge_ink_rows[1]);
        let white = |rows: &[String]| {
            rows.iter()
                .map(|row| row.chars().filter(|&c| c == 'o').count())
                .sum::<usize>()
        };
        assert!(
            white(&badge_ink_rows[0]) >= 25 && white(&badge_ink_rows[1]) >= 25,
            "both badges need a clear round light disc"
        );
        let ink = |rows: &[String]| {
            rows.iter()
                .map(|row| row.chars().filter(|&c| c == '#').count())
                .sum::<usize>()
        };
        assert!(
            ink(&badge_ink_rows[0]) >= 7 && ink(&badge_ink_rows[1]) >= 7,
            "both badges need two dot eyes and a curved mouth"
        );
    }

    #[test]
    fn tattoo_lives_on_details_layer_and_keeps_its_side_when_flipped() {
        for &(state, _) in STATES {
            for (index, frame) in frames(state).iter().enumerate() {
                let anchor = frame
                    .detail_anchor()
                    .unwrap_or_else(|| panic!("{state:?} frame {index} needs a details layer"));
                let mut tattoo_pixels = 0;
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        let pixel = frame.detail_pixel(x, y);
                        if pixel == TATTOO || pixel == TATTOO_CROSS {
                            tattoo_pixels += 1;
                            let dx = x as i32 - anchor;
                            assert!(
                                dx > 0,
                                "{state:?} frame {index} tattoo pixel ({x},{y}) must stay on his left arm (viewer right), dx={dx}"
                            );
                            assert!(
                                x >= 42,
                                "{state:?} frame {index} tattoo pixel ({x},{y}) must stay on the arm, never the torso"
                            );
                        }
                    }
                }
                assert!(
                    tattoo_pixels >= 10,
                    "{state:?} frame {index} needs visible ASCE tattoo pixels, got {tattoo_pixels}"
                );
                let flipped = frame.flip_horizontal();
                assert_eq!(
                    detail_signature(&flipped),
                    detail_signature(frame),
                    "{state:?} frame {index} tattoo must keep its side when flipped"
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
    fn hiken_throws_a_billowing_flame_fist_burst() {
        let hiken = frames(BehaviorState::Hiken);
        assert_eq!(hiken.len(), 10, "Hiken needs the fire-fist sequence");
        let widest = hiken
            .iter()
            .max_by_key(|frame| frame.width())
            .expect("hiken frames");
        assert!(
            (90..=100).contains(&widest.width()),
            "Hiken must stay around 1.5x the 64px canvas, widest {}",
            widest.width()
        );
        assert_eq!(
            widest.height(),
            64,
            "Hiken stretches sideways, feet anchored"
        );
        let hold_frames = hiken
            .iter()
            .filter(|frame| frame.width() == widest.width())
            .count();
        assert!(
            hold_frames >= 2,
            "Hiken must hold at full extension, got {hold_frames} widest frames"
        );
        let flames = [FLAME_RED, FLAME_ORANGE, FLAME_YELLOW, FLAME_PALE];
        for (index, frame) in hiken.iter().enumerate() {
            let row = frame.height() - 1;
            assert!(
                (0..frame.width()).any(|x| frame.pixel(x, row).a == 255),
                "Hiken frame {index} must keep feet on the floor"
            );
            assert!(
                count_colors(frame, &flames) >= 24,
                "Hiken frame {index} needs visible flames"
            );
        }
        // The wide frames show a real fist at the front of the fire burst.
        let fist_skin = (0..widest.height())
            .flat_map(|y| (0..widest.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                x >= 66 && matches!(widest.pixel(x, y), SKIN | SKIN_LIGHT | SKIN_SHADOW)
            })
            .count();
        assert!(
            fist_skin >= 20,
            "Hiken widest frame needs a visible fist at the front, got {fist_skin} skin pixels"
        );
    }

    #[test]
    fn hiken_wide_frame_hit_tests_only_opaque_pixels() {
        let hiken = frames(BehaviorState::Hiken);
        let widest = hiken
            .iter()
            .max_by_key(|frame| frame.width())
            .expect("hiken frames");
        assert!(
            widest.width() > 64 && widest.width() <= 100,
            "flame burst must extend beyond the base canvas but stay compact, got {}",
            widest.width()
        );
        assert_eq!(widest.height(), 64, "flame fist stretches sideways");
        let scale = Species::Ace.scale();
        let image = widest.render_premultiplied_bgra(scale);
        let alpha = |x: u32, y: u32| image.bgra[((y * image.width + x) * 4 + 3) as usize];

        assert_eq!(alpha(32 * scale, 40 * scale), 255, "torso must be opaque");
        let mut rightmost_opaque = 0;
        let mut punch_row = 0;
        for y in 0..image.height {
            let mut row_rightmost = 0;
            for x in 0..image.width {
                if alpha(x, y) == 255 {
                    row_rightmost = x;
                }
            }
            if row_rightmost > rightmost_opaque {
                rightmost_opaque = row_rightmost;
                punch_row = y;
            }
        }
        assert!(
            rightmost_opaque > 64 * scale,
            "flame fist must extend beyond the base canvas, rightmost opaque {rightmost_opaque}"
        );
        let punch_row = punch_row / scale;
        assert!(
            (20..=56).contains(&punch_row),
            "widest opaque row should be the flaming burst, got logical row {punch_row}"
        );
        assert_eq!(alpha(image.width - 1, 0), 0);
        assert_eq!(alpha(image.width - 1, image.height - 1), 0);
        assert_eq!(alpha(image.width - 1, punch_row * scale), 0);
        assert_eq!(alpha((64 + 4) * scale, 2 * scale), 0);
    }

    #[test]
    fn meramera_spreads_flames_around_his_body_with_arms_raised() {
        let meramera = frames(BehaviorState::MeraMera);
        let flames = [FLAME_RED, FLAME_ORANGE, FLAME_YELLOW, FLAME_PALE];
        for (index, frame) in meramera.iter().enumerate() {
            let flame_pixels = count_colors(frame, &flames);
            assert!(
                flame_pixels >= 180,
                "MeraMera frame {index} needs flames around the body, got {flame_pixels}"
            );
            let mut flame_min_x = u32::MAX;
            let mut flame_max_x = 0;
            let mut flame_max_y = 0;
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let pixel = frame.pixel(x, y);
                    if flames.contains(&pixel) {
                        flame_min_x = flame_min_x.min(x);
                        flame_max_x = flame_max_x.max(x);
                        flame_max_y = flame_max_y.max(y);
                    }
                }
            }
            assert!(
                flame_min_x < 10 && flame_max_x > 53,
                "MeraMera frame {index} flames must wrap both sides of the body: {flame_min_x}..{flame_max_x}"
            );
            assert!(
                flame_max_y > 40,
                "MeraMera frame {index} flames must reach down around the body"
            );
            let raised_hands = (0..24)
                .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let pixel = frame.pixel(x, y);
                    pixel == SKIN || pixel == SKIN_LIGHT
                })
                .count();
            assert!(
                raised_hands >= 16,
                "MeraMera frame {index} arms must be raised above his head, got {raised_hands} skin pixels"
            );
        }
    }

    #[test]
    fn hat_bow_takes_off_the_hat_and_bows_politely() {
        let bow = frames(BehaviorState::HatBow);
        assert_eq!(bow.len(), 4);
        let hat = [HAT, HAT_LIGHT, HAT_DARK];
        let top_of = |frame: &Sprite| -> u32 {
            for y in 0..frame.height() {
                if (0..frame.width()).any(|x| frame.pixel(x, y).a == 255) {
                    return y;
                }
            }
            frame.height()
        };
        let idle_top = top_of(&frames(BehaviorState::Idle)[0]);
        for (index, frame) in bow.iter().enumerate() {
            assert!(
                count_colors(frame, &hat) >= 80,
                "HatBow frame {index} must still show his orange hat"
            );
            let row = frame.height() - 1;
            assert!(
                (0..frame.width()).any(|x| frame.pixel(x, row).a == 255),
                "HatBow frame {index} feet must stay on the floor"
            );
        }
        assert!(
            top_of(&bow[2]) > idle_top + 3,
            "HatBow frame 2 must lower his head in a polite bow: top {} vs idle {idle_top}",
            top_of(&bow[2])
        );
    }
}
