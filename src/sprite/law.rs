//! Trafalgar Law (One Piece) chibi pixel art.
//!
//! Chibi Law: white fuzzy spotted hat, dark hair and neat goatee, calm steel-grey
//! eyes with lowered lids, yellow-black hoodie with the Heart Pirates smiley
//! Jolly Roger on the chest, spotted jeans and the long nodachi Kikoku resting
//! on his shoulder. `frames(state)` is the only public surface this module
//! exposes.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 3, Walk 4, Room 6, Shambles 5,
//!   LeanOnSword 4, Dragged 3, Falling 3. `frames` returns `Vec::new()` for
//!   any state Law does not own (he never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; Room frames are 64x80 for the
//!   bubble headroom and `frame_origin` bottom-anchors taller frames.
//! - Anchoring: feet on the bottom row for Idle, Walk, Room and LeanOnSword.
//!   Shambles is the teleport: the pet is relocated only while fully invisible
//!   at `pet::SHAMBLES_REAPPEAR_TICK` (the middle of frame 2, with ticks before,
//!   on and after the relocation all showing that vanish frame), so frames read:
//!   0 solid cast flash with
//!   the blue ring, 1 fading ghost, 2 invisible vanish with only sparkles and
//!   ring, 3 fading in inside a flash, 4 the exact normal Idle pose.
//!   Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Room's "ROOM" speech bubble MUST live on
//!   the overlay canvas (`Some(bubble)`) so facing left never mirrors it.
//!   Asymmetric details (hat spots, tattoo) go on the details canvas with the
//!   face-centre anchor when they must keep their side when flipped.
//! - Colours: yellow-black hoodie with smiley Jolly Roger, white spotted fuzzy
//!   hat, dark jeans, long nodachi Kikoku, translucent blue Room dome.
//!   Every frame needs transparent corners and >= 100 opaque pixels.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::{BehaviorState, SHAMBLES_FRAME_COUNT};

const SKIN: Rgba = Rgba::new(250, 208, 170, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 231, 202, 255);
const SKIN_SHADOW: Rgba = Rgba::new(208, 158, 122, 255);
const HAIR: Rgba = Rgba::new(44, 40, 58, 255);
const HAIR_LIGHT: Rgba = Rgba::new(78, 72, 100, 255);
const HOODIE: Rgba = Rgba::new(246, 206, 62, 255);
const HOODIE_LIGHT: Rgba = Rgba::new(255, 232, 122, 255);
const HOODIE_SHADE: Rgba = Rgba::new(196, 154, 36, 255);
const HOODIE_DARK: Rgba = Rgba::new(50, 46, 66, 255);
const HOODIE_DARK_LIGHT: Rgba = Rgba::new(86, 80, 110, 255);
const HOODIE_DARK_SHADE: Rgba = Rgba::new(32, 30, 46, 255);
const HAT: Rgba = Rgba::new(250, 250, 252, 255);
const HAT_SHADE: Rgba = Rgba::new(204, 208, 224, 255);
const SPOT: Rgba = Rgba::new(98, 70, 52, 255);
const SPOT_DARK: Rgba = Rgba::new(66, 46, 34, 255);
const JEANS: Rgba = Rgba::new(66, 92, 156, 255);
const JEANS_LIGHT: Rgba = Rgba::new(102, 130, 196, 255);
const JEANS_DARK: Rgba = Rgba::new(44, 62, 112, 255);
const JEANS_SPOT: Rgba = Rgba::new(28, 34, 60, 255);
const BOOT: Rgba = Rgba::new(48, 42, 56, 255);
const BOOT_DARK: Rgba = Rgba::new(30, 26, 38, 255);
const BOOT_LIGHT: Rgba = Rgba::new(82, 74, 94, 255);
const BUCKLE: Rgba = Rgba::new(186, 190, 200, 255);
const SWORD_DARK: Rgba = Rgba::new(48, 44, 62, 255);
const SHEATH_LIGHT: Rgba = Rgba::new(92, 86, 118, 255);
const HILT: Rgba = Rgba::new(244, 240, 230, 255);
const HILT_SHADE: Rgba = Rgba::new(194, 188, 176, 255);
const HILT_RED: Rgba = Rgba::new(196, 52, 56, 255);
const HILT_RED_LIGHT: Rgba = Rgba::new(232, 100, 88, 255);
const GUARD: Rgba = Rgba::new(212, 176, 88, 255);
const GUARD_DARK: Rgba = Rgba::new(150, 112, 52, 255);
const EYE_WHITE: Rgba = Rgba::new(246, 243, 236, 255);
const IRIS: Rgba = Rgba::new(94, 104, 122, 255);
const IRIS_DARK: Rgba = Rgba::new(58, 66, 84, 255);
const BROW: Rgba = Rgba::new(34, 30, 46, 255);
const MOUTH_LINE: Rgba = Rgba::new(132, 74, 74, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(120, 54, 60, 255);
const TEETH: Rgba = Rgba::new(255, 250, 240, 255);
const BLUSH: Rgba = Rgba::new(234, 166, 148, 255);
const ROOM: Rgba = Rgba::new(110, 190, 255, 150);
const ROOM_GLOW: Rgba = Rgba::new(152, 214, 255, 80);
const ROOM_EDGE: Rgba = Rgba::new(196, 232, 255, 225);
const FLASH: Rgba = Rgba::new(208, 236, 255, 255);
const FLASH_SOFT: Rgba = Rgba::new(176, 220, 255, 140);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Room => (0..6).map(room).collect(),
        BehaviorState::Shambles => (0..SHAMBLES_FRAME_COUNT).map(shambles).collect(),
        BehaviorState::LeanOnSword => (0..4).map(lean_on_sword).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

const BASE_FEET_Y: i32 = 63;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    Calm,
    Blink,
    Wide,
    Annoyed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Smirk,
    Flat,
    Frown,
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
    hat_dx: i32,
    hat_dy: i32,
}

impl Face {
    fn new(eyes: Eyes, mouth: Mouth) -> Self {
        Self {
            eyes,
            mouth,
            look: 0,
            head_dx: 0,
            head_dy: 0,
            hat_dx: 0,
            hat_dy: 0,
        }
    }

    fn head(self, dx: i32, dy: i32) -> Self {
        Self {
            head_dx: dx,
            head_dy: dy,
            ..self
        }
    }

