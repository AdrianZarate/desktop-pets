//! Lionel Messi (Argentina national team) chibi pixel art.
//!
//! Chibi Messi in the Argentina home kit: light-blue and white vertical
//! stripes, dark navy #10 on the details layer (never mirrored), black shorts,
//! white socks, black boots, short brown hair and short beard, juggling and
//! dribbling a classic black-and-white football. `frames(state)` is the only
//! public surface this module exposes.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 4 (juggling the ball), Walk 4 (dribbling),
//!   Shot 6 (kicks the ball, it flies off and returns), Celebrate 4 (points
//!   both index fingers to the sky), Dragged 3, Falling 3. `frames` returns
//!   `Vec::new()` for any state Messi does not own (he never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; Shot frames may be widened so the
//!   ball can leave the base box, `frame_origin` bottom-anchors them.
//! - Anchoring: feet on the bottom row for Idle, Walk, Shot and Celebrate;
//!   Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Messi has no speech bubble in the spec; if
//!   one is added it MUST live on the overlay canvas so it never mirrors.
//!   Asymmetric details go on the details canvas with the face-centre anchor:
//!   the #10 and the side-parted hair fringe live there, so the shirt number
//!   and the part keep their anatomical side when the sprite faces left.
//! - Face: shaped eyes with a brown iris, a white glint and eyebrows, a small
//!   shaded nose, and a trimmed short beard with a moustache that frame the
//!   mouth instead of covering it. The mouth and the eyes change per state
//!   (calm smile, open grin, shout, startled, gaze lifted when celebrating).
//! - Colours: Argentina home kit (light-blue/white vertical stripes, #10),
//!   black shorts, white socks, short dark beard. Every frame needs
//!   transparent corners and >= 100 opaque pixels.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(240, 196, 150, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 224, 186, 255);
const SKIN_SHADOW: Rgba = Rgba::new(198, 150, 112, 255);
const HAIR: Rgba = Rgba::new(78, 52, 38, 255);
const HAIR_LIGHT: Rgba = Rgba::new(118, 82, 60, 255);
const HAIR_DARK: Rgba = Rgba::new(50, 32, 24, 255);
const BEARD: Rgba = Rgba::new(68, 46, 34, 255);
const STRIPE_BLUE: Rgba = Rgba::new(108, 182, 238, 255);
const STRIPE_BLUE_LIGHT: Rgba = Rgba::new(150, 210, 248, 255);
const STRIPE_BLUE_DARK: Rgba = Rgba::new(74, 144, 204, 255);
const WHITE: Rgba = Rgba::new(248, 248, 250, 255);
const WHITE_SHADE: Rgba = Rgba::new(202, 210, 226, 255);
const SHORTS: Rgba = Rgba::new(42, 42, 52, 255);
const SHORTS_LIGHT: Rgba = Rgba::new(76, 76, 92, 255);
const SHORTS_DARK: Rgba = Rgba::new(26, 26, 36, 255);
const SOCKS: Rgba = Rgba::new(246, 246, 248, 255);
const SOCK_SHADE: Rgba = Rgba::new(204, 208, 222, 255);
const BOOT: Rgba = Rgba::new(38, 34, 46, 255);
const BOOT_DARK: Rgba = Rgba::new(22, 20, 30, 255);
const BOOT_LIGHT: Rgba = Rgba::new(74, 70, 88, 255);
const BALL: Rgba = Rgba::new(252, 252, 250, 255);
const BALL_SHADE: Rgba = Rgba::new(206, 210, 222, 255);
const BALL_DARK: Rgba = Rgba::new(160, 166, 184, 255);
const BALL_PATCH: Rgba = Rgba::new(46, 44, 58, 255);
const NUMBER: Rgba = Rgba::new(28, 34, 62, 255);
const NUMBER_EDGE: Rgba = Rgba::new(244, 244, 248, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(150, 62, 60, 255);
const MOUTH_LINE: Rgba = Rgba::new(128, 64, 58, 255);
const TEETH: Rgba = Rgba::new(255, 250, 240, 255);
const BLUSH: Rgba = Rgba::new(255, 168, 146, 255);
const EYE_WHITE: Rgba = Rgba::new(250, 248, 244, 255);
const IRIS: Rgba = Rgba::new(112, 72, 42, 255);
const BROW: Rgba = Rgba::new(56, 36, 26, 255);
const BEARD_LIGHT: Rgba = Rgba::new(98, 70, 52, 255);
const SPEED: Rgba = Rgba::new(228, 234, 246, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..4).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Shot => (0..6).map(shot).collect(),
        BehaviorState::Celebrate => (0..4).map(celebrate).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

const BASE_FEET_Y: i32 = 63;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    Open,
    Up,
    Happy,
    Wide,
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
}

impl Face {
    fn new(eyes: Eyes, mouth: Mouth) -> Self {
        Self {
            eyes,
            mouth,
            look: 0,
        }
    }

    fn look(self, look: i32) -> Self {
        Self { look, ..self }
    }
}

#[derive(Clone, Copy)]
struct Leg {
    hip_dx: i32,
    knee: (i32, i32),
    foot: (i32, i32),
}

impl Leg {
    const fn stand(dx: i32) -> Self {
        Self {
            hip_dx: dx,
            knee: (dx, 55),
            foot: (dx, 63),
        }
    }

    const fn step(dx: i32, foot_dx: i32, lift: i32) -> Self {
        Self {
            hip_dx: dx,
            knee: (foot_dx, 56 - lift),
            foot: (foot_dx, 63 - lift),
        }
    }

