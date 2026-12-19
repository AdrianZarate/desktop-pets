use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(255, 208, 162, 255);
const SKIN_SHADOW: Rgba = Rgba::new(222, 158, 112, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 232, 196, 255);
const HAIR: Rgba = Rgba::new(44, 38, 46, 255);
const HAIR_LIGHT: Rgba = Rgba::new(74, 62, 74, 255);
const STRAW: Rgba = Rgba::new(240, 204, 112, 255);
const STRAW_LIGHT: Rgba = Rgba::new(252, 228, 158, 255);
const STRAW_DARK: Rgba = Rgba::new(198, 152, 70, 255);
const RED: Rgba = Rgba::new(212, 56, 52, 255);
const RED_LIGHT: Rgba = Rgba::new(240, 98, 80, 255);
const RED_DARK: Rgba = Rgba::new(158, 38, 42, 255);
const SHORTS: Rgba = Rgba::new(58, 112, 196, 255);
const SHORTS_LIGHT: Rgba = Rgba::new(98, 152, 226, 255);
const SHORTS_DARK: Rgba = Rgba::new(36, 74, 142, 255);
const SANDAL: Rgba = Rgba::new(156, 100, 60, 255);
const SANDAL_DARK: Rgba = Rgba::new(108, 66, 40, 255);
const SANDAL_LIGHT: Rgba = Rgba::new(192, 138, 86, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(152, 62, 60, 255);
const TEETH: Rgba = Rgba::new(255, 250, 240, 255);
pub(super) const SCAR: Rgba = Rgba::new(138, 54, 50, 255);
const BLUSH: Rgba = Rgba::new(255, 176, 158, 255);
const MEAT: Rgba = Rgba::new(170, 98, 58, 255);
const MEAT_LIGHT: Rgba = Rgba::new(210, 138, 86, 255);
const MEAT_DARK: Rgba = Rgba::new(124, 66, 40, 255);
const BONE: Rgba = Rgba::new(250, 244, 226, 255);
const BONE_SHADOW: Rgba = Rgba::new(214, 202, 178, 255);
const SPEED: Rgba = Rgba::new(255, 240, 224, 255);

const BASE_FEET_Y: i32 = 63;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..6).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::EatMeat => (0..5).map(eat_meat).collect(),
        BehaviorState::GomuPistol => (0..GOMU_PISTOL_FRAMES).map(gomu_pistol).collect(),
        BehaviorState::Laugh => (0..5).map(laugh).collect(),
        BehaviorState::JumpForJoy => (0..5).map(jump_for_joy).collect(),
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
    Wide,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Grin,
    Open,
    Laugh,
    Chew,
    ChewSide,
    Bite,
}

#[derive(Clone, Copy)]
struct Face {
    eyes: Eyes,
    mouth: Mouth,
    look: i32,
    puff: i32,
    hat_dy: i32,
    hat_dx: i32,
    head_dx: i32,
    head_dy: i32,
}

impl Face {
    fn new(eyes: Eyes, mouth: Mouth) -> Self {
        Self {
            eyes,
            mouth,
            look: 0,
            puff: 0,
            hat_dy: 0,
            hat_dx: 0,
            head_dx: 0,
            head_dy: 0,
        }
    }

    fn hat(self, dy: i32, dx: i32) -> Self {
        Self {
            hat_dy: dy,
            hat_dx: dx,
            ..self
        }
    }