    fn hat(self, dx: i32, dy: i32) -> Self {
        Self {
            hat_dx: dx,
            hat_dy: dy,
            ..self
        }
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
    ((cx - 7, 38 + oy), (cx + 7, 38 + oy))
}

fn round_point(point: (f64, f64)) -> (i32, i32) {
    (point.0.round() as i32, point.1.round() as i32)
}

/// Draws a 2px-thick straight band: one 1px line in `edge` and one in `body`.
fn band(canvas: &mut Canvas, a: (f64, f64), b: (f64, f64), edge: Rgba, body: Rgba) {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / len, dy / len);
    let (ox, oy) = if ux.abs() >= uy.abs() {
        (0.0, -1.0)
    } else {
        (1.0, 0.0)
    };
    canvas.capsule(
        round_point((a.0 + ox, a.1 + oy)),
        round_point((b.0 + ox, b.1 + oy)),
        0,
        edge,
    );
    canvas.capsule(round_point(a), round_point(b), 0, body);
}

/// Paints only where nothing has been drawn yet, so translucent effects never
/// cover the character or its outline.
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
    let top = bottom_y - 5;
    canvas.fill_rect(foot_x - 3, top, foot_x + 2, bottom_y - 2, BOOT);
    canvas.fill_rect(foot_x - 3, top, foot_x + 2, top, BOOT_LIGHT);
    canvas.set(foot_x + 2, top + 1, BOOT_LIGHT);
    canvas.fill_rect(foot_x - 3, bottom_y - 2, foot_x + 3, bottom_y - 1, BOOT);
    canvas.fill_rect(foot_x - 3, bottom_y, foot_x + 3, bottom_y, BOOT_DARK);
    canvas.set(foot_x + 3, bottom_y - 1, BOOT_DARK);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip = (cx + side * 4 + leg.hip_dx, 53 + oy);
        let foot_x = cx + side * 4 + leg.foot_dx;
        let bottom = feet_y - leg.lift;
        canvas.capsule_shaded(hip, (foot_x, bottom - 6), 2, JEANS, JEANS_LIGHT, JEANS_DARK);
        // Spotted jeans: dark spots down the thigh.
        let mid_x = (hip.0 + foot_x) / 2;
        let mid_y = (hip.1 + bottom - 6) / 2;
        canvas.fill_rect(mid_x - 1, mid_y, mid_x, mid_y, JEANS_SPOT);
        canvas.set(mid_x + side * 2, mid_y + 4, JEANS_SPOT);
        draw_boot(canvas, foot_x, bottom);
    }
}

fn draw_hips(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 51 + oy;
    let bottom = 54 + oy;
    canvas.fill_rect(cx - 7, top, cx + 7, bottom, JEANS);
    canvas.fill_rect(cx - 7, top, cx + 7, top, JEANS_DARK);
    canvas.fill_rect(cx - 6, top + 1, cx - 4, top + 1, JEANS_LIGHT);
    canvas.fill_rect(cx, top + 1, cx, bottom, JEANS_DARK);
    canvas.fill_rect(cx + 5, top + 1, cx + 6, bottom, JEANS_DARK);
    // Belt buckle.
    canvas.fill_rect(cx - 1, top, cx, top, BUCKLE);
}

fn draw_jolly_roger(canvas: &mut Canvas, cx: i32, cy: i32) {
    // Heart Pirates smiley: dark ring, bright yellow face, eyes and wide grin.
    canvas.fill_circle(cx, cy, 5, HOODIE_DARK);
    canvas.fill_circle(cx, cy, 4, HOODIE_LIGHT);
    canvas.fill_rect(cx - 2, cy - 2, cx - 2, cy - 1, HOODIE_DARK);
    canvas.fill_rect(cx + 2, cy - 2, cx + 2, cy - 1, HOODIE_DARK);
    canvas.fill_rect(cx - 2, cy + 2, cx + 2, cy + 2, HOODIE_DARK);
    canvas.set(cx - 3, cy + 1, HOODIE_DARK);
    canvas.set(cx + 3, cy + 1, HOODIE_DARK);
    canvas.set(cx - 1, cy - 3, HIGHLIGHT);
}

