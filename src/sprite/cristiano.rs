//! Cristiano Ronaldo (Portugal national team) chibi pixel art.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 4 (bouncing ball), Walk 4 (dribbling with
//!   stepovers), FreeKickStance 4 (legs apart, deep breath), Shot 6 (the kick
//!   itself, always reached from FreeKickStance), Siuuu 6 (jump with spin,
//!   lands arms out with the "¡SIUUU!" bubble), Dragged 3, Falling 3.
//!   `frames` returns `Vec::new()` for any state Cristiano does not own (he
//!   never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; Siuuu frames are 64x80 for the
//!   bubble headroom and `frame_origin` bottom-anchors taller frames.
//! - Anchoring: feet on the bottom row for Idle, Walk, FreeKickStance and
//!   Shot. Siuuu starts and ends on the floor (its middle frames are airborne);
//!   Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Siuuu's "¡SIUUU!" speech bubble MUST live
//!   on the overlay canvas (`Some(bubble)`) so facing left never mirrors it.
//!   Asymmetric details go on the details canvas with the face-centre anchor.
//! - Colours: Portugal home kit (red shirt, #7, green shorts, red socks), dark
//!   hair. Every frame needs transparent corners and >= 100 opaque pixels.
//! - Face: clean-shaven with a shaded jawline, short dark hair with a tight
//!   undercut and a quiff lifted at the front, defined eyebrows, shaped eyes
//!   with a dark iris and a white glint, a straight shaded nose and a
//!   confident smile showing teeth (the shout and the blown breath get their
//!   own mouths).
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(240, 190, 148, 255);
const SKIN_SHADOW: Rgba = Rgba::new(196, 142, 102, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 222, 186, 255);
const HAIR: Rgba = Rgba::new(48, 34, 28, 255);
const HAIR_DARK: Rgba = Rgba::new(30, 22, 20, 255);
const HAIR_LIGHT: Rgba = Rgba::new(86, 64, 50, 255);
const SHIRT: Rgba = Rgba::new(212, 44, 52, 255);
const SHIRT_DARK: Rgba = Rgba::new(158, 26, 38, 255);
const SHIRT_LIGHT: Rgba = Rgba::new(244, 88, 82, 255);
const GREEN: Rgba = Rgba::new(44, 134, 78, 255);
const GREEN_DARK: Rgba = Rgba::new(22, 88, 52, 255);
const GREEN_LIGHT: Rgba = Rgba::new(82, 178, 112, 255);
const SOCK: Rgba = Rgba::new(202, 40, 48, 255);
const SOCK_DARK: Rgba = Rgba::new(146, 24, 34, 255);
const SOCK_LIGHT: Rgba = Rgba::new(236, 80, 76, 255);
const BOOT: Rgba = Rgba::new(34, 34, 46, 255);
const BOOT_DARK: Rgba = Rgba::new(20, 20, 28, 255);
const BOOT_LIGHT: Rgba = Rgba::new(74, 78, 98, 255);
const BALL: Rgba = Rgba::new(252, 252, 252, 255);
const BALL_SHADE: Rgba = Rgba::new(202, 206, 220, 255);
const BALL_PATCH: Rgba = Rgba::new(46, 44, 56, 255);
const NUMBER: Rgba = Rgba::new(252, 248, 238, 255);
const TEETH: Rgba = Rgba::new(255, 250, 240, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(150, 60, 60, 255);
const MOUTH_LINE: Rgba = Rgba::new(126, 60, 56, 255);
const BLUSH: Rgba = Rgba::new(255, 172, 150, 255);
const EYE_WHITE: Rgba = Rgba::new(250, 248, 244, 255);
const IRIS: Rgba = Rgba::new(96, 62, 38, 255);
const BROW: Rgba = Rgba::new(34, 25, 22, 255);
const AIR: Rgba = Rgba::new(232, 242, 252, 255);
const SPIN: Rgba = Rgba::new(226, 238, 250, 255);

const BASE_FEET_Y: i32 = 63;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..4).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::FreeKickStance => (0..4).map(free_kick_stance).collect(),
        BehaviorState::Shot => (0..6).map(shot).collect(),
        BehaviorState::Siuuu => (0..6).map(siuuu).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    Open,
    Blink,
    Happy,
    Focus,
    Wide,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Smile,
    Grin,
    Open,
    Blow,
    Shout,
}

#[derive(Clone, Copy)]
struct Face {
    eyes: Eyes,
    mouth: Mouth,
    look: i32,
    head_dx: i32,
    head_dy: i32,
    back: bool,
    puff: i32,
}

impl Face {
    fn new(eyes: Eyes, mouth: Mouth) -> Self {
        Self {
            eyes,
            mouth,
            look: 0,
            head_dx: 0,
            head_dy: 0,
            back: false,
            puff: 0,
        }
    }

    fn look(self, look: i32) -> Self {
        Self { look, ..self }
    }

