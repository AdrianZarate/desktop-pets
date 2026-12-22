//! Asta (Black Clover) chibi pixel art.
//!
//! Chibi Asta: messy spiky ash-blond hair, big determined green eyes, black
//! headband, Black Bulls short black cape/robe with a gold bull emblem over a
//! dark sleeveless top, muscular bare arms, dark pants and boots. He carries
//! his worn five-leaf grimoire in a holster at his hip and draws his huge black
//! Demon-Slayer greatsword (broad chipped/rusty edge, bandage-wrapped hilt,
//! gold guard) out of it during AstaSlash, returning it afterwards. In
//! AstaBlackForm his right arm (screen-left) blackens with crimson anti-magic
//! cracks, a single black horn grows from the same side, and one ragged
//! black-and-white demon wing unfurls on that side in a flickering dark aura;
//! those asymmetric details live on the unmirrored details layer so they never
//! swap sides when he faces left.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(239, 185, 143, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 216, 180, 255);
const SKIN_SHADE: Rgba = Rgba::new(190, 123, 92, 255);
const HAIR: Rgba = Rgba::new(196, 188, 168, 255);
const HAIR_SHADE: Rgba = Rgba::new(154, 146, 128, 255);
const HAIR_LIGHT: Rgba = Rgba::new(238, 232, 216, 255);
const BAND: Rgba = Rgba::new(28, 28, 36, 255);
const BAND_LIGHT: Rgba = Rgba::new(68, 70, 82, 255);
const EYE_WHITE: Rgba = Rgba::new(248, 246, 240, 255);
const IRIS: Rgba = Rgba::new(52, 158, 82, 255);
const IRIS_LIGHT: Rgba = Rgba::new(116, 214, 132, 255);
const PUPIL: Rgba = Rgba::new(22, 22, 28, 255);
const BROW: Rgba = Rgba::new(86, 76, 62, 255);
const MOUTH: Rgba = Rgba::new(140, 74, 70, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(110, 46, 52, 255);
const MOUTH_TONGUE: Rgba = Rgba::new(196, 92, 96, 255);
const TEETH: Rgba = Rgba::new(250, 246, 236, 255);
const TOP: Rgba = Rgba::new(34, 35, 46, 255);
const TOP_LIGHT: Rgba = Rgba::new(68, 70, 86, 255);
const TOP_SHADE: Rgba = Rgba::new(22, 23, 31, 255);
const ROBE: Rgba = Rgba::new(30, 31, 40, 255);
const ROBE_LIGHT: Rgba = Rgba::new(64, 66, 82, 255);
const ROBE_SHADE: Rgba = Rgba::new(18, 19, 25, 255);
const GOLD: Rgba = Rgba::new(225, 175, 72, 255);
const GOLD_LIGHT: Rgba = Rgba::new(255, 222, 128, 255);
const GOLD_DARK: Rgba = Rgba::new(166, 118, 44, 255);
const PANTS: Rgba = Rgba::new(42, 45, 62, 255);
const PANTS_LIGHT: Rgba = Rgba::new(76, 82, 108, 255);
const PANTS_SHADE: Rgba = Rgba::new(24, 26, 38, 255);
const BOOT: Rgba = Rgba::new(40, 37, 46, 255);
const BOOT_DARK: Rgba = Rgba::new(22, 20, 28, 255);
const BOOT_LIGHT: Rgba = Rgba::new(92, 84, 96, 255);
const SWORD: Rgba = Rgba::new(34, 36, 48, 255);
const SWORD_EDGE: Rgba = Rgba::new(84, 90, 106, 255);
const SWORD_LIGHT: Rgba = Rgba::new(142, 154, 172, 255);
const SWORD_RUST: Rgba = Rgba::new(132, 86, 56, 255);
const SWORD_RUST_LIGHT: Rgba = Rgba::new(184, 124, 78, 255);
const WRAP: Rgba = Rgba::new(226, 216, 194, 255);
const WRAP_SHADE: Rgba = Rgba::new(174, 162, 140, 255);
const WRAP_LINE: Rgba = Rgba::new(112, 102, 88, 255);
const AURA: Rgba = Rgba::new(74, 26, 44, 255);
const AURA_LIGHT: Rgba = Rgba::new(183, 54, 71, 255);
const AURA_DARK: Rgba = Rgba::new(20, 16, 24, 255);
const HORN: Rgba = Rgba::new(26, 24, 32, 255);
const HORN_LIGHT: Rgba = Rgba::new(78, 76, 92, 255);
const BLACK_ARM: Rgba = Rgba::new(24, 22, 30, 255);
const BLACK_ARM_LIGHT: Rgba = Rgba::new(62, 60, 78, 255);
const WING_BLACK: Rgba = Rgba::new(22, 20, 28, 255);
const WING_BONE: Rgba = Rgba::new(240, 240, 246, 255);
const WING_MEMBRANE: Rgba = Rgba::new(198, 200, 210, 255);
const GRIMOIRE: Rgba = Rgba::new(72, 56, 50, 255);
const GRIMOIRE_LIGHT: Rgba = Rgba::new(120, 96, 80, 255);
const GRIMOIRE_SHADE: Rgba = Rgba::new(42, 30, 34, 255);
const GRIMOIRE_PAGES: Rgba = Rgba::new(226, 212, 180, 255);
const GRIMOIRE_PAGES_SHADE: Rgba = Rgba::new(172, 152, 124, 255);
const GRIMOIRE_CLOVER: Rgba = Rgba::new(210, 184, 92, 255);
const GRIMOIRE_GLOW: Rgba = Rgba::new(255, 236, 170, 255);

const FEET_Y: i32 = 63;
const BODY_CX: i32 = 32;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::AstaSlash => (0..8).map(slash).collect(),
        BehaviorState::AstaBlackForm => (0..8).map(black_form).collect(),
        BehaviorState::AstaShout => (0..7).map(shout).collect(),
        BehaviorState::Dragged => (0..4).map(dragged).collect(),
        BehaviorState::Falling => (0..4).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    Open,
    Fierce,
    Blink,
    Wide,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Smile,
    Grit,
    Open,
    Shout,
}

#[derive(Clone, Copy)]
struct Face {
    eyes: Eyes,
    mouth: Mouth,
    head_dx: i32,
    head_dy: i32,
    hair_lean: i32,
}

impl Face {
    fn new(eyes: Eyes, mouth: Mouth) -> Self {
        Self {
            eyes,
            mouth,
            head_dx: 0,
            head_dy: 0,
            hair_lean: 0,
        }
    }

    fn head(self, dx: i32, dy: i32) -> Self {
        Self {
            head_dx: dx,
            head_dy: dy,
            ..self
        }
    }