fn draw_torso(canvas: &mut Canvas, cx: i32, top: i32) {
    // Dark navy hood bunched behind the neck and shoulders.
    canvas.fill_ellipse(cx, top - 1, 8, 3, HOODIE_DARK);
    canvas.fill_rect(cx - 7, top - 1, cx + 7, top, HOODIE_DARK_SHADE);
    // Neck.
    canvas.fill_rect(cx - 2, top - 3, cx + 2, top, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 3, cx + 1, top - 1, SKIN);
    // Yellow hoodie body with rounded shoulders.
    canvas.fill_rect(cx - 8, top, cx + 8, top + 12, HOODIE);
    canvas.fill_ellipse(cx, top + 2, 9, 5, HOODIE);
    // Three-shade volume: light left shoulder, shade down the right side, hem.
    canvas.fill_rect(cx - 7, top + 1, cx - 5, top + 2, HOODIE_LIGHT);
    canvas.fill_rect(cx + 6, top + 3, cx + 8, top + 12, HOODIE_SHADE);
    canvas.fill_ellipse(cx + 7, top + 6, 2, 4, HOODIE_SHADE);
    canvas.fill_rect(cx - 8, top + 12, cx + 8, top + 12, HOODIE_SHADE);
    // Hood drawstrings.
    canvas.set(cx - 4, top + 1, HOODIE_DARK);
    canvas.set(cx - 4, top + 2, HOODIE_DARK);
    canvas.set(cx + 4, top + 1, HOODIE_DARK);
    canvas.set(cx + 4, top + 2, HOODIE_DARK);
    draw_jolly_roger(canvas, cx, top + 6);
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
        HOODIE_DARK,
        HOODIE_DARK_LIGHT,
        HOODIE_DARK_SHADE,
    );
    canvas.capsule_shaded(mid, elbow, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    canvas.capsule_shaded(elbow, hand, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
}

fn draw_hand(canvas: &mut Canvas, pos: (i32, i32)) {
    canvas.fill_circle(pos.0, pos.1, 2, SKIN);
    canvas.set(pos.0 - 1, pos.1 - 1, SKIN_LIGHT);
    canvas.set(pos.0 + 1, pos.1 + 1, SKIN_SHADOW);
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: Mouth) {
    let my = cy + 6;
    match mouth {
        Mouth::Smirk => {
            // Quiet closed smirk: a short line whose corner lifts toward his left.
            canvas.fill_rect(cx - 2, my, cx, my, MOUTH_LINE);
            canvas.fill_rect(cx + 1, my - 1, cx + 2, my - 1, MOUTH_LINE);
            canvas.set(cx, my + 1, SKIN_SHADOW);
        }
        Mouth::Flat => {
            canvas.fill_rect(cx - 2, my, cx + 1, my, MOUTH_LINE);
            canvas.set(cx, my + 1, SKIN_SHADOW);
        }
        Mouth::Frown => {
            canvas.fill_rect(cx - 1, my + 1, cx + 1, my + 1, MOUTH_LINE);
            canvas.set(cx - 2, my, MOUTH_LINE);
            canvas.set(cx + 2, my, MOUTH_LINE);
        }
        Mouth::Open => {
            canvas.fill_rect(cx - 2, my - 1, cx + 2, my + 1, MOUTH_LINE);
            canvas.fill_rect(cx - 1, my - 1, cx + 1, my, MOUTH_INSIDE);
            canvas.set(cx, my + 1, MOUTH_INSIDE);
        }
        Mouth::Shout => {
            canvas.fill_rect(cx - 3, my - 2, cx + 3, my - 2, TEETH);
            canvas.fill_rect(cx - 3, my - 1, cx + 3, my + 1, MOUTH_INSIDE);
            canvas.fill_rect(cx - 3, my - 1, cx - 3, my + 1, MOUTH_LINE);
            canvas.fill_rect(cx + 3, my - 1, cx + 3, my + 1, MOUTH_LINE);
            canvas.fill_rect(cx - 3, my + 1, cx + 3, my + 1, MOUTH_LINE);
        }
    }
}

/// Shaped eye: rounded white, steel-grey iris with a white glint and a heavy
/// upper lash line that keeps his calm, half-lidded look.
fn draw_eye(canvas: &mut Canvas, ex: i32, cy: i32, eyes: Eyes, look: i32) {
    let ix = (ex - 1 + look).clamp(ex - 1, ex);
    match eyes {
        Eyes::Calm => {
            canvas.fill_rect(ex - 2, cy - 2, ex + 2, cy - 2, EYE);
            canvas.fill_rect(ex - 1, cy - 1, ex + 1, cy - 1, EYE_WHITE);
            canvas.fill_rect(ex - 2, cy, ex + 2, cy, EYE_WHITE);
            canvas.fill_rect(ex - 1, cy + 1, ex + 1, cy + 1, EYE_WHITE);
            canvas.fill_rect(ix, cy - 1, ix + 1, cy + 1, IRIS);
            canvas.set(ix, cy - 1, HIGHLIGHT);
            canvas.set(ix + 1, cy + 1, IRIS_DARK);
        }
        Eyes::Blink => {
            // Closed: one calm lash line with its outer corners lifted.
            canvas.fill_rect(ex - 2, cy, ex + 2, cy, EYE);
            canvas.set(ex - 3, cy - 1, EYE);
            canvas.set(ex + 3, cy - 1, EYE);
        }
        Eyes::Wide => {
            // Startled: bigger white with a wide steel iris and its glint.
            canvas.fill_rect(ex - 2, cy - 2, ex + 2, cy - 2, EYE);
            canvas.fill_rect(ex - 1, cy - 1, ex + 1, cy - 1, EYE_WHITE);
            canvas.fill_rect(ex - 2, cy, ex + 2, cy + 1, EYE_WHITE);
            canvas.fill_rect(ex - 1, cy + 2, ex + 1, cy + 2, EYE_WHITE);
            canvas.fill_rect(ix, cy - 1, ix + 1, cy, IRIS);
            canvas.set(ix, cy - 1, HIGHLIGHT);
            canvas.set(ix + 1, cy, IRIS_DARK);
        }
        Eyes::Annoyed => {
            // Narrowed, unimpressed stare under a knit brow.
            canvas.fill_rect(ex - 2, cy - 1, ex + 2, cy - 1, EYE);
            canvas.fill_rect(ex - 2, cy, ex + 2, cy, EYE_WHITE);
            canvas.fill_rect(ex - 1, cy + 1, ex + 1, cy + 1, EYE_WHITE);
            canvas.fill_rect(ix, cy, ix + 1, cy + 1, IRIS);
            canvas.set(ix, cy, HIGHLIGHT);
        }
    }
}

/// Defined dark eyebrow: level when calm, lifted when startled and knit down
/// toward the nose when annoyed.
fn draw_brow(canvas: &mut Canvas, ex: i32, cy: i32, eyes: Eyes, side: i32) {
    let row = match eyes {
        Eyes::Wide => cy - 5,
        _ => cy - 4,
    };
    canvas.fill_rect(ex - 2, row, ex + 2, row, BROW);
    match eyes {
        Eyes::Annoyed => canvas.set(ex - side * 2, row + 1, BROW),
        _ => canvas.set(ex + side * 3, row + 1, BROW),
    }
}

fn draw_face(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Small shaded nose: lit bridge, shadow down the far side and under the tip.
    canvas.set(cx - 1, cy + 2, SKIN_LIGHT);
    canvas.set(cx, cy + 2, SKIN_SHADOW);
    canvas.fill_rect(cx - 1, cy + 3, cx + 1, cy + 3, SKIN_SHADOW);
    canvas.set(cx, cy + 3, SKIN_LIGHT);
    // Soft cheek warmth plus shaded temples and jaw edge.
    for side in [-1, 1] {
        canvas.fill_rect(cx + side * 6, cy + 4, cx + side * 7, cy + 4, BLUSH);
        canvas.set(cx + side * 8, cy - 1, SKIN_SHADOW);
        canvas.set(cx + side * 8, cy, SKIN_SHADOW);
        canvas.set(cx + side * 6, cy + 7, SKIN_SHADOW);
    }
    // Shaped eyes with steel iris and glints, under defined brows.
    for side in [-1, 1] {
        let ex = cx + side * 4;
        draw_eye(canvas, ex, cy, face.eyes, face.look);
        draw_brow(canvas, ex, cy, face.eyes, side);
    }
    draw_mouth(canvas, cx, cy, face.mouth);
}

const HAT_BRIM_RX: i32 = 14;
const HAT_BRIM_RY: i32 = 4;

fn draw_hat(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let hx = cx + face.hat_dx;
    let hy = cy + face.hat_dy;
    // Fluffy crown and wide brim sitting above the brows.
    canvas.fill_ellipse(hx, hy - 13, 12, 6, HAT);
    canvas.fill_ellipse(hx, hy - 9, HAT_BRIM_RX, HAT_BRIM_RY, HAT);
    // Shade along the brim underside and the right of the crown.
    for dy in [0, 1, 2] {
        let half = ellipse_half_width(HAT_BRIM_RX, HAT_BRIM_RY, dy);
        if half > 0 {
            canvas.fill_rect(hx - half, hy - 9 + dy, hx + half, hy - 9 + dy, HAT_SHADE);
        }
    }
    canvas.fill_ellipse(hx + 7, hy - 13, 4, 4, HAT_SHADE);
    canvas.fill_rect(hx - 12, hy - 9, hx - 11, hy - 9, HAT_SHADE);
    // Bright top of the fuzzy crown.
    canvas.fill_ellipse(hx - 4, hy - 15, 5, 2, HIGHLIGHT);
    // Fuzzy tufts around the brim.
    for (dx, dy) in [(-13, -11), (13, -11), (-11, -6), (11, -6), (0, -6)] {
        canvas.set(hx + dx, hy + dy, HAT);
    }
}

/// Brown spots of the white fuzzy hat live on the details layer so they keep
/// their side when the sprite faces left.
fn draw_hat_spots(details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let hx = cx + face.hat_dx;
    let hy = cy + face.hat_dy;
    for (dx, dy, r) in [
        (-5, -13, 2),
        (4, -14, 2),
        (-9, -9, 2),
        (8, -9, 2),
        (0, -8, 1),
        (1, -16, 1),
    ] {
        details.fill_circle(hx + dx, hy + dy, r, SPOT);
        details.set(hx + dx + 1, hy + dy + 1, SPOT_DARK);
    }
}

fn draw_head(canvas: &mut Canvas, details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Dark hair mass and short side tufts.
    canvas.fill_ellipse(cx, cy - 2, 11, 8, HAIR);
    canvas.fill_ellipse(cx - 11, cy + 1, 2, 4, HAIR);
    canvas.fill_ellipse(cx + 11, cy + 1, 2, 4, HAIR);
    canvas.set(cx - 6, cy - 7, HAIR_LIGHT);
    // Ears with an inner fold.
    for side in [-1, 1] {
        let ear = cx + side * 10;
        canvas.fill_ellipse(ear, cy + 1, 2, 3, SKIN);
        canvas.set(ear - side, cy, SKIN_LIGHT);
        canvas.set(ear, cy + 1, SKIN_SHADOW);
        canvas.set(ear - side, cy + 2, SKIN_SHADOW);
    }
    // Face with a light chin.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 6, 5, 2, SKIN_LIGHT);
    // Sideburns tucked under the hat brim and a neat short goatee.
    canvas.fill_rect(cx - 10, cy - 3, cx - 9, cy, HAIR);
    canvas.fill_rect(cx + 9, cy - 3, cx + 10, cy, HAIR);
    canvas.fill_rect(cx - 1, cy + 8, cx + 1, cy + 8, HAIR);
    canvas.fill_rect(cx - 1, cy + 9, cx + 1, cy + 9, HAIR);
    canvas.set(cx - 1, cy + 9, HAIR_LIGHT);
    canvas.set(cx, cy + 10, HAIR);
    draw_face(canvas, cx, cy, face);
    draw_hat(canvas, cx, cy, face);
    draw_hat_spots(details, cx, cy, face);
}

/// Kikoku: dark lacquered sheath, gold guard, white wrapped hilt with red
/// crosses. Guard, tip and pommel are collinear because it is one long sword.
fn draw_kikoku(canvas: &mut Canvas, guard: (f64, f64), tip: (f64, f64), pommel: (f64, f64)) {
    band(canvas, guard, tip, SHEATH_LIGHT, SWORD_DARK);
    // Lacquer shine along the sheath.
    for t in [0.35, 0.7] {
        let point = round_point((
            guard.0 + (tip.0 - guard.0) * t,
            guard.1 + (tip.1 - guard.1) * t,
        ));
        canvas.set(point.0, point.1 + 1, SWORD_DARK);
        canvas.set(point.0, point.1, SHEATH_LIGHT);
    }
    // White hilt wrap with red crosses.
    band(canvas, guard, pommel, HILT_SHADE, HILT);
    for t in [0.25, 0.55, 0.85] {
        let point = round_point((
            guard.0 + (pommel.0 - guard.0) * t,
            guard.1 + (pommel.1 - guard.1) * t,
        ));
        canvas.set(point.0, point.1, HILT_RED);
        canvas.set(point.0 + 1, point.1, HILT_RED_LIGHT);
    }
    // Round gold guard.
    let guard_point = round_point(guard);
    canvas.fill_circle(guard_point.0, guard_point.1, 2, GUARD);
    canvas.set(guard_point.0, guard_point.1, GUARD_DARK);
    canvas.set(guard_point.0 - 1, guard_point.1 + 1, GUARD_DARK);
    // Pommel cap.
    let pommel_point = round_point(pommel);
    canvas.fill_circle(pommel_point.0, pommel_point.1, 1, GUARD_DARK);
}

/// Kikoku resting on his shoulder: the sheath rises past his shoulder with the
/// tip high above, the hilt drops across the front of his chest.
fn draw_shoulder_kikoku(canvas: &mut Canvas, cx: i32, oy: i32, sway: i32) {
    let guard = ((cx + 12) as f64, (33 + oy) as f64);
    let tip = ((cx + 17 + sway) as f64, (3 + oy) as f64);
    let pommel = ((cx + 8) as f64, (48 + oy) as f64);
    draw_kikoku(canvas, guard, tip, pommel);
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
    draw_torso(canvas, cx, 37 + oy);
    draw_head(
        canvas,
        details,
        cx + face.head_dx,
        26 + oy + face.head_dy,
        face,
    );
}

/// Holds the hilt of the shoulder sword and draws his own right arm to it.
fn gripping_arms(canvas: &mut Canvas, cx: i32, oy: i32, reach: i32, swing: i32) {
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Left arm hangs with a light swing.
    let l_hand = (cx - 11 + swing, 47 + oy);
    draw_arm(canvas, l_sh, (cx - 11, 43 + oy), l_hand);
    draw_hand(canvas, l_hand);
    // Right arm bends up to grip the hilt.
    let r_hand = (cx + 11, 42 + oy - reach);
    draw_arm(canvas, r_sh, (cx + 14, 40 + oy - reach / 2), r_hand);
    draw_hand(canvas, r_hand);
}

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, sway, face) = match index % 3 {
        0 => (0, 0, Face::new(Eyes::Calm, Mouth::Smirk)),
        1 => (-1, 1, Face::new(Eyes::Calm, Mouth::Smirk).head(0, -1)),
        _ => (0, 0, Face::new(Eyes::Blink, Mouth::Flat)),
    };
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
    gripping_arms(&mut canvas, 32, oy, 0, 0);
    draw_shoulder_kikoku(&mut canvas, 32, oy, sway);
    finish_layered(canvas, None, Some((details, 32 + face.head_dx)), |_| {})
}

