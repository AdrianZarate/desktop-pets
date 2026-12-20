//! Charles Leclerc (Formula 1) chibi pixel art.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 3 (helmet under arm, waving), Walk 4,
//!   Drive 5 (the red F1 car), Celebrate 5 (fist pump, trophy, champagne),
//!   Dragged 3, Falling 3. `frames` returns `Vec::new()` for any state Leclerc
//!   does not own (he never Sits or Sleeps).
//! - Direction rule (enforced by `pet.rs`): moving rightwards is always
//!   `Drive` (faster, 2.5x walk speed) and moving leftwards is always `Walk`.
//!   The Drive art is drawn facing right; Walk/Celebrate are drawn front-facing
//!   like the other characters and are mirrored automatically when facing left.
//! - Canvas: the base canvas is 64x64 at scale 2, but the Drive frames are
//!   112x48: wider (car body + speed lines to the right) and shorter than the
//!   base box. `frame_origin` anchors the bottom row on the pet box floor for
//!   both facings, so the wheels must touch the last row (47) and the corners
//!   must stay transparent.
//! - Anchoring: feet (and wheels for Drive) on the bottom row for Idle, Walk,
//!   Drive and Celebrate; Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Leclerc has no speech bubble in the spec;
//!   if one is added it MUST live on the overlay canvas so it never mirrors.
//!   Asymmetric details (#16, helmet visor) go on the details canvas with the
//!   face-centre anchor when they must keep their side when flipped.
//! - Colours: red Ferrari-style race suit, red cap/helmet with dark visor,
//!   #16, red F1 car with black tyres and white/red wings. Every frame needs
//!   transparent corners and >= 100 opaque pixels.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(250, 208, 164, 255);
const SKIN_SHADOW: Rgba = Rgba::new(204, 154, 112, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 228, 192, 255);
const BROWN_HAIR: Rgba = Rgba::new(122, 82, 50, 255);
const BROWN_HAIR_DARK: Rgba = Rgba::new(84, 54, 32, 255);
const BROWN_HAIR_LIGHT: Rgba = Rgba::new(158, 112, 72, 255);
const RED: Rgba = Rgba::new(224, 44, 48, 255);
const RED_DARK: Rgba = Rgba::new(160, 26, 32, 255);
const RED_LIGHT: Rgba = Rgba::new(252, 96, 88, 255);
const WHITE: Rgba = Rgba::new(250, 250, 252, 255);
const WHITE_SHADE: Rgba = Rgba::new(204, 208, 222, 255);
const VISOR: Rgba = Rgba::new(30, 32, 42, 255);
const TYRE: Rgba = Rgba::new(32, 32, 38, 255);
const TYRE_LIGHT: Rgba = Rgba::new(78, 78, 90, 255);
const FLOOR: Rgba = Rgba::new(48, 50, 62, 255);
const METAL: Rgba = Rgba::new(184, 190, 204, 255);
const GOLD: Rgba = Rgba::new(250, 210, 82, 255);
const GOLD_DARK: Rgba = Rgba::new(194, 148, 44, 255);
const EXHAUST: Rgba = Rgba::new(224, 228, 238, 255);
const NUMBER: Rgba = Rgba::new(252, 248, 238, 255);
const TEETH: Rgba = Rgba::new(255, 250, 240, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(152, 62, 62, 255);
const BLUSH: Rgba = Rgba::new(255, 176, 156, 255);
const CHAMPAGNE: Rgba = Rgba::new(255, 244, 206, 255);
const FOAM: Rgba = Rgba::new(255, 255, 255, 255);
const BOOT: Rgba = Rgba::new(34, 34, 46, 255);
const BOOT_DARK: Rgba = Rgba::new(20, 20, 28, 255);
const BOOT_LIGHT: Rgba = Rgba::new(74, 78, 98, 255);

const BASE_FEET_Y: i32 = 63;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Drive => (0..5).map(drive).collect(),
        BehaviorState::Celebrate => (0..5).map(celebrate).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    Open,
    Happy,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Smile,
    Grin,
    Open,
    Shout,
}

#[derive(Clone, Copy)]
struct Face {
    eyes: Eyes,
    mouth: Mouth,
    look: i32,
    head_dx: i32,
    head_dy: i32,
}

impl Face {
    fn new(eyes: Eyes, mouth: Mouth) -> Self {
        Self {
            eyes,
            mouth,
            look: 0,
            head_dx: 0,
            head_dy: 0,
        }
    }

    fn head(self, dx: i32, dy: i32) -> Self {
        Self {
            head_dx: dx,
            head_dy: dy,
            ..self
        }
    }
}

#[derive(Clone, Copy)]
struct Leg {
    foot_dx: i32,
    lift: i32,
}

impl Leg {
    const fn stand() -> Self {
        Self {
            foot_dx: 0,
            lift: 0,
        }
    }

    const fn step(foot_dx: i32, lift: i32) -> Self {
        Self { foot_dx, lift }
    }
}

fn oy_of(feet_y: i32, bob: i32) -> i32 {
    feet_y - BASE_FEET_Y + bob
}

fn shoulders(cx: i32, oy: i32) -> ((i32, i32), (i32, i32)) {
    ((cx - 8, 38 + oy), (cx + 8, 38 + oy))
}

