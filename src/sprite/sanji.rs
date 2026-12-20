//! Sanji (One Piece) chibi pixel art.
//!
//! Contract:
//! - States and frame counts: Idle 3, Walk 4, DiableJambe 6, Cooking 5,
//!   LoveStruck 5, Dragged 3, Falling 3. `frames` returns `Vec::new()` for any
//!   state Sanji does not own (he never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; action frames may be wider or taller
//!   (and `frames_for`/`frame_origin` bottom-anchor them on the base box).
//! - Anchoring: feet on the bottom row for grounded states (Idle, Walk,
//!   DiableJambe, Cooking, LoveStruck); Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Speech bubbles go on the overlay canvas so
//!   they never mirror (Sanji has none in the spec). Asymmetric face details
//!   (his visible curly eyebrow, the eye his fringe covers) go on the details
//!   canvas with the face-centre anchor so they keep their side when flipped.
//! - Colours: black suit, blue shirt, dark red tie, blond fringe covering one
//!   eye, curly eyebrow. Every frame needs transparent corners and >= 100 opaque
//!   pixels so clicks pass through empty areas.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(255, 214, 170, 255);
const SKIN_SHADOW: Rgba = Rgba::new(214, 158, 112, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 234, 204, 255);
const HAIR: Rgba = Rgba::new(248, 214, 96, 255);
const HAIR_SHADE: Rgba = Rgba::new(206, 164, 58, 255);
const HAIR_LIGHT: Rgba = Rgba::new(255, 238, 154, 255);
/// Curly eyebrow (dark brown so it reads against the skin).
const BROW: Rgba = Rgba::new(104, 70, 38, 255);
/// Lash of the eye hidden under the long fringe.
const LASH: Rgba = Rgba::new(92, 62, 40, 255);
const SUIT: Rgba = Rgba::new(42, 40, 52, 255);
const SUIT_LIGHT: Rgba = Rgba::new(74, 72, 92, 255);
const SUIT_DARK: Rgba = Rgba::new(26, 24, 34, 255);
const SHIRT: Rgba = Rgba::new(64, 118, 196, 255);
const SHIRT_LIGHT: Rgba = Rgba::new(104, 156, 226, 255);
const TIE: Rgba = Rgba::new(172, 44, 52, 255);
const TIE_DARK: Rgba = Rgba::new(122, 28, 40, 255);
const SHOE: Rgba = Rgba::new(26, 24, 32, 255);
const SHOE_LIGHT: Rgba = Rgba::new(112, 114, 138, 255);
const FLAME: Rgba = Rgba::new(255, 150, 48, 255);
const FLAME_HOT: Rgba = Rgba::new(255, 222, 112, 255);
const FLAME_RED: Rgba = Rgba::new(226, 84, 40, 255);
const PAN: Rgba = Rgba::new(108, 112, 132, 255);
const PAN_LIGHT: Rgba = Rgba::new(166, 172, 194, 255);
const PAN_DARK: Rgba = Rgba::new(44, 44, 58, 255);
const FOOD: Rgba = Rgba::new(244, 196, 106, 255);
const FOOD_DARK: Rgba = Rgba::new(196, 142, 62, 255);
const HEART: Rgba = Rgba::new(255, 112, 148, 255);
const HEART_LIGHT: Rgba = Rgba::new(255, 178, 202, 255);
const SMOKE: Rgba = Rgba::new(226, 230, 240, 255);
const SMOKE_DIM: Rgba = Rgba::new(192, 198, 214, 255);
const CIG: Rgba = Rgba::new(244, 242, 236, 255);
const CIG_EMBER: Rgba = Rgba::new(255, 148, 60, 255);
const MOUTH: Rgba = Rgba::new(150, 72, 72, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(118, 48, 52, 255);
const TEETH: Rgba = Rgba::new(255, 250, 240, 255);
const BLUSH: Rgba = Rgba::new(255, 172, 152, 255);
const SWEAT: Rgba = Rgba::new(150, 210, 240, 255);
const SPEED: Rgba = Rgba::new(255, 240, 224, 255);

const BASE_FEET_Y: i32 = 63;
/// Head centre y on the base canvas (head is roughly a third of the 64px).
const BASE_HEAD_Y: i32 = 26;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::DiableJambe => (0..6).map(diable_jambe).collect(),
        BehaviorState::Cooking => (0..5).map(cooking).collect(),
        BehaviorState::LoveStruck => (0..5).map(love_struck).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SanjiEyes {
    Open,
    Blink,
    Fierce,
    Wide,
    Heart,
    Closed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SanjiMouth {
    Calm,
    Smirk,
    Grit,
    Shout,
    Smile,
    Frown,
}

#[derive(Clone, Copy)]
struct Face {
    eyes: SanjiEyes,
    mouth: SanjiMouth,
    look: i32,
    head_dx: i32,
    head_dy: i32,
    cig: bool,
    blush: bool,
    sweat: bool,
}

impl Face {
    fn new(eyes: SanjiEyes, mouth: SanjiMouth) -> Self {
        Self {
            eyes,
            mouth,
            look: 0,
            head_dx: 0,
            head_dy: 0,
            cig: false,
            blush: false,
            sweat: false,
        }
    }

    fn head(self, dx: i32, dy: i32) -> Self {
        Self {
            head_dx: dx,
            head_dy: dy,
            ..self
        }
    }

    fn cig(self, cig: bool) -> Self {
        Self { cig, ..self }
    }

    fn blush(self, blush: bool) -> Self {
        Self { blush, ..self }
    }

    fn sweat(self, sweat: bool) -> Self {
        Self { sweat, ..self }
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
    ((cx - 7, 39 + oy), (cx + 7, 39 + oy))
}

fn draw_shoe(canvas: &mut Canvas, foot_x: i32, bottom_y: i32) {
    // Slim black dress shoe: upper, sole and a clear top shine.
    canvas.fill_rect(foot_x - 3, bottom_y - 3, foot_x + 2, bottom_y - 2, SHOE);
    canvas.fill_rect(foot_x - 3, bottom_y - 1, foot_x + 3, bottom_y - 1, SHOE);
    canvas.fill_rect(foot_x - 3, bottom_y, foot_x + 3, bottom_y, SHOE);
    canvas.fill_rect(
        foot_x - 2,
        bottom_y - 3,
        foot_x + 1,
        bottom_y - 3,
        SHOE_LIGHT,
    );
    canvas.set(foot_x + 3, bottom_y - 1, SHOE_LIGHT);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip = (cx + side * 4, 54 + oy);
        let foot_x = cx + side * 4 + leg.foot_dx;
        let bottom = feet_y - leg.lift;
        canvas.capsule_shaded(hip, (foot_x, bottom - 4), 2, SUIT, SUIT_LIGHT, SUIT_DARK);
        draw_shoe(canvas, foot_x, bottom);
    }
}

fn draw_kick_leg(canvas: &mut Canvas, hip: (i32, i32), foot: (i32, i32)) {
    canvas.capsule_shaded(hip, foot, 2, SUIT, SUIT_LIGHT, SUIT_DARK);
    canvas.fill_circle(foot.0, foot.1, 3, SHOE);
    canvas.set(foot.0 - 1, foot.1 - 2, SHOE_LIGHT);
    canvas.set(foot.0 + 2, foot.1 + 1, SHOE_LIGHT);
}

fn draw_hips(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 52 + oy;
    // Short trouser waist that steps cleanly from the jacket hem to the legs.
    canvas.fill_rect(cx - 7, top, cx + 7, top, SUIT_DARK);
    canvas.fill_rect(cx - 6, top + 1, cx + 6, top + 2, SUIT);
    canvas.fill_rect(cx, top + 1, cx, top + 2, SUIT_DARK);
    canvas.fill_rect(cx - 6, top + 2, cx + 6, top + 2, SUIT_DARK);
    canvas.fill_rect(cx - 5, top + 1, cx - 4, top + 1, SUIT_LIGHT);
}

fn draw_torso(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 37 + oy;
    let bottom = 50 + oy;
    // Neck.
    canvas.fill_rect(cx - 2, top - 3, cx + 2, top, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 3, cx + 1, top - 1, SKIN);
    // Black suit jacket with a rounded shoulder line and a flared hem. The
    // shoulder rows widen one pixel at a time so the silhouette stays smooth
    // where the jaw meets the jacket.
    for (step, half) in [5, 6, 7, 8].iter().enumerate() {
        let y = top - 3 + step as i32;
        canvas.fill_rect(cx - half, y, cx + half, y, SUIT);
    }
    canvas.fill_rect(cx - 9, top + 1, cx + 9, top + 2, SUIT);
    canvas.fill_ellipse(cx, top + 5, 8, 4, SUIT);
    canvas.fill_rect(cx - 7, top + 2, cx + 7, bottom, SUIT);
    canvas.fill_rect(cx - 8, bottom - 1, cx + 8, bottom + 1, SUIT);
    // Shading: dark right flank, light left shoulder, dark hem line.
    canvas.fill_rect(cx + 5, top + 3, cx + 7, bottom - 2, SUIT_DARK);
    canvas.fill_ellipse(cx + 6, top + 6, 2, 4, SUIT_DARK);
    canvas.fill_rect(cx - 7, top + 2, cx - 6, top + 5, SUIT_LIGHT);
    canvas.fill_rect(cx - 8, bottom + 1, cx + 8, bottom + 1, SUIT_DARK);
    // Blue shirt showing in the open jacket.
    canvas.fill_triangle((cx - 3, top - 1), (cx + 3, top - 1), (cx, top + 10), SHIRT);
    canvas.fill_triangle((cx - 1, top), (cx + 1, top), (cx, top + 4), SHIRT_LIGHT);
    // Collar wings framing the neck.
    canvas.fill_triangle(
        (cx - 5, top - 1),
        (cx - 1, top - 1),
        (cx - 2, top + 3),
        SHIRT_LIGHT,
    );
    canvas.fill_triangle(
        (cx + 5, top - 1),
        (cx + 1, top - 1),
        (cx + 2, top + 3),
        SHIRT_LIGHT,
    );
    // Dark red tie: knot, body and tip.
    canvas.fill_rect(cx - 1, top, cx + 1, top + 1, TIE);
    canvas.fill_rect(cx - 1, top + 2, cx, bottom - 1, TIE);
    canvas.fill_rect(cx, top + 5, cx, top + 8, TIE_DARK);
    canvas.fill_rect(cx - 1, bottom, cx, bottom, TIE_DARK);
    // Jacket lapel lines hugging the shirt opening.
    canvas.capsule((cx - 4, top + 1), (cx - 2, top + 9), 0, SUIT_LIGHT);
    canvas.capsule((cx + 4, top + 1), (cx + 2, top + 9), 0, SUIT_LIGHT);
    // A single jacket button below the opening.
    canvas.set(cx + 3, top + 11, SUIT_LIGHT);
}

/// Spiral eyebrow over the open eye (viewer-left side, his right eye).
fn draw_curly_brow(details: &mut Canvas, cx: i32, cy: i32) {
    // A one-pixel curl: ring with a hook inside so the swirl reads as a spiral.
    details.fill_rect(cx - 6, cy - 5, cx - 3, cy - 5, BROW);
    details.set(cx - 7, cy - 4, BROW);
    details.set(cx - 2, cy - 4, BROW);
    details.fill_rect(cx - 6, cy - 3, cx - 3, cy - 3, BROW);
    details.set(cx - 4, cy - 4, BROW);
}

fn draw_eye(details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let ex = cx - 4;
    let look = face.look;
    match face.eyes {
        SanjiEyes::Open => {
            details.fill_ellipse(ex, cy, 3, 2, TEETH);
            details.fill_rect(ex - 1 + look, cy - 1, ex + look, cy + 1, EYE);
            details.set(ex - 1 + look, cy - 1, HIGHLIGHT);
        }
        SanjiEyes::Blink => {
            details.fill_rect(ex - 3, cy + 1, ex + 2, cy + 1, EYE);
            details.set(ex - 4, cy, EYE);
            details.set(ex + 3, cy, EYE);
        }
        SanjiEyes::Fierce => {
            details.fill_ellipse(ex, cy + 1, 3, 1, TEETH);
            details.fill_rect(ex - 1 + look, cy, ex + look, cy + 1, EYE);
            details.set(ex - 3, cy - 1, EYE);
            details.set(ex - 2, cy, EYE);
        }
        SanjiEyes::Wide => {
            details.fill_ellipse(ex, cy, 3, 3, TEETH);
            details.fill_rect(ex - 1 + look, cy - 1, ex + look, cy, EYE);
            details.set(ex - 2 + look, cy - 1, HIGHLIGHT);
        }
        SanjiEyes::Closed => {
            details.set(ex - 3, cy + 1, EYE);
            details.set(ex - 2, cy, EYE);
            details.set(ex - 1, cy - 1, EYE);
            details.set(ex, cy - 1, EYE);
            details.set(ex + 1, cy - 1, EYE);
            details.set(ex + 2, cy, EYE);
            details.set(ex + 3, cy + 1, EYE);
        }
        SanjiEyes::Heart => {
            draw_heart(details, ex, cy, 3);
        }
    }
}

/// Little heart sprite used for the love-struck eyes and floating hearts.
fn draw_heart(canvas: &mut Canvas, x: i32, y: i32, size: i32) {
    let lobe = (size / 2).max(1);
    canvas.fill_circle(x - lobe, y - 1, lobe, HEART);
    canvas.fill_circle(x + lobe, y - 1, lobe, HEART);
    canvas.fill_triangle((x - size, y), (x + size, y), (x, y + size + lobe), HEART);
    canvas.set(x - lobe - 1, y - 2, HEART_LIGHT);
}

/// Long blond fringe: lives on the details layer so it keeps covering the same
/// anatomical eye when the sprite is flipped.
fn draw_fringe(details: &mut Canvas, cx: i32, cy: i32) {
    details.fill_triangle((cx + 1, cy - 8), (cx + 9, cy - 6), (cx + 6, cy + 3), HAIR);
    details.fill_triangle(
        (cx + 5, cy - 5),
        (cx + 10, cy - 2),
        (cx + 8, cy + 2),
        HAIR_SHADE,
    );
    details.fill_triangle(
        (cx + 2, cy - 6),
        (cx + 6, cy - 5),
        (cx + 4, cy + 1),
        HAIR_LIGHT,
    );
    details.set(cx + 9, cy + 1, HAIR_SHADE);
    details.set(cx + 6, cy + 4, HAIR);
}

fn draw_face_details(details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    draw_eye(details, cx, cy, face);
    draw_curly_brow(details, cx, cy);
    draw_fringe(details, cx, cy);
    // The eye under the fringe: only a hint of its lash peeks out below it.
    details.fill_rect(cx + 7, cy + 3, cx + 8, cy + 3, LASH);
    if face.eyes == SanjiEyes::Heart {
        // Both eyes turn into hearts; the covered one peeks through the fringe.
        draw_heart(details, cx + 5, cy + 1, 3);
    }
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: SanjiMouth) {
    let my = cy + 6;
    match mouth {
        SanjiMouth::Calm => {
            canvas.fill_rect(cx - 1, my, cx + 1, my, MOUTH);
        }
        SanjiMouth::Smirk => {
            canvas.fill_rect(cx - 2, my, cx + 2, my, EYE);
            canvas.set(cx + 3, my - 1, EYE);
        }
        SanjiMouth::Grit => {
            canvas.fill_rect(cx - 3, my - 1, cx + 3, my + 1, EYE);
            canvas.fill_rect(cx - 2, my - 1, cx + 2, my, TEETH);
            canvas.set(cx, my, EYE);
        }
        SanjiMouth::Shout => {
            canvas.fill_ellipse(cx, my, 3, 3, EYE);
            canvas.fill_ellipse(cx, my + 1, 2, 2, MOUTH_INSIDE);
            canvas.set(cx, my - 2, TEETH);
        }
        SanjiMouth::Smile => {
            canvas.fill_rect(cx - 2, my, cx + 2, my, EYE);
            canvas.set(cx - 3, my - 1, EYE);
            canvas.set(cx + 3, my - 1, EYE);
            canvas.fill_rect(cx - 1, my + 1, cx + 1, my + 1, MOUTH_INSIDE);
        }
        SanjiMouth::Frown => {
            canvas.fill_rect(cx - 1, my + 1, cx + 1, my + 1, EYE);
            canvas.set(cx - 2, my, EYE);
            canvas.set(cx + 2, my, EYE);
        }
    }
}

fn draw_cigarette(details: &mut Canvas, cx: i32, cy: i32) {
    // Poking out of the corner of his mouth on the details layer (which has no
    // automatic outline pass), so it carries its own dark lower edge.
    details.fill_rect(cx + 2, cy + 7, cx + 11, cy + 7, OUTLINE);
    details.fill_rect(cx + 2, cy + 6, cx + 8, cy + 6, CIG);
    details.fill_rect(cx + 9, cy + 6, cx + 11, cy + 6, CIG_EMBER);
    details.set(cx + 8, cy + 5, OUTLINE);
    details.set(cx + 12, cy + 6, OUTLINE);
}

fn draw_head(canvas: &mut Canvas, details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Blond hair mass with shine and a soft shade side.
    canvas.fill_ellipse(cx, cy - 3, 11, 8, HAIR);
    canvas.fill_ellipse(cx - 4, cy - 6, 3, 2, HAIR_LIGHT);
    canvas.fill_ellipse(cx + 5, cy - 5, 2, 2, HAIR_SHADE);
    // Ears.
    canvas.fill_ellipse(cx - 10, cy + 2, 2, 3, SKIN);
    canvas.fill_ellipse(cx + 10, cy + 2, 2, 3, SKIN);
    canvas.set(cx - 10, cy + 3, SKIN_SHADOW);
    canvas.set(cx + 10, cy + 3, SKIN_SHADOW);
    // Face with light cheeks.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 5, 7, 4, SKIN_LIGHT);
    // Short symmetric fringe pieces on the temples and beside the ears.
    canvas.fill_triangle((cx - 10, cy - 5), (cx - 6, cy - 6), (cx - 9, cy + 1), HAIR);
    canvas.fill_triangle(
        (cx + 10, cy - 5),
        (cx + 6, cy - 6),
        (cx + 9, cy + 1),
        HAIR_SHADE,
    );
    canvas.fill_rect(cx - 11, cy - 2, cx - 10, cy + 4, HAIR);
    canvas.fill_rect(cx + 10, cy - 2, cx + 11, cy + 4, HAIR_SHADE);
    // Nose, blush and sweat drop.
    canvas.set(cx, cy + 3, SKIN_SHADOW);
    if face.blush {
        canvas.fill_rect(cx - 8, cy + 4, cx - 6, cy + 4, BLUSH);
        canvas.fill_rect(cx + 6, cy + 4, cx + 8, cy + 4, BLUSH);
    }
    if face.sweat {
        canvas.fill_rect(cx - 13, cy - 6, cx - 12, cy - 5, SWEAT);
        canvas.set(cx - 12, cy - 4, SWEAT);
    }
    draw_mouth(canvas, cx, cy, face.mouth);
    draw_face_details(details, cx, cy, face);
    if face.cig {
        draw_cigarette(details, cx, cy);
    }
}

fn draw_arm(canvas: &mut Canvas, shoulder: (i32, i32), elbow: (i32, i32), hand: (i32, i32)) {
    canvas.capsule_shaded(shoulder, elbow, 3, SUIT, SUIT_LIGHT, SUIT_DARK);
    canvas.capsule_shaded(elbow, hand, 2, SUIT, SUIT_LIGHT, SUIT_DARK);
}

fn draw_hand(canvas: &mut Canvas, pos: (i32, i32)) {
    canvas.fill_circle(pos.0, pos.1, 2, SKIN);
    canvas.set(pos.0 - 1, pos.1 - 1, SKIN_LIGHT);
    canvas.set(pos.0 + 1, pos.1 + 1, SKIN_SHADOW);
}

/// Both hands tucked into the trouser pockets of the suit.
fn draw_pockets(canvas: &mut Canvas, cx: i32, oy: i32) {
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_elbow = (cx - 11, 43 + oy);
    let l_cuff = (cx - 9, 48 + oy);
    let r_elbow = (cx + 11, 43 + oy);
    let r_cuff = (cx + 9, 48 + oy);
    draw_arm(canvas, l_sh, l_elbow, l_cuff);
    draw_arm(canvas, r_sh, r_elbow, r_cuff);
    canvas.fill_rect(cx - 11, 47 + oy, cx - 7, 47 + oy, SUIT_LIGHT);
    canvas.fill_rect(cx + 7, 47 + oy, cx + 11, 47 + oy, SUIT_LIGHT);
}

/// Full standing pose of Sanji: body centre, floor row, head bob, legs and
/// face. Bundled so `draw_core` stays readable.
#[derive(Clone, Copy)]
struct Pose {
    cx: i32,
    feet_y: i32,
    bob: i32,
    legs: [Leg; 2],
    face: Face,
}

impl Pose {
    fn new(cx: i32, feet_y: i32, bob: i32, legs: [Leg; 2], face: Face) -> Self {
        Self {
            cx,
            feet_y,
            bob,
            legs,
            face,
        }
    }
}

fn draw_core(canvas: &mut Canvas, details: &mut Canvas, pose: &Pose) {
    let oy = oy_of(pose.feet_y, pose.bob);
    draw_legs(canvas, pose.cx, pose.feet_y, oy, pose.legs);
    draw_hips(canvas, pose.cx, oy);
    draw_torso(canvas, pose.cx, oy);
    draw_head(
        canvas,
        details,
        pose.cx + pose.face.head_dx,
        BASE_HEAD_Y + oy + pose.face.head_dy,
        &pose.face,
    );
}

/// Standing on one leg with a custom kicking leg and torso lean.
#[derive(Clone, Copy)]
struct KickPose {
    cx: i32,
    feet_y: i32,
    bob: i32,
    lean: i32,
    support: Leg,
    hip: (i32, i32),
    foot: (i32, i32),
    face: Face,
}

fn draw_kick_core(canvas: &mut Canvas, details: &mut Canvas, kick: &KickPose) {
    let oy = oy_of(kick.feet_y, kick.bob);
    let bx = kick.cx + kick.lean;
    draw_legs(
        canvas,
        kick.cx,
        kick.feet_y,
        oy,
        [kick.support, Leg::stand()],
    );
    draw_hips(canvas, bx, oy);
    draw_torso(canvas, bx, oy);
    draw_kick_leg(canvas, kick.hip, kick.foot);
    draw_head(
        canvas,
        details,
        bx + kick.face.head_dx,
        BASE_HEAD_Y + oy + kick.face.head_dy,
        &kick.face,
    );
}

fn smoke_puff(canvas: &mut Canvas, x: i32, y: i32, radius: i32) {
    canvas.fill_circle(x, y, radius + 1, SMOKE_DIM);
    canvas.fill_circle(x, y, radius, SMOKE);
    if radius >= 2 {
        canvas.fill_circle(x, y, radius - 1, HIGHLIGHT);
    }
}

/// Tapered flame tongue rising from `base_y` (drawn after the outline pass so
/// the glow stays soft).
fn flame_tongue(canvas: &mut Canvas, x: i32, base_y: i32, width: i32, height: i32) {
    canvas.fill_circle(x, base_y, width, FLAME_RED);
    canvas.fill_triangle_peak(x, base_y - height, height, width, FLAME_RED);
    if width >= 2 {
        canvas.fill_circle(x, base_y, width - 1, FLAME);
        canvas.fill_triangle_peak(x, base_y - height + 2, height - 2, width - 1, FLAME);
        canvas.fill_circle(x, base_y, (width - 2).max(0), FLAME_HOT);
    } else {
        canvas.fill_circle(x, base_y, 0, FLAME_HOT);
    }
}

/// Fire sweeping along a kick: an inner hot core at the shoe plus a tapered
/// arc of flame trailing behind the leg.
fn draw_fire_arc(
    canvas: &mut Canvas,
    center: (i32, i32),
    radius: f64,
    start_deg: f64,
    end_deg: f64,
    width: i32,
) {
    let steps = 110;
    for step in 0..=steps {
        let t = step as f64 / steps as f64;
        let angle = (start_deg + (end_deg - start_deg) * t).to_radians();
        let x = (center.0 as f64 + radius * angle.cos()).round() as i32;
        let y = (center.1 as f64 + radius * angle.sin()).round() as i32;
        let taper = (1.0 - (2.0 * t - 1.0).abs()) * width as f64;
        let inner = taper.ceil() as i32;
        if inner <= 0 {
            continue;
        }
        canvas.fill_circle(x, y, inner + 1, FLAME_RED);
        canvas.fill_circle(x, y, inner, FLAME);
        if inner > 1 {
            canvas.fill_circle(x, y, inner - 1, FLAME_HOT);
        }
    }
}

fn fire_along_leg(canvas: &mut Canvas, hip: (i32, i32), foot: (i32, i32), phase: i32, width: i32) {
    let dx = (foot.0 - hip.0) as f64;
    let dy = (foot.1 - hip.1) as f64;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    // Perpendicular unit vector so the flames lick along one side of the leg.
    let (nx, ny) = (-dy / len, dx / len);
    let sign = if nx + ny >= 0.0 { 1.0 } else { -1.0 };
    let steps = 7;
    for step in 0..=steps {
        let t = step as f64 / steps as f64;
        let wobble = (((step + phase) % 3) - 1) as f64;
        let bx = hip.0 as f64 + dx * t + sign * nx * (width as f64 + wobble);
        let by = hip.1 as f64 + dy * t + sign * ny * (width as f64 + wobble);
        let radius = if step == steps { 2 } else { 1 };
        canvas.fill_circle(bx.round() as i32, by.round() as i32, radius + 1, FLAME_RED);
        canvas.fill_circle(bx.round() as i32, by.round() as i32, radius, FLAME);
        if step + 1 >= steps {
            canvas.fill_circle(bx.round() as i32, by.round() as i32, 1, FLAME_HOT);
        }
    }
    // Burning shoe: flames lick off the sole.
    canvas.fill_circle(foot.0, foot.1 + 3, 3, FLAME_RED);
    canvas.fill_circle(foot.0, foot.1 + 2, 2, FLAME);
    canvas.set(foot.0, foot.1 + 1, FLAME_HOT);
}

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let spec = match index % 3 {
        0 => (0, SanjiEyes::Open, 0),
        1 => (-1, SanjiEyes::Open, 0),
        _ => (0, SanjiEyes::Blink, 0),
    };
    let (bob, eyes, head_dx) = spec;
    let face = Face::new(eyes, SanjiMouth::Smirk)
        .cig(true)
        .head(head_dx, 0);
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::new(cx, feet_y, bob, [Leg::stand(), Leg::stand()], face),
    );
    let oy = oy_of(feet_y, bob);
    draw_pockets(&mut canvas, cx, oy);
    let head_y = BASE_HEAD_Y + oy;
    // The third frame is a blink; keep it distinct from frame 0.
    let puff = index as i32;
    finish_layered(
        canvas,
        None,
        Some((details, cx + face.head_dx)),
        move |canvas| {
            // Small smoke puffs drifting up from the cigarette ember.
            let ember_x = cx + 11;
            let ember_y = head_y + 7;
            match puff {
                0 => {
                    smoke_puff(canvas, ember_x + 2, ember_y - 4, 2);
                    smoke_puff(canvas, ember_x + 4, ember_y - 9, 1);
                }
                1 => {
                    smoke_puff(canvas, ember_x + 3, ember_y - 9, 2);
                    smoke_puff(canvas, ember_x + 6, ember_y - 15, 2);
                }
                _ => {
                    smoke_puff(canvas, ember_x + 4, ember_y - 13, 3);
                    smoke_puff(canvas, ember_x + 7, ember_y - 20, 2);
                    smoke_puff(canvas, ember_x + 2, ember_y - 21, 1);
                }
            }
        },
    )
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let (bob, legs, head_dy, mouth) = match phase % 4 {
        0 => (
            -1,
            [Leg::step(-2, 0), Leg::step(2, 2)],
            0,
            SanjiMouth::Smirk,
        ),
        1 => (0, [Leg::step(0, 2), Leg::step(0, 0)], 1, SanjiMouth::Calm),
        2 => (
            -1,
            [Leg::step(-2, 2), Leg::step(2, 0)],
            0,
            SanjiMouth::Smirk,
        ),
        _ => (0, [Leg::step(0, 0), Leg::step(0, 2)], 1, SanjiMouth::Calm),
    };
    let face = Face::new(SanjiEyes::Open, mouth).head(0, head_dy);
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::new(cx, feet_y, bob, legs, face),
    );
    let oy = oy_of(feet_y, bob);
    // Hands stay in the pockets while he strolls.
    draw_pockets(&mut canvas, cx, oy);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