    fn hair(self, lean: i32) -> Self {
        Self {
            hair_lean: lean,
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
    const fn plant(foot_dx: i32) -> Self {
        Self { foot_dx, lift: 0 }
    }

    const fn step(foot_dx: i32, lift: i32) -> Self {
        Self { foot_dx, lift }
    }
}

#[derive(Clone, Copy)]
struct Cape {
    sway: i32,
    lift: i32,
}

impl Cape {
    const fn still() -> Self {
        Self { sway: 0, lift: 0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArmStyle {
    Skin,
    Dark,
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

fn line_over_empty(canvas: &mut Canvas, a: (i32, i32), b: (i32, i32), color: Rgba) {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let steps = dx.abs().max(dy.abs()).max(1);
    for i in 0..=steps {
        let x = a.0 + dx * i / steps;
        let y = a.1 + dy * i / steps;
        set_over_empty(canvas, x, y, color);
        set_over_empty(canvas, x, y + 1, color);
    }
}

fn draw_boot(canvas: &mut Canvas, foot_x: i32, bottom_y: i32) {
    let top = bottom_y - 6;
    canvas.fill_rect(foot_x - 3, top, foot_x + 2, top, BOOT_LIGHT);
    canvas.fill_rect(foot_x - 3, top + 1, foot_x + 2, bottom_y - 2, BOOT);
    canvas.fill_rect(foot_x - 3, bottom_y - 2, foot_x + 3, bottom_y - 1, BOOT);
    canvas.fill_rect(foot_x - 3, bottom_y, foot_x + 3, bottom_y, BOOT_DARK);
    canvas.fill_rect(foot_x + 2, top + 2, foot_x + 3, bottom_y - 1, BOOT_DARK);
    canvas.set(foot_x - 2, top + 2, BOOT_LIGHT);
    canvas.set(foot_x - 1, top + 3, BOOT_LIGHT);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip_x = cx + side * 4;
        let hip_y = 52 + oy;
        let foot_x = cx + leg.foot_dx;
        let bottom = FEET_Y - leg.lift;
        canvas.capsule_shaded(
            (hip_x, hip_y),
            (foot_x, bottom - 6),
            2,
            PANTS,
            PANTS_LIGHT,
            PANTS_SHADE,
        );
        draw_boot(canvas, foot_x, bottom);
    }
}

fn draw_hips(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 50 + oy;
    canvas.fill_rect(cx - 7, top, cx + 7, top + 3, PANTS);
    canvas.fill_rect(cx - 7, top, cx + 7, top, PANTS_SHADE);
    canvas.fill_rect(cx - 7, top + 1, cx + 7, top + 1, PANTS_SHADE);
    canvas.fill_rect(cx - 1, top, cx + 1, top + 1, GOLD);
    canvas.fill_rect(cx - 6, top + 2, cx - 4, top + 2, PANTS_LIGHT);
    canvas.fill_rect(cx, top + 2, cx, top + 3, PANTS_SHADE);
}

fn draw_cape(canvas: &mut Canvas, cx: i32, oy: i32, cape: Cape) {
    let top = 36 + oy;
    let hem = 49 + oy - cape.lift;
    let left = cx - 12 + cape.sway;
    let right = cx + 11;
    canvas.fill_rect(left, top, right, hem, ROBE);
    canvas.fill_rect(left, top, left + 4, top + 4, ROBE_LIGHT);
    canvas.fill_rect(right - 3, top + 2, right, hem, ROBE_SHADE);
    canvas.fill_rect(
        cx - 5 + cape.sway / 2,
        top + 4,
        cx - 4 + cape.sway / 2,
        hem - 1,
        ROBE_SHADE,
    );
    canvas.fill_rect(cx + 4, top + 5, cx + 5, hem - 1, ROBE_SHADE);
    // Ragged short-cape hem.
    for (dx, drop) in [(-9, 3), (-5, 2), (0, 3), (5, 2), (9, 3)] {
        let hx = cx + dx + cape.sway / 2;
        canvas.fill_triangle((hx - 2, hem), (hx + 2, hem), (hx + 1, hem + drop), ROBE);
    }
    // Trailing tatter behind him (he faces right, so the back is on the left).
    canvas.fill_triangle(
        (left, top + 6),
        (left + 3, top + 6),
        (left - 2, hem + 2),
        ROBE_SHADE,
    );
    // Gold trim along the hem.
    for x in left..=right {
        if (x - left) % 3 == 0 {
            canvas.set(x, hem, GOLD_DARK);
        }
    }
}

fn draw_bull_emblem(canvas: &mut Canvas, ex: i32, ey: i32) {
    // Horns curving up, ears, head and bright snout of the Black Bulls bull.
    canvas.fill_rect(ex - 4, ey - 2, ex - 4, ey - 1, GOLD);
    canvas.set(ex - 3, ey - 2, GOLD_LIGHT);
    canvas.fill_rect(ex + 4, ey - 2, ex + 4, ey - 1, GOLD);
    canvas.set(ex + 3, ey - 2, GOLD_DARK);
    canvas.fill_rect(ex - 3, ey, ex - 3, ey + 1, GOLD_DARK);
    canvas.fill_rect(ex + 3, ey, ex + 3, ey + 1, GOLD_DARK);
    canvas.fill_ellipse(ex, ey + 2, 2, 3, GOLD);
    canvas.fill_rect(ex - 2, ey + 1, ex + 2, ey + 3, GOLD);
    canvas.set(ex - 1, ey + 2, TOP_SHADE);
    canvas.set(ex + 1, ey + 2, TOP_SHADE);
    canvas.fill_rect(ex - 1, ey + 4, ex + 1, ey + 4, GOLD_LIGHT);
    canvas.set(ex, ey + 5, GOLD_DARK);
}

fn draw_torso(canvas: &mut Canvas, cx: i32, top: i32) {
    let bottom = top + 13;
    // Dark sleeveless top with muscular chest/ab shading.
    canvas.fill_ellipse(cx, top + 4, 8, 5, TOP);
    canvas.fill_rect(cx - 7, top + 3, cx + 7, bottom, TOP);
    canvas.fill_rect(cx - 7, top + 1, cx - 5, top + 4, TOP_LIGHT);
    canvas.fill_rect(cx + 5, top + 2, cx + 7, bottom - 1, TOP_SHADE);
    canvas.fill_ellipse(cx + 6, top + 6, 2, 4, TOP_SHADE);
    canvas.fill_rect(cx - 4, top + 3, cx - 1, top + 3, TOP_LIGHT);
    canvas.fill_rect(cx + 1, top + 3, cx + 4, top + 3, TOP_LIGHT);
    canvas.set(cx - 4, top + 6, TOP_LIGHT);
    canvas.set(cx + 4, top + 6, TOP_SHADE);
    canvas.fill_rect(cx - 1, top + 5, cx, top + 10, TOP_SHADE);
    canvas.set(cx - 2, top + 8, TOP_SHADE);
    canvas.set(cx + 2, top + 8, TOP_SHADE);
    // Neck.
    canvas.fill_rect(cx - 2, top - 4, cx + 2, top, SKIN_SHADE);
    canvas.fill_rect(cx - 2, top - 4, cx + 1, top - 1, SKIN);
    // High Black Bulls collar flanking the neck.
    canvas.fill_triangle(
        (cx - 11, top + 1),
        (cx - 6, top - 6),
        (cx - 4, top + 1),
        ROBE,
    );
    canvas.fill_triangle(
        (cx + 11, top + 1),
        (cx + 6, top - 6),
        (cx + 4, top + 1),
        ROBE,
    );
    canvas.set(cx - 6, top - 6, GOLD);
    canvas.set(cx + 6, top - 6, GOLD);
    canvas.fill_rect(cx - 8, top, cx - 7, top + 1, GOLD);
    canvas.fill_rect(cx + 7, top, cx + 8, top + 1, GOLD);
    // Open black robe lapels with gold trim.
    canvas.fill_triangle(
        (cx - 10, top + 1),
        (cx - 5, top),
        (cx - 8, bottom + 1),
        ROBE,
    );
    canvas.fill_triangle(
        (cx - 8, top + 1),
        (cx - 5, top - 1),
        (cx - 5, top + 5),
        ROBE,
    );
    canvas.fill_triangle(
        (cx + 10, top + 1),
        (cx + 5, top),
        (cx + 8, bottom + 1),
        ROBE,
    );
    canvas.fill_triangle(
        (cx + 8, top + 1),
        (cx + 5, top - 1),
        (cx + 5, top + 5),
        ROBE,
    );
    for y in (top + 2)..=bottom {
        let inset = (y - top) / 4;
        canvas.set(cx - 7 + inset, y, GOLD_DARK);
        canvas.set(cx + 7 - inset, y, GOLD_DARK);
    }
    draw_bull_emblem(canvas, cx, top + 4);
}

fn draw_arm(
    canvas: &mut Canvas,
    shoulder: (i32, i32),
    elbow: (i32, i32),
    hand: (i32, i32),
    style: ArmStyle,
) {
    let (base, light, shade) = match style {
        ArmStyle::Skin => (SKIN, SKIN_LIGHT, SKIN_SHADE),
        ArmStyle::Dark => (BLACK_ARM, BLACK_ARM_LIGHT, HORN_LIGHT),
    };
    canvas.capsule_shaded(shoulder, elbow, 3, base, light, shade);
    canvas.capsule_shaded(elbow, hand, 2, base, light, shade);
    canvas.fill_circle(hand.0, hand.1, 3, base);
    canvas.set(hand.0 - 1, hand.1 - 1, light);
    canvas.set(hand.0 + 1, hand.1 + 1, shade);
    canvas.set(shoulder.0, shoulder.1 - 1, light);
    if style == ArmStyle::Dark {
        canvas.fill_rect(elbow.0 - 1, elbow.1 - 1, elbow.0, elbow.1 + 1, AURA_LIGHT);
        canvas.set(shoulder.0 + 1, shoulder.1 + 2, AURA_LIGHT);
        canvas.set(hand.0, hand.1 - 2, AURA_LIGHT);
        canvas.set(hand.0 - 2, hand.1 + 1, AURA_LIGHT);
    }
}

fn arms_relaxed(canvas: &mut Canvas, cx: i32, oy: i32, swing_left: i32, swing_right: i32) {
    let l_sh = (cx - 8, 39 + oy);
    let r_sh = (cx + 8, 39 + oy);
    let l_elbow = (cx - 12 + swing_left / 2, 44 + oy);
    let l_hand = (cx - 13 + swing_left, 50 + oy - swing_left / 2);
    let r_elbow = (cx + 12 + swing_right / 2, 44 + oy);
    let r_hand = (cx + 13 + swing_right, 50 + oy - swing_right / 2);
    draw_arm(canvas, l_sh, l_elbow, l_hand, ArmStyle::Skin);
    draw_arm(canvas, r_sh, r_elbow, r_hand, ArmStyle::Skin);
}

fn draw_hair_back(canvas: &mut Canvas, cx: i32, cy: i32, lean: i32) {
    canvas.fill_ellipse(cx, cy - 4, 11, 7, HAIR);
    canvas.fill_ellipse(cx + 5, cy - 3, 6, 6, HAIR_SHADE);
    // Tall messy ash-blond spikes leaning with the motion.
    canvas.fill_triangle(
        (cx - 4, cy - 6),
        (cx + 3, cy - 7),
        (cx + 1 + lean, cy - 21),
        HAIR,
    );
    canvas.fill_triangle(
        (cx - 3, cy - 7),
        (cx - 1, cy - 7),
        (cx + lean, cy - 17),
        HAIR_LIGHT,
    );
    canvas.fill_triangle(
        (cx - 9, cy - 5),
        (cx - 4, cy - 7),
        (cx - 5 + lean, cy - 18),
        HAIR,
    );
    canvas.fill_triangle(
        (cx - 8, cy - 6),
        (cx - 6, cy - 7),
        (cx - 6 + lean, cy - 14),
        HAIR_LIGHT,
    );
    canvas.fill_triangle(
        (cx + 2, cy - 7),
        (cx + 8, cy - 4),
        (cx + 7 + lean, cy - 19),
        HAIR,
    );
    canvas.fill_triangle(
        (cx + 4, cy - 6),
        (cx + 6, cy - 5),
        (cx + 6 + lean, cy - 14),
        HAIR_SHADE,
    );
    canvas.fill_triangle(
        (cx - 11, cy - 3),
        (cx - 8, cy - 5),
        (cx - 14 + lean / 2, cy - 9),
        HAIR_SHADE,
    );
    canvas.fill_triangle(
        (cx + 8, cy - 4),
        (cx + 11, cy - 1),
        (cx + 14 + lean / 2, cy - 8),
        HAIR,
    );
    canvas.fill_triangle(
        (cx - 6, cy - 6),
        (cx - 2, cy - 7),
        (cx - 9 + lean, cy - 13),
        HAIR,
    );
    canvas.fill_triangle(
        (cx + 3, cy - 6),
        (cx + 6, cy - 5),
        (cx + 11 + lean, cy - 13),
        HAIR_SHADE,
    );
    // Side tufts.
    canvas.fill_triangle(
        (cx - 11, cy - 2),
        (cx - 8, cy - 5),
        (cx - 12 + lean / 2, cy + 3),
        HAIR_SHADE,
    );
    canvas.fill_triangle(
        (cx + 11, cy - 2),
        (cx + 8, cy - 5),
        (cx + 12 + lean / 2, cy + 3),
        HAIR_SHADE,
    );
}

fn draw_headband(canvas: &mut Canvas, cx: i32, cy: i32) {
    let top = cy - 8;
    canvas.fill_rect(cx - 10, top, cx + 10, top + 2, BAND);
    canvas.fill_rect(cx - 9, top, cx + 9, top, BAND_LIGHT);
    canvas.fill_rect(cx - 10, top + 2, cx + 10, top + 2, HORN);
    // Tiny gold bull-horn mark at the centre of the headband.
    canvas.set(cx - 2, top + 1, GOLD);
    canvas.set(cx + 2, top + 1, GOLD);
    canvas.set(cx - 1, top + 1, GOLD_LIGHT);
    canvas.set(cx + 1, top + 1, GOLD_LIGHT);
    canvas.set(cx, top + 2, GOLD);
}

fn draw_brows(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let y = cy - 4;
    let inner_drop = match face.eyes {
        Eyes::Fierce | Eyes::Wide => 2,
        _ => 1,
    };
    for side in [-1, 1] {
        let ex = cx + side * 4;
        let outer = (ex + side * 3, y);
        let inner = (ex - side * 2, y + inner_drop);
        canvas.capsule(outer, inner, 0, BROW);
        canvas.capsule((outer.0, outer.1 + 1), (inner.0, inner.1 + 1), 0, BROW);
        canvas.capsule((outer.0, outer.1 - 1), (inner.0, inner.1 - 1), 0, BROW);
    }
}

fn draw_eyes(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let ey = cy + 2;
    for side in [-1, 1] {
        let ex = cx + side * 4;
        match face.eyes {
            Eyes::Blink => {
                closed_eye(canvas, ex, ey);
                canvas.fill_rect(ex - 2, ey, ex + 2, ey, PUPIL);
                canvas.set(ex - 3, ey - 1, PUPIL);
                canvas.set(ex + 3, ey - 1, PUPIL);
            }
            Eyes::Open | Eyes::Fierce | Eyes::Wide => {
                canvas.fill_ellipse(ex, ey, 3, 3, EYE_WHITE);
                let ix = ex;
                canvas.fill_circle(ix, ey + 1, 2, IRIS);
                canvas.fill_circle(ix, ey, 1, IRIS_LIGHT);
                canvas.fill_rect(ix, ey + 1, ix, ey + 2, PUPIL);
                canvas.set(ix - 1, ey, HIGHLIGHT);
                canvas.set(ix - 2, ey + 2, IRIS);
                canvas.set(ix + 2, ey + 2, IRIS);
                // Upper lid / lash line for a determined look.
                canvas.set(ex + side * 3, ey - 2, PUPIL);
                canvas.set(ex + side * 2, ey - 2, PUPIL);
                canvas.set(ex + side * 3, ey - 1, PUPIL);
            }
        }
    }
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: Mouth) {
    let y = cy + 6;
    match mouth {
        Mouth::Smile => {
            canvas.fill_rect(cx - 1, y, cx + 1, y, MOUTH);
            canvas.set(cx - 2, y - 1, MOUTH);
            canvas.set(cx + 2, y - 1, MOUTH);
        }
        Mouth::Grit => {
            canvas.fill_rect(cx - 2, y, cx + 2, y + 1, MOUTH_INSIDE);
            canvas.fill_rect(cx - 2, y, cx + 2, y, TEETH);
            canvas.set(cx, y, MOUTH_INSIDE);
            canvas.set(cx, y + 1, MOUTH_INSIDE);
        }
        Mouth::Open => {
            canvas.fill_ellipse(cx, y + 1, 2, 2, MOUTH_INSIDE);
            canvas.set(cx - 1, y, TEETH);
            canvas.set(cx + 1, y, TEETH);
        }
        Mouth::Shout => {
            canvas.fill_rect(cx - 2, y - 1, cx + 2, y + 2, MOUTH_INSIDE);
            canvas.fill_rect(cx - 2, y - 1, cx + 2, y, TEETH);
            canvas.fill_rect(cx - 1, y + 2, cx + 1, y + 2, MOUTH_TONGUE);
        }
    }
}

fn draw_horn(canvas: &mut Canvas, cx: i32, cy: i32, growth: i32) {
    if growth <= 0 {
        return;
    }
    let base_y = cy - 5;
    let tip_y = (cy - 5 - growth).max(2);
    let tip_x = cx - 8 - growth / 2;
    canvas.fill_rect(cx - 9, base_y, cx - 2, base_y + 1, HORN);
    canvas.fill_triangle((cx - 9, base_y), (cx - 2, base_y - 1), (tip_x, tip_y), HORN);
    let steps = (base_y - tip_y).max(1);
    for i in 0..steps {
        let t = i as f64 / steps as f64;
        let x = (cx - 9) as f64 + (tip_x as f64 - (cx - 9) as f64) * t;
        let y = base_y as f64 + (tip_y as f64 - base_y as f64) * t;
        canvas.set(x.round() as i32 - 1, y.round() as i32, HORN_LIGHT);
    }
    canvas.set(cx - 8, base_y, HORN_LIGHT);
    canvas.fill_rect(cx - 7, base_y, cx - 4, base_y, HORN_LIGHT);
}

fn draw_head(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face, horn_growth: i32) {
    // Ears.
    canvas.fill_ellipse(cx - 10, cy + 2, 2, 3, SKIN);
    canvas.fill_ellipse(cx + 10, cy + 2, 2, 3, SKIN);
    canvas.set(cx - 10, cy + 3, SKIN_SHADE);
    canvas.set(cx + 10, cy + 3, SKIN_SHADE);
    // Back hair mass and spikes.
    draw_hair_back(canvas, cx, cy, face.hair_lean);
    // Face with a shaded right jaw and light chin.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    for dy in -6..=8 {
        let half = ellipse_half_width(9, 9, dy);
        if half > 0 {
            canvas.set(cx + half, cy + 1 + dy, SKIN_SHADE);
            if dy >= 2 {
                canvas.set(cx + half - 1, cy + 1 + dy, SKIN_SHADE);
            }
        }
    }
    canvas.fill_ellipse(cx - 2, cy + 6, 3, 2, SKIN_LIGHT);
    // Fringe highlights and sideburns over the band ends.
    canvas.fill_rect(
        cx - 7 + face.hair_lean / 2,
        cy - 7,
        cx - 5 + face.hair_lean / 2,
        cy - 7,
        HAIR_LIGHT,
    );
    canvas.fill_rect(
        cx + 3 + face.hair_lean / 2,
        cy - 8,
        cx + 5 + face.hair_lean / 2,
        cy - 8,
        HAIR_LIGHT,
    );
    canvas.fill_triangle((cx - 11, cy - 4), (cx - 8, cy - 5), (cx - 9, cy + 3), HAIR);
    canvas.fill_triangle((cx + 11, cy - 4), (cx + 8, cy - 5), (cx + 9, cy + 3), HAIR);
    draw_headband(canvas, cx, cy);
    // Small strands poking out at the temples below the band.
    canvas.fill_triangle(
        (cx - 9, cy - 5),
        (cx - 6, cy - 5),
        (cx - 8, cy - 1),
        HAIR_SHADE,
    );
    canvas.fill_triangle(
        (cx + 9, cy - 5),
        (cx + 6, cy - 5),
        (cx + 8, cy - 1),
        HAIR_SHADE,
    );
    draw_brows(canvas, cx, cy, face);
    draw_eyes(canvas, cx, cy, face);
    canvas.set(cx, cy + 4, SKIN_SHADE);
    draw_mouth(canvas, cx, cy, face.mouth);
    draw_horn(canvas, cx, cy, horn_growth);
}

fn draw_broad_blade(
    canvas: &mut Canvas,
    guard: (i32, i32),
    tip: (i32, i32),
    half_w: i32,
    chip_phase: i32,
) {
    let dx = (tip.0 - guard.0) as f64;
    let dy = (tip.1 - guard.1) as f64;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.0 {
        return;
    }
    let (ux, uy) = (dx / len, dy / len);
    let (nx, ny) = (-uy, ux);
    let margin = half_w as f64 + 2.0;
    let min_x = ((guard.0.min(tip.0) as f64) - margin).floor() as i32;
    let max_x = ((guard.0.max(tip.0) as f64) + margin).ceil() as i32;
    let min_y = ((guard.1.min(tip.1) as f64) - margin).floor() as i32;
    let max_y = ((guard.1.max(tip.1) as f64) + margin).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f64 - guard.0 as f64;
            let py = y as f64 - guard.1 as f64;
            let t = px * ux + py * uy;
            if t < -0.5 || t > len + 0.5 {
                continue;
            }
            let s = px * nx + py * ny;
            let tip_t = ((len - t) / 5.0).clamp(0.0, 1.0);
            let hw = (half_w as f64 * (0.2 + 0.8 * tip_t)).max(0.6);
            let notch = s > hw - 1.8
                && t > 5.0
                && t < len - 3.0
                && ((t as i32 + chip_phase).rem_euclid(16) / 5) % 4 == 0;
            let limit = if notch { hw - 1.8 } else { hw };
            if s.abs() > limit {
                continue;
            }
            let color = if notch {
                continue;
            } else if s > hw - 1.3 {
                let m = (t as i32 + chip_phase).rem_euclid(9);
                if m == 0 || m == 1 {
                    SWORD_RUST_LIGHT
                } else if m % 3 == 0 {
                    SWORD_RUST
                } else {
                    SWORD_EDGE
                }
            } else if s < -hw + 1.2 {
                SWORD_EDGE
            } else if s.abs() < 1.1 && (t as i32 + chip_phase).rem_euclid(10) < 6 {
                SWORD_LIGHT
            } else if (t as i32 + chip_phase).rem_euclid(13) == 0 && s.abs() < hw - 1.0 {
                SWORD_RUST
            } else {
                SWORD
            };
            canvas.set(x, y, color);
        }
    }
}

fn draw_greatsword(
    canvas: &mut Canvas,
    guard: (i32, i32),
    tip: (i32, i32),
    half_w: i32,
    chip_phase: i32,
) {
    draw_broad_blade(canvas, guard, tip, half_w, chip_phase);
    let dx = (tip.0 - guard.0) as f64;
    let dy = (tip.1 - guard.1) as f64;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / len, dy / len);
    let (nx, ny) = (-uy, ux);
    // Bandage-wrapped grip extending away from the blade.
    for i in 0..=10 {
        let t = i as f64;
        for s in -2i32..=2 {
            let px = guard.0 as f64 - ux * t + nx * s as f64;
            let py = guard.1 as f64 - uy * t + ny * s as f64;
            let color = if s.abs() == 2 {
                WRAP_SHADE
            } else if (i + s + chip_phase).rem_euclid(4) == 0 {
                WRAP_LINE
            } else {
                WRAP
            };
            canvas.set(px.round() as i32, py.round() as i32, color);
        }
    }
    let pommel = (
        (guard.0 as f64 - ux * 11.0).round() as i32,
        (guard.1 as f64 - uy * 11.0).round() as i32,
    );
    canvas.fill_circle(pommel.0, pommel.1, 2, GOLD_DARK);
    canvas.set(pommel.0 - 1, pommel.1 - 1, GOLD);
    // Broad gold crossguard.
    let half_guard = half_w + 3;
    for s in -half_guard..=half_guard {
        for t in -1..=1 {
            let px = guard.0 as f64 + nx * s as f64 + ux * t as f64;
            let py = guard.1 as f64 + ny * s as f64 + uy * t as f64;
            let color = if t == 0 {
                if s.abs() == half_guard {
                    GOLD_DARK
                } else if s % 3 == 0 {
                    GOLD_LIGHT
                } else {
                    GOLD
                }
            } else {
                GOLD_DARK
            };
            canvas.set(px.round() as i32, py.round() as i32, color);
        }
    }
    canvas.set(guard.0, guard.1, GOLD_LIGHT);
}

#[cfg(test)]
fn is_grimoire_color(pixel: Rgba) -> bool {
    matches!(
        pixel,
        GRIMOIRE
            | GRIMOIRE_LIGHT
            | GRIMOIRE_SHADE
            | GRIMOIRE_PAGES
            | GRIMOIRE_PAGES_SHADE
            | GRIMOIRE_CLOVER
            | GRIMOIRE_GLOW
    )
}

/// Closed worn grimoire tucked at his left hip (screen-left), with the
/// five-leaf clover emblem on its cover.
fn draw_grimoire_closed(details: &mut Canvas, cx: i32, oy: i32) {
    let x0 = cx - 11;
    let y0 = 44 + oy;
    details.fill_rect(x0, y0, x0 + 6, y0 + 7, GRIMOIRE);
    details.fill_rect(x0, y0, x0 + 1, y0 + 7, GRIMOIRE_SHADE);
    details.fill_rect(x0 + 2, y0, x0 + 5, y0, GRIMOIRE_LIGHT);
    details.fill_rect(x0 + 6, y0 + 1, x0 + 6, y0 + 6, GRIMOIRE_LIGHT);
    // Worn tattered corners and ragged page block.
    details.set(x0 + 6, y0 + 7, Rgba::transparent());
    details.set(x0 + 5, y0 + 7, Rgba::transparent());
    details.fill_rect(x0 + 1, y0 + 8, x0 + 4, y0 + 8, GRIMOIRE_PAGES);
    details.set(x0 + 3, y0 + 8, GRIMOIRE_PAGES_SHADE);
    details.set(x0, y0 + 8, GRIMOIRE_SHADE);
    // Five-leaf clover emblem.
    let ex = x0 + 4;
    let ey = y0 + 3;
    details.set(ex, ey, GRIMOIRE_SHADE);
    details.set(ex, ey - 2, GRIMOIRE_CLOVER);
    details.set(ex - 1, ey - 1, GRIMOIRE_CLOVER);
    details.set(ex + 1, ey - 1, GRIMOIRE_CLOVER);
    details.set(ex - 1, ey + 1, GRIMOIRE_CLOVER);
    details.set(ex + 1, ey + 1, GRIMOIRE_CLOVER);
    details.set(ex, ey + 2, GRIMOIRE_PAGES_SHADE);
}

/// Floating open grimoire that the sword is drawn out of or returned into.
fn draw_grimoire_open(details: &mut Canvas, cx: i32, cy: i32, phase: i32) {
    // Dark tattered cover.
    details.fill_rect(cx - 9, cy - 3, cx - 1, cy + 6, GRIMOIRE);
    details.fill_rect(cx + 1, cy - 3, cx + 9, cy + 6, GRIMOIRE);
    details.fill_rect(cx, cy - 4, cx, cy + 7, GRIMOIRE_SHADE);
    details.fill_rect(cx - 9, cy + 6, cx - 1, cy + 6, GRIMOIRE_SHADE);
    details.fill_rect(cx + 1, cy + 6, cx + 9, cy + 6, GRIMOIRE_SHADE);
    // Tattered outer corners.
    details.set(cx - 9, cy - 3, Rgba::transparent());
    details.set(cx + 9, cy - 3, Rgba::transparent());
    details.set(cx - 9, cy + 6, Rgba::transparent());
    details.set(cx + 9, cy + 6, Rgba::transparent());
    // Open parchment pages.
    details.fill_rect(cx - 8, cy - 2, cx - 1, cy + 5, GRIMOIRE_PAGES);
    details.fill_rect(cx + 1, cy - 2, cx + 8, cy + 5, GRIMOIRE_PAGES);
    details.fill_rect(cx - 8, cy + 5, cx - 1, cy + 5, GRIMOIRE_PAGES_SHADE);
    details.fill_rect(cx + 1, cy + 5, cx + 8, cy + 5, GRIMOIRE_PAGES_SHADE);
    // Worn ink lines on the pages.
    for row in [cy, cy + 2, cy + 4] {
        details.fill_rect(cx - 6, row, cx - 2, row, GRIMOIRE_PAGES_SHADE);
        details.fill_rect(cx + 2, row, cx + 6, row, GRIMOIRE_PAGES_SHADE);
    }
    // Five-leaf clover on the right page.
    let ex = cx + 4;
    let ey = cy + 1;
    details.set(ex, ey, GRIMOIRE_CLOVER);
    details.set(ex, ey - 1, GRIMOIRE_CLOVER);
    details.set(ex - 1, ey, GRIMOIRE_CLOVER);
    details.set(ex + 1, ey, GRIMOIRE_CLOVER);
    details.set(ex, ey + 1, GRIMOIRE_CLOVER);
    // Faint golden glow flickering around the open book.
    let spark = phase.rem_euclid(2);
    details.set(cx - 11 + spark, cy - 1, GRIMOIRE_GLOW);
    details.set(cx + 11 - spark, cy + 2, GRIMOIRE_GLOW);
    details.set(cx - 4 + spark, cy - 6, GRIMOIRE_GLOW);
    details.set(cx + 5 - spark, cy - 6, GRIMOIRE_GLOW);
}

/// Keeps the demon wing behind his body and cape like the original draw order.
fn mask_wing_behind_body(details: &mut Canvas, base: &Canvas) {
    for (index, pixel) in details.pixels.iter_mut().enumerate() {
        if !matches!(*pixel, WING_BLACK | WING_BONE | WING_MEMBRANE) {
            continue;
        }
        if base.pixels[index].a != 0 {
            *pixel = Rgba::transparent();
        }
    }
}

/// Gives unmirrored detail art a dark outline wherever the base silhouette
/// leaves a gap.
fn outline_details(details: &mut Canvas, base: &Canvas) {
    let source = details.pixels.clone();
    let width = details.width as i32;
    let height = details.height as i32;
    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) as usize;
            if source[index].a != 0 || base.pixels[index].a != 0 {
                continue;
            }
            let touches = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let nx = x + dx;
                let ny = y + dy;
                if nx < 0 || ny < 0 || nx >= width || ny >= height {
                    return false;
                }
                source[(ny * width + nx) as usize].a != 0
            });
            if touches {
                details.pixels[index] = OUTLINE;
            }
        }
    }
}