    fn puff(self, puff: i32) -> Self {
        Self { puff, ..self }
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

fn draw_sandal(canvas: &mut Canvas, cx: i32, bottom_y: i32) {
    let top = bottom_y - 3;
    // Sole and straps.
    canvas.fill_rect(cx - 4, bottom_y - 1, cx + 4, bottom_y, SANDAL_DARK);
    canvas.fill_rect(cx - 4, bottom_y - 2, cx + 4, bottom_y - 2, SANDAL);
    canvas.fill_rect(cx - 4, top, cx - 3, top, SANDAL);
    canvas.fill_rect(cx + 3, top, cx + 4, top, SANDAL);
    // Toes peeking out.
    canvas.fill_rect(cx - 2, top, cx + 2, top, SKIN);
    canvas.fill_rect(cx - 1, top, cx, top, SKIN_LIGHT);
    // Strap shine.
    canvas.set(cx - 3, top + 1, SANDAL_LIGHT);
    canvas.set(cx + 3, top + 1, SANDAL_LIGHT);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip = (cx + side * 4 + leg.hip_dx, 55 + oy);
        let foot_x = cx + side * 4 + leg.foot_dx;
        let bottom = feet_y - leg.lift;
        canvas.capsule_shaded(hip, (foot_x, bottom - 3), 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
        draw_sandal(canvas, foot_x, bottom);
    }
}

fn draw_shorts(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 49 + oy;
    let split = top + 4;
    let bottom = top + 8;
    canvas.fill_rect(cx - 7, top, cx + 7, split, SHORTS);
    canvas.fill_rect(cx - 7, split + 1, cx - 2, bottom, SHORTS);
    canvas.fill_rect(cx + 2, split + 1, cx + 7, bottom, SHORTS);
    // Waistband and fold.
    canvas.fill_rect(cx - 7, top, cx + 7, top, SHORTS_LIGHT);
    canvas.fill_rect(cx - 7, split, cx + 7, split, SHORTS_DARK);
    canvas.fill_rect(cx, top + 1, cx, split, SHORTS_DARK);
    // Cuffs.
    canvas.fill_rect(cx - 7, bottom, cx - 2, bottom, SHORTS_DARK);
    canvas.fill_rect(cx + 2, bottom, cx + 7, bottom, SHORTS_DARK);
    canvas.fill_rect(cx - 6, top + 1, cx - 5, top + 3, SHORTS_LIGHT);
}

fn draw_torso(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 37 + oy;
    let bottom = 50 + oy;
    // Bare chest and stomach showing through the open vest.
    canvas.fill_rect(cx - 5, top, cx + 5, bottom - 1, SKIN);
    canvas.fill_ellipse(cx, top + 6, 5, 6, SKIN);
    canvas.fill_ellipse(cx + 3, top + 8, 2, 3, SKIN_SHADOW);
    canvas.fill_rect(cx - 3, top + 1, cx - 2, top + 3, SKIN_LIGHT);
    // Open red vest: wider panels covering the sides and shoulders so they
    // read as a vest, leaving a narrow bare-chest opening in the middle.
    canvas.fill_ellipse(cx - 7, top + 6, 4, 8, RED);
    canvas.fill_ellipse(cx + 7, top + 6, 4, 8, RED);
    canvas.fill_rect(cx - 10, top + 3, cx - 3, bottom - 1, RED);
    canvas.fill_rect(cx + 3, top + 3, cx + 10, bottom - 1, RED);
    canvas.fill_ellipse(cx - 9, top + 10, 3, 3, RED);
    canvas.fill_ellipse(cx + 9, top + 10, 3, 3, RED);
    // Dark inner edges next to the bare chest, light outer folds.
    canvas.fill_rect(cx - 3, top + 2, cx - 3, bottom - 2, RED_DARK);
    canvas.fill_rect(cx + 3, top + 2, cx + 3, bottom - 2, RED_DARK);
    canvas.fill_rect(cx - 9, top + 2, cx - 9, top + 7, RED_LIGHT);
    canvas.fill_rect(cx + 8, top + 2, cx + 8, top + 5, RED_LIGHT);
    canvas.fill_rect(cx - 9, bottom - 1, cx - 3, bottom - 1, RED_DARK);
    canvas.fill_rect(cx + 3, bottom - 1, cx + 9, bottom - 1, RED_DARK);
    // Collar lapels framing the neck.
    canvas.fill_triangle(
        (cx - 5, top - 1),
        (cx - 1, top - 1),
        (cx - 3, top + 5),
        RED_LIGHT,
    );
    canvas.fill_triangle(
        (cx + 5, top - 1),
        (cx + 1, top - 1),
        (cx + 3, top + 5),
        RED_LIGHT,
    );
    // Neck.
    canvas.fill_rect(cx - 2, top - 3, cx + 2, top, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 3, cx + 1, top - 1, SKIN);
}

fn draw_head(canvas: &mut Canvas, details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Messy black hair mass with short side tufts near the ears (kept clear
    // of the cheeks so the face stays readable).
    canvas.fill_ellipse(cx, cy - 2, 11, 9, HAIR);
    canvas.fill_triangle((cx - 12, cy), (cx - 9, cy), (cx - 12, cy + 4), HAIR);
    canvas.fill_triangle((cx + 12, cy), (cx + 9, cy), (cx + 12, cy + 4), HAIR);
    // Ears.
    canvas.fill_ellipse(cx - 10, cy + 1, 2, 3, SKIN);
    canvas.fill_ellipse(cx + 10, cy + 1, 2, 3, SKIN);
    canvas.set(cx - 10, cy + 2, SKIN_SHADOW);
    canvas.set(cx + 10, cy + 2, SKIN_SHADOW);
    // Face with light cheeks.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 5, 7, 4, SKIN_LIGHT);
    // Messy fringe over the forehead, ending above the eyes.
    canvas.fill_triangle((cx - 8, cy - 7), (cx - 4, cy - 7), (cx - 6, cy - 3), HAIR);
    canvas.fill_triangle((cx - 3, cy - 8), (cx + 2, cy - 8), (cx - 1, cy - 4), HAIR);
    canvas.fill_triangle((cx + 3, cy - 7), (cx + 8, cy - 7), (cx + 6, cy - 3), HAIR);
    canvas.set(cx - 5, cy - 6, HAIR_LIGHT);
    canvas.set(cx + 4, cy - 5, HAIR_LIGHT);
    draw_face(canvas, details, cx, cy, face);
    draw_hat(canvas, cx, cy, face);
}

fn draw_face(canvas: &mut Canvas, details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let eye_y = cy;
    match face.eyes {
        Eyes::Open => {
            for side in [-1, 1] {
                let ex = cx + side * 4;
                // Bright sclera with a small dark pupil and a glint.
                canvas.fill_ellipse(ex, eye_y, 3, 3, TEETH);
                canvas.fill_rect(ex - 1 + face.look, eye_y, ex + face.look, eye_y + 2, EYE);
                canvas.set(ex - 1 + face.look, eye_y, HIGHLIGHT);
                canvas.fill_rect(ex - 2, eye_y - 3, ex + 2, eye_y - 3, HAIR);
            }
        }
        Eyes::Blink => {
            for side in [-1, 1] {
                let ex = cx + side * 4;
                canvas.fill_rect(ex - 3, eye_y + 1, ex + 3, eye_y + 1, EYE);
                canvas.set(ex - 4, eye_y, EYE);
                canvas.set(ex + 4, eye_y, EYE);
            }
        }
        Eyes::Happy => {
            for side in [-1, 1] {
                let ex = cx + side * 4;
                canvas.set(ex - 3, eye_y + 2, EYE);
                canvas.set(ex - 2, eye_y + 1, EYE);
                canvas.set(ex - 1, eye_y, EYE);
                canvas.set(ex, eye_y, EYE);
                canvas.set(ex + 1, eye_y, EYE);
                canvas.set(ex + 2, eye_y + 1, EYE);
                canvas.set(ex + 3, eye_y + 2, EYE);
            }
        }
        Eyes::Wide => {
            for side in [-1, 1] {
                let ex = cx + side * 4;
                canvas.fill_ellipse(ex, eye_y, 3, 4, TEETH);
                canvas.fill_rect(ex - 1 + face.look, eye_y, ex + face.look, eye_y + 1, EYE);
                canvas.set(ex - 1 + face.look, eye_y - 1, HIGHLIGHT);
            }
        }
    }
    if face.eyes != Eyes::Happy {
        canvas.fill_rect(cx - 6, cy - 5, cx - 3, cy - 5, HAIR);
        canvas.fill_rect(cx + 3, cy - 5, cx + 6, cy - 5, HAIR);
    }
    // Nose.
    canvas.set(cx, cy + 3, SKIN_SHADOW);
    // Blush and puffed cheeks while chewing.
    canvas.fill_rect(cx - 8, cy + 4, cx - 7, cy + 4, BLUSH);
    canvas.fill_rect(cx + 7, cy + 4, cx + 8, cy + 4, BLUSH);
    if face.puff > 0 {
        canvas.fill_circle(cx - 8, cy + 6, 2 + face.puff, SKIN_LIGHT);
        canvas.fill_circle(cx + 8, cy + 6, 2 + face.puff, SKIN_LIGHT);
        canvas.set(cx - 10, cy + 7, SKIN_SHADOW);
        canvas.set(cx + 10, cy + 7, SKIN_SHADOW);
    }
    // Stitched scar under his left eye (viewer's right). It lives on the
    // post-flip details layer so it never jumps to the other cheek when the
    // sprite is mirrored.
    details.set(cx + 5, cy + 4, SCAR);
    details.set(cx + 6, cy + 5, SCAR);
    details.set(cx + 5, cy + 6, SCAR);
    details.set(cx + 6, cy + 7, SCAR);
    details.set(cx + 8, cy + 5, SCAR);
    draw_mouth(canvas, cx, cy, face.mouth);
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: Mouth) {
    let my = cy + 6;
    match mouth {
        Mouth::Grin => {
            // Wide white-teeth grin with a 1px dark outline.
            canvas.fill_ellipse(cx, my, 5, 2, EYE);
            canvas.fill_ellipse(cx, my, 4, 1, TEETH);
            canvas.set(cx - 1, my + 1, EYE);
            canvas.set(cx + 1, my + 1, EYE);
            canvas.set(cx - 6, cy + 5, EYE);
            canvas.set(cx + 6, cy + 5, EYE);
        }
        Mouth::Open => {
            canvas.fill_ellipse(cx, my, 4, 4, EYE);
            canvas.fill_ellipse(cx, my + 1, 3, 2, MOUTH_INSIDE);
            canvas.fill_rect(cx - 2, my + 2, cx + 2, my + 2, BLUSH);
            canvas.fill_rect(cx - 2, my - 3, cx + 2, my - 3, TEETH);
        }
        Mouth::Laugh => {
            canvas.fill_ellipse(cx, my, 6, 4, EYE);
            canvas.fill_ellipse(cx, my + 1, 5, 2, MOUTH_INSIDE);
            canvas.fill_ellipse(cx, my + 3, 3, 1, BLUSH);
            canvas.fill_rect(cx - 4, my - 3, cx + 4, my - 3, TEETH);
        }
        Mouth::Chew => {
            canvas.fill_rect(cx - 2, my, cx + 2, my, EYE);
            canvas.set(cx - 3, my - 1, EYE);
            canvas.set(cx + 3, my - 1, EYE);
            canvas.set(cx, my + 1, MOUTH_INSIDE);
        }
        Mouth::ChewSide => {
            canvas.fill_rect(cx - 1, my, cx + 2, my, EYE);
            canvas.set(cx + 3, my - 1, EYE);
            canvas.set(cx - 2, my + 1, MOUTH_INSIDE);
        }
        Mouth::Bite => {
            canvas.fill_ellipse(cx, my, 5, 3, EYE);
            canvas.fill_ellipse(cx, my + 1, 4, 2, MOUTH_INSIDE);
            canvas.fill_rect(cx - 4, my - 2, cx + 4, my - 2, TEETH);
        }
    }
}

fn draw_hat(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let hx = cx + face.hat_dx;
    let hy = cy + face.hat_dy;
    // Brim underside and top.
    canvas.fill_ellipse(hx, hy - 8, 16, 4, STRAW_DARK);
    canvas.fill_ellipse(hx, hy - 10, 16, 4, STRAW);
    canvas.fill_ellipse(hx - 6, hy - 11, 7, 2, STRAW_LIGHT);
    // Crown.
    canvas.fill_ellipse(hx, hy - 16, 9, 6, STRAW);
    canvas.fill_ellipse(hx + 4, hy - 13, 4, 3, STRAW_DARK);
    // Red ribbon following the crown silhouette.
    for (index, dy) in [4, 5].iter().enumerate() {
        let half = ellipse_half_width(9, 6, *dy);
        if half > 0 {
            let color = if index == 0 { RED } else { RED_DARK };
            canvas.fill_rect(hx - half, hy - 16 + dy, hx + half, hy - 16 + dy, color);
        }
    }
    canvas.fill_rect(hx - 4, hy - 12, hx - 2, hy - 12, RED_LIGHT);
    canvas.fill_ellipse(hx - 4, hy - 19, 3, 2, STRAW_LIGHT);
}

fn draw_arm(canvas: &mut Canvas, shoulder: (i32, i32), elbow: (i32, i32), hand: (i32, i32)) {
    canvas.capsule_shaded(shoulder, elbow, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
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
    draw_torso(canvas, cx, oy);
    draw_head(
        canvas,
        details,
        cx + face.head_dx,
        26 + oy + face.head_dy,
        face,
    );
}

fn shoulders(cx: i32, oy: i32) -> ((i32, i32), (i32, i32)) {
    ((cx - 7, 38 + oy), (cx + 7, 38 + oy))
}

fn hanging_arms(canvas: &mut Canvas, cx: i32, oy: i32, swing: i32) {
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_elbow = (cx - 11, 42 + oy);
    let l_hand = (cx - 11 + swing, 47 + oy);
    let r_elbow = (cx + 11, 42 + oy);
    let r_hand = (cx + 11 - swing, 47 + oy);
    draw_arm(canvas, l_sh, l_elbow, l_hand);
    draw_arm(canvas, r_sh, r_elbow, r_hand);
    draw_hand(canvas, l_hand);
    draw_hand(canvas, r_hand);
}

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let spec = match index {
        0 => (0, Face::new(Eyes::Open, Mouth::Grin), None),
        1 => (-1, Face::new(Eyes::Open, Mouth::Grin), None),
        2 => (0, Face::new(Eyes::Blink, Mouth::Grin), None),
        3 => (0, Face::new(Eyes::Open, Mouth::Grin), Some((44, 14))),
        4 => (
            -1,
            Face::new(Eyes::Happy, Mouth::Grin).hat(-2, -1),
            Some((43, 10)),
        ),
        _ => (
            0,
            Face::new(Eyes::Open, Mouth::Grin).hat(-1, 0),
            Some((45, 20)),
        ),
    };
    let (bob, face, hat_hand) = spec;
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
    match hat_hand {
        None => hanging_arms(&mut canvas, 32, oy, 0),
        Some((hx, hy)) => {
            let (l_sh, r_sh) = shoulders(32, oy);
            let l_elbow = (22, 43 + oy);
            let l_hand = (22, 48 + oy);
            draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
            draw_hand(&mut canvas, l_hand);
            let r_elbow = (45, 30 + oy + face.hat_dy);
            let r_hand = (hx, hy + oy);
            draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
            draw_hand(&mut canvas, r_hand);
        }
    }
    finish_layered(canvas, None, Some((details, 32 + face.head_dx)), |_| {})
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let (bob, legs, hat_dy, eyes, mouth, swing) = match phase % 4 {
        0 => (
            0,
            [Leg::step(-4, 0), Leg::step(4, 0)],
            0,
            Eyes::Open,
            Mouth::Grin,
            3,
        ),
        1 => (
            -3,
            [Leg::step(0, 2), Leg::step(0, 0)],
            -1,
            Eyes::Open,
            Mouth::Open,
            0,
        ),
        2 => (
            0,
            [Leg::step(4, 0), Leg::step(-4, 0)],
            0,
            Eyes::Open,
            Mouth::Grin,
            -3,
        ),
        _ => (
            -3,
            [Leg::step(0, 0), Leg::step(0, 2)],
            -1,
            Eyes::Open,
            Mouth::Open,
            0,
        ),
    };
    let face = Face::new(eyes, mouth).hat(hat_dy, 0);
    draw_core(&mut canvas, &mut details, 32, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    hanging_arms(&mut canvas, 32, oy, swing);
    finish_layered(canvas, None, Some((details, 32 + face.head_dx)), |_| {})
}

fn draw_meat(canvas: &mut Canvas, center: (i32, i32)) {
    let (cx, cy) = center;
    // White bone clearly sticking out of the top-right end.
    canvas.capsule((cx + 4, cy - 4), (cx + 12, cy - 9), 2, BONE);
    canvas.fill_circle(cx + 13, cy - 11, 2, BONE);
    canvas.fill_circle(cx + 15, cy - 8, 2, BONE);
    canvas.set(cx + 14, cy - 9, BONE_SHADOW);
    canvas.set(cx + 12, cy - 7, BONE_SHADOW);
    // Big bone-in meat chunk with three shade levels and a browned crust.
    canvas.fill_ellipse(cx, cy, 8, 7, MEAT);
    canvas.fill_ellipse(cx - 3, cy - 3, 4, 3, MEAT_LIGHT);
    canvas.fill_ellipse(cx + 3, cy + 3, 4, 3, MEAT_DARK);
    canvas.set(cx - 5, cy - 5, MEAT_LIGHT);
    canvas.set(cx, cy + 4, MEAT_DARK);
    canvas.set(cx + 5, cy + 1, MEAT_DARK);
    canvas.set(cx - 1, cy - 5, MEAT_DARK);
}

fn eat_meat(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let spec = match index {
        0 => (0, 47, Eyes::Open, Mouth::Bite, 0, 0, 0),
        1 => (0, 42, Eyes::Open, Mouth::Bite, 0, 0, 1),
        2 => (0, 48, Eyes::Happy, Mouth::Chew, 1, 0, 0),
        3 => (1, 48, Eyes::Happy, Mouth::ChewSide, 2, -1, 0),
        _ => (0, 48, Eyes::Open, Mouth::Chew, 1, 0, 0),
    };
    let (meat_dx, meat_dy, eyes, mouth, puff, bob, head_dy) = spec;
    let face = Face::new(eyes, mouth).puff(puff).head(0, head_dy);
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
    let meat_center = (32 + meat_dx, meat_dy + oy);
    let (l_sh, r_sh) = shoulders(32, oy);
    let l_hand = (meat_center.0 - 6, meat_center.1 - 2);
    let r_hand = (meat_center.0 + 6, meat_center.1 - 2);
    draw_arm(&mut canvas, l_sh, (22, 43 + oy), l_hand);
    draw_arm(&mut canvas, r_sh, (42, 43 + oy), r_hand);
    draw_meat(&mut canvas, meat_center);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, 32 + face.head_dx)), |_| {})
}

/// 10 frames: wind-up, three stretch steps, three frames holding the fist at
/// full extension (a short pause that reads clearly), then two snap-back
/// steps. Ten frames at 8 ticks each match the 80-tick GomuPistol duration.
const GOMU_PISTOL_FRAMES: usize = 10;

fn gomu_pistol_frame_width(index: usize) -> u32 {
    match index {
        1 => 112,
        2 => 152,
        3 => 196,
        4 => 224,
        5..=7 => 232,
        8 => 152,
        _ => 64,
    }
}

fn gomu_pistol_fist_x(index: usize) -> i32 {
    match index {
        1 => 74,
        2 => 112,
        3 => 150,
        4 => 178,
        5 => 180,
        6 => 178,
        7 => 176,
        8 => 104,
        _ => 0,
    }
}

fn gomu_pistol(index: usize) -> Sprite {
    let width = gomu_pistol_frame_width(index);
    let mut canvas = Canvas::new(width, 64);
    let mut details = Canvas::new(width, 64);
    let cx = 32;
    let feet_y = BASE_FEET_Y;
    let bob = 0;
    let legs = [Leg::step(-3, 0), Leg::step(5, 0)];
    let face = match index {
        0 => Face::new(Eyes::Open, Mouth::Grin),
        1..=3 => Face::new(Eyes::Open, Mouth::Grin),
        4..=7 => Face::new(Eyes::Wide, Mouth::Open),
        _ => Face::new(Eyes::Open, Mouth::Open),
    };
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Left arm braced back.
    let l_elbow = (19, 42 + oy);
    let l_hand = (17, 46 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_hand(&mut canvas, l_hand);

    let fist_x = gomu_pistol_fist_x(index);
    if fist_x == 0 {
        // Wind-up (0) or recovered arm (9) with the arm still bent.
        let (elbow, hand) = if index == 0 {
            ((44, 41 + oy), (41, 46 + oy))
        } else {
            ((43, 40 + oy), (44, 45 + oy))
        };
        draw_arm(&mut canvas, r_sh, elbow, hand);
        draw_hand(&mut canvas, hand);
    } else {
        let y = 38 + oy;
        let fist_r = if index >= 4 { 7 } else { 5 };
        // Rubber arm stretched taut toward the fist.
        canvas.capsule_shaded(r_sh, (fist_x - 4, y), 3, SKIN, SKIN_LIGHT, SKIN_SHADOW);
        // Big clear fist with knuckle shading.
        canvas.fill_circle(fist_x, y, fist_r, SKIN);
        canvas.fill_circle(fist_x - 2, y - 2, fist_r - 3, SKIN_LIGHT);
        canvas.fill_circle(fist_x + 2, y + 2, fist_r - 3, SKIN_SHADOW);
        canvas.fill_rect(
            fist_x - 1,
            y - fist_r + 2,
            fist_x + 1,
            y - fist_r + 2,
            SKIN_SHADOW,
        );
        if fist_r >= 7 {
            // Finger creases so the big fist reads as a fist.
            for offset in [-3, 0, 3] {
                canvas.fill_rect(fist_x + offset, y - 2, fist_x + offset, y + 3, SKIN_SHADOW);
            }
        }
    }
    let effects = |canvas: &mut Canvas| {
        if fist_x > 0 {
            // Speed lines trailing along the stretched arm.
            for offset in 0..3 {
                let y = 32 + oy + offset * 6;
                let start = 48 + offset * 3;
                let len = (fist_x - 12 - start).max(0);
                let mut x = start;
                while x < start + len {
                    canvas.fill_rect(x, y, (x + 3).min(start + len), y, SPEED);
                    x += 7;
                }
            }
            if index >= 4 {
                // Impact burst at full extension; it grows and relaxes over
                // the three hold frames so the pause is visible.
                let burst = match index {
                    4 => 10,
                    5 => 16,
                    6 => 13,
                    _ => 8,
                };
                let y = y_of_arm(oy);
                canvas.fill_rect(fist_x + burst, y, fist_x + burst + 5, y, HIGHLIGHT);
                canvas.capsule(
                    (fist_x + 7, y - 8),
                    (fist_x + 7 + burst, y - 8 - burst),
                    1,
                    HIGHLIGHT,
                );
                canvas.capsule(
                    (fist_x + 7, y + 8),
                    (fist_x + 7 + burst, y + 8 + burst),
                    1,
                    HIGHLIGHT,
                );
                canvas.capsule((fist_x, y - 10), (fist_x, y - 10 - burst), 1, HIGHLIGHT);
                canvas.capsule((fist_x, y + 10), (fist_x, y + 10 + burst), 1, HIGHLIGHT);
            }
            if index == 9 {
                // Small puff left behind when the arm snaps back.
                for step in 0..3 {
                    canvas.set(44 + step * 4, 39 + oy + step, SPEED);
                    canvas.set(46 + step * 4, 44 + oy - step, SPEED);
                }
            }
        }
    };
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), effects)
}

