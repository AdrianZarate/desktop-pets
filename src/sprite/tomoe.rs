//! Tomoe (Kamisama Hajimemashita) chibi pixel art.
//!
//! Contract:
//! - States and frame counts: Idle 3, Walk 4, FoxFire 6, SweepShrine 5,
//!   Pout 5, Dragged 3, Falling 3. `frames` returns `Vec::new()` for any state
//!   Tomoe does not own (he never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; Pout frames are 64x80 to leave
//!   headroom for the speech bubble, and `frame_origin` bottom-anchors taller
//!   frames on the base box.
//! - Anchoring: feet on the bottom row for Idle, Walk, FoxFire, SweepShrine
//!   and Pout; Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Pout's "¡Hmph!" speech bubble MUST live on
//!   the overlay canvas (`Some(bubble)`) so facing left never mirrors the
//!   text. Asymmetric details (the gold hair pin, fox eyes and markings) go on
//!   the details canvas with the face-centre anchor so they keep their side
//!   when flipped.
//! - Colours: long silver-white hair, fox ears, fluffy fox tail, dark
//!   kimono/hakama, blue-violet kitsunebi. Every frame needs transparent
//!   corners and >= 100 opaque pixels.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(255, 226, 204, 255);
const SKIN_SHADOW: Rgba = Rgba::new(214, 178, 152, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 242, 230, 255);
const HAIR: Rgba = Rgba::new(230, 232, 244, 255);
const HAIR_SHADE: Rgba = Rgba::new(176, 180, 204, 255);
const HAIR_LIGHT: Rgba = Rgba::new(252, 252, 255, 255);
const KIMONO: Rgba = Rgba::new(58, 46, 88, 255);
const KIMONO_LIGHT: Rgba = Rgba::new(96, 80, 136, 255);
const KIMONO_DARK: Rgba = Rgba::new(38, 30, 60, 255);
const HAKAMA: Rgba = Rgba::new(132, 120, 168, 255);
const HAKAMA_LIGHT: Rgba = Rgba::new(172, 162, 200, 255);
const HAKAMA_DARK: Rgba = Rgba::new(94, 84, 126, 255);
const OBI: Rgba = Rgba::new(214, 166, 84, 255);
const OBI_DARK: Rgba = Rgba::new(166, 120, 56, 255);
const OBI_LIGHT: Rgba = Rgba::new(246, 208, 132, 255);
const COLLAR: Rgba = Rgba::new(246, 246, 252, 255);
const TAIL: Rgba = Rgba::new(244, 244, 252, 255);
const TAIL_SHADE: Rgba = Rgba::new(204, 208, 228, 255);
const EAR_INNER: Rgba = Rgba::new(255, 176, 196, 255);
const IRIS: Rgba = Rgba::new(238, 184, 68, 255);
const IRIS_DARK: Rgba = Rgba::new(170, 116, 36, 255);
const MARK: Rgba = Rgba::new(148, 110, 208, 255);
const ORNAMENT: Rgba = Rgba::new(250, 214, 120, 255);
const ORNAMENT_DARK: Rgba = Rgba::new(196, 152, 68, 255);
const FOXFIRE: Rgba = Rgba::new(120, 160, 255, 255);
const FOXFIRE_CORE: Rgba = Rgba::new(196, 184, 255, 255);
const FOXFIRE_DEEP: Rgba = Rgba::new(92, 110, 224, 255);
const BROOM: Rgba = Rgba::new(166, 120, 74, 255);
const BROOM_LIGHT: Rgba = Rgba::new(198, 152, 100, 255);
const BRISTLE: Rgba = Rgba::new(226, 196, 120, 255);
const BRISTLE_DARK: Rgba = Rgba::new(184, 150, 86, 255);
const LEAF: Rgba = Rgba::new(120, 170, 90, 255);
const LEAF_DARK: Rgba = Rgba::new(84, 132, 66, 255);
const LEAF_GOLD: Rgba = Rgba::new(228, 162, 72, 255);
const MOUTH: Rgba = Rgba::new(160, 84, 92, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(126, 58, 68, 255);
const BLUSH: Rgba = Rgba::new(255, 176, 168, 255);
const SWEAT: Rgba = Rgba::new(150, 210, 240, 255);
const TEETH: Rgba = Rgba::new(255, 250, 244, 255);
const WIND: Rgba = Rgba::new(212, 220, 240, 255);

const BASE_FEET_Y: i32 = 63;
const BASE_HEAD_Y: i32 = 26;
const POUT_HEIGHT: u32 = 80;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::FoxFire => (0..6).map(fox_fire).collect(),
        BehaviorState::SweepShrine => (0..5).map(sweep_shrine).collect(),
        BehaviorState::Pout => (0..5).map(pout).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TomoeEyes {
    Open,
    Blink,
    Sharp,
    Closed,
    Away,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TomoeMouth {
    Smile,
    Smirk,
    Frown,
    Shout,
    Pout,
    Open,
}

#[derive(Clone, Copy)]
struct Face {
    eyes: TomoeEyes,
    mouth: TomoeMouth,
    look: i32,
    head_dx: i32,
    head_dy: i32,
    puff: i32,
    blush: bool,
    sweat: bool,
}

impl Face {
    fn new(eyes: TomoeEyes, mouth: TomoeMouth) -> Self {
        Self {
            eyes,
            mouth,
            look: 0,
            head_dx: 0,
            head_dy: 0,
            puff: 0,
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

    fn look(self, look: i32) -> Self {
        Self { look, ..self }
    }

    fn puff(self, puff: i32) -> Self {
        Self { puff, ..self }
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

/// Big fluffy white fox tail curling up behind the body; `sway` and `lift` move
/// the plume so the tail swishes between frames.
fn draw_tail(canvas: &mut Canvas, cx: i32, oy: i32, sway: i32, lift: i32) {
    let puffs = [
        (cx - 7, 51 + oy, 5),
        (cx - 12, 47 + oy, 6),
        (cx - 15 - sway, 41 + oy, 6),
        (cx - 16 - sway * 2, 34 + oy - lift, 5),
        (cx - 13 - sway * 3, 28 + oy - lift * 2, 3),
    ];
    for &(x, y, r) in &puffs {
        canvas.fill_circle(x, y, r, TAIL);
    }
    // Shaded underside so the plume has volume.
    for &(x, y, r) in &puffs {
        if r >= 4 {
            canvas.fill_circle(x + 2, y + 2, r - 2, TAIL_SHADE);
        }
    }
    canvas.fill_circle(puffs[2].0 - 2, puffs[2].1 - 2, 2, HAIR_LIGHT);
    canvas.fill_circle(puffs[3].0 - 1, puffs[3].1 - 1, 1, HAIR_LIGHT);
    // Pointed tip flicking up and away from the body.
    let (tx, ty, _) = puffs[4];
    canvas.fill_triangle((tx + 2, ty + 3), (tx - 2, ty + 4), (tx - 5, ty - 3), TAIL);
    canvas.set(tx - 2, ty - 2, TAIL_SHADE);
    canvas.set(tx - 1, ty + 3, TAIL_SHADE);
}

/// Long silver hair falling behind the shoulders down to the waist. The inner
/// part runs under the torso so the lock never leaves a thin gap beside the
/// face.
fn draw_back_hair(canvas: &mut Canvas, cx: i32, oy: i32, sway: i32) {
    let top = 24 + oy;
    let mid = 40 + oy;
    let bottom = 51 + oy;
    // Upper part stays glued to the head; the lower lengths sway.
    // The inner part runs under the torso/face so a turned head never leaves a
    // thin dark gap beside the locks; only the outer sliver stays visible.
    canvas.fill_rect(cx - 14, top, cx - 2, mid, HAIR);
    canvas.fill_rect(cx - 14 + sway, mid + 1, cx - 2 + sway, bottom, HAIR);
    canvas.fill_rect(cx + 2, top, cx + 14, mid, HAIR_SHADE);
    canvas.fill_rect(cx + 2 + sway, mid + 1, cx + 14 + sway, bottom, HAIR_SHADE);
    // Light strand on the visible outer part of the left lock.
    canvas.fill_rect(cx - 12, top, cx - 11, mid, HAIR_LIGHT);
    // Pointed tips below the waist.
    canvas.fill_triangle(
        (cx - 14 + sway, bottom),
        (cx - 8 + sway, bottom),
        (cx - 11 + sway, bottom + 4),
        HAIR,
    );
    canvas.fill_triangle(
        (cx + 8 + sway, bottom),
        (cx + 14 + sway, bottom),
        (cx + 11 + sway, bottom + 4),
        HAIR_SHADE,
    );
}

fn draw_ears(canvas: &mut Canvas, cx: i32, cy: i32) {
    for side in [-1, 1] {
        let bx = cx + side * 8;
        let peak = (cx + side * 10, cy - 18);
        canvas.fill_triangle((bx - 6, cy - 5), (bx + 5, cy - 7), peak, HAIR);
        // Shaded outer edge and dark tip.
        canvas.fill_triangle(
            (bx + side * 3, cy - 7),
            peak,
            (bx + side * 6, cy - 4),
            HAIR_SHADE,
        );
        canvas.set(peak.0, peak.1, HAIR_SHADE);
        // Pink inner ear.
        canvas.fill_triangle(
            (bx - 3, cy - 7),
            (bx + 2, cy - 8),
            (cx + side * 9, cy - 14),
            EAR_INNER,
        );
    }
}

/// White tabi sock with a dark wooden geta sole.
fn draw_tabi(canvas: &mut Canvas, foot_x: i32, bottom_y: i32) {
    canvas.fill_rect(foot_x - 3, bottom_y - 3, foot_x + 2, bottom_y - 1, COLLAR);
    canvas.fill_rect(foot_x - 3, bottom_y, foot_x + 3, bottom_y, KIMONO_DARK);
    canvas.set(foot_x + 3, bottom_y - 1, KIMONO_DARK);
    canvas.set(foot_x - 1, bottom_y - 1, HAIR_SHADE);
    canvas.set(foot_x - 2, bottom_y - 3, HAIR_LIGHT);
}

fn draw_hakama(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    // Waist block that splits into two wide pleated hakama legs.
    let top = 51 + oy;
    canvas.fill_rect(cx - 8, top, cx + 8, top + 2, HAKAMA);
    canvas.fill_rect(cx - 8, top, cx + 8, top, HAKAMA_DARK);
    for pleat in [-4, 0, 4] {
        canvas.fill_rect(cx + pleat, top + 1, cx + pleat, top + 2, HAKAMA_DARK);
    }
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip = (cx + side * 5, 54 + oy);
        let foot_x = cx + side * 5 + leg.foot_dx;
        let bottom = feet_y - leg.lift;
        canvas.capsule_shaded(
            hip,
            (foot_x, bottom - 3),
            3,
            HAKAMA,
            HAKAMA_LIGHT,
            HAKAMA_DARK,
        );
        canvas.capsule(hip, (foot_x, bottom - 4), 0, HAKAMA_DARK);
        canvas.set(hip.0 - 1, 56 + oy, HAKAMA_LIGHT);
        draw_tabi(canvas, foot_x, bottom);
    }
}

fn draw_kimono(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 37 + oy;
    let bottom = 50 + oy;
    // Neck.
    canvas.fill_rect(cx - 2, top - 3, cx + 2, top, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 3, cx + 1, top - 1, SKIN);
    // Dark kimono with shoulder rows that widen one pixel at a time.
    for (step, half) in [5, 6, 7, 8].iter().enumerate() {
        let y = top - 3 + step as i32;
        canvas.fill_rect(cx - half, y, cx + half, y, KIMONO);
    }
    canvas.fill_rect(cx - 9, top + 1, cx + 9, top + 2, KIMONO);
    canvas.fill_ellipse(cx, top + 5, 8, 4, KIMONO);
    canvas.fill_rect(cx - 8, top + 2, cx + 8, bottom, KIMONO);
    // Shading: dark right flank, light left shoulder.
    canvas.fill_rect(cx + 6, top + 3, cx + 8, bottom - 4, KIMONO_DARK);
    canvas.fill_rect(cx - 8, top + 2, cx - 7, top + 5, KIMONO_LIGHT);
    // Open neck framed by crossing white collar bands.
    canvas.fill_triangle((cx - 4, top - 1), (cx + 4, top - 1), (cx, top + 5), SKIN);
    canvas.set(cx, top + 3, SKIN_SHADOW);
    canvas.capsule((cx - 5, top - 1), (cx, top + 5), 1, COLLAR);
    canvas.capsule((cx + 5, top - 1), (cx + 1, top + 5), 1, COLLAR);
    canvas.set(cx + 1, top + 3, HAIR_SHADE);
    // Gold obi sash with a highlight and a dark lower edge.
    canvas.fill_rect(cx - 8, bottom - 3, cx + 8, bottom, OBI);
    canvas.fill_rect(cx - 8, bottom, cx + 8, bottom, OBI_DARK);
    canvas.fill_rect(cx - 6, bottom - 3, cx - 4, bottom - 3, OBI_LIGHT);
    canvas.fill_rect(cx - 2, bottom - 2, cx - 1, bottom - 1, OBI_DARK);
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: TomoeMouth) {
    let my = cy + 6;
    match mouth {
        TomoeMouth::Smile => {
            canvas.fill_rect(cx - 1, my, cx + 1, my, EYE);
            canvas.set(cx - 2, my - 1, EYE);
            canvas.set(cx + 2, my - 1, EYE);
        }
        TomoeMouth::Smirk => {
            canvas.fill_rect(cx - 1, my, cx + 2, my, EYE);
            canvas.set(cx + 3, my - 1, EYE);
        }
        TomoeMouth::Frown => {
            canvas.fill_rect(cx - 1, my + 1, cx + 1, my + 1, EYE);
            canvas.set(cx - 2, my, EYE);
            canvas.set(cx + 2, my, EYE);
        }
        TomoeMouth::Shout => {
            canvas.fill_ellipse(cx, my, 3, 3, EYE);
            canvas.fill_ellipse(cx, my + 1, 2, 2, MOUTH_INSIDE);
            canvas.set(cx, my - 2, TEETH);
        }
        TomoeMouth::Pout => {
            // Small pursed pout.
            canvas.fill_rect(cx - 1, my, cx + 1, my, MOUTH);
            canvas.set(cx + 2, my - 1, MOUTH);
            canvas.set(cx + 1, my + 1, MOUTH_INSIDE);
        }
        TomoeMouth::Open => {
            canvas.fill_ellipse(cx, my, 2, 2, EYE);
            canvas.set(cx, my, MOUTH_INSIDE);
        }
    }
}

/// Fox eyes and violet markings. Drawn on the post-flip details layer together
/// with the gold hair pin so they stay put when the character faces left.
fn draw_face_details(details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let look = face.look;
    for side in [-1, 1] {
        let ex = cx + side * 4;
        match face.eyes {
            TomoeEyes::Open | TomoeEyes::Sharp | TomoeEyes::Away => {
                details.fill_ellipse(ex, cy, 3, 2, TEETH);
                details.fill_rect(ex - 1 + look, cy - 1, ex + 1 + look, cy + 1, IRIS);
                details.fill_rect(ex + look, cy - 1, ex + look, cy + 1, EYE);
                details.set(ex - 1 + look, cy - 1, HIGHLIGHT);
                details.set(ex + 1 + look, cy + 1, IRIS_DARK);
                // Sharp fox eyeliner at the outer corner.
                details.set(ex + side * 3, cy - 2, EYE);
                details.set(ex + side * 4, cy - 3, EYE);
                if face.eyes == TomoeEyes::Sharp {
                    details.set(ex + side * 2, cy - 2, EYE);
                    details.set(ex - side * 2, cy - 2, EYE);
                }
            }
            TomoeEyes::Blink => {
                details.fill_rect(ex - 3, cy + 1, ex + 3, cy + 1, EYE);
                details.set(ex - 4, cy, EYE);
                details.set(ex + 4, cy, EYE);
                details.set(ex + side * 4, cy - 3, EYE);
            }
            TomoeEyes::Closed => {
                details.set(ex - 3, cy + 1, EYE);
                details.set(ex - 2, cy, EYE);
                details.set(ex - 1, cy - 1, EYE);
                details.set(ex, cy - 1, EYE);
                details.set(ex + 1, cy - 1, EYE);
                details.set(ex + 2, cy, EYE);
                details.set(ex + 3, cy + 1, EYE);
                details.set(ex + side * 4, cy - 3, EYE);
            }
        }
        // Violet eye markings under the outer corners.
        details.set(ex + side * 3, cy + 2, MARK);
        details.set(ex + side * 4, cy + 3, MARK);
    }
    // Gold hair pin on the left lock (viewer-left side).
    details.fill_rect(cx - 13, cy + 1, cx - 10, cy + 1, ORNAMENT);
    details.fill_rect(cx - 14, cy, cx - 14, cy + 2, ORNAMENT_DARK);
    details.set(cx - 12, cy, ORNAMENT_DARK);
    details.set(cx - 11, cy + 2, ORNAMENT_DARK);
    details.set(cx - 9, cy, ORNAMENT);
}

fn draw_head(canvas: &mut Canvas, details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    draw_ears(canvas, cx, cy);
    // Silver hair mass with a shine and a shaded side.
    canvas.fill_ellipse(cx, cy - 3, 11, 8, HAIR);
    canvas.fill_ellipse(cx - 4, cy - 6, 3, 2, HAIR_LIGHT);
    canvas.fill_ellipse(cx + 5, cy - 5, 2, 2, HAIR_SHADE);
    // Face with light cheeks.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 5, 7, 4, SKIN_LIGHT);
    // Side locks framing the cheeks.
    canvas.fill_rect(cx - 11, cy - 3, cx - 9, cy + 8, HAIR);
    canvas.fill_rect(cx + 9, cy - 3, cx + 11, cy + 8, HAIR_SHADE);
    canvas.fill_rect(cx - 10, cy + 6, cx - 10, cy + 8, HAIR_SHADE);
    canvas.set(cx + 10, cy + 7, HAIR);
    // Pointed fringe over the forehead.
    canvas.fill_triangle((cx - 9, cy - 6), (cx - 3, cy - 7), (cx - 6, cy - 2), HAIR);
    canvas.fill_triangle((cx - 2, cy - 7), (cx + 3, cy - 7), (cx, cy - 3), HAIR_LIGHT);
    canvas.fill_triangle(
        (cx + 3, cy - 7),
        (cx + 9, cy - 6),
        (cx + 6, cy - 2),
        HAIR_SHADE,
    );
    // Nose.
    canvas.set(cx, cy + 3, SKIN_SHADOW);
    if face.blush {
        canvas.fill_rect(cx - 8, cy + 4, cx - 6, cy + 4, BLUSH);
        canvas.fill_rect(cx + 6, cy + 4, cx + 8, cy + 4, BLUSH);
    }
    // Puffed cheeks while pouting (kept clear of the mouth).
    if face.puff > 0 {
        for side in [-1, 1] {
            let px = cx + side * (5 + face.puff);
            let radius = 1 + face.puff;
            canvas.fill_circle(px, cy + 6, radius, SKIN_LIGHT);
            canvas.set(px + side * radius, cy + 6, SKIN_SHADOW);
            canvas.set(px, cy + 6 + radius, SKIN_SHADOW);
        }
    }
    if face.sweat {
        canvas.fill_rect(cx - 13, cy - 6, cx - 12, cy - 5, SWEAT);
        canvas.set(cx - 12, cy - 4, SWEAT);
    }
    draw_mouth(canvas, cx, cy, face.mouth);
    draw_face_details(details, cx, cy, face);
}

fn draw_hand(canvas: &mut Canvas, pos: (i32, i32)) {
    canvas.fill_circle(pos.0, pos.1, 2, SKIN);
    canvas.set(pos.0 - 1, pos.1 - 1, SKIN_LIGHT);
    canvas.set(pos.0 + 1, pos.1 + 1, SKIN_SHADOW);
}

fn draw_sleeve(canvas: &mut Canvas, shoulder: (i32, i32), elbow: (i32, i32), cuff: (i32, i32)) {
    canvas.capsule_shaded(shoulder, elbow, 3, KIMONO, KIMONO_LIGHT, KIMONO_DARK);
    // Wide bell sleeve hanging off the forearm.
    canvas.capsule_shaded(elbow, cuff, 4, KIMONO, KIMONO_LIGHT, KIMONO_DARK);
}

/// Both hands tucked into the wide sleeves held together in front of the chest.
fn draw_tucked_sleeves(canvas: &mut Canvas, bx: i32, oy: i32) {
    let (l_sh, r_sh) = shoulders(bx, oy);
    let l_elbow = (bx - 10, 42 + oy);
    let l_cuff = (bx - 2, 45 + oy);
    let r_elbow = (bx + 10, 42 + oy);
    let r_cuff = (bx + 2, 45 + oy);
    draw_sleeve(canvas, l_sh, l_elbow, l_cuff);
    draw_sleeve(canvas, r_sh, r_elbow, r_cuff);
    // White cuff edge peeking where the sleeves meet.
    canvas.fill_rect(bx - 1, 42 + oy, bx + 1, 42 + oy, COLLAR);
    // Sleeve fold shadow.
    canvas.fill_rect(bx - 7, 46 + oy, bx - 3, 46 + oy, KIMONO_DARK);
    canvas.fill_rect(bx + 3, 46 + oy, bx + 7, 46 + oy, KIMONO_DARK);
}

/// Full standing pose of Tomoe: body centre, floor row, bob, legs, tail swish,
/// hair sway and face. Bundled so `draw_core` stays readable.
#[derive(Clone, Copy)]
struct Pose {
    cx: i32,
    feet_y: i32,
    bob: i32,
    legs: [Leg; 2],
    tail_sway: i32,
    tail_lift: i32,
    hair_sway: i32,
    face: Face,
}

impl Pose {
    fn stand(cx: i32, feet_y: i32, bob: i32, legs: [Leg; 2], face: Face) -> Self {
        Self {
            cx,
            feet_y,
            bob,
            legs,
            tail_sway: 0,
            tail_lift: 0,
            hair_sway: 0,
            face,
        }
    }

    fn tail(self, sway: i32, lift: i32) -> Self {
        Self {
            tail_sway: sway,
            tail_lift: lift,
            ..self
        }
    }

    fn hair(self, sway: i32) -> Self {
        Self {
            hair_sway: sway,
            ..self
        }
    }
}

fn draw_core(canvas: &mut Canvas, details: &mut Canvas, pose: &Pose) {
    let oy = oy_of(pose.feet_y, pose.bob);
    draw_tail(canvas, pose.cx, oy, pose.tail_sway, pose.tail_lift);
    draw_back_hair(canvas, pose.cx, oy, pose.hair_sway);
    draw_hakama(canvas, pose.cx, pose.feet_y, oy, pose.legs);
    draw_kimono(canvas, pose.cx, oy);
    draw_head(
        canvas,
        details,
        pose.cx + pose.face.head_dx,
        BASE_HEAD_Y + oy + pose.face.head_dy,
        &pose.face,
    );
}

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    // (bob, tail sway, tail lift, head dx, eyes)
    let spec = match index % 3 {
        0 => (0, 0, 0, 0, TomoeEyes::Open),
        1 => (-1, 1, 1, 0, TomoeEyes::Open),
        _ => (0, -1, 0, 1, TomoeEyes::Blink),
    };
    let (bob, sway, lift, head_dx, eyes) = spec;
    let face = Face::new(eyes, TomoeMouth::Smile).head(head_dx, 0);
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::stand(cx, feet_y, bob, [Leg::stand(), Leg::stand()], face)
            .tail(sway, lift)
            .hair(sway),
    );
    let oy = oy_of(feet_y, bob);
    draw_tucked_sleeves(&mut canvas, cx, oy);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    // (bob, legs, head dy, tail sway, sleeve swing)
    let (bob, legs, head_dy, sway, swing) = match phase % 4 {
        0 => (-1, [Leg::step(-2, 0), Leg::step(2, 2)], 0, 0, 3),
        1 => (0, [Leg::step(0, 2), Leg::step(0, 0)], 1, 1, 0),
        2 => (-1, [Leg::step(-2, 2), Leg::step(2, 0)], 0, 0, -3),
        _ => (0, [Leg::step(0, 0), Leg::step(0, 2)], 1, -1, 0),
    };
    let face = Face::new(TomoeEyes::Open, TomoeMouth::Smile).head(0, head_dy);
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::stand(cx, feet_y, bob, legs, face)
            .tail(sway, 0)
            .hair(sway),
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Wide sleeves swing opposite each other, hands tucked inside.
    draw_sleeve(
        &mut canvas,
        l_sh,
        (cx - 11, 42 + oy),
        (cx - 11 + swing, 47 + oy),
    );
    draw_sleeve(
        &mut canvas,
        r_sh,
        (cx + 11, 42 + oy),
        (cx + 11 - swing, 47 + oy),
    );
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

/// Small blue-violet kitsunebi flame (teardrop pointing up).
fn kitsune_flame(canvas: &mut Canvas, x: i32, y: i32, flick: i32) {
    canvas.fill_circle(x, y + 1, 2, FOXFIRE_DEEP);
    canvas.fill_triangle_peak(x, y - 3 - flick, 4, 2, FOXFIRE_DEEP);
    canvas.fill_circle(x, y + 1, 1, FOXFIRE);
    canvas.fill_triangle_peak(x, y - 2 - flick, 3, 1, FOXFIRE);
    canvas.set(x, y + 1, FOXFIRE_CORE);
    canvas.set(x, y - 1, FOXFIRE_CORE);
}

fn fox_fire(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let bx = cx - 1;
    let bob = [0, -1, -1, 0, -1, 0][index % 6];
    let sway = [-1, 0, 1, 0, -1, 0][index % 6];
    let lift = [1, 1, 0, 0, 1, 1][index % 6];
    let eyes = match index % 6 {
        2 => TomoeEyes::Sharp,
        _ => TomoeEyes::Open,
    };
    let face = Face::new(eyes, TomoeMouth::Smirk).look(1);
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::stand(bx, feet_y, bob, [Leg::stand(), Leg::stand()], face)
            .tail(sway, lift)
            .hair(sway),
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(bx, oy);
    // Left arm tucked across the chest while the right hand rises.
    draw_sleeve(&mut canvas, l_sh, (bx - 10, 42 + oy), (bx - 2, 45 + oy));
    let elbow = (bx + 13, 30 + oy);
    let hand = (bx + 14, 21 + oy);
    canvas.capsule_shaded(r_sh, elbow, 3, KIMONO, KIMONO_LIGHT, KIMONO_DARK);
    // Wide sleeve falls back from the raised forearm.
    canvas.capsule_shaded(
        elbow,
        (bx + 13, 27 + oy),
        4,
        KIMONO,
        KIMONO_LIGHT,
        KIMONO_DARK,
    );
    canvas.capsule_shaded((bx + 13, 27 + oy), hand, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    draw_hand(&mut canvas, hand);
    // Two raised fingers for the kitsunebi sign.
    canvas.set(hand.0 - 1, hand.1 - 3, SKIN);
    canvas.set(hand.0 + 1, hand.1 - 3, SKIN);
    let anchor = bx + face.head_dx;
    let orbit_center = (hand.0 + 1, hand.1 - 3);
    finish_layered(canvas, None, Some((details, anchor)), move |canvas| {
        // Three kitsunebi flames orbiting the raised hand.
        for k in 0..3 {
            let angle = index as f64 * 60.0 + k as f64 * 120.0;
            let rad = angle.to_radians();
            let x = orbit_center.0 + (rad.cos() * 6.5).round() as i32;
            let y = orbit_center.1 + (rad.sin() * 6.0).round() as i32;
            kitsune_flame(
                canvas,
                x,
                y,
                if (index + k).is_multiple_of(2) { 0 } else { 1 },
            );
        }
    })
}

fn draw_broom(canvas: &mut Canvas, top: (i32, i32), tip: (i32, i32), tilt: i32) {
    // Bamboo pole with a lighter edge.
    canvas.capsule(top, tip, 1, BROOM);
    canvas.capsule(top, tip, 0, BROOM_LIGHT);
    // Binding band above the bristles.
    let bind = ((top.0 + tip.0 * 2) / 3, (top.1 + tip.1 * 2) / 3);
    canvas.fill_circle(bind.0, bind.1, 2, OBI);
    canvas.set(bind.0 + 1, bind.1 + 1, OBI_DARK);
    // Fan of bamboo bristles sweeping the ground.
    let hx = tip.0 + 1 + tilt;
    let hy = tip.1 - 1;
    canvas.fill_triangle(
        (hx - 2, hy - 4),
        (hx + 2, hy - 4),
        (hx - 6, hy + 5),
        BRISTLE,
    );
    canvas.fill_triangle(
        (hx - 2, hy - 4),
        (hx + 2, hy - 4),
        (hx + 6, hy + 5),
        BRISTLE,
    );
    canvas.capsule((hx, hy - 3), (hx - 4, hy + 4), 0, BRISTLE_DARK);
    canvas.capsule((hx, hy - 3), (hx + 1, hy + 4), 0, BRISTLE_DARK);
    canvas.capsule((hx, hy - 3), (hx + 4, hy + 4), 0, BRISTLE_DARK);
}

fn draw_leaf(canvas: &mut Canvas, x: i32, y: i32, color: Rgba, stem: Rgba) {
    canvas.fill_ellipse(x, y, 2, 1, color);
    canvas.set(x - 1, y - 1, color);
    canvas.set(x + 1, y + 1, color);
    canvas.set(x - 3, y, stem);
}

fn sweep_shrine(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let bob = [0, -1, 0, -1, 0][index % 5];
    let lean = [0, 1, 2, 1, 0][index % 5];
    let bx = cx + lean;
    let face = Face::new(TomoeEyes::Open, TomoeMouth::Smile).head(lean, 0);
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::stand(bx, feet_y, bob, [Leg::stand(), Leg::stand()], face)
            .tail(-1, 0)
            .hair(lean),
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(bx, oy);
    // Broom sweeps left to right and back while both hands grip the pole.
    let sweep = [-3, 0, 3, 1, -2][index % 5];
    let top = (bx + 10 + sweep, 34 + oy);
    let tip = (bx + 15 + sweep, 57 + oy);
    // Sleeves reach forward to the pole, hands visible on it.
    let l_hand = (bx + 8 + sweep, 40 + oy);
    let r_hand = (bx + 10 + sweep / 2, 47 + oy);
    draw_sleeve(&mut canvas, l_sh, (bx - 4, 41 + oy), l_hand);
    draw_hand(&mut canvas, l_hand);
    draw_sleeve(&mut canvas, r_sh, (bx + 12, 41 + oy), r_hand);
    draw_broom(&mut canvas, top, tip, sweep / 2);
    draw_hand(&mut canvas, r_hand);
    // A few autumn leaves scattered on the ground, pushed along by the broom.
    let leaves = [
        (-14, 61, LEAF),
        (-23, 58, LEAF_GOLD),
        (23, 60, LEAF_DARK),
        (28, 57, LEAF_GOLD),
    ];
    for (step, (lx, ly, color)) in leaves.iter().enumerate() {
        let push = (sweep + step as i32) % 3;
        let stem = if *color == LEAF { LEAF_DARK } else { OBI_DARK };
        draw_leaf(&mut canvas, cx + lx + push, *ly, *color, stem);
    }
    finish_layered(canvas, None, Some((details, bx + face.head_dx)), |_| {})
}

fn pout(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, POUT_HEIGHT);
    let mut details = Canvas::new(64, POUT_HEIGHT);
    let feet_y = (POUT_HEIGHT as i32) - 1;
    let cx = 32;
    // (bob, head dx, puff, eyes)
    let spec = match index % 5 {
        0 => (0, 3, 1, TomoeEyes::Away),
        1 => (-1, 4, 2, TomoeEyes::Closed),
        2 => (0, 5, 2, TomoeEyes::Closed),
        3 => (-1, 4, 1, TomoeEyes::Away),
        _ => (0, 3, 2, TomoeEyes::Away),
    };
    let (bob, head_dx, puff, eyes) = spec;
    let face = Face::new(eyes, TomoeMouth::Pout)
        .head(head_dx, 0)
        .look(2)
        .puff(puff)
        .blush(true);
    let sway = [-1, 0, 1, 0, -1][index % 5];
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::stand(cx, feet_y, bob, [Leg::stand(), Leg::stand()], face)
            .tail(sway, -1)
            .hair(sway),
    );
    let oy = oy_of(feet_y, bob);
    draw_tucked_sleeves(&mut canvas, cx, oy);
    // "¡Hmph!" speech bubble on its own unmirrored overlay layer.
    let mut bubble = Canvas::new(64, POUT_HEIGHT);
    text::draw_bubble(&mut bubble, 20, 2, "¡Hmph!");
    finish_layered(
        canvas,
        Some(bubble),
        Some((details, cx + face.head_dx)),
        |_| {},
    )
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let (dx, bob, legs) = match index % 3 {
        0 => (-1, 0, [Leg::step(-2, 3), Leg::step(0, 2)]),
        1 => (0, -1, [Leg::step(0, 2), Leg::step(0, 2)]),
        _ => (1, 0, [Leg::step(0, 3), Leg::step(2, 2)]),
    };
    let bx = cx + dx;
    let mouth = match index % 3 {
        1 => TomoeMouth::Open,
        _ => TomoeMouth::Frown,
    };
    let face = Face::new(TomoeEyes::Sharp, mouth).sweat(true);
    let sway = [-1, 0, 1][index % 3];
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::stand(bx, feet_y, bob, legs, face)
            .tail(sway, -2)
            .hair(sway),
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(bx, oy);
    // Held up by the collar: sleeves flail up beside the head.
    let wiggle = [0, 2, -1][index % 3];
    let l_elbow = (bx - 14, 30 + oy);
    let l_hand = (bx - 13 + wiggle, 17 + oy);
    let r_elbow = (bx + 14, 30 + oy);
    let r_hand = (bx + 13 - wiggle, 18 + oy);
    draw_sleeve(&mut canvas, l_sh, l_elbow, l_hand);
    draw_sleeve(&mut canvas, r_sh, r_elbow, r_hand);
    draw_hand(&mut canvas, (l_hand.0, l_hand.1 - 3));
    draw_hand(&mut canvas, (r_hand.0, r_hand.1 - 3));
    finish_layered(canvas, None, Some((details, bx + face.head_dx)), |_| {})
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    // (bob, legs, left arm (elbow, cuff), right arm (elbow, cuff))
    let spec = match index % 3 {
        0 => (
            -3,
            [Leg::step(-4, 5), Leg::step(4, 1)],
            ((22, 28), (18, 16)),
            ((43, 41), (46, 44)),
        ),
        1 => (
            -4,
            [Leg::step(-3, 1), Leg::step(3, 5)],
            ((22, 41), (18, 44)),
            ((42, 28), (46, 16)),
        ),
        _ => (
            -1,
            [Leg::step(-5, 3), Leg::step(5, 3)],
            ((22, 33), (17, 23)),
            ((42, 33), (47, 23)),
        ),
    };
    let (bob, legs, l_arm, r_arm) = spec;
    let face = Face::new(TomoeEyes::Open, TomoeMouth::Shout)
        .look(0)
        .sweat(true);
    let sway = [1, 0, -1][index % 3];
    draw_core(
        &mut canvas,
        &mut details,
        &Pose::stand(cx, feet_y, bob, legs, face)
            .tail(sway, 1)
            .hair(sway),
    );
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_elbow = (l_arm.0 .0, l_arm.0 .1 + oy);
    let l_cuff = (l_arm.1 .0, l_arm.1 .1 + oy);
    let r_elbow = (r_arm.0 .0, r_arm.0 .1 + oy);
    let r_cuff = (r_arm.1 .0, r_arm.1 .1 + oy);
    draw_sleeve(&mut canvas, l_sh, l_elbow, l_cuff);
    draw_sleeve(&mut canvas, r_sh, r_elbow, r_cuff);
    draw_hand(&mut canvas, (l_cuff.0, l_cuff.1 - 3));
    draw_hand(&mut canvas, (r_cuff.0, r_cuff.1 - 3));
    let phase = index as i32;
    finish_layered(
        canvas,
        None,
        Some((details, cx + face.head_dx)),
        move |canvas| {
            // Wind lines rushing upward past the falling yokai.
            for step in 0..3 {
                let x = 21 + step * 11 + (phase % 2) * 2;
                let y = 12 + step * 5 + phase * 2;
                canvas.fill_rect(x, y, x, y + 5, WIND);
                canvas.fill_rect(x + 1, y + 7, x + 1, y + 10, WIND);
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNED: [(BehaviorState, usize, u32); 7] = [
        (BehaviorState::Idle, 3, 64),
        (BehaviorState::Walk, 4, 64),
        (BehaviorState::FoxFire, 6, 64),
        (BehaviorState::SweepShrine, 5, 64),
        (BehaviorState::Pout, 5, 80),
        (BehaviorState::Dragged, 3, 64),
        (BehaviorState::Falling, 3, 64),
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
        for (state, count, height) in OWNED {
            let frames = frames(state);
            assert_eq!(frames.len(), count, "{state:?}");
            for frame in &frames {
                assert_eq!((frame.width(), frame.height()), (64, height), "{state:?}");
            }
        }
        for state in [
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::DiableJambe,
            BehaviorState::LoveStruck,
        ] {
            assert!(frames(state).is_empty(), "{state:?} is not a Tomoe state");
        }
    }

    #[test]
    fn every_state_animates_with_distinct_frames() {
        for (state, _, _) in OWNED {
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
        // Soft effects (kitsunebi flames, wind lines) are painted over the
        // finished silhouette, so they may border its outline; the body art
        // itself must never leave a dark outline pixel buried inside it.
        let soft = [FOXFIRE, FOXFIRE_CORE, FOXFIRE_DEEP, WIND];
        for (state, _, _) in OWNED {
            for (index, frame) in frames(state).iter().enumerate() {
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        if frame.base_pixel(x, y) != OUTLINE {
                            continue;
                        }
                        let mut edge = false;
                        for dy in -1i32..=1 {
                            for dx in -1i32..=1 {
                                if dx == 0 && dy == 0 {
                                    continue;
                                }
                                let nx = x as i32 + dx;
                                let ny = y as i32 + dy;
                                let pixel = frame.base_pixel(nx as u32, ny as u32);
                                if pixel.a == 0 || pixel == OUTLINE || soft.contains(&pixel) {
                                    edge = true;
                                }
                            }
                        }
                        assert!(
                            edge,
                            "{state:?} frame {index}: outline pixel ({x},{y}) is buried inside the body"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn grounded_states_keep_a_foot_on_the_bottom_row() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::FoxFire,
            BehaviorState::SweepShrine,
            BehaviorState::Pout,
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
    fn hair_pin_stays_on_the_same_anatomical_side_when_flipped() {
        for (state, _, _) in OWNED {
            for (index, frame) in frames(state).iter().enumerate() {
                let anchor = frame.detail_anchor().unwrap_or_else(|| {
                    panic!("{state:?} frame {index} needs a details layer for the face")
                });
                let mut pin = Vec::new();
                let mut markings = Vec::new();
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        let pixel = frame.detail_pixel(x, y);
                        if pixel == ORNAMENT || pixel == ORNAMENT_DARK {
                            pin.push(x as i32 - anchor);
                        }
                        if pixel == MARK {
                            markings.push(x as i32 - anchor);
                        }
                    }
                }
                assert!(
                    !pin.is_empty() && pin.iter().all(|&dx| dx < 0),
                    "{state:?} frame {index}: the gold hair pin belongs to the viewer-left lock: {pin:?}"
                );
                assert!(
                    markings.iter().any(|&dx| dx < 0) && markings.iter().any(|&dx| dx > 0),
                    "{state:?} frame {index} needs the violet markings under both eyes"
                );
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
                    "{state:?} frame {index}: face details must keep their anatomical side"
                );
                assert_eq!(flipped.flip_horizontal(), *frame);
            }
        }
    }

    #[test]
    fn idle_tail_swishes_its_silhouette_between_frames() {
        let frames = frames(BehaviorState::Idle);
        let leftmost: Vec<u32> = frames
            .iter()
            .map(|frame| {
                (0..frame.width())
                    .find(|&x| {
                        (0..frame.height())
                            .any(|y| matches!(frame.pixel(x, y), p if p == TAIL || p == TAIL_SHADE))
                    })
                    .expect("Idle frame needs a visible tail")
            })
            .collect();
        assert_ne!(leftmost[0], leftmost[1], "tail must swish: {leftmost:?}");
        assert_ne!(leftmost[1], leftmost[2], "tail must swish: {leftmost:?}");
    }

    #[test]
    fn foxfire_kitsunebi_flames_orbit_the_raised_hand() {
        let frames = frames(BehaviorState::FoxFire);
        let mut shapes = Vec::new();
        for (index, frame) in frames.iter().enumerate() {
            let flames: Vec<(u32, u32)> = (0..frame.width())
                .flat_map(|x| (0..frame.height()).map(move |y| (x, y)))
                .filter(|&(x, y)| {
                    matches!(frame.pixel(x, y), p if p == FOXFIRE || p == FOXFIRE_CORE || p == FOXFIRE_DEEP)
                })
                .collect();
            assert!(
                flames.len() >= 30,
                "FoxFire frame {index} needs visible kitsunebi, got {}",
                flames.len()
            );
            shapes.push(flames);
        }
        for first in 0..shapes.len() {
            for second in (first + 1)..shapes.len() {
                assert_ne!(
                    shapes[first], shapes[second],
                    "FoxFire frames {first} and {second} must place the flames differently"
                );
            }
        }
        let min_x = shapes.iter().flatten().map(|p| p.0).min().unwrap();
        let max_x = shapes.iter().flatten().map(|p| p.0).max().unwrap();
        let min_y = shapes.iter().flatten().map(|p| p.1).min().unwrap();
        let max_y = shapes.iter().flatten().map(|p| p.1).max().unwrap();
        assert!(
            max_x - min_x >= 10 && max_y - min_y >= 10,
            "the flames must orbit around the hand, span {}x{}",
            max_x - min_x,
            max_y - min_y
        );
    }

    #[test]
    fn sweep_shrine_moves_the_broom_and_scatters_leaves() {
        let frames = frames(BehaviorState::SweepShrine);
        let mut leaf_centroids = Vec::new();
        for (index, frame) in frames.iter().enumerate() {
            let bristle = pixels_of(frame, BRISTLE);
            assert!(
                bristle.len() >= 24,
                "SweepShrine frame {index} needs the broom bristles"
            );
            let lowest = bristle.iter().map(|p| p.1).max().unwrap();
            assert!(
                lowest >= 56,
                "SweepShrine frame {index}: the broom must sweep the floor, lowest bristle row {lowest}"
            );
            let leaves: Vec<(u32, u32)> = (0..frame.width())
                .flat_map(|x| (0..frame.height()).map(move |y| (x, y)))
                .filter(|&(x, y)| {
                    matches!(frame.pixel(x, y), p if p == LEAF || p == LEAF_DARK || p == LEAF_GOLD)
                })
                .collect();
            assert!(
                leaves.len() >= 12,
                "SweepShrine frame {index} needs leaves on the ground, got {}",
                leaves.len()
            );
            let sum_x: u32 = leaves.iter().map(|p| p.0).sum();
            leaf_centroids.push(sum_x / leaves.len() as u32);
        }
        assert!(
            leaf_centroids.windows(2).any(|w| w[0] != w[1]),
            "the leaves must move as the broom sweeps: {leaf_centroids:?}"
        );
    }

    #[test]
    fn pout_bubble_is_legible_and_never_mirrors() {
        let frames = frames(BehaviorState::Pout);
        assert_eq!(frames.len(), 5);
        for (index, frame) in frames.iter().enumerate() {
            assert_eq!((frame.width(), frame.height()), (64, 80));
            assert!(
                frame.has_overlay(),
                "Pout frame {index} needs the bubble overlay"
            );
            // The bubble lives in the top rows, above the character.
            let mut white = 0;
            let mut glyph = 0;
            let mut min_x = frame.width();
            let mut max_x = 0;
            for y in 0..20 {
                for x in 0..frame.width() {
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
            assert!(
                white > 150,
                "Pout frame {index} bubble white pixels: {white}"
            );
            assert!(glyph > 40, "Pout frame {index} glyph pixels: {glyph}");
            assert!(
                (0..20).all(|y| (0..frame.width()).all(|x| frame.base_pixel(x, y).a == 0)),
                "Pout frame {index}: the character art must stay below the bubble"
            );
            // Facing left moves the bubble box but never mirrors its pixels.
            let flipped = frame.flip_horizontal();
            let target_min_x = frame.width() - 1 - max_x;
            let target_max_x = frame.width() - 1 - min_x;
            for y in 0..20 {
                for x in min_x..=max_x {
                    let target_x = target_min_x + (x - min_x);
                    assert_eq!(
                        flipped.pixel(target_x, y),
                        frame.pixel(x, y),
                        "Pout frame {index}: bubble pixel ({x},{y}) must not mirror"
                    );
                }
                for x in 0..target_min_x {
                    assert_eq!(flipped.pixel(x, y).a, 0, "Pout frame {index}: stray pixel");
                }
                for x in target_max_x + 1..frame.width() {
                    assert_eq!(flipped.pixel(x, y).a, 0, "Pout frame {index}: stray pixel");
                }
            }
        }
    }
}