fn walk(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs, sway, swing, face) = match index % 4 {
        0 => (
            -1,
            [Leg::step(-2, 2), Leg::step(2, 0)],
            0,
            3,
            Face::new(Eyes::Calm, Mouth::Smirk),
        ),
        1 => (
            0,
            [Leg::step(-2, 0), Leg::step(2, 2)],
            -1,
            1,
            Face::new(Eyes::Calm, Mouth::Smirk),
        ),
        2 => (
            -1,
            [Leg::step(-3, 2), Leg::step(3, 0)],
            1,
            -3,
            Face::new(Eyes::Calm, Mouth::Smirk),
        ),
        _ => (
            0,
            [Leg::step(-3, 0), Leg::step(3, 2)],
            0,
            -1,
            Face::new(Eyes::Calm, Mouth::Smirk),
        ),
    };
    draw_core(&mut canvas, &mut details, 32, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    gripping_arms(&mut canvas, 32, oy, 0, swing);
    draw_shoulder_kikoku(&mut canvas, 32, oy, sway);
    finish_layered(canvas, None, Some((details, 32 + face.head_dx)), |_| {})
}

fn draw_ring(canvas: &mut Canvas, cx: i32, cy: i32, radius: i32, color: Rgba) {
    let steps = 220;
    for step in 0..steps {
        let angle = step as f64 * std::f64::consts::TAU / steps as f64;
        let x = cx + (angle.cos() * radius as f64).round() as i32;
        let y = cy + (angle.sin() * radius as f64).round() as i32;
        set_over_empty(canvas, x, y, color);
    }
}