/// Finalizes an Asta frame with his unmirrored details layer (grimoire and the
/// asymmetric Black Form arm, horn and wing) anchored to the body centre.
fn finish_asta(canvas: Canvas, mut details: Canvas, effects: impl FnOnce(&mut Canvas)) -> Sprite {
    mask_wing_behind_body(&mut details, &canvas);
    outline_details(&mut details, &canvas);
    finish_layered(canvas, None, Some((details, BODY_CX)), effects)
}

fn lerp_i(a: i32, b: i32, t: f64) -> i32 {
    (a as f64 + (b as f64 - a as f64) * t).round() as i32
}

fn draw_wing(canvas: &mut Canvas, cx: i32, oy: i32, spread: i32, flap: i32) {
    let f = spread.clamp(0, 10) as f64 / 10.0;
    let root = (cx - 5, 37 + oy);
    let wrist = (
        lerp_i(cx - 8, cx - 13, f),
        lerp_i(33 + oy, 27 + oy - flap, f),
    );
    let tip_upper = (
        lerp_i(cx - 10, cx - 21, f),
        lerp_i(28 + oy, 8 + oy - flap * 2, f),
    );
    let tip_mid = (
        lerp_i(cx - 11, cx - 23, f),
        lerp_i(32 + oy, 22 + oy - flap, f),
    );
    let tip_low = (
        lerp_i(cx - 10, cx - 20, f),
        lerp_i(37 + oy, 36 + oy + flap, f),
    );
    // Black ragged demon wing membrane.
    canvas.fill_triangle(root, wrist, tip_upper, WING_BLACK);
    canvas.fill_triangle(wrist, tip_upper, tip_mid, WING_BLACK);
    canvas.fill_triangle(wrist, tip_mid, tip_low, WING_BLACK);
    // Tattered edges.
    let tatter = ((tip_mid.0 + tip_low.0) / 2, (tip_mid.1 + tip_low.1) / 2);
    canvas.fill_triangle(
        (tatter.0 - 3, tatter.1),
        (tatter.0 + 2, tatter.1),
        (tatter.0 - 1, tatter.1 + 4),
        WING_BLACK,
    );
    canvas.fill_triangle(
        (tip_upper.0 + 5, tip_upper.1 + 5),
        (tip_mid.0 + 5, tip_mid.1 - 1),
        (tip_mid.0 + 3, tip_mid.1 + 5),
        WING_BLACK,
    );
    // Pale ragged membrane streaks between the black panels.
    canvas.fill_triangle(
        wrist,
        tip_mid,
        ((tip_mid.0 + tip_low.0) / 2, (tip_mid.1 + tip_low.1) / 2),
        WING_MEMBRANE,
    );
    canvas.fill_triangle(
        wrist,
        tip_upper,
        ((tip_upper.0 + tip_mid.0) / 2, (tip_upper.1 + tip_mid.1) / 2),
        WING_MEMBRANE,
    );
    // White bones and finger claws.
    canvas.capsule(root, wrist, 1, WING_BONE);
    canvas.capsule(wrist, tip_upper, 0, WING_BONE);
    canvas.capsule(wrist, tip_mid, 0, WING_BONE);
    canvas.capsule(wrist, tip_low, 0, WING_BONE);
    canvas.fill_circle(tip_upper.0, tip_upper.1, 1, WING_BONE);
    canvas.fill_circle(tip_mid.0, tip_mid.1, 1, WING_BONE);
    canvas.fill_circle(tip_low.0, tip_low.1, 1, WING_BONE);
}