    const fn raised(hip_dx: i32, knee: (i32, i32), foot: (i32, i32)) -> Self {
        Self { hip_dx, knee, foot }
    }
}

fn oy_of(feet_y: i32, bob: i32) -> i32 {
    feet_y - BASE_FEET_Y + bob
}

fn shoulders(cx: i32, oy: i32) -> ((i32, i32), (i32, i32)) {
    ((cx - 7, 38 + oy), (cx + 7, 38 + oy))
}

/// Classic football: white ball with black pentagon patches, shaded along the
/// lower-right rim so it reads as a sphere.
fn draw_ball(canvas: &mut Canvas, x: i32, y: i32, r: i32) {
    canvas.fill_circle(x, y, r, BALL);
    // Shade the lower-right rim.
    for dy in 1..=r {
        for dx in 0..=r {
            let d2 = dx * dx + dy * dy;
            let inner = (r - 2).max(1);
            if d2 <= r * r && d2 > inner * inner {
                canvas.set(x + dx, y + dy, BALL_SHADE);
            }
        }
    }
    canvas.set(x + r - 1, y + r - 2, BALL_DARK);
    canvas.set(x + r - 2, y + r - 1, BALL_DARK);
    // Black pentagons: one in the middle and five spread around it.
    canvas.fill_rect(x - 1, y - 1, x, y, BALL_PATCH);
    let dist = (r as f64 - 1.4).max(1.0);
    for step in 0..5 {
        let angle = step as f64 * std::f64::consts::TAU / 5.0 + 1.4;
        let px = x + (angle.cos() * dist).round() as i32;
        let py = y + (angle.sin() * dist).round() as i32;
        canvas.set(px, py, BALL_PATCH);
    }
}

/// 3x5 glyphs for the shirt number. Most significant bit is the left column.
const DIGIT_ROWS: [[u8; 5]; 2] = [
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b101, 0b101, 0b101, 0b111],
];

/// Draws "10" on the details layer with a 1px light halo so the number stays
/// legible over the stripes and never reads mirrored when Messi faces left.
fn draw_number(details: &mut Canvas, cx: i32, top: i32) {
    let x0 = cx - 3;
    for (index, rows) in DIGIT_ROWS.iter().enumerate() {
        let gx = x0 + index as i32 * 4;
        for (row, bits) in rows.iter().enumerate() {
            for col in 0..3 {
                if bits & (1 << (2 - col)) != 0 {
                    let (x, y) = (gx + col, top + row as i32);
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        details.set(x + dx, y + dy, NUMBER_EDGE);
                    }
                }
            }
        }
    }
    for (index, rows) in DIGIT_ROWS.iter().enumerate() {
        let gx = x0 + index as i32 * 4;
        for (row, bits) in rows.iter().enumerate() {
            for col in 0..3 {
                if bits & (1 << (2 - col)) != 0 {
                    details.set(gx + col, top + row as i32, NUMBER);
                }
            }
        }
    }
}

fn draw_boot(canvas: &mut Canvas, foot_x: i32, bottom_y: i32) {
    let top = bottom_y - 4;
    canvas.fill_rect(foot_x - 3, top, foot_x + 2, bottom_y - 1, BOOT);
    canvas.fill_rect(foot_x - 3, top, foot_x + 2, top, BOOT_LIGHT);
    canvas.set(foot_x + 2, top + 1, BOOT_LIGHT);
    // Toe pointing forward (+x) and a dark sole.
    canvas.fill_rect(foot_x - 3, bottom_y - 1, foot_x + 3, bottom_y, BOOT);
    canvas.set(foot_x + 3, bottom_y - 1, BOOT_DARK);
    canvas.fill_rect(foot_x - 3, bottom_y, foot_x + 3, bottom_y, BOOT_DARK);
}