    fn head(self, dx: i32, dy: i32) -> Self {
        Self {
            head_dx: dx,
            head_dy: dy,
            ..self
        }
    }

    fn back(self) -> Self {
        Self { back: true, ..self }
    }

    fn puff(self, puff: i32) -> Self {
        Self { puff, ..self }
    }
}

#[derive(Clone, Copy)]
struct Leg {
    hip_dx: i32,
    foot_dx: i32,
    lift: i32,
}

impl Leg {
    const fn stand() -> Self {
        Self {
            hip_dx: 0,
            foot_dx: 0,
            lift: 0,
        }
    }

    const fn step(foot_dx: i32, lift: i32) -> Self {
        Self {
            hip_dx: 0,
            foot_dx,
            lift,
        }
    }
}

fn oy_of(feet_y: i32, bob: i32) -> i32 {
    feet_y - BASE_FEET_Y + bob
}

fn shoulders(cx: i32, oy: i32) -> ((i32, i32), (i32, i32)) {
    ((cx - 8, 38 + oy), (cx + 8, 38 + oy))
}

/// 3x5 digits for the jersey number. They are painted on the unmirrored
/// details layer so the number never reads backwards facing left.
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
    // Football boot: dark upper, lighter cuff, sole on the floor row and a
    // slightly longer toe pointing right.
    canvas.fill_rect(foot_x - 3, bottom_y - 3, foot_x + 2, bottom_y - 1, BOOT);
    canvas.fill_rect(
        foot_x - 3,
        bottom_y - 3,
        foot_x + 2,
        bottom_y - 3,
        BOOT_LIGHT,
    );
    canvas.set(foot_x + 1, bottom_y - 2, BOOT_LIGHT);
    canvas.fill_rect(foot_x - 3, bottom_y, foot_x + 3, bottom_y, BOOT_DARK);
    canvas.set(foot_x + 3, bottom_y - 1, BOOT);
}

fn draw_ball(canvas: &mut Canvas, x: i32, y: i32, r: i32) {
    canvas.fill_circle(x, y, r, BALL);
    canvas.fill_ellipse(x + 1, y + 1, r - 1, r - 1, BALL_SHADE);
    canvas.fill_circle(x - 1, y - 1, r - 2, BALL);
    // Dark pentagon patches so the ball reads as a football.
    canvas.fill_circle(x, y, 1, BALL_PATCH);
    canvas.set(x - r + 2, y - 1, BALL_PATCH);
    canvas.set(x + r - 1, y + 1, BALL_PATCH);
    canvas.set(x + 1, y - r + 1, BALL_PATCH);
    canvas.set(x - 1, y + r - 1, BALL_PATCH);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip_x = cx + side * 4 + leg.hip_dx;
        let foot_x = cx + side * 4 + leg.foot_dx;
        let bottom = feet_y - leg.lift;
        // Red socks with a green band at the top.
        canvas.capsule_shaded(
            (hip_x, 55 + oy),
            (foot_x, bottom - 4),
            2,
            SOCK,
            SOCK_LIGHT,
            SOCK_DARK,
        );
        canvas.fill_rect(hip_x - 1, 57 + oy, hip_x + 1, 57 + oy, GREEN_LIGHT);
        draw_boot(canvas, foot_x, bottom);
    }
}

fn draw_shorts(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 49 + oy;
    let split = top + 4;
    let bottom = top + 7;
    canvas.fill_rect(cx - 8, top, cx + 8, split, GREEN);
    canvas.fill_rect(cx - 8, split + 1, cx - 2, bottom, GREEN);
    canvas.fill_rect(cx + 2, split + 1, cx + 8, bottom, GREEN);
    // Waistband, inseam and hem.
    canvas.fill_rect(cx - 8, top, cx + 8, top, GREEN_LIGHT);
    canvas.fill_rect(cx - 8, split, cx + 8, split, GREEN_DARK);
    canvas.fill_rect(cx, top + 1, cx, split, GREEN_DARK);
    canvas.fill_rect(cx - 8, bottom, cx - 2, bottom, GREEN_DARK);
    canvas.fill_rect(cx + 2, bottom, cx + 8, bottom, GREEN_DARK);
    canvas.fill_rect(cx - 7, top + 1, cx - 6, top + 2, GREEN_LIGHT);
    canvas.fill_rect(cx + 5, top + 1, cx + 6, bottom - 1, GREEN_DARK);
}