fn diable_jambe(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    // (bob, lean, kick hip dx, kick foot dx, kick foot y, mouth)
    let (bob, lean, hip_dx, foot_dx, foot_y, mouth) = match index % 6 {
        0 => (2, 0, 4, 8, 58, SanjiMouth::Grit),
        1 => (0, -1, 4, 17, 55, SanjiMouth::Grit),
        2 => (-1, -2, 3, 24, 44, SanjiMouth::Shout),
        3 => (-1, -2, 3, 22, 27, SanjiMouth::Shout),
        4 => (-1, -3, 2, 18, 19, SanjiMouth::Shout),
        _ => (1, -1, 4, 15, 57, SanjiMouth::Grit),
    };
    let face = Face::new(SanjiEyes::Fierce, mouth);
    let bx = cx + lean;
    let oy = oy_of(feet_y, bob);
    let hip = (bx + hip_dx, 51 + oy.min(4));
    let foot = (bx + foot_dx, foot_y);
    draw_kick_core(
        &mut canvas,
        &mut details,
        &KickPose {
            cx,
            feet_y,
            bob,
            lean,
            support: Leg::step(-2, 0),
            hip,
            foot,
            face,
        },
    );
    let (l_sh, r_sh) = shoulders(bx, oy);
    // Balancing arms: one reaches back, the other guards forward.
    let l_elbow = (bx - 12, 42 + oy);
    let l_hand = (bx - 16, 38 + oy);
    let r_elbow = (bx + 12, 42 + oy);
    let r_hand = (bx + 15, 39 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_hand(&mut canvas, l_hand);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
    draw_hand(&mut canvas, r_hand);
    let anchor = bx + face.head_dx;
    let phase = index as i32;
    let center = (bx + 2, 43 + oy);
    finish_layered(canvas, None, Some((details, anchor)), move |canvas| {
        // Fire sweeps behind the kick; the burning leg is redrawn on top so it
        // stays readable against the glow.
        match index % 6 {
            0 => {
                // Ignition: flames start licking at the tucked foot.
                flame_tongue(canvas, foot.0 - 3, foot.1 + 2, 2, 5);
                flame_tongue(canvas, foot.0 + 3, foot.1 + 2, 2, 4);
            }
            1 => {
                draw_fire_arc(canvas, center, 18.0, 24.0, 60.0, 2);
                flame_tongue(canvas, foot.0, foot.1 + 2, 3, 6);
            }
            2 => {
                // Full horizontal kick: a bright fire crescent trails it.
                draw_fire_arc(canvas, center, 21.0, -25.0, 22.0, 3);
                draw_fire_arc(canvas, center, 15.0, -12.0, 16.0, 2);
            }
            3 => {
                draw_fire_arc(canvas, center, 23.0, -60.0, -14.0, 3);
                draw_fire_arc(canvas, center, 16.0, -46.0, -22.0, 2);
            }
            4 => {
                // Overhead kick: a burst of flame around the raised shoe.
                draw_fire_arc(canvas, foot, 7.0, -130.0, 110.0, 3);
                draw_fire_arc(canvas, center, 19.0, -42.0, -6.0, 3);
            }
            _ => {
                // Landing: the fire breaks into embers around the shoe.
                for step in 0..4 {
                    let ex = foot.0 + 2 + step * 2;
                    let ey = foot.1 - 2 - (step % 2) * 3;
                    canvas.fill_circle(ex, ey, 1, FLAME);
                    canvas.set(ex, ey, FLAME_HOT);
                }
                flame_tongue(canvas, foot.0, foot.1 + 2, 2, 5);
            }
        }
        fire_along_leg(canvas, hip, foot, phase, 3);
        draw_kick_leg(canvas, hip, foot);
        // Glowing ember under the burning shoe.
        canvas.fill_circle(foot.0, foot.1 + 3, 2, FLAME);
        canvas.set(foot.0, foot.1 + 3, FLAME_HOT);
        canvas.set(foot.0 - 1, foot.1 + 4, FLAME_HOT);
    })
}

fn draw_pan(canvas: &mut Canvas, center: (i32, i32)) {
    let (px, py) = center;
    // Handle running back to the hand on the lower left.
    canvas.capsule((px - 8, py + 2), (px - 9, py + 5), 1, PAN_DARK);
    canvas.set(px - 8, py + 3, PAN_LIGHT);
    // Steel bowl: bright rim, grey body and a dark underside.
    canvas.fill_ellipse(px, py, 8, 3, PAN);
    canvas.fill_rect(px - 6, py - 2, px + 6, py - 2, PAN_LIGHT);
    canvas.set(px + 7, py - 1, PAN_LIGHT);
    canvas.set(px - 7, py - 1, PAN_LIGHT);
    canvas.fill_ellipse(px, py + 2, 6, 1, PAN_DARK);
    // Inner well so the food looks like it sits in the pan.
    canvas.fill_ellipse(px, py, 5, 1, PAN_DARK);
    canvas.fill_ellipse(px, py, 4, 1, PAN);
}

fn draw_food(canvas: &mut Canvas, x: i32, y: i32, phase: usize) {
    match phase % 4 {
        0 => {
            // Omelette sitting in the pan.
            canvas.fill_ellipse(x, y, 4, 2, FOOD);
            canvas.fill_ellipse(x - 1, y, 2, 1, FOOD_DARK);
        }
        1 => {
            // Tumbling edge-on.
            canvas.fill_ellipse(x, y, 4, 3, FOOD);
            canvas.fill_ellipse(x + 1, y + 1, 2, 2, FOOD_DARK);
        }
        2 => {
            // Apex: rounded and bright.
            canvas.fill_ellipse(x, y, 4, 3, FOOD);
            canvas.fill_ellipse(x - 1, y - 1, 2, 1, FOOD_DARK);
        }
        _ => {
            // Falling back, tilted the other way.
            canvas.fill_ellipse(x, y, 3, 4, FOOD);
            canvas.fill_ellipse(x - 1, y - 1, 1, 2, FOOD_DARK);
        }
    }
}

fn cooking(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let bob = [0, -1, -1, 0, 0][index % 5];
    let eyes = match index % 5 {
        2 => SanjiEyes::Closed,
        _ => SanjiEyes::Open,
    };
    let face = Face::new(eyes, SanjiMouth::Smirk);
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::new(cx, feet_y, bob, [Leg::stand(), Leg::stand()], face),
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Left hand on the hip, right arm holding the frying pan.
    let l_elbow = (cx - 12, 43 + oy);
    let l_hand = (cx - 9, 47 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_hand(&mut canvas, l_hand);
    let pan_center = (cx + 19, 43 + oy);
    let r_elbow = (cx + 11, 42 + oy);
    let r_hand = (cx + 11, 47 + oy);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
    draw_pan(&mut canvas, pan_center);
    draw_hand(&mut canvas, r_hand);
    // The food flips out of the pan and lands back in it.
    let food_offset = match index % 5 {
        0 => (0, -2),
        1 => (1, -8),
        2 => (1, -15),
        3 => (-1, -10),
        _ => (0, -2),
    };
    let food = (pan_center.0 + food_offset.0, pan_center.1 + food_offset.1);
    let food_phase = match index % 5 {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        _ => 0,
    };
    draw_food(&mut canvas, food.0, food.1, food_phase);
    let pan_fire_y = pan_center.1 + 6;
    let pan_fire_x = pan_center.0 + 1;
    let phase = index as i32;
    finish_layered(
        canvas,
        None,
        Some((details, cx + face.head_dx)),
        move |canvas| {
            // Stove flames licking under the pan, flickering per frame.
            let heights = [5, 7, 6, 8, 5];
            for (tongue, offset) in [-4, 0, 4].iter().enumerate() {
                let wobble = ((phase + tongue as i32) % 3) - 1;
                flame_tongue(
                    canvas,
                    pan_fire_x + offset + wobble,
                    pan_fire_y,
                    2,
                    heights[(index + tongue) % 5],
                );
            }
            // Little sparks trailing the flipped food.
            match index % 5 {
                1 => {
                    canvas.set(food.0 - 3, food.1 + 4, FLAME_HOT);
                    canvas.set(food.0 + 3, food.1 + 5, FLAME);
                }
                2 => {
                    canvas.set(food.0 - 4, food.1 + 3, FLAME_HOT);
                    canvas.set(food.0 + 3, food.1 + 2, FLAME_HOT);
                    canvas.set(food.0, food.1 + 6, FLAME);
                }
                3 => {
                    canvas.set(food.0 - 3, food.1 + 2, FLAME);
                    canvas.set(food.0 + 4, food.1 + 4, FLAME_HOT);
                }
                _ => {}
            }
        },
    )
}

/// Wavy noodle legs for the love-struck dance (still touching the floor).
fn draw_noodle_leg(canvas: &mut Canvas, hip_x: i32, feet_y: i32, wave: i32) {
    let top = (hip_x, 54);
    let mid = (hip_x + wave, 57);
    let low = (hip_x - wave, 60);
    let foot = (hip_x, feet_y - 4);
    canvas.capsule_shaded(top, mid, 2, SUIT, SUIT_LIGHT, SUIT_DARK);
    canvas.capsule_shaded(mid, low, 2, SUIT, SUIT_LIGHT, SUIT_DARK);
    canvas.capsule_shaded(low, foot, 2, SUIT, SUIT_LIGHT, SUIT_DARK);
    draw_shoe(canvas, hip_x, feet_y);
}

fn love_struck(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let phase = index as i32;
    // (body dx, bob, wave, head dx)
    let spec = match index % 5 {
        0 => (0, 0, 2, 0),
        1 => (-2, -1, 3, -1),
        2 => (0, -2, 1, 0),
        3 => (2, -1, -3, 1),
        _ => (0, 0, -2, 0),
    };
    let (dx, bob, wave, head_dx) = spec;
    let bx = cx + dx;
    let oy = oy_of(feet_y, bob);
    // Legs wobble like noodles while the feet stay planted.
    draw_noodle_leg(&mut canvas, cx - 4, feet_y, wave);
    draw_noodle_leg(&mut canvas, cx + 4, feet_y, wave);
    draw_hips(&mut canvas, bx, oy);
    draw_torso(&mut canvas, bx, oy);
    let face = Face::new(SanjiEyes::Heart, SanjiMouth::Smile)
        .head(head_dx, 0)
        .blush(true);
    draw_head(
        &mut canvas,
        &mut details,
        bx + face.head_dx,
        BASE_HEAD_Y + oy,
        &face,
    );
    // Dreamy noodle arms curved up beside the head.
    let (l_sh, r_sh) = shoulders(bx, oy);
    let arm_sway = [-4, -1, 2, 1, -2][index % 5];
    let l_elbow = (bx - 14, 38 + oy + arm_sway / 2);
    let l_hand = (bx - 15 - arm_sway, 28 + oy);
    let r_elbow = (bx + 14, 38 + oy - arm_sway / 2);
    let r_hand = (bx + 15 + arm_sway, 29 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_hand(&mut canvas, l_hand);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
    draw_hand(&mut canvas, r_hand);
    let anchor = bx + face.head_dx;
    let head_y = BASE_HEAD_Y + oy;
    finish_layered(canvas, None, Some((details, anchor)), move |canvas| {
        // Floating pink hearts drifting up around him.
        let hearts = [
            (-13, -4, 1),
            (-7, -12, 2),
            (2, -15, 1),
            (10, -9, 2),
            (14, 0, 1),
        ];
        for (step, (hx, hy, size)) in hearts.iter().enumerate() {
            let rise = (phase * 2 + step as i32 * 3) % 12;
            let x = bx + hx + ((phase + step as i32) % 3) - 1;
            let y = head_y + hy - rise + 6;
            if y < 3 {
                continue;
            }
            draw_heart(canvas, x, y, *size);
        }
    })
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let (dx, bob, legs) = match index % 3 {
        0 => (-1, 0, [Leg::step(-2, 3), Leg::step(1, 2)]),
        1 => (0, -1, [Leg::step(-1, 2), Leg::step(1, 2)]),
        _ => (1, 0, [Leg::step(1, 2), Leg::step(-2, 3)]),
    };
    let mouth = match index % 3 {
        1 => SanjiMouth::Shout,
        _ => SanjiMouth::Frown,
    };
    let face = Face::new(SanjiEyes::Fierce, mouth).sweat(true);
    let bx = cx + dx;
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::new(bx, feet_y, bob, legs, face),
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(bx, oy);
    // Held up by the collar: arms raised and flailing.
    let wiggle = [0, 2, -1][index % 3];
    let l_elbow = (bx - 14, 30 + oy);
    let l_hand = (bx - 13 + wiggle, 15 + oy);
    let r_elbow = (bx + 14, 30 + oy);
    let r_hand = (bx + 13 - wiggle, 16 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_hand(&mut canvas, l_hand);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
    draw_hand(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, bx + face.head_dx)), |_| {})
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    // (bob, legs, left arm (elbow, hand), right arm (elbow, hand))
    let spec = match index % 3 {
        0 => (
            -4,
            [Leg::step(-4, 5), Leg::step(4, 1)],
            ((22, 28), (18, 17)),
            ((43, 41), (46, 43)),
        ),
        1 => (
            -5,
            [Leg::step(-3, 1), Leg::step(3, 5)],
            ((22, 41), (18, 43)),
            ((42, 28), (46, 17)),
        ),
        _ => (
            -1,
            [Leg::step(-5, 3), Leg::step(5, 3)],
            ((22, 33), (17, 24)),
            ((42, 33), (47, 24)),
        ),
    };
    let (bob, legs, l_arm, r_arm) = spec;
    let face = Face::new(SanjiEyes::Wide, SanjiMouth::Shout).sweat(true);
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::new(cx, feet_y, bob, legs, face),
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_elbow = (l_arm.0 .0, l_arm.0 .1 + oy);
    let l_hand = (l_arm.1 .0, l_arm.1 .1 + oy);
    let r_elbow = (r_arm.0 .0, r_arm.0 .1 + oy);
    let r_hand = (r_arm.1 .0, r_arm.1 .1 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_hand(&mut canvas, l_hand);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
    draw_hand(&mut canvas, r_hand);
    let phase = index as i32;
    finish_layered(
        canvas,
        None,
        Some((details, cx + face.head_dx)),
        move |canvas| {
            // Speed lines whipping upward past the falling suit.
            for step in 0..3 {
                let x = 20 + step * 11 + (phase % 2) * 2;
                let y = 12 + step * 5 + phase * 2;
                canvas.fill_rect(x, y, x, y + 5, SPEED);
                canvas.fill_rect(x + 1, y + 7, x + 1, y + 10, SPEED);
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNED: [(BehaviorState, usize); 7] = [
        (BehaviorState::Idle, 3),
        (BehaviorState::Walk, 4),
        (BehaviorState::DiableJambe, 6),
        (BehaviorState::Cooking, 5),
        (BehaviorState::LoveStruck, 5),
        (BehaviorState::Dragged, 3),
        (BehaviorState::Falling, 3),
    ];

    fn pixels_of(sprite: &Sprite, color: Rgba) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for y in 0..sprite.height() {
            for x in 0..sprite.width() {
                if sprite.pixel(x, y) == color {
                    out.push((x, y));
                }
            }
        }
        out
    }

    #[test]
    fn every_owned_state_has_its_declared_frame_count_and_size() {
        for (state, count) in OWNED {
            let frames = frames(state);
            assert_eq!(frames.len(), count, "{state:?}");
            for frame in &frames {
                assert_eq!((frame.width(), frame.height()), (64, 64), "{state:?}");
            }
        }
        for state in [
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::FoxFire,
            BehaviorState::Pout,
        ] {
            assert!(frames(state).is_empty(), "{state:?} is not a Sanji state");
        }
    }

    #[test]
    fn every_state_animates_with_distinct_frames() {
        for (state, _) in OWNED {
            let frames = frames(state);
            for first in 0..frames.len() {
                for second in (first + 1)..frames.len() {
                    assert_ne!(
                        frames[first], frames[second],
                        "{state:?} frames {first} and {second} must differ"
                    );
                }
            }
        }
    }

    #[test]
    fn outline_pixels_only_sit_on_the_silhouette() {
        // Soft glow effects (smoke, flames, hearts, speed lines) are painted over
        // the finished silhouette, so they may border its outline; the body art
        // itself must never carry a dark outline pixel away from the edge.
        let soft = [
            FLAME,
            FLAME_HOT,
            FLAME_RED,
            SMOKE,
            SMOKE_DIM,
            HEART,
            HEART_LIGHT,
            SPEED,
        ];
        for (state, _) in OWNED {
            for (index, frame) in frames(state).iter().enumerate() {
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        if frame.base_pixel(x, y) != OUTLINE {
                            continue;
                        }
                        let mut touches_transparent = false;
                        for dy in -1i32..=1 {
                            for dx in -1i32..=1 {
                                if dx == 0 && dy == 0 {
                                    continue;
                                }
                                let nx = x as i32 + dx;
                                let ny = y as i32 + dy;
                                let pixel = frame.base_pixel(nx as u32, ny as u32);
                                if pixel.a == 0 || pixel == OUTLINE || soft.contains(&pixel) {
                                    touches_transparent = true;
                                }
                            }
                        }
                        assert!(
                            touches_transparent,
                            "{state:?} frame {index}: outline pixel ({x},{y}) is buried inside the body"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn covered_eye_stays_on_the_same_anatomical_side_when_flipped() {
        for (state, _) in OWNED {
            for (index, frame) in frames(state).iter().enumerate() {
                let anchor = frame.detail_anchor().unwrap_or_else(|| {
                    panic!("{state:?} frame {index} needs a details layer for the face")
                });
                let mut fringe = Vec::new();
                let mut brow = Vec::new();
                let mut visible_eye = Vec::new();
                let mut covered_lash = Vec::new();
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        let pixel = frame.detail_pixel(x, y);
                        if pixel.a == 0 {
                            continue;
                        }
                        let dx = x as i32 - anchor;
                        if pixel == HAIR || pixel == HAIR_SHADE || pixel == HAIR_LIGHT {
                            fringe.push(dx);
                        } else if pixel == BROW {
                            brow.push(dx);
                        } else if pixel == EYE {
                            visible_eye.push(dx);
                        } else if pixel == LASH {
                            covered_lash.push(dx);
                        }
                    }
                }
                assert!(
                    !fringe.is_empty() && fringe.iter().all(|&dx| dx > 0),
                    "{state:?} frame {index}: the long fringe must cover the viewer-right eye: {fringe:?}"
                );
                assert!(
                    !brow.is_empty() && brow.iter().all(|&dx| dx < 0),
                    "{state:?} frame {index}: the curly eyebrow belongs to the open eye side: {brow:?}"
                );
                assert!(
                    visible_eye.iter().all(|&dx| dx < 0),
                    "{state:?} frame {index}: open eye pixels leaked onto the covered side: {visible_eye:?}"
                );
                if state != BehaviorState::LoveStruck {
                    assert!(
                        visible_eye.len() >= 4,
                        "{state:?} frame {index} needs its visible eye"
                    );
                    assert!(
                        !covered_lash.is_empty() && covered_lash.iter().all(|&dx| dx > 0),
                        "{state:?} frame {index}: the covered eye lash must stay under the fringe"
                    );
                }
                // Facing left mirrors the body but the fringe, brow and eye keep
                // their side relative to the face centre.
                let flipped = frame.flip_horizontal();
                let flipped_anchor = flipped.detail_anchor().expect("flipped details layer");
                assert_eq!(flipped_anchor, frame.width() as i32 - 1 - anchor);
                let collect = |sprite: &Sprite, anchor: i32| {
                    let mut pixels = Vec::new();
                    for y in 0..sprite.height() {
                        for x in 0..sprite.width() {
                            let pixel = sprite.detail_pixel(x, y);
                            if pixel.a != 0 {
                                pixels.push((x as i32 - anchor, y, pixel));
                            }
                        }
                    }
                    pixels
                };
                assert_eq!(
                    collect(&flipped, flipped_anchor),
                    collect(frame, anchor),
                    "{state:?} frame {index}: details must keep their anatomical side when facing left"
                );
                assert_eq!(flipped.flip_horizontal(), *frame);
            }
        }
    }

    #[test]
    fn grounded_states_keep_a_foot_on_the_bottom_row() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::DiableJambe,
            BehaviorState::Cooking,
            BehaviorState::LoveStruck,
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
    fn signature_props_read_in_each_state() {
        for (index, frame) in frames(BehaviorState::Idle).iter().enumerate() {
            assert!(
                pixels_of(frame, SMOKE).len() >= 6,
                "Idle frame {index} needs drifting smoke puffs"
            );
            assert!(
                pixels_of(frame, CIG).len() >= 2,
                "Idle frame {index} needs the cigarette in his mouth"
            );
        }
        for (index, frame) in frames(BehaviorState::Walk).iter().enumerate() {
            // Hands are tucked into the pockets: no bare hand skin below the neck.
            for y in 40..frame.height() {
                for x in 0..frame.width() {
                    assert_ne!(
                        frame.pixel(x, y),
                        SKIN,
                        "Walk frame {index}: bare hand skin at ({x},{y}) must stay in the pockets"
                    );
                }
            }
        }
        for (index, frame) in frames(BehaviorState::DiableJambe).iter().enumerate() {
            let flames = pixels_of(frame, FLAME).len()
                + pixels_of(frame, FLAME_HOT).len()
                + pixels_of(frame, FLAME_RED).len();
            assert!(
                flames >= 40,
                "DiableJambe frame {index} needs strong flames, got {flames}"
            );
        }
        for (index, frame) in frames(BehaviorState::Cooking).iter().enumerate() {
            assert!(
                pixels_of(frame, PAN).len() >= 20,
                "Cooking frame {index} needs the frying pan"
            );
            let flames = pixels_of(frame, FLAME).len() + pixels_of(frame, FLAME_HOT).len();
            assert!(
                flames >= 10,
                "Cooking frame {index} needs stove flames, got {flames}"
            );
            assert!(
                pixels_of(frame, FOOD).len() >= 8,
                "Cooking frame {index} needs the food being flipped"
            );
        }
        for (index, frame) in frames(BehaviorState::LoveStruck).iter().enumerate() {
            assert!(
                pixels_of(frame, HEART).len() >= 24,
                "LoveStruck frame {index} needs heart eyes and floating hearts"
            );
        }
    }
}