fn draw_leg(canvas: &mut Canvas, cx: i32, oy: i32, leg: Leg) {
    let hip = (cx + leg.hip_dx, 52 + oy);
    let knee = (cx + leg.knee.0, leg.knee.1 + oy);
    let foot_x = cx + leg.foot.0;
    let bottom = leg.foot.1;
    // Bare thigh, white sock and black boot.
    canvas.capsule_shaded(hip, knee, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    canvas.capsule_shaded(knee, (foot_x, bottom - 5), 2, SOCKS, WHITE, SOCK_SHADE);
    draw_boot(canvas, foot_x, bottom);
}

fn draw_shorts(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 50 + oy;
    let split = top + 3;
    let bottom = top + 6;
    canvas.fill_rect(cx - 8, top, cx + 8, split, SHORTS);
    canvas.fill_rect(cx - 8, split + 1, cx - 2, bottom, SHORTS);
    canvas.fill_rect(cx + 2, split + 1, cx + 8, bottom, SHORTS);
    // Waistband, crotch and folded highlight.
    canvas.fill_rect(cx - 8, top, cx + 8, top, SHORTS_LIGHT);
    canvas.fill_rect(cx - 8, split, cx + 8, split, SHORTS_DARK);
    canvas.fill_rect(cx - 1, split + 1, cx + 1, bottom, SHORTS_DARK);
    canvas.fill_rect(cx - 7, top + 1, cx - 5, top + 2, SHORTS_LIGHT);
    // Thin white side stripes.
    canvas.fill_rect(cx - 8, top + 1, cx - 8, bottom, WHITE_SHADE);
    canvas.fill_rect(cx + 8, top + 1, cx + 8, bottom, WHITE_SHADE);
    canvas.fill_rect(cx - 8, bottom, cx - 2, bottom, SHORTS_DARK);
    canvas.fill_rect(cx + 2, bottom, cx + 8, bottom, SHORTS_DARK);
}

fn draw_torso(canvas: &mut Canvas, cx: i32, top: i32) {
    // Neck.
    canvas.fill_rect(cx - 2, top - 3, cx + 2, top, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 3, cx + 1, top - 1, SKIN);
    // Argentina home kit: light-blue and white vertical stripes.
    for dx in -8..=8 {
        let blue = ((dx + 8) / 4) % 2 == 0;
        let color = if blue { STRIPE_BLUE } else { WHITE };
        canvas.fill_rect(cx + dx, top, cx + dx, top + 12, color);
    }
    // Side shading keeps the shade levels of the edge stripes.
    for dy in 0..=12 {
        canvas.set(cx - 8, top + dy, STRIPE_BLUE_LIGHT);
        canvas.set(cx + 8, top + dy, STRIPE_BLUE_DARK);
    }
    // Rounded shoulders: soften the two top corners.
    canvas.set(cx - 8, top, Rgba::transparent());
    canvas.set(cx + 8, top, Rgba::transparent());
    // Hem and a soft fold under the chest.
    for dx in -7..=7 {
        let blue = ((dx + 8) / 4) % 2 == 0;
        canvas.set(
            cx + dx,
            top + 12,
            if blue { STRIPE_BLUE_DARK } else { WHITE_SHADE },
        );
    }
    canvas.set(cx - 4, top + 10, WHITE_SHADE);
    canvas.set(cx + 2, top + 11, WHITE_SHADE);
    // White collar.
    canvas.fill_triangle((cx - 3, top), (cx + 3, top), (cx, top + 2), WHITE);
    canvas.set(cx - 3, top, STRIPE_BLUE_DARK);
    canvas.set(cx + 3, top, STRIPE_BLUE_DARK);
}

fn draw_arm(canvas: &mut Canvas, shoulder: (i32, i32), elbow: (i32, i32), hand: (i32, i32)) {
    let mid = (
        shoulder.0 + (elbow.0 - shoulder.0) * 2 / 3,
        shoulder.1 + (elbow.1 - shoulder.1) * 2 / 3,
    );
    canvas.capsule_shaded(
        shoulder,
        mid,
        3,
        STRIPE_BLUE,
        STRIPE_BLUE_LIGHT,
        STRIPE_BLUE_DARK,
    );
    canvas.capsule_shaded(mid, elbow, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    canvas.capsule_shaded(elbow, hand, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
}

fn draw_hand(canvas: &mut Canvas, pos: (i32, i32)) {
    canvas.fill_circle(pos.0, pos.1, 2, SKIN);
    canvas.set(pos.0 - 1, pos.1 - 1, SKIN_LIGHT);
    canvas.set(pos.0 + 1, pos.1 + 1, SKIN_SHADOW);
}

/// Trimmed beard runs: (row offset from the head centre, from dx, to dx). The
/// ring hugs the jawline and closes under the chin while leaving the mouth
/// patch open.
const BEARD_RUNS: &[(i32, i32, i32)] = &[
    (2, -8, -7),
    (2, 7, 8),
    (3, -8, -7),
    (3, 7, 8),
    (4, -8, -7),
    (4, 7, 8),
    (5, -8, -7),
    (5, 7, 8),
    (6, -7, -6),
    (6, 6, 7),
    (7, -6, -5),
    (7, 5, 6),
    (8, -5, 5),
    (9, -4, 4),
    (10, 0, 0),
];

/// Shaped eye: rounded white with a brown iris, a white glint and an upper
/// lash line.
fn draw_eye(canvas: &mut Canvas, ex: i32, cy: i32, eyes: Eyes, look: i32) {
    let ix = (ex - 1 + look).clamp(ex - 1, ex);
    match eyes {
        Eyes::Open => {
            canvas.fill_rect(ex - 1, cy - 2, ex + 1, cy - 2, EYE);
            canvas.fill_rect(ex - 1, cy - 1, ex + 1, cy - 1, EYE_WHITE);
            canvas.fill_rect(ex - 2, cy, ex + 2, cy, EYE_WHITE);
            canvas.fill_rect(ex - 1, cy + 1, ex + 1, cy + 1, EYE_WHITE);
            canvas.fill_rect(ix, cy - 1, ix + 1, cy + 1, IRIS);
            canvas.set(ix, cy - 1, HIGHLIGHT);
            canvas.set(ix + 1, cy + 1, EYE);
        }
        Eyes::Up => {
            // Gaze lifted: the lash rises and the iris rides high in the eye.
            canvas.fill_rect(ex - 2, cy - 3, ex + 2, cy - 3, EYE);
            canvas.fill_rect(ex - 1, cy - 2, ex + 1, cy - 2, EYE_WHITE);
            canvas.fill_rect(ex - 2, cy - 1, ex + 2, cy - 1, EYE_WHITE);
            canvas.fill_rect(ex - 2, cy, ex + 2, cy, EYE_WHITE);
            canvas.fill_rect(ex - 1, cy + 1, ex + 1, cy + 1, EYE_WHITE);
            canvas.fill_rect(ix, cy - 2, ix + 1, cy, IRIS);
            canvas.set(ix, cy - 2, HIGHLIGHT);
            canvas.set(ix + 1, cy, EYE);
        }
        Eyes::Happy => {
            // Closed, upturned smiling eyes.
            canvas.set(ex - 3, cy + 1, EYE);
            canvas.set(ex - 2, cy, EYE);
            canvas.set(ex - 1, cy - 1, EYE);
            canvas.set(ex, cy - 1, EYE);
            canvas.set(ex + 1, cy - 1, EYE);
            canvas.set(ex + 2, cy, EYE);
            canvas.set(ex + 3, cy + 1, EYE);
        }
        Eyes::Wide => {
            // Startled: bigger white with a small iris.
            canvas.fill_rect(ex - 1, cy - 3, ex + 1, cy - 3, EYE);
            canvas.fill_rect(ex - 1, cy - 2, ex + 1, cy - 2, EYE_WHITE);
            canvas.fill_rect(ex - 2, cy - 1, ex + 2, cy, EYE_WHITE);
            canvas.fill_rect(ex - 1, cy + 1, ex + 1, cy + 1, EYE_WHITE);
            canvas.fill_rect(ix, cy - 1, ix + 1, cy, IRIS);
            canvas.set(ix, cy - 1, HIGHLIGHT);
        }
    }
}

/// Brown eyebrow above the eye, lifted with an upward gaze.
fn draw_brow(canvas: &mut Canvas, ex: i32, cy: i32, eyes: Eyes) {
    let row = match eyes {
        Eyes::Up | Eyes::Wide => cy - 5,
        _ => cy - 4,
    };
    canvas.fill_rect(ex - 2, row, ex + 2, row, BROW);
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: Mouth) {
    match mouth {
        Mouth::Smile => {
            // Calm closed smile, corners lifted.
            canvas.fill_rect(cx - 3, cy + 6, cx + 3, cy + 6, MOUTH_LINE);
            canvas.set(cx - 4, cy + 5, MOUTH_LINE);
            canvas.set(cx + 4, cy + 5, MOUTH_LINE);
        }
        Mouth::Grin => {
            // Open happy grin with a row of upper teeth.
            canvas.fill_rect(cx - 3, cy + 5, cx + 3, cy + 5, TEETH);
            canvas.set(cx - 4, cy + 5, MOUTH_LINE);
            canvas.set(cx + 4, cy + 5, MOUTH_LINE);
            canvas.set(cx - 3, cy + 6, MOUTH_LINE);
            canvas.set(cx + 3, cy + 6, MOUTH_LINE);
            canvas.fill_rect(cx - 2, cy + 6, cx + 2, cy + 6, MOUTH_INSIDE);
        }
        Mouth::Open => {
            // Small open mouth while the ball leaves his boot.
            canvas.fill_rect(cx - 1, cy + 5, cx + 1, cy + 5, MOUTH_LINE);
            canvas.set(cx - 2, cy + 6, MOUTH_LINE);
            canvas.set(cx + 2, cy + 6, MOUTH_LINE);
            canvas.fill_rect(cx - 1, cy + 6, cx + 1, cy + 6, MOUTH_INSIDE);
        }
        Mouth::Shout => {
            // Wide shout for the kick and the fall.
            canvas.fill_rect(cx - 2, cy + 5, cx + 2, cy + 5, TEETH);
            canvas.set(cx - 3, cy + 5, MOUTH_LINE);
            canvas.set(cx + 3, cy + 5, MOUTH_LINE);
            canvas.set(cx - 3, cy + 6, MOUTH_LINE);
            canvas.set(cx + 3, cy + 6, MOUTH_LINE);
            canvas.fill_rect(cx - 2, cy + 6, cx + 2, cy + 6, MOUTH_INSIDE);
        }
    }
}

/// Side-parted fringe. It lives on the details layer so the part stays on the
/// same side of his head when the sprite faces left.
fn draw_fringe(details: &mut Canvas, cx: i32, cy: i32) {
    // Hairline across the top of the forehead, high on the part side (his
    // right, +x) and swept down toward his left.
    details.fill_rect(cx - 4, cy - 7, cx + 4, cy - 7, HAIR);
    details.fill_rect(cx - 5, cy - 6, cx + 1, cy - 6, HAIR);
    details.set(cx - 6, cy - 6, HAIR);
    // Part seam running up into the crown, with a shine along the sweep.
    details.fill_rect(cx + 2, cy - 9, cx + 2, cy - 7, HAIR_DARK);
    details.set(cx + 3, cy - 8, HAIR_DARK);
    details.set(cx + 1, cy - 8, HAIR_LIGHT);
    details.set(cx - 2, cy - 7, HAIR_LIGHT);
    details.set(cx - 4, cy - 7, HAIR_LIGHT);
}

fn draw_head(canvas: &mut Canvas, details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Short brown hair with a soft shine on the crown.
    canvas.fill_ellipse(cx, cy - 2, 11, 8, HAIR);
    canvas.fill_ellipse(cx - 4, cy - 8, 3, 2, HAIR_LIGHT);
    // Ears with an inner fold.
    for side in [-1, 1] {
        let ear = cx + side * 10;
        canvas.fill_ellipse(ear, cy + 2, 2, 3, SKIN);
        canvas.set(ear - side, cy + 1, SKIN_LIGHT);
        canvas.set(ear, cy + 2, SKIN_SHADOW);
        canvas.set(ear - side, cy + 3, SKIN_SHADOW);
    }
    // Face with lit cheeks and shaded temples.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 4, 5, 2, SKIN_LIGHT);
    for side in [-1, 1] {
        canvas.set(cx + side * 8, cy - 1, SKIN_SHADOW);
        canvas.set(cx + side * 8, cy, SKIN_SHADOW);
        canvas.fill_rect(cx + side * 6, cy + 3, cx + side * 6, cy + 3, BLUSH);
        canvas.set(cx + side * 5, cy + 3, BLUSH);
    }
    // Neatly trimmed short beard hugging the jawline and chin.
    for &(dy, x0, x1) in BEARD_RUNS {
        canvas.fill_rect(cx + x0, cy + dy, cx + x1, cy + dy, BEARD);
    }
    // Moustache framing the mouth from above, with its shadow on the lip.
    canvas.fill_rect(cx - 4, cy + 4, cx + 4, cy + 4, BEARD);
    canvas.set(cx - 5, cy + 5, BEARD);
    canvas.set(cx + 5, cy + 5, BEARD);
    canvas.fill_rect(cx - 1, cy + 4, cx + 1, cy + 4, BEARD_LIGHT);
    // Small shaded nose.
    canvas.set(cx - 1, cy + 2, SKIN_LIGHT);
    canvas.set(cx, cy + 2, SKIN_SHADOW);
    canvas.set(cx - 1, cy + 3, SKIN_SHADOW);
    canvas.set(cx, cy + 3, SKIN_SHADOW);
    canvas.set(cx + 1, cy + 3, SKIN_SHADOW);
    draw_mouth(canvas, cx, cy, face.mouth);
    // Shaped eyes with iris, glint and brows.
    for side in [-1, 1] {
        let ex = cx + side * 4;
        draw_eye(canvas, ex, cy, face.eyes, face.look);
        draw_brow(canvas, ex, cy, face.eyes);
    }
    draw_fringe(details, cx, cy);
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
    draw_leg(canvas, cx, oy, legs[0]);
    draw_leg(canvas, cx, oy, legs[1]);
    draw_shorts(canvas, cx, oy);
    let top = 37 + oy;
    draw_torso(canvas, cx, top);
    draw_head(canvas, details, cx, 26 + oy, face);
    draw_number(details, cx, top + 3);
}

/// Hanging arms with a walk swing.
fn hanging_arms(canvas: &mut Canvas, cx: i32, oy: i32, swing: i32) {
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_hand = (cx - 11 + swing, 47 + oy);
    let r_hand = (cx + 11 - swing, 47 + oy);
    draw_arm(canvas, l_sh, (cx - 11, 43 + oy), l_hand);
    draw_arm(canvas, r_sh, (cx + 11, 43 + oy), r_hand);
    draw_hand(canvas, l_hand);
    draw_hand(canvas, r_hand);
}

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let bob = [0, -1, -1, 0][index % 4];
    // He juggles the ball on his right instep: the raised foot meets it low,
    // the ball floats up to knee height between touches.
    let (knee, foot, ball, eyes) = match index % 4 {
        0 => ((8, 57), (11, 60), (11, 52), Eyes::Open),
        1 => ((8, 55), (11, 58), (11, 44), Eyes::Open),
        2 => ((8, 54), (11, 57), (10, 35), Eyes::Up),
        _ => ((8, 56), (11, 59), (11, 46), Eyes::Open),
    };
    let face = Face::new(eyes, Mouth::Smile).look(1);
    draw_core(
        &mut canvas,
        &mut details,
        cx,
        feet_y,
        bob,
        [
            Leg::stand(-4),
            Leg::raised(4, (knee.0, knee.1), (foot.0, foot.1)),
        ],
        &face,
    );
    let oy = oy_of(feet_y, bob);
    // Arms out for balance while juggling.
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_elbow = (cx - 11, 41 + oy);
    let l_hand = (cx - 14, 37 + oy);
    let r_elbow = (cx + 12, 41 + oy);
    let r_hand = (cx + 15, 37 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    draw_ball(&mut canvas, cx + ball.0, ball.1, 5);
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

fn walk(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let (bob, legs, swing, roll) = match index % 4 {
        0 => (0, [Leg::step(-4, -7, 0), Leg::step(4, 3, 0)], 3, (15, 58)),
        1 => (-1, [Leg::step(-4, -4, 2), Leg::step(4, 0, 0)], 1, (14, 56)),
        2 => (0, [Leg::step(-4, 3, 0), Leg::step(4, -7, 0)], -3, (16, 58)),
        _ => (-1, [Leg::step(-4, 0, 0), Leg::step(4, -4, 2)], -1, (15, 57)),
    };
    let face = Face::new(Eyes::Open, Mouth::Smile).look(1);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    hanging_arms(&mut canvas, cx, oy, swing);
    draw_ball(&mut canvas, cx + roll.0, roll.1, 5);
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

/// Shot: wind-up, kick, the ball flies out past the base box and returns.
fn shot(index: usize) -> Sprite {
    let frame_spec = match index % 6 {
        0 => (64, 0, [Leg::stand(-4), Leg::step(4, -1, 0)]),
        1 => (64, 0, [Leg::stand(-4), Leg::step(4, -4, 2)]),
        2 => (80, 0, [Leg::stand(-4), Leg::raised(4, (6, 52), (14, 50))]),
        3 => (96, 0, [Leg::stand(-4), Leg::raised(4, (5, 53), (9, 52))]),
        4 => (96, -1, [Leg::stand(-4), Leg::step(4, 2, 0)]),
        _ => (80, 0, [Leg::stand(-4), Leg::step(4, 2, 0)]),
    };
    let (width, bob, legs) = frame_spec;
    let ball = [
        (41, 58, 5),
        (43, 58, 5),
        (53, 44, 5),
        (76, 32, 5),
        (84, 20, 5),
        (56, 44, 5),
    ];
    let (ball_x, ball_y, ball_r) = ball[index % 6];
    let cx = 32;
    let mut canvas = Canvas::new(width, 64);
    let mut details = Canvas::new(width, 64);
    let face = match index % 6 {
        0 | 1 => Face::new(Eyes::Open, Mouth::Smile).look(1),
        2 => Face::new(Eyes::Open, Mouth::Shout).look(1),
        3 | 4 => Face::new(Eyes::Up, Mouth::Open).look(1),
        _ => Face::new(Eyes::Open, Mouth::Smile).look(1),
    };
    draw_core(&mut canvas, &mut details, cx, BASE_FEET_Y, bob, legs, &face);
    let oy = oy_of(BASE_FEET_Y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Arms balance the kick.
    let (l_hand, r_hand) = match index % 6 {
        0 => ((cx - 13, 44 + oy), (cx + 12, 44 + oy)),
        1 => ((cx - 15, 39 + oy), (cx + 11, 45 + oy)),
        2 => ((cx - 15, 37 + oy), (cx + 8, 46 + oy)),
        3 | 4 => ((cx - 13, 39 + oy), (cx + 13, 39 + oy)),
        _ => ((cx - 12, 42 + oy), (cx + 13, 41 + oy)),
    };
    draw_arm(&mut canvas, l_sh, (cx - 12, 43 + oy), l_hand);
    draw_arm(&mut canvas, r_sh, (cx + 12, 43 + oy), r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    draw_ball(&mut canvas, ball_x, ball_y, ball_r);
    // Speed lines behind the kicked ball.
    if (2..=4).contains(&(index % 6)) {
        for (offset, len) in [(0, 6), (4, 4), (-4, 4)] {
            let start = ball_x - ball_r - 4 - len;
            let x0 = start.max(4);
            canvas.fill_rect(x0, ball_y + offset, start + len, ball_y + offset, SPEED);
        }
    }
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

fn celebrate(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let bob = [0, -1, -2, -1][index % 4];
    let (eyes, mouth, reach) = match index % 4 {
        0 => (Eyes::Up, Mouth::Shout, 0),
        1 => (Eyes::Up, Mouth::Open, 1),
        2 => (Eyes::Happy, Mouth::Grin, 1),
        _ => (Eyes::Up, Mouth::Open, 0),
    };
    let face = Face::new(eyes, mouth);
    draw_core(
        &mut canvas,
        &mut details,
        cx,
        feet_y,
        bob,
        [Leg::stand(-4), Leg::stand(4)],
        &face,
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Both arms up, index fingers pointing at the sky.
    for side in [-1, 1] {
        let shoulder = if side < 0 { l_sh } else { r_sh };
        let elbow = (cx + side * 11, 29 + oy - reach);
        let hand = (cx + side * 11, 20 + oy - reach);
        draw_arm(&mut canvas, shoulder, elbow, hand);
        // Index finger.
        canvas.fill_rect(hand.0, hand.1 - 7, hand.0, hand.1 - 2, SKIN);
        canvas.set(hand.0 - 1, hand.1 - 6, SKIN_LIGHT);
        draw_hand(&mut canvas, hand);
    }
    // The ball rests by his feet.
    let roll = [16, 17, 16, 15][index % 4];
    draw_ball(&mut canvas, cx + roll, 58, 4);
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (dx, legs, bob) = match index % 3 {
        0 => (-1, [Leg::step(-4, -6, 0), Leg::step(4, 2, 0)], 0),
        1 => (0, [Leg::stand(-4), Leg::stand(4)], -1),
        _ => (1, [Leg::step(-4, 2, 0), Leg::step(4, -6, 0)], 0),
    };
    let cx = 32 + dx;
    let face = Face::new(Eyes::Wide, Mouth::Open);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Left arm up (lifted by the scruff), the ball tucked under his right arm.
    let l_hand = (cx - 10, 14 + oy);
    draw_arm(&mut canvas, l_sh, (cx - 11, 27 + oy), l_hand);
    draw_hand(&mut canvas, l_hand);
    draw_arm(&mut canvas, r_sh, (cx + 13, 42 + oy), (cx + 9, 49 + oy));
    draw_ball(&mut canvas, cx + 10, 45 + oy, 4);
    draw_hand(&mut canvas, (cx + 8, 49 + oy));
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let (bob, legs, arms) = match index % 3 {
        0 => (
            -1,
            [Leg::step(-4, -6, 2), Leg::step(4, 4, 0)],
            (((21, 30), (19, 23)), ((43, 42), (45, 42))),
        ),
        1 => (
            0,
            [Leg::step(-4, 4, 0), Leg::step(4, -6, 2)],
            (((21, 42), (19, 42)), ((43, 30), (45, 23))),
        ),
        _ => (
            -1,
            [Leg::step(-4, -5, 2), Leg::step(4, 5, 2)],
            (((21, 31), (19, 25)), ((43, 31), (45, 25))),
        ),
    };
    let face = Face::new(Eyes::Wide, Mouth::Shout);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let ((l_elbow, l_hand), (r_elbow, r_hand)) = arms;
    let l_hand = (l_hand.0, l_hand.1 + oy);
    let r_hand = (r_hand.0, r_hand.1 + oy);
    draw_arm(&mut canvas, l_sh, (l_elbow.0, l_elbow.1 + oy), l_hand);
    draw_arm(&mut canvas, r_sh, (r_elbow.0, r_elbow.1 + oy), r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    // The ball tumbles alongside him.
    let (bx, by) = [(16, 48), (15, 52), (17, 44)][index % 3];
    draw_ball(&mut canvas, bx, by, 4);
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATES: [(BehaviorState, usize); 6] = [
        (BehaviorState::Idle, 4),
        (BehaviorState::Walk, 4),
        (BehaviorState::Shot, 6),
        (BehaviorState::Celebrate, 4),
        (BehaviorState::Dragged, 3),
        (BehaviorState::Falling, 3),
    ];

    fn ball_center(frame: &Sprite) -> Option<(f32, f32)> {
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        let mut count = 0.0;
        for y in 0..frame.height() {
            for x in 0..frame.width() {
                if frame.pixel(x, y) == BALL {
                    sum_x += x as f32;
                    sum_y += y as f32;
                    count += 1.0;
                }
            }
        }
        if count == 0.0 {
            None
        } else {
            Some((sum_x / count, sum_y / count))
        }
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
        for (state, count) in STATES {
            let state_frames = frames(state);
            assert_eq!(state_frames.len(), count, "{state:?} frame count");
            for frame in &state_frames {
                assert_eq!(frame.height(), 64, "{state:?} height");
                assert!(frame.width() >= 64, "{state:?} width");
                let opaque = frame.pixels.iter().filter(|p| p.a == 255).count();
                assert!(opaque >= 100, "{state:?} opaque pixels: {opaque}");
                let (width, height) = (frame.width(), frame.height());
                for (x, y) in [
                    (0, 0),
                    (width - 1, 0),
                    (0, height - 1),
                    (width - 1, height - 1),
                ] {
                    assert_eq!(frame.pixel(x, y).a, 0, "{state:?} corner ({x},{y})");
                }
            }
        }
        let widest = frames(BehaviorState::Shot)
            .iter()
            .map(Sprite::width)
            .max()
            .unwrap();
        assert!(
            widest > 64,
            "the kicked ball may leave the base box, widest frame is {widest}"
        );
        // Messi never sits or sleeps.
        assert!(frames(BehaviorState::Sit).is_empty());
        assert!(frames(BehaviorState::Sleep).is_empty());
        assert!(frames(BehaviorState::Room).is_empty());
    }

    #[test]
    fn every_state_animates_with_distinct_frames() {
        for (state, _) in STATES {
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
            BehaviorState::Shot,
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
    fn kit_shows_light_blue_and_white_vertical_stripes() {
        for (index, frame) in frames(BehaviorState::Idle).iter().enumerate() {
            let mut best: Vec<Rgba> = Vec::new();
            for y in 28..52 {
                let row: Vec<Rgba> = (24..40)
                    .map(|x| frame.base_pixel(x, y))
                    .filter(|pixel| *pixel == STRIPE_BLUE || *pixel == WHITE)
                    .collect();
                if row.len() > best.len() {
                    best = row;
                }
            }
            let blue = best.iter().filter(|p| **p == STRIPE_BLUE).count();
            let white = best.iter().filter(|p| **p == WHITE).count();
            assert!(blue >= 3, "idle frame {index} blue stripe pixels: {blue}");
            assert!(
                white >= 3,
                "idle frame {index} white stripe pixels: {white}"
            );
            let transitions = best.windows(2).filter(|pair| pair[0] != pair[1]).count();
            assert!(
                transitions >= 2,
                "idle frame {index} needs vertical light-blue and white stripes, transitions: {transitions}"
            );
        }
    }

    #[test]
    fn number_ten_lives_on_the_details_layer_and_never_reads_mirrored() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Shot,
            BehaviorState::Celebrate,
        ] {
            for (index, frame) in frames(state).iter().enumerate() {
                let anchor = frame
                    .detail_anchor()
                    .unwrap_or_else(|| panic!("{state:?} frame {index} needs a details layer"));
                let base_numbers = frame.pixels.iter().filter(|p| **p == NUMBER).count();
                assert_eq!(
                    base_numbers, 0,
                    "{state:?} frame {index}: the #10 must live on the details layer only"
                );
                let digits: Vec<(i32, u32)> = (0..frame.height())
                    .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
                    .filter(|&(x, y)| frame.detail_pixel(x, y) == NUMBER)
                    .map(|(x, y)| (x as i32 - anchor, y))
                    .collect();
                assert!(
                    digits.len() >= 12,
                    "{state:?} frame {index}: the #10 needs legible digits, got {}",
                    digits.len()
                );
                let left = digits.iter().map(|&(dx, _)| dx).min().unwrap();
                let right = digits.iter().map(|&(dx, _)| dx).max().unwrap();
                assert!(right - left >= 5, "two digits side by side");
                let top = digits.iter().map(|&(_, y)| y).min().unwrap();
                let mid = top + 2;
                let has = |dx: i32, y: u32| digits.contains(&(dx, y));
                // "1" fills the leftmost column only through its flag/stem rows;
                // "0" has both side columns set on its middle row.
                assert!(
                    has(right, mid),
                    "{state:?} frame {index}: the 0 must sit on the right"
                );
                assert!(
                    !has(left, mid),
                    "{state:?} frame {index}: the 1 must sit on the left"
                );
                let flipped = frame.flip_horizontal();
                assert_eq!(
                    detail_signature(&flipped),
                    detail_signature(frame),
                    "{state:?} frame {index}: the #10 must keep reading 10 when facing left"
                );
            }
        }
    }

    #[test]
    fn idle_juggles_the_ball_above_his_foot() {
        let idle = frames(BehaviorState::Idle);
        let mut heights = Vec::new();
        for (index, frame) in idle.iter().enumerate() {
            let (x, y) =
                ball_center(frame).unwrap_or_else(|| panic!("idle frame {index} needs the ball"));
            assert!(x > 30.0 && x < 50.0, "idle frame {index} ball x: {x}");
            heights.push(y);
        }
        let top = heights.iter().cloned().fold(f32::MAX, f32::min);
        let bottom = heights.iter().cloned().fold(f32::MIN, f32::max);
        assert!(
            bottom - top >= 8.0,
            "the juggled ball rises and falls, heights: {heights:?}"
        );
    }

    #[test]
    fn walk_dribbles_the_ball_close_to_his_feet() {
        for (index, frame) in frames(BehaviorState::Walk).iter().enumerate() {
            let (x, y) =
                ball_center(frame).unwrap_or_else(|| panic!("walk frame {index} needs the ball"));
            assert!(x > 36.0 && x < 58.0, "walk frame {index} ball ahead: {x}");
            assert!(
                (50.0..=62.0).contains(&y),
                "walk frame {index} ball low: {y}"
            );
        }
    }

    #[test]
    fn shot_kicks_the_ball_away_and_it_comes_back() {
        let shot = frames(BehaviorState::Shot);
        let centers: Vec<(f32, f32)> = shot
            .iter()
            .enumerate()
            .map(|(index, frame)| {
                ball_center(frame).unwrap_or_else(|| panic!("shot frame {index} needs the ball"))
            })
            .collect();
        let far = centers
            .iter()
            .cloned()
            .fold(
                (0.0f32, 0.0f32),
                |acc, point| {
                    if point.0 > acc.0 {
                        point
                    } else {
                        acc
                    }
                },
            );
        assert!(
            far.0 > 66.0,
            "the kicked ball leaves the base box, farthest center: {far:?}"
        );
        let last = centers[5];
        assert!(
            last.0 < 60.0,
            "the ball comes back to him, last center: {last:?}"
        );
        assert!(
            last.1 > 40.0,
            "the returning ball drops back down, last center: {last:?}"
        );
    }

    #[test]
    fn celebrate_points_both_index_fingers_to_the_sky() {
        for (index, frame) in frames(BehaviorState::Celebrate).iter().enumerate() {
            let mut raised_left = false;
            let mut raised_right = false;
            let mut top_y = frame.height();
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let pixel = frame.pixel(x, y);
                    if pixel.a != 255 {
                        continue;
                    }
                    top_y = top_y.min(y);
                    if pixel != SKIN {
                        continue;
                    }
                    if x <= 27 && y <= 16 {
                        raised_left = true;
                    }
                    if x >= 37 && y <= 16 {
                        raised_right = true;
                    }
                }
            }
            assert!(
                raised_left && raised_right,
                "celebrate frame {index} must raise both hands above his head (left: {raised_left}, right: {raised_right})"
            );
            assert!(
                top_y <= 14,
                "celebrate frame {index} reaches up to the sky, topmost opaque row: {top_y}"
            );
        }
    }

    #[test]
    fn idle_face_has_brows_iris_highlights_and_a_mouth_clear_of_the_beard() {
        let frame = &frames(BehaviorState::Idle)[0];
        // Idle frame 0 stands on the floor without a bob: head centre (32, 26).
        let (cx, cy) = (32i32, 26i32);
        let count_in = |color: Rgba, x0: i32, y0: i32, x1: i32, y1: i32| -> usize {
            let mut count = 0;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    if frame.base_pixel(x as u32, y as u32) == color {
                        count += 1;
                    }
                }
            }
            count
        };
        let left_brow = count_in(BROW, cx - 7, cy - 6, cx - 1, cy - 3);
        let right_brow = count_in(BROW, cx + 1, cy - 6, cx + 7, cy - 3);
        assert!(left_brow >= 4, "left eyebrow pixels: {left_brow}");
        assert!(right_brow >= 4, "right eyebrow pixels: {right_brow}");
        let iris = count_in(IRIS, cx - 8, cy - 3, cx + 8, cy + 2);
        let glints = count_in(HIGHLIGHT, cx - 8, cy - 3, cx + 8, cy + 2);
        assert!(iris >= 8, "iris pixels: {iris}");
        assert!(glints >= 2, "eye highlight pixels: {glints}");
        let mouth = count_in(MOUTH_LINE, cx - 3, cy + 5, cx + 3, cy + 6);
        assert!(mouth >= 3, "mouth line pixels: {mouth}");
        let beard_in_mouth = count_in(BEARD, cx - 3, cy + 5, cx + 3, cy + 6);
        assert_eq!(
            beard_in_mouth, 0,
            "the beard must frame the mouth, not cover it"
        );
        let beard = count_in(BEARD, cx - 8, cy + 2, cx + 8, cy + 10);
        assert!(beard >= 20, "beard pixels along the jaw: {beard}");
        let nose = count_in(SKIN_SHADOW, cx - 1, cy + 2, cx + 1, cy + 3);
        assert!(nose >= 2, "nose shading pixels: {nose}");
    }

    #[test]
    fn dragged_and_falling_keep_the_ball() {
        for state in [BehaviorState::Dragged, BehaviorState::Falling] {
            for (index, frame) in frames(state).iter().enumerate() {
                assert!(
                    ball_center(frame).is_some(),
                    "{state:?} frame {index} keeps the ball"
                );
            }
        }
    }
}