fn room(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut details = Canvas::new(64, 80);
    let feet_y = 79;
    let radii = [17, 22, 26, 30, 26, 22];
    let reach = [0, 0, 2, 3, 3, 2];
    let bob = [0, -1, -1, 0, -1, 0][index % 6];
    let face = Face::new(
        if index % 6 == 4 {
            Eyes::Blink
        } else {
            Eyes::Calm
        },
        Mouth::Smirk,
    );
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
    // Right arm keeps Kikoku on his shoulder.
    let r_hand = (43, 42 + oy);
    draw_arm(&mut canvas, r_sh, (46, 40 + oy), r_hand);
    draw_hand(&mut canvas, r_hand);
    // Left arm reaches out to cast ROOM.
    let l_hand = (21, 39 + oy - reach[index % 6]);
    draw_arm(&mut canvas, l_sh, (23, 43 + oy), l_hand);
    draw_hand(&mut canvas, l_hand);
    draw_shoulder_kikoku(&mut canvas, 32, oy, 0);
    // "ROOM" bubble on its own unmirrored overlay layer.
    let mut bubble = Canvas::new(64, 80);
    text::draw_bubble(&mut bubble, 26, 2, "ROOM");
    let radius = radii[index % 6];
    let phase = index % 6;
    finish_layered(
        canvas,
        Some(bubble),
        Some((details, 32 + face.head_dx)),
        move |canvas| {
            let center_y = 58;
            // Translucent dome: bright rim, softer inner glow and floor glow.
            draw_ring(canvas, 32, center_y, radius, ROOM_EDGE);
            draw_ring(canvas, 32, center_y, radius - 2, ROOM);
            draw_ring(canvas, 32, center_y, radius - 4, ROOM_GLOW);
            let floor_rx = (radius * 2 / 3).min(26);
            for step in 0..72 {
                let angle = step as f64 * std::f64::consts::TAU / 72.0;
                let x = 32 + (angle.cos() * floor_rx as f64).round() as i32;
                let y = 77 + (angle.sin() * 3.0).round() as i32;
                set_over_empty(canvas, x, y, ROOM_GLOW);
            }
            // Blue sparkles drifting inside the dome.
            for spark in 0..8i32 {
                let dx = (spark * 17 + phase as i32 * 5) % (radius * 2) - radius;
                let dy = (spark * 11 + phase as i32 * 3) % ((radius - 6) * 2) - (radius - 6);
                if dx * dx + dy * dy < (radius - 8).max(4) * (radius - 8).max(4) {
                    set_over_empty(canvas, 32 + dx, center_y + dy, FLASH);
                    set_over_empty(canvas, 32 + dx + 1, center_y + dy, FLASH);
                }
            }
        },
    )
}

fn draw_sparkles(canvas: &mut Canvas, cx: i32, cy: i32, spread: i32, phase: usize) {
    for spark in 0..7i32 {
        let dx = (spark * 13 + phase as i32 * 7) % (spread * 2) - spread;
        let dy = (spark * 9 + phase as i32 * 5) % (spread * 2) - spread;
        set_over_empty(canvas, cx + dx, cy + dy, FLASH);
        set_over_empty(canvas, cx + dx + 1, cy + dy, FLASH);
        set_over_empty(canvas, cx + dx, cy + dy + 1, FLASH_SOFT);
    }
}

/// Blue flash streaks radiating around Law, kept well inside the canvas so
/// nothing gets clipped by the frame edges.
fn draw_flash_rays(canvas: &mut Canvas, cx: i32, cy: i32, inner: i32, outer: i32, color: Rgba) {
    for ray in 0..8 {
        let angle = ray as f64 * std::f64::consts::TAU / 8.0 + 0.39;
        let (cos, sin) = (angle.cos(), angle.sin());
        for step in inner..=outer {
            let x = cx + (cos * step as f64).round() as i32;
            let y = cy + (sin * step as f64).round() as i32;
            set_over_empty(canvas, x, y, color);
        }
    }
}

fn fade_canvas(mut canvas: Canvas, fade: u32) -> Canvas {
    for pixel in &mut canvas.pixels {
        if pixel.a != 0 {
            pixel.a = (pixel.a as u32 * fade / 255) as u8;
        }
    }
    canvas
}

/// Ghost silhouette of the full body: the finished, outlined sprite blitted
/// with every alpha scaled down so he fades out before teleporting. The
/// details layer (hat spots) is faded separately by `fade_canvas` so it never
/// stays fully opaque over a ghost body.
fn blit_ghost(canvas: &mut Canvas, body: Canvas, fade: u32) {
    let sprite = finish(body);
    for y in 0..sprite.height() {
        for x in 0..sprite.width() {
            let pixel = sprite.pixel(x, y);
            if pixel.a == 0 {
                continue;
            }
            let alpha = (pixel.a as u32 * fade / 255) as u8;
            if alpha > 0 {
                canvas.set(
                    x as i32,
                    y as i32,
                    Rgba::new(pixel.r, pixel.g, pixel.b, alpha),
                );
            }
        }
    }
}

fn shambles_body(cx: i32, feet_y: i32, sway: i32) -> (Canvas, Canvas, i32) {
    let mut body = character_canvas();
    let mut details = character_canvas();
    let face = Face::new(Eyes::Wide, Mouth::Open);
    draw_core(
        &mut body,
        &mut details,
        cx,
        feet_y,
        0,
        [Leg::stand(), Leg::stand()],
        &face,
    );
    let oy = oy_of(feet_y, 0);
    gripping_arms(&mut body, cx, oy, 0, 0);
    draw_shoulder_kikoku(&mut body, cx, oy, sway);
    (body, details, cx + face.head_dx)
}