/// 3x5 digits for the race number. They live on the unmirrored details layer
/// so the number never reads backwards when the sprite faces left.
fn digit_glyph(ch: char) -> Option<[u8; 5]> {
    Some(match ch {
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '6' => [0b011, 0b100, 0b111, 0b101, 0b111],
        _ => return None,
    })
}

fn draw_number(details: &mut Canvas, cx: i32, top: i32, digits: &str) {
    let width = digits.chars().count() as i32 * 4 - 1;
    let mut x = cx - width / 2;
    for ch in digits.chars() {
        if let Some(rows) = digit_glyph(ch) {
            for (row, bits) in rows.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) != 0 {
                        details.set(x + col, top + row as i32, NUMBER);
                    }
                }
            }
        }
        x += 4;
    }
}

fn draw_boot(canvas: &mut Canvas, foot_x: i32, bottom_y: i32) {
    // Dark racing boot with a red flash on the heel, sole on the floor row.
    canvas.fill_rect(foot_x - 3, bottom_y - 3, foot_x + 2, bottom_y - 1, BOOT);
    canvas.fill_rect(
        foot_x - 3,
        bottom_y - 3,
        foot_x + 2,
        bottom_y - 3,
        BOOT_LIGHT,
    );
    canvas.fill_rect(foot_x - 3, bottom_y - 2, foot_x - 3, bottom_y - 1, RED);
    canvas.fill_rect(foot_x - 3, bottom_y, foot_x + 3, bottom_y, BOOT_DARK);
    canvas.set(foot_x + 3, bottom_y - 1, BOOT);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip_x = cx + side * 4;
        let foot_x = hip_x + leg.foot_dx;
        let bottom = feet_y - leg.lift;
        // Red race-suit leg with a white stripe down the outside seam.
        canvas.capsule_shaded(
            (hip_x, 52 + oy),
            (foot_x, bottom - 4),
            2,
            RED,
            RED_LIGHT,
            RED_DARK,
        );
        for step in 0..4 {
            let t = step;
            let x = hip_x + side * 2 + (foot_x - hip_x) * t / 4;
            let y = 54 + oy + (bottom - 4 - (52 + oy)) * t / 4;
            canvas.set(x, y, WHITE);
        }
        draw_boot(canvas, foot_x, bottom);
    }
}

fn draw_hips(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 49 + oy;
    canvas.fill_rect(cx - 8, top, cx + 8, top + 5, RED);
    // White belt with a red shade band under it.
    canvas.fill_rect(cx - 8, top, cx + 8, top, WHITE);
    canvas.fill_rect(cx - 8, top + 1, cx + 8, top + 1, RED_DARK);
    canvas.fill_rect(cx, top + 2, cx, top + 4, RED_DARK);
    canvas.fill_rect(cx - 8, top + 5, cx + 8, top + 5, RED_DARK);
    canvas.fill_rect(cx + 5, top + 2, cx + 7, top + 4, RED_DARK);
}

fn draw_torso(canvas: &mut Canvas, details: &mut Canvas, cx: i32, oy: i32) {
    let top = 37 + oy;
    let bottom = 50 + oy;
    // Neck.
    canvas.fill_rect(cx - 2, top - 3, cx + 2, top - 1, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 3, cx + 1, top - 2, SKIN);
    // Red race suit with three shade levels.
    canvas.fill_ellipse(cx, top + 5, 9, 7, RED);
    canvas.fill_rect(cx - 8, top, cx + 8, bottom, RED);
    canvas.fill_rect(cx + 5, top + 2, cx + 7, bottom - 1, RED_DARK);
    canvas.fill_ellipse(cx + 6, top + 6, 2, 4, RED_DARK);
    canvas.fill_rect(cx - 7, top + 1, cx - 5, top + 3, RED_LIGHT);
    // White collar and shoulder panels.
    canvas.fill_rect(cx - 3, top - 1, cx + 3, top, WHITE);
    canvas.fill_rect(cx - 8, top + 1, cx - 7, top + 4, WHITE);
    canvas.fill_rect(cx + 7, top + 1, cx + 8, top + 4, WHITE);
    // Small yellow Ferrari-style shield badge on his chest.
    canvas.fill_rect(cx - 6, top + 4, cx - 4, top + 5, GOLD);
    canvas.fill_rect(cx - 6, top + 6, cx - 4, top + 6, GOLD);
    canvas.set(cx - 5, top + 7, GOLD);
    canvas.set(cx - 6, top + 3, GOLD_DARK);
    canvas.set(cx - 5, top + 6, GOLD_DARK);
    // The #16 lives on the unmirrored details layer.
    draw_number(details, cx + 1, top + 4, "16");
}