fn draw_aura_tongue(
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
        let wobble = if ((i + phase) / 4) % 2 == 0 {
            0
        } else if phase % 2 == 0 {
            1
        } else {
            -1
        };
        let half = ((max_half as f32 * (1.0 - t).powf(0.75)).round() as i32).max(1);
        let center = cx + wobble;
        for x in (center - half)..=(center + half) {
            let a = (x - center).abs();
            let color = if a == half {
                AURA
            } else if a == half - 1 {
                AURA_LIGHT
            } else if i > height - 4 {
                AURA_LIGHT
            } else {
                AURA_DARK
            };
            set_over_empty(canvas, x, y, color);
        }
    }
}

fn draw_black_aura(canvas: &mut Canvas, index: usize, intensity: i32) {
    let p = index as i32;
    let shift = p % 2;
    // Flickering crimson wisp on the back side, always present in the build-up.
    let base_y = 39 - (p % 3);
    for i in 0..=10 {
        let y = base_y - i;
        if !(20..=39).contains(&y) {
            continue;
        }
        let x = 4 + if (i / 2 + p).rem_euclid(3) == 0 { 1 } else { 0 };
        set_over_empty(canvas, x, y, if i % 3 == 0 { AURA_LIGHT } else { AURA });
        set_over_empty(canvas, x + 1, y, AURA_LIGHT);
    }
    if intensity >= 2 {
        draw_aura_tongue(canvas, 8 + shift, 61, 22 + intensity * 2, 3, p);
        draw_aura_tongue(canvas, 15, 61, 16 + intensity * 2, 2, p + 1);
        draw_aura_tongue(canvas, 56 - shift, 61, 22 + intensity * 2, 3, p + 2);
        draw_aura_tongue(canvas, 49, 61, 16 + intensity * 2, 2, p + 3);
    }
    if intensity >= 4 {
        draw_aura_tongue(canvas, 22, 62, 14 + intensity, 2, p + 4);
        draw_aura_tongue(canvas, 42, 62, 16 + intensity, 2, p + 5);
    }
    let particles = intensity.max(1) + 4;
    for k in 0..particles {
        let x = 4 + (k * 11 + p * 7).rem_euclid(56);
        let y = 8 + (k * 9 + p * 5).rem_euclid(48);
        let color = if (k + p).rem_euclid(3) == 0 {
            AURA_LIGHT
        } else if (k + p).rem_euclid(3) == 1 {
            AURA
        } else {
            AURA_DARK
        };
        set_over_empty(canvas, x, y, color);
        if (k + p) % 4 == 0 {
            set_over_empty(canvas, x + 1, y, color);
        }
    }
}