fn shambles(index: usize) -> Sprite {
    let cx = 32;
    let feet_y = BASE_FEET_Y;
    match index % SHAMBLES_FRAME_COUNT {
        // Cast: he is still solid where he stands, inside a blue flash ring.
        0 => {
            let (canvas, details, anchor) = shambles_body(cx, feet_y, 0);
            finish_layered(canvas, None, Some((details, anchor)), |canvas| {
                draw_ring(canvas, cx, 36, 24, ROOM_EDGE);
                draw_ring(canvas, cx, 36, 20, FLASH);
                draw_flash_rays(canvas, cx, 36, 21, 25, FLASH);
                draw_sparkles(canvas, cx, 34, 16, 0);
            })
        }
        // Fade out: translucent ghost; the hat-spot details fade with him.
        1 => {
            let fade = 110;
            let (body, details, anchor) = shambles_body(cx, feet_y, 1);
            let details = fade_canvas(details, fade);
            finish_layered(
                character_canvas(),
                None,
                Some((details, anchor)),
                move |canvas| {
                    blit_ghost(canvas, body, fade);
                    draw_ring(canvas, cx, 36, 27, FLASH);
                    draw_ring(canvas, cx, 36, 24, FLASH);
                    draw_ring(canvas, cx, 36, 20, ROOM);
                    draw_flash_rays(canvas, cx, 36, 22, 25, FLASH);
                    draw_sparkles(canvas, cx, 34, 16, 1);
                },
            )
        }
        // Vanish: no body at all, only the collapsing blue ring and sparkles.
        // The pet relocates its window while this frame is on screen.
        2 => finish_layered(character_canvas(), None, None, |canvas| {
            draw_ring(canvas, cx, 36, 18, FLASH);
            draw_ring(canvas, cx, 36, 14, ROOM);
            draw_sparkles(canvas, cx, 36, 12, 2);
        }),
        // Fade in at the new spot: translucent ghost inside a bright ring.
        3 => {
            let fade = 170;
            let (body, details, anchor) = shambles_body(cx, feet_y, 0);
            let details = fade_canvas(details, fade);
            finish_layered(
                character_canvas(),
                None,
                Some((details, anchor)),
                move |canvas| {
                    blit_ghost(canvas, body, fade);
                    draw_ring(canvas, cx, 36, 25, FLASH);
                    draw_ring(canvas, cx, 36, 22, FLASH);
                    draw_ring(canvas, cx, 36, 19, ROOM_EDGE);
                    draw_flash_rays(canvas, cx, 36, 20, 24, FLASH);
                    draw_sparkles(canvas, cx, 34, 14, 3);
                },
            )
        }
        // Back to his exact normal Idle pose so the state handoff is seamless.
        _ => idle(0),
    }
}