fn draw_cap(canvas: &mut Canvas, cx: i32, cy: i32) {
    // Red cap dome.
    canvas.fill_ellipse(cx, cy - 9, 11, 5, RED);
    canvas.fill_rect(cx - 11, cy - 9, cx + 11, cy - 6, RED);
    canvas.fill_ellipse(cx - 3, cy - 11, 5, 2, RED_LIGHT);
    canvas.fill_rect(cx - 1, cy - 14, cx - 1, cy - 13, RED_DARK);
    // Brim projecting forward (viewer's right) with a dark underside.
    canvas.fill_rect(cx - 7, cy - 6, cx + 12, cy - 6, RED);
    canvas.fill_rect(cx + 4, cy - 6, cx + 13, cy - 6, RED);
    canvas.fill_rect(cx + 1, cy - 5, cx + 13, cy - 5, RED_DARK);
    canvas.set(cx + 12, cy - 6, RED_LIGHT);
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Short brown hair peeking from under the cap.
    canvas.fill_ellipse(cx, cy - 2, 10, 8, BROWN_HAIR);
    canvas.fill_rect(cx - 10, cy - 3, cx - 9, cy + 1, BROWN_HAIR_DARK);
    canvas.fill_rect(cx + 9, cy - 3, cx + 10, cy + 1, BROWN_HAIR_DARK);
    // Ears.
    canvas.fill_ellipse(cx - 10, cy + 1, 2, 3, SKIN);
    canvas.fill_ellipse(cx + 10, cy + 1, 2, 3, SKIN);
    canvas.set(cx - 10, cy + 2, SKIN_SHADOW);
    canvas.set(cx + 10, cy + 2, SKIN_SHADOW);
    // Face with light cheeks.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 5, 7, 4, SKIN_LIGHT);
    // Hair fringe and sideburns under the cap.
    canvas.fill_triangle(
        (cx - 8, cy - 5),
        (cx - 4, cy - 5),
        (cx - 6, cy - 2),
        BROWN_HAIR,
    );
    canvas.fill_triangle(
        (cx - 3, cy - 6),
        (cx + 2, cy - 6),
        (cx - 1, cy - 3),
        BROWN_HAIR,
    );
    canvas.fill_triangle(
        (cx + 3, cy - 5),
        (cx + 8, cy - 5),
        (cx + 6, cy - 2),
        BROWN_HAIR,
    );
    canvas.set(cx - 5, cy - 4, BROWN_HAIR_LIGHT);
    canvas.set(cx + 4, cy - 4, BROWN_HAIR_LIGHT);
    draw_face(canvas, cx, cy, face);
    draw_cap(canvas, cx, cy);
}

fn draw_face(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let eye_y = cy;
    for side in [-1, 1] {
        let ex = cx + side * 4;
        match face.eyes {
            Eyes::Open => {
                canvas.fill_ellipse(ex, eye_y, 3, 3, TEETH);
                canvas.fill_rect(
                    ex - 1 + face.look,
                    eye_y - 1,
                    ex + face.look,
                    eye_y + 1,
                    EYE,
                );
                canvas.set(ex - 1 + face.look, eye_y - 1, HIGHLIGHT);
            }
            Eyes::Happy => {
                canvas.set(ex - 3, eye_y + 2, EYE);
                canvas.set(ex - 2, eye_y + 1, EYE);
                canvas.fill_rect(ex - 1, eye_y, ex + 1, eye_y, EYE);
                canvas.set(ex + 2, eye_y + 1, EYE);
                canvas.set(ex + 3, eye_y + 2, EYE);
            }
        }
    }
    // Friendly raised brows.
    canvas.fill_rect(cx - 6, cy - 3, cx - 3, cy - 3, BROWN_HAIR_DARK);
    canvas.fill_rect(cx + 3, cy - 3, cx + 6, cy - 3, BROWN_HAIR_DARK);
    // Nose and blush.
    canvas.set(cx, cy + 3, SKIN_SHADOW);
    canvas.fill_rect(cx - 7, cy + 4, cx - 6, cy + 4, BLUSH);
    canvas.fill_rect(cx + 6, cy + 4, cx + 7, cy + 4, BLUSH);
    draw_mouth(canvas, cx, cy, face.mouth);
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: Mouth) {
    let my = cy + 6;
    match mouth {
        Mouth::Smile => {
            canvas.fill_rect(cx - 3, my, cx + 3, my, EYE);
            canvas.set(cx - 4, my - 1, EYE);
            canvas.set(cx + 4, my - 1, EYE);
            canvas.fill_rect(cx - 2, my, cx + 2, my, TEETH);
        }
        Mouth::Grin => {
            canvas.fill_ellipse(cx, my, 5, 2, EYE);
            canvas.fill_ellipse(cx, my, 4, 1, TEETH);
            canvas.set(cx - 1, my + 1, EYE);
            canvas.set(cx + 1, my + 1, EYE);
            canvas.set(cx - 6, cy + 5, EYE);
            canvas.set(cx + 6, cy + 5, EYE);
        }
        Mouth::Open => {
            canvas.fill_ellipse(cx, my, 3, 3, EYE);
            canvas.fill_ellipse(cx, my + 1, 2, 2, MOUTH_INSIDE);
            canvas.fill_rect(cx - 2, my - 2, cx + 2, my - 2, TEETH);
        }
        Mouth::Shout => {
            canvas.fill_ellipse(cx, my, 5, 4, EYE);
            canvas.fill_ellipse(cx, my + 1, 4, 2, MOUTH_INSIDE);
            canvas.fill_rect(cx - 3, my - 3, cx + 3, my - 3, TEETH);
        }
    }
}