fn draw_slash_arc(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    radius: f64,
    a0: f64,
    a1: f64,
    color: Rgba,
) {
    let steps = (((a1 - a0).abs() * radius) * 1.5).ceil().max(4.0) as i32;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let angle = a0 + (a1 - a0) * t;
        let x = cx + (angle.cos() * radius).round() as i32;
        let y = cy + (angle.sin() * radius).round() as i32;
        set_over_empty(canvas, x, y, color);
        set_over_empty(canvas, x, y + 1, color);
        if i % 3 == 0 {
            set_over_empty(canvas, x + 1, y, color);
        }
    }
}

fn draw_impact_burst(canvas: &mut Canvas, cx: i32, cy: i32) {
    for k in 0..8 {
        let angle = k as f64 * std::f64::consts::FRAC_PI_4 + 0.2;
        for step in 4..=9 {
            if step >= 7 || k % 2 == 0 {
                let x = cx + (angle.cos() * step as f64).round() as i32;
                let y = cy + (angle.sin() * step as f64).round() as i32;
                let color = if k % 3 == 0 { GOLD_LIGHT } else { AURA_LIGHT };
                set_over_empty(canvas, x, y, color);
            }
        }
    }
}

fn draw_shout_marks(canvas: &mut Canvas, cx: i32, cy: i32, phase: i32, strength: i32) {
    let streaks = [
        ((44, 13), (51, 6)),
        ((48, 20), (57, 17)),
        ((45, 27), (54, 29)),
        ((19, 13), (12, 7)),
        ((15, 22), (7, 20)),
        ((18, 30), (10, 34)),
    ];
    for (i, &(start, end)) in streaks.iter().enumerate() {
        if i as i32 >= strength {
            continue;
        }
        let wobble = ((phase + i as i32) % 2) * 1;
        let adj = if end.0 > cx { wobble } else { -wobble };
        let ey = end.1 + if (phase + i as i32) % 3 == 0 { 1 } else { 0 };
        let color = if (i + phase as usize) % 2 == 0 {
            GOLD_LIGHT
        } else {
            AURA_LIGHT
        };
        line_over_empty(canvas, (start.0 + adj, start.1), (end.0 + adj, ey), color);
    }
    let sparks = 4 + strength.max(0) as usize;
    for k in 0..sparks {
        let x = 44 + (k as i32 * 7 + phase * 5).rem_euclid(18);
        let y = 6 + (k as i32 * 5 + phase * 3).rem_euclid(25);
        let color = if k % 2 == 0 { GOLD_LIGHT } else { AURA_LIGHT };
        set_over_empty(canvas, x, y, color);
        if k % 3 == 0 {
            set_over_empty(canvas, x + 1, y, GOLD_LIGHT);
        }
    }
    set_over_empty(canvas, cx + 12, cy - 16, GOLD_LIGHT);
}

fn grip_hands(guard: (i32, i32), tip: (i32, i32)) -> ((i32, i32), (i32, i32)) {
    let dx = (guard.0 - tip.0) as f64;
    let dy = (guard.1 - tip.1) as f64;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (hx, hy) = (dx / len, dy / len);
    let hand_a = (
        (guard.0 as f64 + hx * 2.5).round() as i32,
        (guard.1 as f64 + hy * 2.5).round() as i32,
    );
    let hand_b = (
        (guard.0 as f64 + hx * 7.0).round() as i32,
        (guard.1 as f64 + hy * 7.0).round() as i32,
    );
    (hand_a, hand_b)
}

fn draw_two_hand_arms(
    canvas: &mut Canvas,
    cx: i32,
    oy: i32,
    hand_a: (i32, i32),
    hand_b: (i32, i32),
) {
    let (left_hand, right_hand) = if hand_a.0 <= hand_b.0 {
        (hand_a, hand_b)
    } else {
        (hand_b, hand_a)
    };
    let l_sh = (cx - 8, 39 + oy);
    let r_sh = (cx + 8, 39 + oy);
    let l_elbow = (
        (l_sh.0 + left_hand.0) / 2 - 2,
        (l_sh.1 + left_hand.1) / 2 + 3,
    );
    let r_elbow = (
        (r_sh.0 + right_hand.0) / 2 + 2,
        (r_sh.1 + right_hand.1) / 2 + 2,
    );
    draw_arm(canvas, l_sh, l_elbow, left_hand, ArmStyle::Skin);
    draw_arm(canvas, r_sh, r_elbow, right_hand, ArmStyle::Skin);
}

fn draw_slash_arms(
    canvas: &mut Canvas,
    cx: i32,
    oy: i32,
    grip_hand: (i32, i32),
    left_hand: (i32, i32),
) {
    let r_sh = (cx + 8, 39 + oy);
    let r_elbow = (
        (r_sh.0 + grip_hand.0) / 2 + 2,
        (r_sh.1 + grip_hand.1) / 2 + 1,
    );
    draw_arm(canvas, r_sh, r_elbow, grip_hand, ArmStyle::Skin);
    let l_sh = (cx - 8, 39 + oy);
    let l_elbow = (
        (l_sh.0 + left_hand.0) / 2 - 2,
        (l_sh.1 + left_hand.1) / 2 + 2,
    );
    draw_arm(canvas, l_sh, l_elbow, left_hand, ArmStyle::Skin);
}

fn draw_grip_fist(canvas: &mut Canvas, hand: (i32, i32)) {
    canvas.fill_circle(hand.0, hand.1, 3, SKIN);
    canvas.set(hand.0 - 1, hand.1 - 1, SKIN_LIGHT);
    canvas.set(hand.0 + 1, hand.1 + 1, SKIN_SHADE);
}

fn draw_grip_fists(canvas: &mut Canvas, hand_a: (i32, i32), hand_b: (i32, i32)) {
    for hand in [hand_a, hand_b] {
        draw_grip_fist(canvas, hand);
    }
}

fn idle(index: usize) -> Sprite {
    let index = index % 3;
    let cx = BODY_CX;
    let (bob, swing, cape, face) = match index {
        0 => (0, 0, Cape::still(), Face::new(Eyes::Open, Mouth::Smile)),
        1 => (
            -1,
            1,
            Cape { sway: -1, lift: 0 },
            Face::new(Eyes::Open, Mouth::Smile).head(0, -1).hair(1),
        ),
        _ => (0, 0, Cape::still(), Face::new(Eyes::Blink, Mouth::Smile)),
    };
    let oy = bob;
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    draw_cape(&mut canvas, cx, oy, cape);
    draw_legs(&mut canvas, cx, oy, [Leg::plant(-5), Leg::plant(5)]);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(
        &mut canvas,
        cx + face.head_dx,
        24 + oy + face.head_dy,
        &face,
        0,
    );
    arms_relaxed(&mut canvas, cx, oy, swing, -swing);
    draw_grimoire_closed(&mut details, cx, oy);
    finish_asta(canvas, details, |_| {})
}

fn walk(index: usize) -> Sprite {
    let index = index % 4;
    let cx = BODY_CX;
    let (bob, legs, swing_l, swing_r, cape, lean) = match index {
        0 => (
            0,
            [Leg::plant(-7), Leg::plant(7)],
            4,
            -4,
            Cape { sway: -3, lift: 0 },
            -1,
        ),
        1 => (
            -1,
            [Leg::step(-3, 2), Leg::plant(4)],
            1,
            -1,
            Cape { sway: -1, lift: 1 },
            0,
        ),
        2 => (
            0,
            [Leg::plant(7), Leg::plant(-7)],
            -4,
            4,
            Cape { sway: -3, lift: 0 },
            -1,
        ),
        _ => (
            -1,
            [Leg::plant(-4), Leg::step(4, 2)],
            -1,
            1,
            Cape { sway: -1, lift: 1 },
            -2,
        ),
    };
    let oy = bob;
    let face = Face::new(Eyes::Open, Mouth::Smile).hair(lean);
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    draw_cape(&mut canvas, cx, oy, cape);
    draw_legs(&mut canvas, cx, oy, legs);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(&mut canvas, cx, 24 + oy, &face, 0);
    arms_relaxed(&mut canvas, cx, oy, swing_l, swing_r);
    draw_grimoire_closed(&mut details, cx, oy);
    finish_asta(canvas, details, |_| {})
}

struct SlashPose {
    bob: i32,
    legs: [Leg; 2],
    face: Face,
    cape: Cape,
    guard: (i32, i32),
    tip: (i32, i32),
    front: bool,
    two_handed: bool,
    left_hand: (i32, i32),
    smear: Option<(f64, f64, f64)>,
    burst: bool,
}

fn slash(index: usize) -> Sprite {
    let index = index % 8;
    match index {
        0 => slash_draw(),
        7 => slash_return(),
        _ => slash_swing(index),
    }
}