fn draw_torso(canvas: &mut Canvas, details: &mut Canvas, cx: i32, oy: i32, face: &Face) {
    let top = 37 + oy;
    let bottom = 50 + oy;
    // Neck.
    canvas.fill_rect(cx - 2, top - 3, cx + 2, top - 1, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 3, cx + 1, top - 2, SKIN);
    // Red shirt with a puffed chest while he takes a deep breath.
    canvas.fill_ellipse(cx, top + 5, 9 + face.puff, 7, SHIRT);
    canvas.fill_rect(cx - 8, top, cx + 8, bottom, SHIRT);
    canvas.fill_rect(cx + 5, top + 2, cx + 7, bottom - 1, SHIRT_DARK);
    canvas.fill_ellipse(cx + 6, top + 6, 2, 4, SHIRT_DARK);
    canvas.fill_rect(cx - 7, top + 1, cx - 5, top + 3, SHIRT_LIGHT);
    canvas.fill_rect(cx - 4, top + 6, cx - 3, top + 9, SHIRT_LIGHT);
    // Green trim on the flanks and hem.
    canvas.fill_rect(cx - 8, top + 1, cx - 8, bottom - 1, GREEN);
    canvas.fill_rect(cx + 8, top + 1, cx + 8, bottom - 1, GREEN);
    canvas.fill_rect(cx - 8, bottom, cx + 8, bottom, SHIRT_DARK);
    // Green collar.
    canvas.fill_rect(cx - 3, top - 1, cx + 3, top, GREEN);
    canvas.fill_rect(cx - 3, top - 1, cx - 2, top - 1, GREEN_LIGHT);
    canvas.set(cx, top, GREEN_DARK);
    // The #7 lives on the unmirrored details layer.
    draw_number(details, cx, top + 4, "7");
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    if face.back {
        // Back of the head during the Siuuu spin: full dark hair, no face.
        canvas.fill_ellipse(cx, cy - 1, 10, 10, HAIR);
        canvas.fill_ellipse(cx - 3, cy - 5, 5, 4, HAIR_LIGHT);
        canvas.set(cx - 6, cy - 7, HAIR_LIGHT);
        canvas.set(cx + 4, cy - 4, HAIR_LIGHT);
        canvas.fill_triangle(
            (cx - 8, cy + 8),
            (cx - 3, cy + 8),
            (cx - 6, cy + 12),
            HAIR_DARK,
        );
        canvas.fill_triangle(
            (cx + 8, cy + 8),
            (cx + 3, cy + 8),
            (cx + 6, cy + 12),
            HAIR_DARK,
        );
        canvas.fill_rect(cx - 5, cy + 9, cx + 5, cy + 11, HAIR_DARK);
        canvas.fill_ellipse(cx - 10, cy + 1, 2, 3, SKIN);
        canvas.fill_ellipse(cx + 10, cy + 1, 2, 3, SKIN);
        canvas.set(cx - 10, cy + 3, SKIN_SHADOW);
        canvas.set(cx + 10, cy + 3, SKIN_SHADOW);
        return;
    }
    // Short dark hair: a tight fade at the sides and the front lifted into a
    // swept-up quiff.
    canvas.fill_ellipse(cx, cy - 4, 10, 6, HAIR);
    // The hair at the front is lifted into a blunt, swept-up quiff.
    canvas.fill_rect(cx + 1, cy - 13, cx + 3, cy - 13, HAIR);
    canvas.fill_rect(cx, cy - 12, cx + 4, cy - 12, HAIR);
    canvas.fill_rect(cx - 1, cy - 11, cx + 5, cy - 11, HAIR);
    canvas.fill_rect(cx - 2, cy - 10, cx + 6, cy - 10, HAIR);
    canvas.fill_rect(cx + 1, cy - 12, cx + 2, cy - 12, HAIR_LIGHT);
    canvas.fill_rect(cx + 1, cy - 11, cx + 3, cy - 11, HAIR_LIGHT);
    canvas.set(cx + 4, cy - 10, HAIR_LIGHT);
    // Undercut: short, dark sides above the ears.
    canvas.fill_rect(cx - 9, cy - 2, cx - 9, cy, HAIR_DARK);
    canvas.fill_rect(cx + 9, cy - 2, cx + 9, cy, HAIR_DARK);
    // Ears with an inner fold.
    for side in [-1, 1] {
        let ear = cx + side * 10;
        canvas.fill_ellipse(ear, cy + 2, 2, 3, SKIN);
        canvas.set(ear - side, cy + 1, SKIN_LIGHT);
        canvas.set(ear, cy + 2, SKIN_SHADOW);
        canvas.set(ear - side, cy + 3, SKIN_SHADOW);
    }
    // Face with light cheeks.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 4, 5, 2, SKIN_LIGHT);
    // Rounded hairline over the forehead with short sideburns, kept above the
    // brows.
    canvas.fill_rect(cx - 4, cy - 7, cx + 4, cy - 7, HAIR);
    canvas.fill_rect(cx - 5, cy - 6, cx - 3, cy - 6, HAIR);
    canvas.fill_rect(cx + 3, cy - 6, cx + 5, cy - 6, HAIR);
    canvas.fill_rect(cx - 6, cy - 6, cx - 6, cy - 5, HAIR);
    canvas.fill_rect(cx + 6, cy - 6, cx + 6, cy - 5, HAIR);
    canvas.fill_rect(cx - 9, cy - 1, cx - 9, cy + 1, HAIR_DARK);
    canvas.fill_rect(cx + 9, cy - 1, cx + 9, cy + 1, HAIR_DARK);
    // Strong jaw: a crisp shadow running along the jawline and a crease under
    // the lip.
    for side in [-1, 1] {
        canvas.set(cx + side * 7, cy + 6, SKIN_SHADOW);
        canvas.set(cx + side * 6, cy + 7, SKIN_SHADOW);
        canvas.set(cx + side * 5, cy + 8, SKIN_SHADOW);
        canvas.set(cx + side * 4, cy + 9, SKIN_SHADOW);
    }
    canvas.fill_rect(cx - 2, cy + 7, cx + 2, cy + 7, SKIN_SHADOW);
    draw_face(canvas, cx, cy, face);
}