fn draw_arm(canvas: &mut Canvas, shoulder: (i32, i32), elbow: (i32, i32), hand: (i32, i32)) {
    // Red race-suit sleeve, white cuff and a bare hand.
    canvas.capsule_shaded(shoulder, elbow, 2, RED, RED_LIGHT, RED_DARK);
    canvas.capsule_shaded(elbow, hand, 2, RED, RED_LIGHT, RED_DARK);
    let cuff = ((elbow.0 * 2 + hand.0) / 3, (elbow.1 * 2 + hand.1) / 3);
    canvas.fill_circle(cuff.0, cuff.1, 3, WHITE);
    canvas.capsule_shaded(cuff, hand, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
}

fn draw_hand(canvas: &mut Canvas, pos: (i32, i32)) {
    canvas.fill_circle(pos.0, pos.1, 2, SKIN);
    canvas.set(pos.0 - 1, pos.1 - 1, SKIN_LIGHT);
    canvas.set(pos.0 + 1, pos.1 + 1, SKIN_SHADOW);
}

fn draw_core(
    canvas: &mut Canvas,
    details: &mut Canvas,
    cx: i32,
    feet_y: i32,
    bob: i32,
    legs: [Leg; 2],
    face: &Face,
) {
    let oy = oy_of(feet_y, bob);
    draw_legs(canvas, cx, feet_y, oy, legs);
    draw_hips(canvas, cx, oy);
    draw_torso(canvas, details, cx, oy);
    draw_head(canvas, cx + face.head_dx, 26 + oy + face.head_dy, face);
}

/// White helmet with a red centre stripe and a dark visor, tucked under his
/// arm while he waves.
fn draw_helmet(canvas: &mut Canvas, cx: i32, cy: i32) {
    canvas.fill_circle(cx, cy, 6, WHITE);
    canvas.fill_ellipse(cx + 1, cy + 3, 4, 2, WHITE_SHADE);
    canvas.fill_ellipse(cx, cy, 1, 6, RED);
    canvas.fill_rect(cx - 5, cy, cx + 4, cy + 2, VISOR);
    canvas.set(cx - 4, cy - 3, RED_LIGHT);
    canvas.set(cx - 5, cy - 2, RED_LIGHT);
}

fn draw_trophy(canvas: &mut Canvas, cx: i32, top: i32) {
    // Gold cup: rim, bowl, handles, stem and base.
    canvas.fill_rect(cx - 4, top, cx + 4, top + 3, GOLD);
    canvas.fill_rect(cx - 4, top, cx + 4, top, GOLD_DARK);
    canvas.fill_rect(cx - 4, top + 3, cx + 4, top + 3, GOLD_DARK);
    canvas.fill_rect(cx - 2, top + 1, cx - 1, top + 2, HIGHLIGHT);
    canvas.set(cx - 5, top + 1, GOLD);
    canvas.set(cx - 5, top + 2, GOLD_DARK);
    canvas.set(cx + 5, top + 1, GOLD);
    canvas.set(cx + 5, top + 2, GOLD_DARK);
    canvas.fill_rect(cx - 1, top + 4, cx + 1, top + 5, GOLD_DARK);
    canvas.fill_rect(cx - 3, top + 6, cx + 3, top + 6, GOLD);
    canvas.fill_rect(cx - 3, top + 7, cx + 3, top + 7, GOLD_DARK);
}

fn draw_bottle(canvas: &mut Canvas, base: (i32, i32)) {
    let (x, y) = base;
    // Champagne bottle tilted to the right: dark body, gold foil neck.
    canvas.fill_rect(x - 2, y, x + 2, y + 7, VISOR);
    canvas.fill_rect(x - 2, y + 1, x - 2, y + 6, TYRE_LIGHT);
    canvas.fill_rect(x - 1, y - 4, x + 1, y - 1, VISOR);
    canvas.fill_rect(x - 1, y - 5, x + 1, y - 5, GOLD);
    canvas.fill_rect(x - 3, y + 2, x + 3, y + 4, WHITE);
}

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, wave, eyes) = match index % 3 {
        0 => (0, 0, Eyes::Open),
        1 => (-1, 1, Eyes::Happy),
        _ => (0, 2, Eyes::Open),
    };
    let face = Face::new(eyes, Mouth::Smile);
    draw_core(
        &mut canvas,
        &mut details,
        32,
        feet_y,
        bob,
        [Leg::stand(), Leg::stand()],
        &face,
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(32, oy);
    // Left arm hugs the helmet tucked under it.
    let l_elbow = (19, 42 + oy);
    let l_hand = (21, 47 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_helmet(&mut canvas, 17, 46 + oy);
    draw_hand(&mut canvas, l_hand);
    // Right arm waves.
    let r_elbow = (44, 31 + oy);
    let r_hand = (46 + wave, 17 + oy - wave);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
    draw_hand(&mut canvas, r_hand);
    if index == 1 {
        // Wave motion ticks beside the raised hand.
        canvas.fill_rect(52, 14 + oy, 54, 14 + oy, FOAM);
        canvas.fill_rect(53, 19 + oy, 55, 19 + oy, FOAM);
    }
    finish_layered(canvas, None, Some((details, 32)), |_| {})
}

fn walk(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs, swing) = match index % 4 {
        0 => (-1, [Leg::step(-3, 0), Leg::step(3, 0)], 3),
        1 => (0, [Leg::step(-2, 0), Leg::step(6, 4)], 1),
        2 => (-1, [Leg::step(3, 0), Leg::step(-3, 0)], -3),
        _ => (0, [Leg::step(6, 4), Leg::step(-2, 0)], -1),
    };
    let face = Face::new(Eyes::Open, Mouth::Smile);
    draw_core(&mut canvas, &mut details, 32, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(32, oy);
    let l_hand = (21 + swing, 48 + oy);
    let r_hand = (43 - swing, 48 + oy);
    draw_arm(&mut canvas, l_sh, (21, 42 + oy), l_hand);
    draw_hand(&mut canvas, l_hand);
    draw_arm(&mut canvas, r_sh, (43, 42 + oy), r_hand);
    draw_hand(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, 32)), |_| {})
}