fn slash_draw() -> Sprite {
    let cx = BODY_CX;
    let oy = 0;
    let face = Face::new(Eyes::Fierce, Mouth::Grit).hair(-1);
    let guard = (17, 34);
    let tip = (12, 6);
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    draw_cape(&mut canvas, cx, oy, Cape { sway: -1, lift: 1 });
    draw_greatsword(&mut canvas, guard, tip, 4, 0);
    draw_legs(&mut canvas, cx, oy, [Leg::plant(-5), Leg::plant(5)]);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(&mut canvas, cx, 24 + oy, &face, 0);
    // His right arm (screen-left) reaches for the hilt emerging from the book.
    draw_arm(
        &mut canvas,
        (cx - 8, 39 + oy),
        (cx - 12, 36 + oy),
        (18, 31),
        ArmStyle::Skin,
    );
    draw_arm(
        &mut canvas,
        (cx + 8, 39 + oy),
        (cx + 13, 44 + oy),
        (cx + 13, 50 + oy),
        ArmStyle::Skin,
    );
    draw_grimoire_open(&mut details, 15, 37, 0);
    finish_asta(canvas, details, |_| {})
}

fn slash_return() -> Sprite {
    let cx = BODY_CX;
    let oy = 0;
    let face = Face::new(Eyes::Open, Mouth::Smile);
    let guard = (22, 31);
    let tip = (17, 45);
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    draw_cape(&mut canvas, cx, oy, Cape::still());
    draw_greatsword(&mut canvas, guard, tip, 4, 7);
    draw_legs(&mut canvas, cx, oy, [Leg::plant(-5), Leg::plant(5)]);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(&mut canvas, cx, 24 + oy, &face, 0);
    let (hand_a, _) = grip_hands(guard, tip);
    draw_arm(
        &mut canvas,
        (cx - 8, 39 + oy),
        (cx - 11, 35 + oy),
        hand_a,
        ArmStyle::Skin,
    );
    draw_arm(
        &mut canvas,
        (cx + 8, 39 + oy),
        (cx + 13, 43 + oy),
        (cx + 13, 50 + oy),
        ArmStyle::Skin,
    );
    draw_grimoire_open(&mut details, 15, 43, 1);
    finish_asta(canvas, details, |_| {})
}

fn slash_swing(index: usize) -> Sprite {
    let cx = BODY_CX;
    let pose = match index {
        1 => SlashPose {
            bob: 1,
            legs: [Leg::plant(-6), Leg::plant(8)],
            face: Face::new(Eyes::Fierce, Mouth::Grit).head(-2, 2).hair(-2),
            cape: Cape { sway: 2, lift: 0 },
            guard: (39, 32),
            tip: (12, 5),
            front: false,
            two_handed: true,
            left_hand: (0, 0),
            smear: None,
            burst: false,
        },
        2 => SlashPose {
            bob: 0,
            legs: [Leg::plant(-5), Leg::plant(7)],
            face: Face::new(Eyes::Fierce, Mouth::Grit).hair(1),
            cape: Cape { sway: -1, lift: 1 },
            guard: (41, 32),
            tip: (17, 4),
            front: false,
            two_handed: false,
            left_hand: (17, 38),
            smear: Some((28.0, -2.45, -2.05)),
            burst: false,
        },
        3 => SlashPose {
            bob: -1,
            legs: [Leg::plant(-5), Leg::plant(7)],
            face: Face::new(Eyes::Fierce, Mouth::Open).hair(2),
            cape: Cape { sway: -3, lift: 2 },
            guard: (44, 34),
            tip: (58, 4),
            front: true,
            two_handed: false,
            left_hand: (15, 30),
            smear: Some((28.0, -2.4, -1.05)),
            burst: false,
        },
        4 => SlashPose {
            bob: 1,
            legs: [Leg::plant(-6), Leg::plant(8)],
            face: Face::new(Eyes::Fierce, Mouth::Shout).head(2, 1).hair(2),
            cape: Cape { sway: -4, lift: 3 },
            guard: (45, 39),
            tip: (59, 61),
            front: true,
            two_handed: false,
            left_hand: (14, 36),
            smear: Some((28.0, -2.3, 0.55)),
            burst: true,
        },
        5 => SlashPose {
            bob: 1,
            legs: [Leg::plant(-6), Leg::plant(7)],
            face: Face::new(Eyes::Fierce, Mouth::Grit).head(1, 1).hair(1),
            cape: Cape { sway: -2, lift: 2 },
            guard: (41, 41),
            tip: (57, 61),
            front: true,
            two_handed: false,
            left_hand: (16, 42),
            smear: Some((27.0, -1.7, 1.05)),
            burst: false,
        },
        _ => SlashPose {
            bob: 0,
            legs: [Leg::plant(-5), Leg::plant(6)],
            face: Face::new(Eyes::Fierce, Mouth::Grit),
            cape: Cape { sway: -1, lift: 1 },
            guard: (40, 40),
            tip: (54, 60),
            front: true,
            two_handed: false,
            left_hand: (19, 47),
            smear: Some((26.0, -0.9, 0.95)),
            burst: false,
        },
    };
    let oy = pose.bob;
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    if !pose.front {
        draw_greatsword(&mut canvas, pose.guard, pose.tip, 4, index as i32);
    }
    draw_cape(&mut canvas, cx, oy, pose.cape);
    draw_legs(&mut canvas, cx, oy, pose.legs);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(
        &mut canvas,
        cx + pose.face.head_dx,
        24 + oy + pose.face.head_dy,
        &pose.face,
        0,
    );
    let (hand_a, hand_b) = grip_hands(pose.guard, pose.tip);
    if pose.two_handed {
        draw_two_hand_arms(&mut canvas, cx, oy, hand_a, hand_b);
    } else {
        draw_slash_arms(
            &mut canvas,
            cx,
            oy,
            hand_a,
            (pose.left_hand.0, pose.left_hand.1 + oy),
        );
    }
    if pose.front {
        draw_greatsword(&mut canvas, pose.guard, pose.tip, 4, index as i32);
        if pose.two_handed {
            draw_grip_fists(&mut canvas, hand_a, hand_b);
        } else {
            draw_grip_fist(&mut canvas, hand_a);
        }
    }
    draw_grimoire_closed(&mut details, cx, oy);
    finish_asta(canvas, details, |effects| {
        if let Some((radius, a0, a1)) = pose.smear {
            draw_slash_arc(effects, 33, 34, radius, a0, a1, AURA_LIGHT);
            draw_slash_arc(effects, 33, 34, radius - 2.0, a0 + 0.1, a1 - 0.05, AURA);
        }
        if pose.burst {
            draw_impact_burst(effects, 52, 49);
        }
    })
}

fn black_form(index: usize) -> Sprite {
    let index = index % 8;
    let cx = BODY_CX;
    let bob = [1, 0, -1, -1, -1, -1, 0, -1][index];
    let oy = bob;
    let wing_spread = [0, 2, 5, 7, 9, 10, 9, 8][index];
    let wing_flap = [0, 0, 1, 2, 0, -1, 1, 0][index];
    let horn_growth = [2, 6, 10, 13, 15, 15, 15, 15][index];
    let intensity = [1, 2, 3, 4, 5, 5, 5, 5][index];
    let cape_sway = [-1, -2, -2, -1, -2, -1, -2, -1][index];
    let cape_lift = [0, 1, 2, 2, 3, 2, 3, 2][index];
    let eyes = if index == 1 { Eyes::Wide } else { Eyes::Fierce };
    let mouth = if index < 2 {
        Mouth::Grit
    } else if index < 4 {
        Mouth::Open
    } else {
        Mouth::Grit
    };
    let face = Face::new(eyes, mouth)
        .head(
            if index % 2 == 0 { 0 } else { 1 },
            if index < 2 { 1 } else { 0 },
        )
        .hair(if index % 2 == 0 { -1 } else { 1 });
    let legs = if index == 0 {
        [Leg::step(-5, 0), Leg::step(6, 0)]
    } else {
        [Leg::plant(-4), Leg::plant(5)]
    };
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    draw_cape(
        &mut canvas,
        cx,
        oy,
        Cape {
            sway: cape_sway,
            lift: cape_lift,
        },
    );
    draw_legs(&mut canvas, cx, oy, legs);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(
        &mut canvas,
        cx + face.head_dx,
        24 + oy + face.head_dy,
        &face,
        0,
    );
    // Asymmetric Black Form anatomy lives on the unmirrored details layer so
    // his right arm (screen-left), horn and wing keep their body side when
    // facing left.
    draw_grimoire_closed(&mut details, cx, oy);
    draw_wing(&mut details, cx, oy, wing_spread, wing_flap);
    draw_horn(
        &mut details,
        cx + face.head_dx,
        24 + oy + face.head_dy,
        horn_growth,
    );
    let dark_style = if index >= 1 {
        ArmStyle::Dark
    } else {
        ArmStyle::Skin
    };
    let raise = [0, 2, 4, 6, 8, 7, 8, 7][index];
    // His right arm stays on screen-left and blackens/raises there.
    let r_sh = (cx - 8, 39 + oy);
    let r_elbow = (cx - 13, 38 + oy - raise / 2);
    let r_hand = (cx - 18, 35 + oy - raise);
    draw_arm(&mut details, r_sh, r_elbow, r_hand, dark_style);
    // His left arm stays on screen-right.
    let l_sh = (cx + 8, 39 + oy);
    draw_arm(
        &mut details,
        l_sh,
        (cx + 13, 44 + oy),
        (cx + 13, 49 + oy - (index as i32 % 2)),
        ArmStyle::Skin,
    );
    finish_asta(canvas, details, |effects| {
        draw_black_aura(effects, index, intensity);
    })
}