fn lean_on_sword(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let bob = [0, -1, 0, -1][index % 4];
    let nod = [0, 1, 0, 2][index % 4];
    let face = Face::new(
        if index % 4 == 2 {
            Eyes::Blink
        } else {
            Eyes::Calm
        },
        Mouth::Smirk,
    )
    .head(2, nod)
    .hat(2, nod);
    let cx = 31;
    draw_core(
        &mut canvas,
        &mut details,
        cx,
        feet_y,
        bob,
        [Leg::step(-1, 0), Leg::step(2, 0)],
        &face,
    );
    let oy = oy_of(feet_y, bob);
    // Kikoku planted upright in front of him, sheath tip on the floor.
    let sword_x = (cx + 18) as f64;
    draw_kikoku(
        &mut canvas,
        (sword_x, (39 + oy) as f64),
        (sword_x, 62.0),
        (sword_x, (25 + oy) as f64),
    );
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Left arm hangs loose, right arm leans on the pommel.
    let l_hand = (cx - 11, 47 + oy);
    draw_arm(&mut canvas, l_sh, (cx - 11, 43 + oy), l_hand);
    draw_hand(&mut canvas, l_hand);
    let r_hand = (cx + 17, 23 + oy);
    draw_arm(&mut canvas, r_sh, (cx + 14, 35 + oy), r_hand);
    draw_hand(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (dx, legs, bob) = match index % 3 {
        0 => (-1, [Leg::step(-2, 0), Leg::step(1, 0)], 0),
        1 => (0, [Leg::stand(), Leg::stand()], -1),
        _ => (1, [Leg::step(1, 0), Leg::step(-2, 0)], 0),
    };
    let cx = 32 + dx;
    let face = Face::new(Eyes::Annoyed, Mouth::Frown);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Both arms up: he is lifted by the scruff, Kikoku dangling from his hand.
    let l_hand = (cx - 10, 14 + oy);
    let r_hand = (cx + 10, 14 + oy);
    draw_arm(&mut canvas, l_sh, (cx - 11, 27 + oy), l_hand);
    draw_arm(&mut canvas, r_sh, (cx + 11, 27 + oy), r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    draw_kikoku(
        &mut canvas,
        ((cx + 14) as f64, (26 + oy) as f64),
        ((cx + 15) as f64, (60 + oy) as f64),
        ((cx + 13) as f64, (10 + oy) as f64),
    );
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let (bob, legs, arms, sword_tilt) = match index % 3 {
        0 => (
            -1,
            [Leg::step(-2, 2), Leg::step(2, 0)],
            (((21, 30), (19, 23)), ((43, 42), (45, 42))),
            -2,
        ),
        1 => (
            0,
            [Leg::step(2, 0), Leg::step(-2, 2)],
            (((21, 42), (19, 42)), ((43, 30), (45, 23))),
            0,
        ),
        _ => (
            -1,
            [Leg::step(-3, 1), Leg::step(3, 1)],
            (((21, 31), (19, 25)), ((43, 31), (45, 25))),
            2,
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
    // Kikoku trails beside him as he falls.
    let guard = ((cx + 11 + sword_tilt) as f64, (34 + oy) as f64);
    let tip = ((cx + 20 + sword_tilt) as f64, (58 + oy) as f64);
    let pommel = ((cx + 7 + sword_tilt) as f64, (20 + oy) as f64);
    draw_kikoku(&mut canvas, guard, tip, pommel);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::behavior::SHAMBLES_VANISH_FRAME;

    const STATES: [(BehaviorState, usize, (u32, u32)); 7] = [
        (BehaviorState::Idle, 3, (64, 64)),
        (BehaviorState::Walk, 4, (64, 64)),
        (BehaviorState::Room, 6, (64, 80)),
        (BehaviorState::Shambles, SHAMBLES_FRAME_COUNT, (64, 64)),
        (BehaviorState::LeanOnSword, 4, (64, 64)),
        (BehaviorState::Dragged, 3, (64, 64)),
        (BehaviorState::Falling, 3, (64, 64)),
    ];

    const BODY: [Rgba; 7] = [SKIN, HAIR, HOODIE, HAT, JEANS, JEANS_LIGHT, HILT];
    const KIKOKU: [Rgba; 6] = [SWORD_DARK, SHEATH_LIGHT, HILT, HILT_SHADE, HILT_RED, GUARD];
    const DOME: [Rgba; 3] = [ROOM, ROOM_GLOW, ROOM_EDGE];
    const SHAMBLES_EFFECTS: [Rgba; 5] = [ROOM, ROOM_GLOW, ROOM_EDGE, FLASH, FLASH_SOFT];

    fn count_colors(frame: &Sprite, colors: &[Rgba]) -> usize {
        frame
            .pixels
            .iter()
            .filter(|pixel| pixel.a == 255 && colors.contains(pixel))
            .count()
    }

    fn position_of(frame: &Sprite, colors: &[Rgba]) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for y in 0..frame.height() {
            for x in 0..frame.width() {
                let pixel = frame.pixel(x, y);
                if pixel.a != 0 && colors.contains(&pixel) {
                    out.push((x, y));
                }
            }
        }
        out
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
        for (state, count, (width, height)) in STATES {
            let state_frames = frames(state);
            assert_eq!(state_frames.len(), count, "{state:?} frame count");
            for frame in &state_frames {
                assert_eq!(
                    (frame.width(), frame.height()),
                    (width, height),
                    "{state:?}"
                );
                let opaque = frame.pixels.iter().filter(|p| p.a == 255).count();
                assert!(opaque >= 100, "{state:?} opaque pixels: {opaque}");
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
        // Law never sits or sleeps.
        assert!(frames(BehaviorState::Sit).is_empty());
        assert!(frames(BehaviorState::Sleep).is_empty());
        assert!(frames(BehaviorState::EatMeat).is_empty());
        let room = frames(BehaviorState::Room);
        assert!(room.iter().all(Sprite::has_overlay));
    }

    #[test]
    fn every_state_animates_with_distinct_frames() {
        for (state, _, _) in STATES {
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
            BehaviorState::Room,
            BehaviorState::LeanOnSword,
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
    fn idle_and_walk_rest_kikoku_on_his_shoulder() {
        for state in [BehaviorState::Idle, BehaviorState::Walk] {
            for (index, frame) in frames(state).iter().enumerate() {
                let sword = position_of(frame, &KIKOKU);
                assert!(
                    sword.len() >= 40,
                    "{state:?} frame {index} needs a visible Kikoku, got {}",
                    sword.len()
                );
                let top = sword.iter().map(|&(_, y)| y).min().unwrap();
                let left = sword.iter().map(|&(x, _)| x).min().unwrap();
                assert!(
                    top <= 14,
                    "{state:?} frame {index}: the long nodachi must rise above his shoulder, top y = {top}"
                );
                assert!(
                    left >= 36,
                    "{state:?} frame {index}: the sword stays on his shoulder side, left x = {left}"
                );
            }
        }
    }

    #[test]
    fn room_expands_a_translucent_dome_around_him() {
        let room = frames(BehaviorState::Room);
        let mut extents = Vec::new();
        for (index, frame) in room.iter().enumerate() {
            let dome = position_of(frame, &DOME);
            assert!(
                dome.len() >= 40,
                "room frame {index} needs a visible dome, got {}",
                dome.len()
            );
            let translucent = frame.pixels.iter().filter(|p| p.a > 0 && p.a < 255).count();
            assert!(translucent >= 40, "room frame {index} dome is translucent");
            let extent = dome
                .iter()
                .map(|&(x, _)| (x as i32 - 32).abs())
                .max()
                .unwrap();
            extents.push(extent);
            assert!(count_colors(frame, &BODY) >= 250, "room frame {index} body");
        }
        assert!(extents[0] < extents[3], "the dome expands: {extents:?}");
        assert!(
            extents[5] < extents[3],
            "the dome shrinks back at the end: {extents:?}"
        );
    }

    #[test]
    fn room_bubble_is_unmirrored_room_text_on_the_overlay_layer() {
        for (index, frame) in frames(BehaviorState::Room).iter().enumerate() {
            assert!(frame.has_overlay(), "room frame {index} needs the overlay");
            let width = frame.width();
            let mut min_x = width;
            let mut max_x = 0;
            let mut white = 0;
            let mut glyph = 0;
            for y in 0..16 {
                for x in 0..width {
                    let pixel = frame.pixel(x, y);
                    if pixel.a != 0 {
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                    }
                    if pixel == HIGHLIGHT {
                        white += 1;
                    }
                    if pixel == EYE {
                        glyph += 1;
                    }
                }
            }
            assert!(min_x <= max_x, "room frame {index} bubble box");
            assert!(
                min_x > 0 && max_x + 1 < width,
                "room frame {index} bubble must stay inside the canvas after the wider M glyph: {min_x}..{max_x} of {width}"
            );
            assert!(white > 80, "room frame {index} bubble fill pixels: {white}");
            assert!(glyph > 20, "room frame {index} ROOM glyph pixels: {glyph}");
            let flipped = frame.flip_horizontal();
            let flipped_min_x = width - 1 - max_x;
            for y in 0..16 {
                for x in min_x..=max_x {
                    let target = flipped_min_x + (x - min_x);
                    assert_eq!(
                        flipped.pixel(target, y),
                        frame.pixel(x, y),
                        "room frame {index} bubble pixel ({x},{y}) must not mirror"
                    );
                }
            }
            // Character art below the bubble still mirrors normally.
            for y in 24..frame.height() {
                for x in 0..width {
                    if frame.detail_pixel(x, y).a != 0
                        || frame.detail_pixel(width - 1 - x, y).a != 0
                    {
                        continue;
                    }
                    assert_eq!(
                        flipped.base_pixel(x, y),
                        frame.base_pixel(width - 1 - x, y),
                        "room frame {index} base art at ({x},{y}) must mirror"
                    );
                }
            }
        }
    }

    #[test]
    fn shambles_reads_as_a_clean_vanish_and_reappear() {
        let shambles = frames(BehaviorState::Shambles);
        assert_eq!(
            shambles.len(),
            SHAMBLES_FRAME_COUNT,
            "flash, fade-out, vanish, fade-in, idle"
        );
        let opaque = |frame: &Sprite| frame.pixels.iter().filter(|p| p.a == 255).count();
        let ghost = |frame: &Sprite| frame.pixels.iter().filter(|p| p.a > 0 && p.a < 255).count();

        // Frame 0: still solid, with the blue cast flash around him.
        assert!(
            count_colors(&shambles[0], &BODY) >= 250,
            "cast frame must show him solid"
        );
        assert!(
            position_of(&shambles[0], &[FLASH, FLASH_SOFT]).len() >= 20,
            "cast frame needs the blue flash"
        );

        // Frames 1 and 3: fading ghosts, never solid body colors.
        for index in [1usize, 3] {
            assert_eq!(
                count_colors(&shambles[index], &BODY),
                0,
                "shambles frame {index} must be a faded ghost, not solid body"
            );
            assert!(
                ghost(&shambles[index]) >= 150,
                "shambles frame {index} ghost pixels: {}",
                ghost(&shambles[index])
            );
            let detail_alpha = (0..shambles[index].height())
                .flat_map(|y| (0..shambles[index].width()).map(move |x| (x, y)))
                .map(|(x, y)| shambles[index].detail_pixel(x, y).a)
                .max()
                .unwrap_or(0);
            assert!(
                detail_alpha > 0 && detail_alpha < 255,
                "shambles frame {index} hat spots must fade with the ghost, max alpha {detail_alpha}"
            );
        }

        // Frame 2 is the vanish moment the relocation happens on: no body or
        // sword pixels, only translucent/blue effect pixels.
        let vanish = &shambles[SHAMBLES_VANISH_FRAME];
        let body_pixels = vanish
            .pixels
            .iter()
            .filter(|p| p.a > 0 && !SHAMBLES_EFFECTS.contains(p))
            .count();
        assert_eq!(
            body_pixels, 0,
            "vanish frame must have no body pixels, got {body_pixels}"
        );
        assert!(
            opaque(vanish) >= 100,
            "vanish frame still needs visible sparkles, opaque: {}",
            opaque(vanish)
        );

        // The last frame is the exact normal Idle pose so the handoff is clean.
        assert_eq!(shambles[4], frames(BehaviorState::Idle)[0]);

        // Opaque pixels fade out (0 > 1 > 2) and then fade back in (2 < 3 < 4).
        let counts: Vec<usize> = shambles.iter().map(opaque).collect();
        assert!(
            counts[0] > counts[1] && counts[1] > counts[2],
            "fade out must decrease opaque pixels: {counts:?}"
        );
        assert!(
            counts[2] < counts[3] && counts[3] < counts[4],
            "fade in must increase opaque pixels: {counts:?}"
        );
    }

    #[test]
    fn hat_spots_live_on_the_details_layer_and_keep_their_side() {
        for (state, _, _) in STATES {
            for (index, frame) in frames(state).iter().enumerate() {
                let anchor = match frame.detail_anchor() {
                    Some(anchor) => anchor,
                    None => {
                        assert_eq!(
                            (state, index),
                            (BehaviorState::Shambles, SHAMBLES_VANISH_FRAME),
                            "{state:?} frame {index} needs a details layer"
                        );
                        continue;
                    }
                };
                assert!(
                    (20..=44).contains(&anchor),
                    "{state:?} frame {index} anchor {anchor} follows the face centre"
                );
                let spots = (0..frame.height())
                    .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        let pixel = frame.detail_pixel(x, y);
                        pixel.a > 0 && (pixel.r, pixel.g, pixel.b) == (SPOT.r, SPOT.g, SPOT.b)
                    })
                    .count();
                assert!(
                    spots >= 6,
                    "{state:?} frame {index} hat spots on the details layer: {spots}"
                );
                let flipped = frame.flip_horizontal();
                assert_eq!(
                    detail_signature(&flipped),
                    detail_signature(frame),
                    "{state:?} frame {index} details must keep their offsets from the face centre"
                );
            }
        }
    }

    #[test]
    fn lean_on_sword_plants_kikoku_on_the_floor() {
        for (index, frame) in frames(BehaviorState::LeanOnSword).iter().enumerate() {
            let sword = position_of(frame, &KIKOKU);
            assert!(
                sword.len() >= 40,
                "lean frame {index} needs the planted Kikoku, got {}",
                sword.len()
            );
            let bottom = sword.iter().map(|&(_, y)| y).max().unwrap();
            assert!(
                bottom >= 60,
                "lean frame {index}: the sheath is planted on the floor, bottom y = {bottom}"
            );
        }
    }

    /// The old lilac under-eye bags must never come back in any state.
    const OLD_EYE_BAGS: [Rgba; 2] = [Rgba::new(184, 168, 190, 255), Rgba::new(150, 134, 162, 255)];

    #[test]
    fn no_eye_bag_colour_appears_in_any_state() {
        for (state, _, _) in STATES {
            for (index, frame) in frames(state).iter().enumerate() {
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        for pixel in [
                            frame.pixel(x, y),
                            frame.base_pixel(x, y),
                            frame.detail_pixel(x, y),
                        ] {
                            assert!(
                                !OLD_EYE_BAGS.contains(&pixel),
                                "{state:?} frame {index} has an eye-bag pixel at ({x},{y})"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn idle_face_has_brows_iris_highlights_and_a_mouth() {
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
        let iris = count_in(IRIS, cx - 8, cy - 3, cx + 8, cy + 2)
            + count_in(IRIS_DARK, cx - 8, cy - 3, cx + 8, cy + 2);
        let glints = count_in(HIGHLIGHT, cx - 8, cy - 3, cx + 8, cy + 2);
        assert!(iris >= 8, "steel iris pixels: {iris}");
        assert!(glints >= 2, "eye highlight pixels: {glints}");
        let mouth = count_in(MOUTH_LINE, cx - 4, cy + 5, cx + 4, cy + 7);
        assert!(mouth >= 3, "mouth line pixels: {mouth}");
        let nose = count_in(SKIN_SHADOW, cx - 1, cy + 2, cx + 1, cy + 3);
        assert!(nose >= 2, "nose shading pixels: {nose}");
        let goatee = count_in(HAIR, cx - 2, cy + 8, cx + 2, cy + 10);
        assert!(goatee >= 6, "goatee pixels on the chin: {goatee}");
    }

    #[test]
    fn dragged_and_falling_hold_kikoku() {
        for state in [BehaviorState::Dragged, BehaviorState::Falling] {
            for (index, frame) in frames(state).iter().enumerate() {
                let sword = position_of(frame, &KIKOKU);
                assert!(
                    sword.len() >= 24,
                    "{state:?} frame {index} keeps Kikoku, got {}",
                    sword.len()
                );
                assert!(
                    count_colors(frame, &BODY) >= 250,
                    "{state:?} frame {index} body"
                );
            }
        }
    }
}