fn draw_tyre(canvas: &mut Canvas, cx: i32, cy: i32, phase: i32) {
    // Big black tyre with a sidewall highlight, grey rim and a spinning spoke
    // bar so the wheel reads as rolling.
    canvas.fill_circle(cx, cy, 7, TYRE);
    for (dx, dy) in [(-4, -4), (-5, -3), (-3, -5), (4, 4)] {
        canvas.set(cx + dx, cy + dy, TYRE_LIGHT);
    }
    canvas.fill_circle(cx, cy, 4, TYRE_LIGHT);
    canvas.fill_circle(cx, cy, 3, METAL);
    let angle = phase as f64 * 28.0;
    let (sx, sy) = (
        (angle.cos() * 3.0).round() as i32,
        (angle.sin() * 3.0).round() as i32,
    );
    canvas.capsule((cx - sx, cy - sy), (cx + sx, cy + sy), 0, TYRE_LIGHT);
    canvas.fill_circle(cx, cy, 1, VISOR);
}

fn drive(index: usize) -> Sprite {
    // Wide, low frame (112x48) with the car facing right; the bottom row is
    // the floor the tyres roll on.
    let mut canvas = Canvas::new(112, 48);
    let mut details = Canvas::new(112, 48);
    let phase = index as i32;
    // The body bounces on its suspension while the tyres stay planted.
    let b = [0, -1, 0, -1, 0][index % 5];

    // Speed lines trailing behind the car (left side).
    let streak = [10, 15, 8, 13, 17][index % 5];
    for (row, y) in [25, 32, 39].iter().enumerate() {
        let start = 1 + ((phase + row as i32) % 3) * 2;
        let len = (streak - row as i32 * 3).max(5);
        canvas.fill_rect(start, y + b, start + len, y + b, EXHAUST);
    }
    // Exhaust puffs popping out of the rear end.
    canvas.set(21 - phase % 2, 37 + b, EXHAUST);
    canvas.set(19 - phase % 3, 36 + b, EXHAUST);
    canvas.set(17 - phase % 2, 38 + b, EXHAUST);

    // Rear wing: red endplate carrying two white planes on two pylons.
    canvas.fill_rect(14, 15 + b, 20, 29 + b, RED_DARK);
    canvas.fill_rect(15, 16 + b, 19, 28 + b, RED);
    canvas.fill_rect(18, 16 + b, 36, 17 + b, WHITE);
    canvas.fill_rect(18, 20 + b, 34, 21 + b, WHITE);
    canvas.fill_rect(26, 21 + b, 29, 29 + b, RED_DARK);
    canvas.fill_rect(32, 21 + b, 35, 28 + b, RED_DARK);

    // Floor plank under the body.
    canvas.fill_rect(24, 39 + b, 100, 40 + b, FLOOR);

    // Engine cover: rear taper, main block and air box / roll hoop.
    canvas.fill_triangle((31, 28 + b), (22, 38 + b), (31, 39 + b), RED);
    canvas.fill_rect(30, 28 + b, 56, 39 + b, RED);
    canvas.fill_rect(46, 19 + b, 55, 30 + b, RED);
    canvas.fill_ellipse(51, 20 + b, 4, 3, RED);
    canvas.fill_rect(48, 20 + b, 52, 21 + b, VISOR);
    canvas.fill_rect(33, 29 + b, 45, 29 + b, RED_LIGHT);

    // Nose cone tapering to the front wing, plus the sidepod bulge.
    canvas.fill_triangle((66, 31 + b), (104, 36 + b), (66, 39 + b), RED);
    canvas.fill_rect(40, 33 + b, 72, 39 + b, RED);
    canvas.fill_ellipse(58, 36 + b, 20, 4, RED);
    // Shade under the body and a dark sidepod intake.
    canvas.fill_rect(32, 38 + b, 98, 39 + b, RED_DARK);
    canvas.fill_rect(70, 37 + b, 96, 38 + b, RED_DARK);
    canvas.fill_rect(71, 33 + b, 77, 35 + b, VISOR);

    // Open cockpit, the driver's red helmet inside it and a thin halo above.
    canvas.fill_ellipse(62, 29 + b, 7, 3, VISOR);
    canvas.fill_circle(62, 24 + b, 5, RED);
    canvas.fill_ellipse(63, 26 + b, 3, 2, RED_DARK);
    canvas.fill_rect(59, 23 + b, 66, 24 + b, VISOR);
    canvas.fill_rect(61, 19 + b, 63, 20 + b, WHITE);
    canvas.capsule((53, 22 + b), (61, 18 + b), 0, VISOR);
    canvas.capsule((61, 18 + b), (68, 20 + b), 0, VISOR);
    canvas.capsule((68, 20 + b), (69, 30 + b), 0, VISOR);

    // Front wing: red endplate and white planes.
    canvas.fill_rect(104, 31 + b, 110, 41 + b, RED);
    canvas.fill_rect(105, 33 + b, 109, 39 + b, RED_DARK);
    canvas.fill_rect(92, 37 + b, 108, 39 + b, WHITE);
    canvas.fill_rect(94, 35 + b, 106, 36 + b, WHITE_SHADE);

    // Yellow shield badge and the #16 on the engine cover side.
    canvas.fill_rect(33, 28 + b, 36, 30 + b, GOLD);
    canvas.fill_rect(34, 31 + b, 35, 31 + b, GOLD);
    canvas.set(33, 31 + b, GOLD_DARK);
    canvas.set(36, 31 + b, GOLD_DARK);
    canvas.set(34, 32 + b, GOLD_DARK);
    draw_number(&mut details, 47, 30 + b, "16");

    // Tyres last so they sit clearly in front of the bodywork.
    for (tyre, x) in [(0, 36), (1, 86)] {
        draw_tyre(&mut canvas, x, 40, phase + tyre);
    }
    finish_layered(canvas, None, Some((details, 56)), |_| {})
}