fn shout(index: usize) -> Sprite {
    let index = index % 7;
    let cx = BODY_CX;
    let (bob, face, legs, left_arm, right_arm, cape, mark_strength) = match index {
        0 => (
            1,
            Face::new(Eyes::Blink, Mouth::Grit).head(0, 1),
            [Leg::plant(-6), Leg::plant(6)],
            ((20, 45), (20, 51)),
            ((44, 45), (44, 51)),
            Cape { sway: 0, lift: 0 },
            0,
        ),
        1 => (
            1,
            Face::new(Eyes::Fierce, Mouth::Grit).head(0, 2),
            [Leg::plant(-7), Leg::plant(7)],
            ((18, 45), (18, 50)),
            ((46, 45), (46, 50)),
            Cape { sway: 1, lift: 1 },
            0,
        ),
        2 => (
            0,
            Face::new(Eyes::Fierce, Mouth::Open),
            [Leg::plant(-6), Leg::plant(6)],
            ((21, 44), (23, 49)),
            ((45, 40), (48, 34)),
            Cape { sway: -1, lift: 1 },
            3,
        ),
        3 => (
            -1,
            Face::new(Eyes::Fierce, Mouth::Shout).head(1, 0).hair(2),
            [Leg::plant(-6), Leg::plant(7)],
            ((20, 43), (24, 48)),
            ((46, 35), (48, 26)),
            Cape { sway: -2, lift: 2 },
            6,
        ),
        4 => (
            -1,
            Face::new(Eyes::Fierce, Mouth::Shout).head(0, 0).hair(1),
            [Leg::plant(-6), Leg::plant(7)],
            ((20, 43), (23, 49)),
            ((46, 35), (47, 26)),
            Cape { sway: -1, lift: 2 },
            6,
        ),
        5 => (
            0,
            Face::new(Eyes::Fierce, Mouth::Shout).head(-1, 0).hair(0),
            [Leg::plant(-6), Leg::plant(6)],
            ((21, 44), (24, 49)),
            ((46, 36), (49, 27)),
            Cape { sway: -2, lift: 1 },
            6,
        ),
        _ => (
            -1,
            Face::new(Eyes::Fierce, Mouth::Shout).head(1, 0).hair(2),
            [Leg::plant(-6), Leg::plant(7)],
            ((20, 43), (23, 48)),
            ((47, 35), (49, 25)),
            Cape { sway: -2, lift: 2 },
            6,
        ),
    };
    let oy = bob;
    let mut canvas = character_canvas();
    draw_cape(&mut canvas, cx, oy, cape);
    draw_legs(&mut canvas, cx, oy, legs);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(
        &mut canvas,
        cx + face.head_dx,
        24 + oy + face.head_dy,
        &face,
        0,
    );
    let l_sh = (cx - 8, 39 + oy);
    let r_sh = (cx + 8, 39 + oy);
    draw_arm(
        &mut canvas,
        l_sh,
        (left_arm.0 .0, left_arm.0 .1 + oy),
        (left_arm.1 .0, left_arm.1 .1 + oy),
        ArmStyle::Skin,
    );
    draw_arm(
        &mut canvas,
        r_sh,
        (right_arm.0 .0, right_arm.0 .1 + oy),
        (right_arm.1 .0, right_arm.1 .1 + oy),
        ArmStyle::Skin,
    );
    let head_cy = 24 + oy + face.head_dy;
    let mut details = character_canvas();
    draw_grimoire_closed(&mut details, cx, oy);
    finish_asta(canvas, details, |effects| {
        if mark_strength > 0 {
            draw_shout_marks(effects, cx, head_cy, index as i32, mark_strength);
        }
    })
}

fn dragged(index: usize) -> Sprite {
    let index = index % 4;
    let cx = BODY_CX;
    let (bob, legs, face, left_hand, right_hand, cape, lean) = match index {
        0 => (
            0,
            [Leg::step(-6, 0), Leg::step(3, 2)],
            Face::new(Eyes::Wide, Mouth::Open),
            (16, 29),
            (49, 27),
            Cape { sway: -1, lift: 2 },
            -1,
        ),
        1 => (
            -1,
            [Leg::step(-4, 1), Leg::step(4, 0)],
            Face::new(Eyes::Wide, Mouth::Open).head(0, -1),
            (14, 32),
            (50, 24),
            Cape { sway: 0, lift: 3 },
            1,
        ),
        2 => (
            1,
            [Leg::step(-7, 0), Leg::step(2, 1)],
            Face::new(Eyes::Fierce, Mouth::Open).head(1, 1),
            (17, 26),
            (47, 31),
            Cape { sway: 1, lift: 2 },
            2,
        ),
        _ => (
            0,
            [Leg::step(-5, 0), Leg::step(5, 3)],
            Face::new(Eyes::Wide, Mouth::Open).head(-1, 0),
            (15, 30),
            (48, 29),
            Cape { sway: -1, lift: 4 },
            -2,
        ),
    };
    let oy = bob;
    let face = face.hair(lean);
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    draw_cape(&mut canvas, cx, oy, cape);
    draw_legs(&mut canvas, cx, oy, legs);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(
        &mut canvas,
        cx + face.head_dx,
        24 + oy + face.head_dy,
        &face,
        0,
    );
    let l_sh = (cx - 8, 39 + oy);
    let r_sh = (cx + 8, 39 + oy);
    draw_arm(
        &mut canvas,
        l_sh,
        (cx - 13, 36 + oy),
        (left_hand.0, left_hand.1 + oy),
        ArmStyle::Skin,
    );
    draw_arm(
        &mut canvas,
        r_sh,
        (cx + 13, 35 + oy),
        (right_hand.0, right_hand.1 + oy),
        ArmStyle::Skin,
    );
    draw_grimoire_closed(&mut details, cx, oy);
    finish_asta(canvas, details, |_| {})
}