fn y_of_arm(oy: i32) -> i32 {
    38 + oy
}

fn laugh(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut details = Canvas::new(64, 80);
    let feet_y = 79;
    let shake: [(i32, i32, i32); 5] =
        [(0, 0, 0), (-1, -1, -1), (-1, -1, 0), (0, -1, -1), (1, 0, 0)];
    let (dx, bob, hat_dy) = shake[index % 5];
    let face = Face::new(Eyes::Happy, Mouth::Laugh).hat(hat_dy, 0);
    draw_core(
        &mut canvas,
        &mut details,
        32 + dx,
        feet_y,
        bob,
        [Leg::stand(), Leg::stand()],
        &face,
    );
    let oy = oy_of(feet_y, bob);
    let cx = 32 + dx;
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_hand = (cx - 4, 46 + oy);
    let r_hand = (cx + 4, 46 + oy);
    draw_arm(&mut canvas, l_sh, (cx - 11, 43 + oy), l_hand);
    draw_arm(&mut canvas, r_sh, (cx + 11, 43 + oy), r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    // The speech bubble lives on its own layer so facing left never mirrors
    // the "Shishishi" text.
    let mut bubble = Canvas::new(64, 80);
    text::draw_bubble(&mut bubble, 10 + dx, 2, "Shishishi");
    finish_layered(
        canvas,
        Some(bubble),
        Some((details, cx + face.head_dx)),
        |_| {},
    )
}

fn jump_for_joy(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut details = Canvas::new(64, 80);
    let base = 79;
    let cx = 32;
    // (feet_y, legs, elbow_x, elbow_y, hand_x, hand_y, eyes, mouth, hat_dy)
    let spec = match index {
        0 => (
            base + 3,
            [Leg::stand(), Leg::stand()],
            12,
            43,
            12,
            47,
            Eyes::Open,
            Mouth::Grin,
            0,
        ),
        1 => (
            base - 5,
            [Leg::stand(), Leg::stand()],
            15,
            28,
            14,
            6,
            Eyes::Open,
            Mouth::Open,
            -1,
        ),
        2 => (
            base - 13,
            [Leg::step(0, 2), Leg::step(0, 2)],
            15,
            28,
            14,
            2,
            Eyes::Happy,
            Mouth::Laugh,
            -2,
        ),
        3 => (
            base - 5,
            [Leg::stand(), Leg::stand()],
            14,
            33,
            14,
            11,
            Eyes::Open,
            Mouth::Open,
            -1,
        ),
        _ => (
            base + 2,
            [Leg::stand(), Leg::stand()],
            12,
            43,
            12,
            48,
            Eyes::Open,
            Mouth::Grin,
            0,
        ),
    };
    let (feet_y, legs, elbow_x, elbow_y, hand_x, hand_y, eyes, mouth, hat_dy) = spec;
    let face = Face::new(eyes, mouth).hat(hat_dy, 0);
    draw_core(&mut canvas, &mut details, cx, feet_y, 0, legs, &face);
    let oy = oy_of(feet_y, 0);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_hand = (cx - hand_x, hand_y + oy);
    let r_hand = (cx + hand_x, hand_y + oy);
    draw_arm(&mut canvas, l_sh, (cx - elbow_x, elbow_y + oy), l_hand);
    draw_arm(&mut canvas, r_sh, (cx + elbow_x, elbow_y + oy), r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let spec = match index % 3 {
        0 => (-1, [Leg::step(-2, 0), Leg::step(1, 0)], -1),
        1 => (0, [Leg::stand(), Leg::stand()], 0),
        _ => (1, [Leg::step(1, 0), Leg::step(-2, 0)], -1),
    };
    let (dx, legs, bob) = spec;
    let cx = 32 + dx;
    let face = Face::new(Eyes::Happy, Mouth::Laugh).hat(-2, 0);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_hand = (cx - 10, 14 + oy);
    let r_hand = (cx + 10, 14 + oy);
    draw_arm(&mut canvas, l_sh, (cx - 11, 27 + oy), l_hand);
    draw_arm(&mut canvas, r_sh, (cx + 11, 27 + oy), r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    // Arms are (elbow, hand) canvas points per side, offset by oy at draw time.
    let spec = match index % 3 {
        0 => (
            -1,
            [Leg::step(-2, 2), Leg::step(2, 0)],
            (((21, 30), (20, 23)), ((43, 42), (45, 42))),
            -2,
        ),
        1 => (
            0,
            [Leg::step(2, 0), Leg::step(-2, 2)],
            (((21, 42), (19, 42)), ((43, 30), (44, 23))),
            -1,
        ),
        _ => (
            -1,
            [Leg::step(-3, 1), Leg::step(3, 1)],
            (((21, 31), (19, 25)), ((43, 31), (45, 25))),
            -2,
        ),
    };
    let (bob, legs, arms, hat_dy) = spec;
    let face = Face::new(Eyes::Wide, Mouth::Open).hat(hat_dy, 0);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let ((l_elbow, l_hand), (r_elbow, r_hand)) = arms;
    let l_hand = (l_hand.0, l_hand.1 + oy);
    let r_hand = (r_hand.0, r_hand.1 + oy);
    let l_elbow = (l_elbow.0, l_elbow.1 + oy);
    let r_elbow = (r_elbow.0, r_elbow.1 + oy);
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand);
    draw_arm(&mut canvas, r_sh, r_elbow, r_hand);
    draw_hand(&mut canvas, l_hand);
    draw_hand(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}