fn celebrate(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    // Fist pump, trophy raised overhead, then the champagne spray.
    let (bob, eyes, mouth) = match index % 5 {
        0 => (1, Eyes::Happy, Mouth::Grin),
        1 => (0, Eyes::Happy, Mouth::Shout),
        2 => (0, Eyes::Happy, Mouth::Grin),
        3 => (-1, Eyes::Happy, Mouth::Shout),
        _ => (0, Eyes::Open, Mouth::Grin),
    };
    let face = Face::new(eyes, mouth);
    draw_core(
        &mut canvas,
        &mut details,
        cx,
        feet_y,
        bob,
        [Leg::stand(), Leg::stand()],
        &face,
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    match index % 5 {
        0 => {
            // Both fists clenched at chest height, ready to burst.
            let l_hand = (cx - 6, 45 + oy);
            let r_hand = (cx + 6, 45 + oy);
            draw_arm(&mut canvas, l_sh, (cx - 13, 43 + oy), l_hand);
            draw_arm(&mut canvas, r_sh, (cx + 13, 43 + oy), r_hand);
            draw_hand(&mut canvas, l_hand);
            draw_hand(&mut canvas, r_hand);
        }
        1 => {
            // Right fist punched high, left fist on his hip.
            let l_hand = (cx - 9, 48 + oy);
            let r_hand = (cx + 12, 15 + oy);
            draw_arm(&mut canvas, l_sh, (cx - 14, 42 + oy), l_hand);
            draw_arm(&mut canvas, r_sh, (cx + 14, 27 + oy), r_hand);
            draw_hand(&mut canvas, l_hand);
            draw_hand(&mut canvas, r_hand);
            // Punch lines above the fist.
            canvas.fill_rect(cx + 8, 8 + oy, cx + 8, 10 + oy, FOAM);
            canvas.fill_rect(cx + 16, 8 + oy, cx + 16, 10 + oy, FOAM);
        }
        2 | 3 => {
            // Both arms up, trophy held overhead clear of his cap.
            let l_hand = (cx - 5, 11 + oy);
            let r_hand = (cx + 5, 11 + oy);
            draw_arm(&mut canvas, l_sh, (cx - 14, 27 + oy), l_hand);
            draw_arm(&mut canvas, r_sh, (cx + 14, 27 + oy), r_hand);
            draw_trophy(&mut canvas, cx, 2 + oy);
            draw_hand(&mut canvas, l_hand);
            draw_hand(&mut canvas, r_hand);
            // Gold sparkles around the cup.
            for (dx, dy) in [(-12, 7), (11, 6), (13, 14), (-14, 15)] {
                canvas.set(cx + dx, dy + oy, GOLD);
            }
        }
        _ => {
            // Trophy in the left hand, champagne bottle spraying in the right.
            let l_hand = (cx - 12, 26 + oy);
            let r_hand = (cx + 12, 34 + oy);
            draw_arm(&mut canvas, l_sh, (cx - 14, 34 + oy), l_hand);
            draw_trophy(&mut canvas, cx - 14, 15 + oy);
            draw_hand(&mut canvas, l_hand);
            draw_arm(&mut canvas, r_sh, (cx + 14, 42 + oy), r_hand);
            draw_bottle(&mut canvas, (cx + 12, 32 + oy));
            draw_hand(&mut canvas, r_hand);
            // Champagne spray arcing up and away from the bottle.
            let spray = [
                (cx + 17, 24 + oy),
                (cx + 19, 20 + oy),
                (cx + 16, 18 + oy),
                (cx + 21, 14 + oy),
                (cx + 18, 11 + oy),
                (cx + 23, 8 + oy),
                (cx + 20, 5 + oy),
                (cx + 26, 12 + oy),
            ];
            for (spray_x, spray_y) in spray {
                canvas.fill_circle(spray_x, spray_y, 1, CHAMPAGNE);
            }
            for (foam_x, foam_y) in [(cx + 16, 30 + oy), (cx + 14, 27 + oy), (cx + 18, 27 + oy)] {
                canvas.set(foam_x, foam_y, FOAM);
            }
        }
    }
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (dx, bob, legs) = match index % 3 {
        0 => (-1, 0, [Leg::step(-2, 0), Leg::step(1, 0)]),
        1 => (0, -1, [Leg::stand(), Leg::stand()]),
        _ => (1, 0, [Leg::step(1, 0), Leg::step(-2, 0)]),
    };
    let cx = 32 + dx;
    let face = Face::new(Eyes::Open, Mouth::Open).head(0, -1);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Arms up, holding on.
    let l_hand = (cx - 11, 13 + oy);
    let r_hand = (cx + 11, 13 + oy);
    draw_arm(&mut canvas, l_sh, (cx - 13, 27 + oy), l_hand);
    draw_arm(&mut canvas, r_sh, (cx + 13, 27 + oy), r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    // Arms flailing, legs kicking while he drops.
    let (bob, legs, arms) = match index % 3 {
        0 => (
            -1,
            [Leg::step(-3, 2), Leg::step(3, 0)],
            (((20, 29), (17, 22)), ((44, 42), (47, 43))),
        ),
        1 => (
            0,
            [Leg::step(3, 0), Leg::step(-3, 2)],
            (((20, 42), (17, 43)), ((44, 29), (47, 22))),
        ),
        _ => (
            -1,
            [Leg::step(-3, 2), Leg::step(3, 2)],
            (((20, 31), (16, 25)), ((44, 31), (48, 25))),
        ),
    };
    let face = Face::new(Eyes::Open, Mouth::Shout);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let ((l_elbow, l_hand), (r_elbow, r_hand)) = arms;
    for (shoulder, elbow, hand) in [(l_sh, l_elbow, l_hand), (r_sh, r_elbow, r_hand)] {
        let elbow = (elbow.0, elbow.1 + oy);
        let hand = (hand.0, hand.1 + oy);
        draw_arm(&mut canvas, shoulder, elbow, hand);
        draw_hand(&mut canvas, hand);
    }
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNED: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Drive,
        BehaviorState::Celebrate,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    /// Every dark outline pixel must come from the shared silhouette pass: it
    /// sits next to the opaque body, and every transparent pixel touching the
    /// body is outlined.
    fn assert_outline_on_silhouette(frame: &Sprite, label: &str) {
        let width = frame.width() as i32;
        let height = frame.height() as i32;
        let base = |x: i32, y: i32| -> Rgba {
            if x < 0 || y < 0 || x >= width || y >= height {
                Rgba::transparent()
            } else {
                frame.base_pixel(x as u32, y as u32)
            }
        };
        let inner = |x: i32, y: i32| {
            let pixel = base(x, y);
            pixel.a != 0 && pixel != OUTLINE
        };
        for y in 0..height {
            for x in 0..width {
                let touches_inner = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| inner(x + dx, y + dy));
                let pixel = base(x, y);
                if pixel == OUTLINE {
                    assert!(
                        touches_inner,
                        "{label}: outline pixel at ({x},{y}) is buried inside the silhouette"
                    );
                } else if pixel.a == 0 {
                    assert!(
                        !touches_inner,
                        "{label}: silhouette pixel at ({x},{y}) has no 1px outline"
                    );
                }
            }
        }
    }

    #[test]
    fn drive_frames_are_wide_and_wheel_anchored() {
        let frames = frames(BehaviorState::Drive);
        assert_eq!(frames.len(), 5);
        for (index, frame) in frames.iter().enumerate() {
            assert_eq!(
                (frame.width(), frame.height()),
                (112, 48),
                "Drive frame {index}"
            );
            let bottom = frame.height() - 1;
            assert!(
                (0..frame.width()).any(|x| frame.pixel(x, bottom).a == 255),
                "Drive frame {index} wheels must touch the bottom row"
            );
        }
    }

    /// The car is drawn facing right: both tyres touch the floor, the tall
    /// rear wing / airbox sits on the trailing (left) half and the low nose and
    /// front wing reach the leading (right) end.
    #[test]
    fn drive_car_reads_as_a_right_facing_f1_car() {
        for (index, frame) in frames(BehaviorState::Drive).iter().enumerate() {
            let bottom = frame.height() - 1;
            let tyre_on = |from: u32, to: u32| (from..to).any(|x| frame.pixel(x, bottom).a == 255);
            assert!(
                tyre_on(16, 56) && tyre_on(56, 112),
                "Drive frame {index} needs a rear and a front tyre on the floor"
            );
            // Tall bodywork (rear wing, air box, halo) is on the trailing half.
            let mut tall_xs = Vec::new();
            for y in 6..24u32 {
                for x in 0..frame.width() {
                    if frame.pixel(x, y).a == 255 {
                        tall_xs.push(x);
                    }
                }
            }
            assert!(
                !tall_xs.is_empty(),
                "Drive frame {index} needs high bodywork"
            );
            let tall_mean = tall_xs.iter().sum::<u32>() as f32 / tall_xs.len() as f32;
            assert!(
                tall_mean < 56.0,
                "Drive frame {index}: tall bodywork must trail on the left, mean x {tall_mean}"
            );
            // The nose and front wing reach the right end of the frame.
            let nose_reach = (28..46u32)
                .flat_map(|y| (0..frame.width()).filter(move |&x| frame.pixel(x, y).a == 255))
                .max()
                .unwrap_or(0);
            assert!(
                nose_reach >= 100,
                "Drive frame {index}: nose and front wing must reach the right end, max x {nose_reach}"
            );
        }
    }

    #[test]
    fn frames_have_declared_sizes() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Celebrate,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            let frames = frames(state);
            assert!(!frames.is_empty(), "{state:?}");
            for frame in frames {
                assert_eq!((frame.width(), frame.height()), (64, 64), "{state:?}");
            }
        }
        assert!(frames(BehaviorState::Sit).is_empty());
        assert!(frames(BehaviorState::Sleep).is_empty());
    }

    #[test]
    fn every_state_animates_with_distinct_frames() {
        for state in OWNED {
            let list = frames(state);
            assert!(list.len() >= 3, "{state:?} needs animation frames");
            for first in 0..list.len() {
                for second in (first + 1)..list.len() {
                    assert_ne!(
                        list[first], list[second],
                        "{state:?} frames {first} and {second} are identical"
                    );
                }
            }
        }
        let walk = frames(BehaviorState::Walk);
        assert_ne!(walk[0], walk[2], "opposite steps must differ");
    }

    #[test]
    fn outline_only_on_the_silhouette() {
        for state in OWNED {
            for (index, frame) in frames(state).iter().enumerate() {
                assert_outline_on_silhouette(frame, &format!("{state:?} frame {index}"));
            }
        }
    }

    #[test]
    fn race_number_16_lives_on_the_details_layer_and_never_mirrors() {
        for state in OWNED {
            for (index, frame) in frames(state).iter().enumerate() {
                let anchor = frame.detail_anchor().unwrap_or_else(|| {
                    panic!("{state:?} frame {index} needs a details layer for the #16")
                });
                let number_pixels = |sprite: &Sprite, sprite_anchor: i32| {
                    let mut pixels = Vec::new();
                    for y in 0..sprite.height() {
                        for x in 0..sprite.width() {
                            if sprite.detail_pixel(x, y) == NUMBER {
                                pixels.push((x as i32 - sprite_anchor, y));
                            }
                        }
                    }
                    pixels.sort_unstable();
                    pixels
                };
                let original = number_pixels(frame, anchor);
                assert!(
                    original.len() >= 12,
                    "{state:?} frame {index} must show the #16, got {} pixels",
                    original.len()
                );
                let span = original.iter().map(|&(dx, _)| dx).max().unwrap()
                    - original.iter().map(|&(dx, _)| dx).min().unwrap();
                assert!(
                    span >= 6,
                    "{state:?} frame {index}: #16 needs both digits, span {span}"
                );
                // Digits never live on the mirrored base canvas.
                for &(dx, y) in &original {
                    let x = (dx + anchor) as u32;
                    assert_ne!(
                        frame.base_pixel(x, y),
                        NUMBER,
                        "{state:?} frame {index}: number painted on the base layer would mirror"
                    );
                }
                let flipped = frame.flip_horizontal();
                let flipped_anchor = flipped.detail_anchor().expect("flipped details anchor");
                assert_eq!(
                    number_pixels(&flipped, flipped_anchor),
                    original,
                    "{state:?} frame {index}: the #16 must keep its left-to-right shape facing left"
                );
                let mut mirrored: Vec<(i32, u32)> =
                    original.iter().map(|&(dx, y)| (-dx, y)).collect();
                mirrored.sort_unstable();
                assert_ne!(
                    mirrored, original,
                    "{state:?} frame {index}: the #16 glyph must be asymmetric"
                );
            }
        }
    }

    #[test]
    fn feet_stay_anchored_on_the_bottom_row() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Celebrate,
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
    fn celebrate_raises_the_trophy_and_sprays_champagne() {
        let celebrate = frames(BehaviorState::Celebrate);
        assert_eq!(celebrate.len(), 5);
        let gold_frames = celebrate
            .iter()
            .filter(|frame| {
                (0..frame.height()).any(|y| {
                    (0..frame.width()).any(|x| {
                        let pixel = frame.pixel(x, y);
                        pixel == GOLD || pixel == GOLD_DARK
                    })
                })
            })
            .count();
        assert!(
            gold_frames >= 3,
            "the trophy must appear in several celebrate frames, got {gold_frames}"
        );
        let last = &celebrate[celebrate.len() - 1];
        let droplets = (0..last.height())
            .flat_map(|y| (0..last.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| last.pixel(x, y) == CHAMPAGNE)
            .count();
        assert!(
            droplets >= 6,
            "the champagne spray needs droplets, got {droplets}"
        );
    }
}