fn falling(index: usize) -> Sprite {
    let index = index % 4;
    let cx = BODY_CX;
    let (bob, legs, face, left_hand, right_hand, cape, lean) = match index {
        0 => (
            -1,
            [Leg::step(-7, 0), Leg::step(4, 2)],
            Face::new(Eyes::Wide, Mouth::Open),
            (13, 27),
            (51, 24),
            Cape { sway: -2, lift: 3 },
            -2,
        ),
        1 => (
            0,
            [Leg::step(-5, 1), Leg::step(6, 0)],
            Face::new(Eyes::Fierce, Mouth::Open).head(1, 0),
            (17, 33),
            (49, 21),
            Cape { sway: -1, lift: 4 },
            2,
        ),
        2 => (
            -1,
            [Leg::step(-6, 0), Leg::step(5, 2)],
            Face::new(Eyes::Wide, Mouth::Open).head(-1, -1),
            (14, 32),
            (52, 30),
            Cape { sway: 1, lift: 2 },
            1,
        ),
        _ => (
            0,
            [Leg::step(-4, 2), Leg::step(6, 0)],
            Face::new(Eyes::Fierce, Mouth::Open).head(0, 0),
            (18, 25),
            (50, 28),
            Cape { sway: -2, lift: 4 },
            -1,
        ),
    };
    let oy = bob;
    let face = face.hair(lean);
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    draw_cape(&mut canvas, cx, oy, cape);
    draw_legs(&mut canvas, cx, oy, legs);
    draw_hips(&mut canvas, cx, oy);
    draw_torso(&mut canvas, cx, 37 + oy);
    draw_head(
        &mut canvas,
        cx + face.head_dx,
        24 + oy + face.head_dy,
        &face,
        0,
    );
    let l_sh = (cx - 8, 39 + oy);
    let r_sh = (cx + 8, 39 + oy);
    draw_arm(
        &mut canvas,
        l_sh,
        (cx - 13, 35 + oy),
        (left_hand.0, left_hand.1 + oy),
        ArmStyle::Skin,
    );
    draw_arm(
        &mut canvas,
        r_sh,
        (cx + 13, 35 + oy),
        (right_hand.0, right_hand.1 + oy),
        ArmStyle::Skin,
    );
    draw_grimoire_closed(&mut details, cx, oy);
    finish_asta(canvas, details, |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_where(frame: &Sprite, mut predicate: impl FnMut(Rgba) -> bool) -> usize {
        let mut count = 0;
        for y in 0..frame.height() {
            for x in 0..frame.width() {
                if predicate(frame.pixel(x, y)) {
                    count += 1;
                }
            }
        }
        count
    }

    fn count_in_region(
        frame: &Sprite,
        x0: u32,
        x1: u32,
        y0: u32,
        y1: u32,
        mut predicate: impl FnMut(Rgba) -> bool,
    ) -> usize {
        let mut count = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                if predicate(frame.pixel(x, y)) {
                    count += 1;
                }
            }
        }
        count
    }

    fn top_opaque_row(frame: &Sprite) -> u32 {
        (0..frame.height())
            .find(|&y| (0..frame.width()).any(|x| frame.pixel(x, y).a == 255))
            .unwrap_or(frame.height())
    }

    #[test]
    fn asta_frames_leave_room_on_horizontal_edges() {
        for state in BehaviorState::ASTA_STATES {
            for (index, frame) in frames(state).iter().enumerate() {
                for y in 0..64 {
                    assert_eq!(frame.pixel(0, y).a, 0, "{state:?} frame {index} left");
                    assert_eq!(frame.pixel(63, y).a, 0, "{state:?} frame {index} right");
                }
            }
        }
    }

    #[test]
    fn asta_states_have_rich_distinct_frames() {
        let expected = [
            (BehaviorState::Idle, 3),
            (BehaviorState::Walk, 4),
            (BehaviorState::AstaSlash, 8),
            (BehaviorState::AstaBlackForm, 8),
            (BehaviorState::AstaShout, 7),
            (BehaviorState::Dragged, 4),
            (BehaviorState::Falling, 4),
        ];
        for (state, count) in expected {
            let state_frames = frames(state);
            assert_eq!(state_frames.len(), count, "{state:?} frame count");
            for (index, frame) in state_frames.iter().enumerate() {
                assert_eq!((frame.width(), frame.height()), (64, 64));
                for (x, y) in [(0, 0), (63, 0), (0, 63), (63, 63)] {
                    assert_eq!(frame.pixel(x, y).a, 0, "{state:?} frame {index} corner");
                }
                let opaque = frame.pixels.iter().filter(|p| p.a == 255).count();
                assert!(
                    opaque >= 100,
                    "{state:?} frame {index} only {opaque} opaque pixels"
                );
                assert!(
                    (0..64).any(|x| frame.pixel(x, 63).a == 255),
                    "{state:?} frame {index} must touch the floor"
                );
            }
            for first in 0..state_frames.len() {
                for second in (first + 1)..state_frames.len() {
                    assert_ne!(
                        state_frames[first], state_frames[second],
                        "{state:?} frames {first} and {second} duplicate"
                    );
                }
            }
        }
    }

    #[test]
    fn walk_cycle_has_contact_passing_bob_and_secondary_motion() {
        let walk = frames(BehaviorState::Walk);
        assert_eq!(walk.len(), 4);
        assert_ne!(walk[0], walk[2], "opposite contact poses must differ");
        let tops: Vec<u32> = walk.iter().map(top_opaque_row).collect();
        assert!(
            tops.windows(2).any(|pair| pair[0] != pair[1]),
            "walk needs a vertical body bob, tops: {tops:?}"
        );
        let mut changed_bottom = 0;
        for y in 50..64 {
            for x in 0..64 {
                if walk[0].pixel(x, y) != walk[2].pixel(x, y) {
                    changed_bottom += 1;
                }
            }
        }
        assert!(
            changed_bottom >= 25,
            "contact poses need clearly swapped legs, got {changed_bottom} changed pixels"
        );
    }

    #[test]
    fn idle_has_light_spiky_hair_green_eyes_and_blink() {
        let idle = frames(BehaviorState::Idle);
        assert_eq!(idle.len(), 3);
        let light_hair = |frame: &Sprite| {
            count_in_region(frame, 0, 64, 0, 22, |p| {
                p.a == 255
                    && p.r >= 185
                    && p.g >= 180
                    && p.b >= 165
                    && p.r >= p.b
                    && p.r - p.b <= 45
            })
        };
        for (index, frame) in idle.iter().enumerate() {
            assert!(
                light_hair(frame) >= 20,
                "idle frame {index} needs ash-blond spiky hair, got {}",
                light_hair(frame)
            );
        }
        let green = |frame: &Sprite| {
            count_where(frame, |p| {
                p.a == 255 && p.g as i32 > p.r as i32 + 20 && p.g as i32 > p.b as i32 + 20
            })
        };
        assert!(green(&idle[0]) >= 4, "idle frame 0 needs big green eyes");
        assert_eq!(green(&idle[2]), 0, "idle frame 2 closes his eyes to blink");
    }

    #[test]
    fn slash_blade_sweeps_through_distinct_angles() {
        let slash = frames(BehaviorState::AstaSlash);
        assert!(slash.len() >= 8, "slash needs a full swing sequence");
        let mut bounds = Vec::new();
        let mut max_smear = 0;
        for (index, frame) in slash.iter().enumerate() {
            let mut min_x = 64;
            let mut min_y = 64;
            let mut max_x = 0;
            let mut max_y = 0;
            for y in 0..64 {
                for x in 0..64 {
                    if frame.pixel(x, y) == SWORD_LIGHT {
                        min_x = min_x.min(x);
                        min_y = min_y.min(y);
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
            }
            assert!(
                min_x <= max_x && min_y <= max_y,
                "slash frame {index} has no visible blade"
            );
            let blade_bounds = (min_x, min_y, max_x, max_y);
            if !bounds.contains(&blade_bounds) {
                bounds.push(blade_bounds);
            }
            let smear = count_where(frame, |p| p == AURA_LIGHT);
            max_smear = max_smear.max(smear);
        }
        assert!(
            bounds.len() >= 7,
            "slash needs a visible blade sweep, got {bounds:?}"
        );
        assert!(
            max_smear >= 30,
            "slash needs a broad anti-magic smear arc, got {max_smear}"
        );
    }

    #[test]
    fn black_form_keeps_a_red_wing_accent_visible() {
        for (index, frame) in frames(BehaviorState::AstaBlackForm).iter().enumerate() {
            assert!(
                count_in_region(frame, 0, 24, 20, 40, |p| p == AURA_LIGHT) >= 4,
                "black-form frame {index} needs a visible red anti-magic accent"
            );
        }
    }

    #[test]
    fn black_form_builds_up_into_horn_dark_arm_and_wing() {
        let form = frames(BehaviorState::AstaBlackForm);
        assert!(form.len() >= 8, "black form needs transformation frames");
        let wing_white = |frame: &Sprite| {
            count_in_region(frame, 0, 30, 8, 48, |p| {
                p.a == 255 && p.r >= 220 && p.g >= 220 && p.b >= 220
            })
        };
        let last = form.last().expect("black form frames");
        assert!(
            wing_white(last) >= 8,
            "black form needs a visible white-wing silhouette, got {}",
            wing_white(last)
        );
        assert!(
            wing_white(&form[0]) < wing_white(last),
            "the demon wing must unfurl during the transformation"
        );
        let dark_horn = |frame: &Sprite| {
            count_in_region(frame, 24, 42, 0, 14, |p| {
                p.a == 255 && p.r < 55 && p.g < 55 && p.b < 70
            })
        };
        assert!(
            dark_horn(last) >= 2,
            "black form needs the single dark horn against the light hair"
        );
    }

    #[test]
    fn shout_crouches_then_pumps_fist_with_shout_marks() {
        let shout = frames(BehaviorState::AstaShout);
        assert_eq!(shout.len(), 7);
        let raised_skin = |frame: &Sprite| count_in_region(frame, 44, 64, 0, 29, |p| p == SKIN);
        let later_min = shout[3..]
            .iter()
            .map(raised_skin)
            .min()
            .expect("shout hold frames");
        assert!(
            later_min >= 8,
            "shout must pump a visible raised fist, got {later_min}"
        );
        assert!(
            raised_skin(&shout[0]) < later_min,
            "shout must start crouched before the fist pump"
        );
        let marks = |frame: &Sprite| {
            count_in_region(frame, 40, 62, 8, 31, |p| p == GOLD_LIGHT || p == AURA_LIGHT)
        };
        assert!(marks(&shout[4]) >= 6, "shout needs energetic shout marks");
        assert!(
            top_opaque_row(&shout[0]) > top_opaque_row(&shout[3]),
            "the crouch must sit visibly lower than the fist pump"
        );
    }

    fn is_sword_color(pixel: Rgba) -> bool {
        matches!(
            pixel,
            SWORD | SWORD_EDGE | SWORD_LIGHT | SWORD_RUST | SWORD_RUST_LIGHT | WRAP | WRAP_SHADE | WRAP_LINE
        )
    }

    #[test]
    fn asta_carries_grimoire_at_side_without_sword_on_back() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::AstaShout,
            BehaviorState::Dragged,
            BehaviorState::Falling,
            BehaviorState::AstaBlackForm,
        ] {
            for (index, frame) in frames(state).iter().enumerate() {
                let sword = count_where(frame, is_sword_color);
                assert_eq!(
                    sword, 0,
                    "{state:?} frame {index} must not carry the sword on his back"
                );
                let grimoire = count_in_region(frame, 0, 40, 38, 56, is_grimoire_color);
                assert!(
                    grimoire >= 8,
                    "{state:?} frame {index} needs his grimoire at his side, got {grimoire}"
                );
            }
        }
    }

    #[test]
    fn black_form_blackened_arm_stays_on_screen_left_when_facing_either_way() {
        let form = frames(BehaviorState::AstaBlackForm);
        for (index, frame) in form.iter().enumerate() {
            for (facing, sprite) in [
                ("right", frame.clone()),
                ("left", frame.flip_horizontal()),
            ] {
                let left = count_in_region(&sprite, 0, 32, 30, 58, |p| {
                    matches!(p, BLACK_ARM | BLACK_ARM_LIGHT)
                });
                let right = count_in_region(&sprite, 32, 64, 30, 58, |p| {
                    matches!(p, BLACK_ARM | BLACK_ARM_LIGHT)
                });
                assert_eq!(
                    right, 0,
                    "black form frame {index} {facing} has black arm pixels on screen-right"
                );
                if index >= 1 {
                    assert!(
                        left >= 10,
                        "black form frame {index} {facing} needs the blackened right arm on screen-left, got {left}"
                    );
                }
            }
        }
    }

    #[test]
    fn black_form_horn_and_wing_stay_on_screen_left_side_in_both_facings() {
        let form = frames(BehaviorState::AstaBlackForm);
        for (index, frame) in form.iter().enumerate() {
            for (facing, sprite) in [
                ("right", frame.clone()),
                ("left", frame.flip_horizontal()),
            ] {
                let wing_left = count_in_region(&sprite, 0, 32, 6, 50, |p| {
                    matches!(p, WING_MEMBRANE | WING_BONE)
                });
                let wing_right = count_in_region(&sprite, 32, 64, 6, 50, |p| {
                    matches!(p, WING_MEMBRANE | WING_BONE)
                });
                assert_eq!(
                    wing_right, 0,
                    "black form frame {index} {facing} mirrors the demon wing to screen-right"
                );
                let horn_left = count_in_region(&sprite, 0, 32, 0, 15, |p| {
                    matches!(p, HORN | HORN_LIGHT)
                });
                let horn_right = count_in_region(&sprite, 32, 64, 0, 15, |p| {
                    matches!(p, HORN | HORN_LIGHT)
                });
                assert_eq!(
                    horn_right, 0,
                    "black form frame {index} {facing} mirrors the horn to screen-right"
                );
                if index == form.len() - 1 {
                    assert!(wing_left >= 8, "black form needs a visible white wing");
                    assert!(horn_left >= 2, "black form needs the dark horn on screen-left");
                }
            }
        }
    }

    #[test]
    fn slash_draws_sword_from_open_grimoire_and_returns_it() {
        let slash = frames(BehaviorState::AstaSlash);
        assert_eq!(slash.len(), 8);
        let near_grimoire = |frame: &Sprite| {
            let mut grimoire = Vec::new();
            let mut sword = Vec::new();
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let pixel = frame.pixel(x, y);
                    if is_grimoire_color(pixel) {
                        grimoire.push((x as i32, y as i32));
                    }
                    if matches!(pixel, SWORD_LIGHT | SWORD_EDGE | SWORD_RUST_LIGHT) {
                        sword.push((x as i32, y as i32));
                    }
                }
            }
            grimoire.iter().any(|&(gx, gy)| {
                sword.iter()
                    .any(|&(sx, sy)| (gx - sx).abs() <= 3 && (gy - sy).abs() <= 3)
            })
        };
        for (index, frame) in slash.iter().enumerate() {
            assert!(
                count_where(frame, is_grimoire_color) >= 8,
                "slash frame {index} needs his grimoire"
            );
        }
        assert!(
            near_grimoire(&slash[0]),
            "slash frame 0 must show the sword emerging from the grimoire"
        );
        assert!(
            near_grimoire(&slash[7]),
            "slash frame 7 must show the sword returning into the grimoire"
        );
    }

    #[test]
    fn dragged_and_falling_keep_both_hands_raised() {
        for state in [BehaviorState::Dragged, BehaviorState::Falling] {
            let state_frames = frames(state);
            assert_eq!(state_frames.len(), 4, "{state:?} frame count");
            for (index, frame) in state_frames.iter().enumerate() {
                let left = count_in_region(frame, 0, 23, 0, 39, |p| p == SKIN);
                let right = count_in_region(frame, 42, 64, 0, 39, |p| p == SKIN);
                assert!(left >= 3, "{state:?} frame {index} left hand not raised");
                assert!(right >= 3, "{state:?} frame {index} right hand not raised");
            }
        }
    }
}