/// Shaped eye: rounded white with a dark iris, a white glint and an upper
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
        Eyes::Focus => {
            // Determined squint: heavier lash, iris down low.
            canvas.fill_rect(ex - 2, cy - 2, ex + 2, cy - 2, EYE);
            canvas.fill_rect(ex - 1, cy - 1, ex + 1, cy - 1, EYE_WHITE);
            canvas.fill_rect(ex - 2, cy, ex + 2, cy, EYE_WHITE);
            canvas.fill_rect(ix, cy - 1, ix + 1, cy, IRIS);
            canvas.set(ix, cy - 1, HIGHLIGHT);
        }
        Eyes::Blink => {
            canvas.fill_rect(ex - 2, cy, ex + 2, cy, EYE);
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
            canvas.fill_rect(ex - 1, cy - 2, ex + 1, cy - 2, EYE);
            canvas.fill_rect(ex - 1, cy - 1, ex + 1, cy - 1, EYE_WHITE);
            canvas.fill_rect(ex - 2, cy, ex + 2, cy + 1, EYE_WHITE);
            canvas.fill_rect(ex - 1, cy + 2, ex + 1, cy + 2, EYE_WHITE);
            canvas.fill_rect(ix, cy - 1, ix + 1, cy, IRIS);
            canvas.set(ix, cy - 1, HIGHLIGHT);
        }
    }
}

/// Defined dark eyebrow, lifted for a startled look.
fn draw_brow(canvas: &mut Canvas, ex: i32, cy: i32, eyes: Eyes, side: i32) {
    let row = match eyes {
        Eyes::Wide => cy - 5,
        _ => cy - 4,
    };
    let _ = side;
    canvas.fill_rect(ex - 2, row, ex + 2, row, BROW);
}

fn draw_face(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Straight, shaded nose.
    canvas.set(cx - 1, cy + 2, SKIN_LIGHT);
    canvas.set(cx, cy + 2, SKIN_SHADOW);
    canvas.fill_rect(cx - 1, cy + 3, cx + 1, cy + 3, SKIN_SHADOW);
    canvas.set(cx, cy + 3, SKIN_LIGHT);
    // A touch of colour on the cheeks.
    for side in [-1, 1] {
        canvas.set(cx + side * 5, cy + 4, BLUSH);
        canvas.set(cx + side * 6, cy + 4, BLUSH);
    }
    draw_mouth(canvas, cx, cy, face.mouth);
    // Shaped eyes with iris, glint and defined brows.
    for side in [-1, 1] {
        let ex = cx + side * 4;
        draw_eye(canvas, ex, cy, face.eyes, face.look);
        draw_brow(canvas, ex, cy, face.eyes, side);
    }
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: Mouth) {
    match mouth {
        Mouth::Smile => {
            // Confident smile: lifted corners, a flash of teeth and a lower lip.
            canvas.set(cx - 3, cy + 5, MOUTH_LINE);
            canvas.set(cx + 3, cy + 5, MOUTH_LINE);
            canvas.set(cx - 3, cy + 6, MOUTH_LINE);
            canvas.set(cx + 3, cy + 6, MOUTH_LINE);
            canvas.fill_rect(cx - 2, cy + 6, cx + 2, cy + 6, TEETH);
            canvas.fill_rect(cx - 2, cy + 7, cx + 2, cy + 7, MOUTH_LINE);
        }
        Mouth::Grin => {
            // Broad open grin with a full row of teeth.
            canvas.fill_rect(cx - 4, cy + 5, cx + 4, cy + 5, MOUTH_LINE);
            canvas.fill_rect(cx - 3, cy + 5, cx + 3, cy + 5, TEETH);
            canvas.set(cx - 4, cy + 6, MOUTH_LINE);
            canvas.set(cx + 4, cy + 6, MOUTH_LINE);
            canvas.fill_rect(cx - 3, cy + 6, cx + 3, cy + 6, MOUTH_INSIDE);
            canvas.set(cx - 4, cy + 7, MOUTH_LINE);
            canvas.set(cx + 4, cy + 7, MOUTH_LINE);
            canvas.fill_rect(cx - 3, cy + 7, cx + 3, cy + 7, MOUTH_INSIDE);
            canvas.fill_rect(cx - 2, cy + 8, cx + 2, cy + 8, MOUTH_LINE);
        }
        Mouth::Open => {
            canvas.fill_rect(cx - 1, cy + 5, cx + 1, cy + 5, MOUTH_LINE);
            canvas.set(cx - 2, cy + 6, MOUTH_LINE);
            canvas.set(cx + 2, cy + 6, MOUTH_LINE);
            canvas.fill_rect(cx - 1, cy + 6, cx + 1, cy + 6, MOUTH_INSIDE);
            canvas.fill_rect(cx - 1, cy + 7, cx + 1, cy + 7, MOUTH_LINE);
        }
        Mouth::Blow => {
            // Pursed lips blowing out a deep breath.
            canvas.set(cx, cy + 5, MOUTH_LINE);
            canvas.set(cx - 1, cy + 6, MOUTH_LINE);
            canvas.set(cx, cy + 6, MOUTH_INSIDE);
            canvas.set(cx + 1, cy + 6, MOUTH_LINE);
            canvas.set(cx, cy + 7, MOUTH_LINE);
        }
        Mouth::Shout => {
            // Wide shout for the Siuuu and the kick.
            canvas.fill_rect(cx - 3, cy + 4, cx + 3, cy + 4, MOUTH_LINE);
            canvas.fill_rect(cx - 2, cy + 4, cx + 2, cy + 4, TEETH);
            canvas.set(cx - 4, cy + 5, MOUTH_LINE);
            canvas.set(cx + 4, cy + 5, MOUTH_LINE);
            canvas.set(cx - 4, cy + 6, MOUTH_LINE);
            canvas.set(cx + 4, cy + 6, MOUTH_LINE);
            canvas.fill_rect(cx - 3, cy + 5, cx + 3, cy + 6, MOUTH_INSIDE);
            canvas.fill_rect(cx - 3, cy + 7, cx + 3, cy + 7, MOUTH_LINE);
        }
    }
}

fn draw_arm(
    canvas: &mut Canvas,
    shoulder: (i32, i32),
    elbow: (i32, i32),
    hand: (i32, i32),
    sleeve: bool,
) {
    if sleeve {
        // Short shirt sleeve with a green cuff band at its end.
        let mid = (
            shoulder.0 + (elbow.0 - shoulder.0) * 2 / 5,
            shoulder.1 + (elbow.1 - shoulder.1) * 2 / 5,
        );
        let cuff = (
            shoulder.0 + (elbow.0 - shoulder.0) * 3 / 5,
            shoulder.1 + (elbow.1 - shoulder.1) * 3 / 5,
        );
        canvas.capsule_shaded(shoulder, mid, 3, SHIRT, SHIRT_LIGHT, SHIRT_DARK);
        canvas.capsule_shaded(mid, cuff, 3, GREEN, GREEN_LIGHT, GREEN_DARK);
        canvas.capsule_shaded(cuff, elbow, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    } else {
        canvas.capsule_shaded(shoulder, elbow, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    }
    canvas.capsule_shaded(elbow, hand, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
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
    draw_shorts(canvas, cx, oy);
    draw_torso(canvas, details, cx, oy, face);
    draw_head(canvas, cx + face.head_dx, 26 + oy + face.head_dy, face);
}

/// Both arms akimbo with the hands resting on his hips.
fn hands_on_hips(canvas: &mut Canvas, cx: i32, oy: i32) {
    let (l_sh, r_sh) = shoulders(cx, oy);
    for (side, shoulder) in [(-1, l_sh), (1, r_sh)] {
        let elbow = (cx + side * 14, 42 + oy);
        let hand = (cx + side * 9, 48 + oy);
        draw_arm(canvas, shoulder, elbow, hand, true);
        draw_hand(canvas, hand);
    }
}

fn draw_speed_arc(
    canvas: &mut Canvas,
    center: (i32, i32),
    radius: f64,
    start_deg: f64,
    end_deg: f64,
    width: i32,
    color: Rgba,
) {
    let steps = 60;
    for step in 0..=steps {
        let t = step as f64 / steps as f64;
        let angle = (start_deg + (end_deg - start_deg) * t).to_radians();
        let x = center.0 as f64 + radius * angle.cos();
        let y = center.1 as f64 + radius * angle.sin();
        canvas.fill_circle(x.round() as i32, y.round() as i32, width, color);
    }
}

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    // Knee-up keepy-uppy: the raised knee flicks the ball back up while both
    // hands rest confidently on his hips.
    let (ball, bob, knee) = [
        ((44, 58), 0, 0),
        ((43, 45), -1, 4),
        ((44, 31), -2, 7),
        ((43, 43), -1, 3),
    ][index % 4];
    let legs = [Leg::stand(), Leg::step(2, knee)];
    let face = Face::new(Eyes::Open, Mouth::Smile).look(1);
    draw_core(&mut canvas, &mut details, 32, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    hands_on_hips(&mut canvas, 32, oy);
    draw_ball(&mut canvas, ball.0, ball.1, 4);
    if index == 0 {
        // Bounce marks where the ball rests on the turf.
        canvas.fill_rect(38, 62, 40, 62, AIR);
        canvas.fill_rect(48, 62, 50, 62, AIR);
    }
    finish_layered(canvas, None, Some((details, 32)), |_| {})
}

fn walk(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    // Stepovers: the legs cross over the ball while it rolls ahead.
    let (bob, legs, swing, ball_x, ball_y) = match index % 4 {
        0 => (-1, [Leg::step(-3, 0), Leg::step(3, 0)], 3, 46, 58),
        1 => (0, [Leg::step(-2, 0), Leg::step(6, 5)], 1, 49, 58),
        2 => (-1, [Leg::step(3, 0), Leg::step(-3, 0)], -3, 47, 58),
        _ => (0, [Leg::step(6, 5), Leg::step(-2, 0)], -1, 45, 58),
    };
    let face = Face::new(Eyes::Open, Mouth::Smile).look(1);
    draw_core(&mut canvas, &mut details, 32, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(32, oy);
    let l_hand = (21 + swing, 48 + oy);
    let r_hand = (43 - swing, 48 + oy);
    draw_arm(&mut canvas, l_sh, (21, 42 + oy), l_hand, true);
    draw_hand(&mut canvas, l_hand);
    draw_arm(&mut canvas, r_sh, (43, 42 + oy), r_hand, true);
    draw_hand(&mut canvas, r_hand);
    draw_ball(&mut canvas, ball_x, ball_y, 4);
    // A short trail behind the rolling ball.
    let trail = 36 + (index as i32 % 2) * 2;
    canvas.fill_rect(trail, 62, trail + 3, 62, AIR);
    finish_layered(canvas, None, Some((details, 32)), |_| {})
}

fn free_kick_stance(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    // Legs apart, chest puffing up while he draws a deep breath.
    let bob = [0, -1, -2, -1][index % 4];
    let puff = [0, 1, 2, 1][index % 4];
    let (eyes, mouth, head_dy) = match index % 4 {
        0 => (Eyes::Open, Mouth::Smile, 0),
        1 => (Eyes::Blink, Mouth::Blow, -1),
        2 => (Eyes::Blink, Mouth::Blow, -2),
        _ => (Eyes::Focus, Mouth::Smile, -1),
    };
    let face = Face::new(eyes, mouth).head(0, head_dy).puff(puff);
    let legs = [Leg::step(-5, 0), Leg::step(5, 0)];
    draw_core(&mut canvas, &mut details, 32, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    hands_on_hips(&mut canvas, 32, oy);
    // The ball waits on the ground ahead of him.
    draw_ball(&mut canvas, 49, 58, 4);
    if puff >= 1 {
        // Breath puff leaving his lips.
        let cy = 26 + oy + head_dy;
        canvas.fill_circle(43, cy + 6, 1, AIR);
        if puff >= 2 {
            canvas.fill_circle(48, cy + 5, 1, AIR);
        }
    }
    finish_layered(canvas, None, Some((details, 32)), |_| {})
}

fn shot(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    // Wind-up, contact and follow-through, with the ball flying away.
    let (kick_dx, kick_lift, bob, ball, eyes, mouth, arm_back) = match index % 6 {
        0 => (-4, 0, 0, (44, 58), Eyes::Focus, Mouth::Smile, 3),
        1 => (3, 1, -1, (46, 58), Eyes::Focus, Mouth::Smile, 1),
        2 => (7, 2, -1, (53, 52), Eyes::Focus, Mouth::Shout, -2),
        3 => (8, 7, 0, (58, 40), Eyes::Open, Mouth::Shout, -4),
        4 => (5, 4, -1, (57, 26), Eyes::Open, Mouth::Open, -2),
        _ => (1, 0, 0, (51, 14), Eyes::Open, Mouth::Smile, 1),
    };
    let face = Face::new(eyes, mouth).look(1);
    let legs = [Leg::step(-2, 0), Leg::step(kick_dx, kick_lift)];
    draw_core(&mut canvas, &mut details, 32, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(32, oy);
    // Left arm out for balance, right arm counter-swinging.
    let l_elbow = (20, 41 + oy);
    let l_hand = (16 - arm_back, 38 + oy + arm_back);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand, true);
    draw_hand(&mut canvas, l_hand);
    let r_elbow = (44, 41 + oy);
    let r_hand = (48 + arm_back / 2, 39 + oy - arm_back);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand, true);
    draw_hand(&mut canvas, r_hand);
    draw_ball(&mut canvas, ball.0, ball.1, 4);
    if index == 2 {
        // Contact burst at his boot.
        let (bx, by) = ball;
        canvas.fill_rect(bx - 8, by + 2, bx - 6, by + 2, AIR);
        canvas.fill_rect(bx - 7, by + 4, bx - 5, by + 4, AIR);
    }
    if (2..=4).contains(&index) {
        // Flight trail behind the ball.
        let (bx, by) = ball;
        canvas.fill_rect(bx - 6, by + 3, bx - 4, by + 3, AIR);
        canvas.set(bx - 8, by + 5, AIR);
    }
    finish_layered(canvas, None, Some((details, 32)), |_| {})
}

fn siuuu(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut details = Canvas::new(64, 80);
    let floor = 79;
    let cx = 32;
    // Crouch, leap, mid-air half spin (back view), spin out, land, hold.
    let (feet_y, bob, legs, arms, eyes, mouth, back) = match index % 6 {
        0 => (
            floor,
            3,
            [Leg::step(-4, 0), Leg::step(4, 0)],
            (((19, 46), (16, 50)), ((45, 46), (48, 50))),
            Eyes::Focus,
            Mouth::Smile,
            false,
        ),
        1 => (
            floor - 5,
            0,
            [Leg::step(-1, 0), Leg::step(1, 0)],
            (((18, 34), (15, 28)), ((46, 34), (49, 28))),
            Eyes::Open,
            Mouth::Shout,
            false,
        ),
        2 => (
            floor - 12,
            0,
            [Leg::step(-2, 4), Leg::step(2, 4)],
            (((15, 40), (10, 38)), ((49, 40), (54, 38))),
            Eyes::Open,
            Mouth::Smile,
            true,
        ),
        3 => (
            floor - 12,
            0,
            [Leg::step(2, 3), Leg::step(-2, 3)],
            (((15, 38), (10, 36)), ((49, 38), (54, 36))),
            Eyes::Open,
            Mouth::Shout,
            false,
        ),
        4 => (
            floor - 2,
            1,
            [Leg::step(-4, 0), Leg::step(4, 0)],
            (((16, 42), (12, 40)), ((48, 42), (52, 40))),
            Eyes::Happy,
            Mouth::Shout,
            false,
        ),
        _ => (
            floor,
            0,
            [Leg::step(-4, 0), Leg::step(4, 0)],
            (((18, 46), (16, 52)), ((46, 46), (48, 52))),
            Eyes::Open,
            Mouth::Grin,
            false,
        ),
    };
    let face = if back {
        Face::new(eyes, mouth).back()
    } else {
        Face::new(eyes, mouth)
    };
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let ((l_elbow, l_hand), (r_elbow, r_hand)) = arms;
    for (shoulder, elbow, hand) in [(l_sh, l_elbow, l_hand), (r_sh, r_elbow, r_hand)] {
        let elbow = (elbow.0, elbow.1 + oy);
        let hand = (hand.0, hand.1 + oy);
        draw_arm(&mut canvas, shoulder, elbow, hand, true);
        draw_hand(&mut canvas, hand);
    }
    if index == 2 || index == 3 {
        // Spin swoosh around the airborne body.
        let center = (cx, 46 + oy);
        if index == 2 {
            draw_speed_arc(&mut canvas, center, 21.0, 110.0, 250.0, 1, SPIN);
            draw_speed_arc(&mut canvas, center, 16.0, 140.0, 220.0, 1, SPIN);
        } else {
            draw_speed_arc(&mut canvas, center, 21.0, -70.0, 70.0, 1, SPIN);
            draw_speed_arc(&mut canvas, center, 16.0, -40.0, 40.0, 1, SPIN);
        }
    }
    // The "¡SIUUU!" bubble lives on its own unmirrored layer.
    let mut bubble = Canvas::new(64, 80);
    text::draw_bubble(&mut bubble, 10, 2, "¡SIUUU!");
    finish_layered(canvas, Some(bubble), Some((details, cx)), |_| {})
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
    let face = Face::new(Eyes::Wide, Mouth::Open).head(0, -1);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Arms up, holding on.
    let l_hand = (cx - 11, 13 + oy);
    let r_hand = (cx + 11, 13 + oy);
    draw_arm(&mut canvas, l_sh, (cx - 13, 27 + oy), l_hand, true);
    draw_arm(&mut canvas, r_sh, (cx + 13, 27 + oy), r_hand, true);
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
    let face = Face::new(Eyes::Open, Mouth::Shout).look(-1);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let ((l_elbow, l_hand), (r_elbow, r_hand)) = arms;
    for (shoulder, elbow, hand) in [(l_sh, l_elbow, l_hand), (r_sh, r_elbow, r_hand)] {
        let elbow = (elbow.0, elbow.1 + oy);
        let hand = (hand.0, hand.1 + oy);
        draw_arm(&mut canvas, shoulder, elbow, hand, true);
        draw_hand(&mut canvas, hand);
    }
    finish_layered(canvas, None, Some((details, cx)), |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNED: [BehaviorState; 7] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::FreeKickStance,
        BehaviorState::Shot,
        BehaviorState::Siuuu,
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
    fn frames_have_declared_sizes_and_siuuu_overlay() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::FreeKickStance,
            BehaviorState::Shot,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            let frames = frames(state);
            assert!(!frames.is_empty(), "{state:?}");
            for frame in frames {
                assert_eq!((frame.width(), frame.height()), (64, 64), "{state:?}");
            }
        }
        let siuuu = frames(BehaviorState::Siuuu);
        assert_eq!(siuuu.len(), 6);
        for frame in siuuu {
            assert_eq!((frame.width(), frame.height()), (64, 80));
            assert!(frame.has_overlay());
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
    fn jersey_number_7_lives_on_the_details_layer_and_never_mirrors() {
        for state in OWNED {
            for (index, frame) in frames(state).iter().enumerate() {
                let anchor = frame.detail_anchor().unwrap_or_else(|| {
                    panic!("{state:?} frame {index} needs a details layer for the #7")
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
                    original.len() >= 7,
                    "{state:?} frame {index} must show the #7, got {} pixels",
                    original.len()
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
                    "{state:?} frame {index}: the #7 must keep its left-to-right shape facing left"
                );
                let mut mirrored: Vec<(i32, u32)> =
                    original.iter().map(|&(dx, y)| (-dx, y)).collect();
                mirrored.sort_unstable();
                assert_ne!(
                    mirrored, original,
                    "{state:?} frame {index}: the #7 glyph must be asymmetric"
                );
            }
        }
    }

    #[test]
    fn siuuu_bubble_text_is_never_mirrored() {
        for (index, frame) in frames(BehaviorState::Siuuu).iter().enumerate() {
            assert!(
                frame.has_overlay(),
                "Siuuu frame {index} needs the bubble overlay"
            );
            let width = frame.width();
            let rows = 0..16u32;
            let mut min_x = width;
            let mut max_x = 0;
            for y in rows.clone() {
                for x in 0..width {
                    if frame.pixel(x, y).a != 0 {
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                    }
                }
            }
            assert!(min_x <= max_x, "Siuuu frame {index} has no bubble");
            let flipped = frame.flip_horizontal();
            let mirrored_min = width - 1 - max_x;
            for y in rows.clone() {
                for x in min_x..=max_x {
                    assert_eq!(
                        flipped.pixel(mirrored_min + (x - min_x), y),
                        frame.pixel(x, y),
                        "Siuuu frame {index}: bubble pixel ({x},{y}) must stay readable facing left"
                    );
                }
            }
            let glyph = rows
                .clone()
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .filter(|&(x, y)| frame.pixel(x, y) == EYE)
                .count();
            assert!(
                glyph >= 30,
                "Siuuu frame {index} needs legible ¡SIUUU! glyph pixels, got {glyph}"
            );
        }
    }

    #[test]
    fn feet_stay_anchored_on_the_bottom_row() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::FreeKickStance,
            BehaviorState::Shot,
        ] {
            for (index, frame) in frames(state).iter().enumerate() {
                let row = frame.height() - 1;
                assert!(
                    (0..frame.width()).any(|x| frame.pixel(x, row).a == 255),
                    "{state:?} frame {index} floats above the floor"
                );
            }
        }
        let siuuu = frames(BehaviorState::Siuuu);
        for (label, frame) in [("first", &siuuu[0]), ("last", &siuuu[siuuu.len() - 1])] {
            let row = frame.height() - 1;
            assert!(
                (0..frame.width()).any(|x| frame.pixel(x, row).a == 255),
                "Siuuu {label} frame must start and land on the floor"
            );
        }
        for (index, frame) in siuuu.iter().enumerate().take(siuuu.len() - 1).skip(1) {
            let row = frame.height() - 1;
            assert!(
                !(0..frame.width()).any(|x| frame.pixel(x, row).a != 0),
                "Siuuu frame {index} must be airborne"
            );
        }
    }

    #[test]
    fn idle_face_has_defined_brows_eye_highlights_and_a_toothy_smile() {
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
        let teeth = count_in(TEETH, cx - 3, cy + 5, cx + 3, cy + 7);
        let mouth = count_in(MOUTH_LINE, cx - 4, cy + 5, cx + 4, cy + 7);
        assert!(teeth >= 5, "smile teeth pixels: {teeth}");
        assert!(mouth >= 3, "mouth line pixels: {mouth}");
        let jaw = count_in(SKIN_SHADOW, cx - 8, cy + 6, cx + 8, cy + 10);
        assert!(jaw >= 4, "jaw shading pixels: {jaw}");
    }

    #[test]
    fn football_states_show_the_ball() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::FreeKickStance,
            BehaviorState::Shot,
        ] {
            for (index, frame) in frames(state).iter().enumerate() {
                let patch = (0..frame.height())
                    .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
                    .filter(|&(x, y)| frame.pixel(x, y) == BALL_PATCH)
                    .count();
                assert!(
                    patch >= 4,
                    "{state:?} frame {index} needs the football, got {patch} patch pixels"
                );
            }
        }
    }
}
