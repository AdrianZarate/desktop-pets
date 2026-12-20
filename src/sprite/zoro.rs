use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(246, 200, 152, 255);
const SKIN_SHADOW: Rgba = Rgba::new(210, 150, 104, 255);
const SKIN_LIGHT: Rgba = Rgba::new(255, 224, 186, 255);
const HAIR: Rgba = Rgba::new(84, 168, 92, 255);
const HAIR_DARK: Rgba = Rgba::new(48, 116, 66, 255);
const HAIR_LIGHT: Rgba = Rgba::new(132, 206, 114, 255);
const SHIRT: Rgba = Rgba::new(250, 248, 242, 255);
const SHIRT_SHADOW: Rgba = Rgba::new(210, 208, 202, 255);
const HARAMAKI: Rgba = Rgba::new(62, 132, 76, 255);
const HARAMAKI_DARK: Rgba = Rgba::new(40, 98, 58, 255);
const HARAMAKI_LIGHT: Rgba = Rgba::new(98, 168, 100, 255);
const PANTS: Rgba = Rgba::new(52, 56, 74, 255);
const PANTS_DARK: Rgba = Rgba::new(34, 36, 52, 255);
const PANTS_LIGHT: Rgba = Rgba::new(78, 84, 108, 255);
const BOOT: Rgba = Rgba::new(74, 54, 44, 255);
const BOOT_DARK: Rgba = Rgba::new(46, 34, 30, 255);
const BOOT_LIGHT: Rgba = Rgba::new(116, 90, 72, 255);
pub(super) const GOLD: Rgba = Rgba::new(246, 204, 84, 255);
pub(super) const GOLD_DARK: Rgba = Rgba::new(196, 148, 48, 255);
pub(super) const SWORD_DARK: Rgba = Rgba::new(52, 48, 58, 255);
pub(super) const SWORD_LIGHT: Rgba = Rgba::new(96, 90, 106, 255);
pub(super) const HILT_WHITE: Rgba = Rgba::new(240, 236, 224, 255);
pub(super) const HILT_WHITE_SHADE: Rgba = Rgba::new(196, 191, 180, 255);
pub(super) const HILT_BLACK: Rgba = Rgba::new(46, 44, 54, 255);
pub(super) const HILT_BLACK_LIGHT: Rgba = Rgba::new(80, 76, 92, 255);
pub(super) const HILT_RED: Rgba = Rgba::new(138, 38, 44, 255);
pub(super) const HILT_RED_LIGHT: Rgba = Rgba::new(176, 64, 60, 255);
const BLADE: Rgba = Rgba::new(200, 208, 220, 255);
const BLADE_LIGHT: Rgba = Rgba::new(250, 252, 255, 255);
pub(super) const SCAR: Rgba = Rgba::new(188, 122, 94, 255);
const TEETH: Rgba = Rgba::new(255, 250, 240, 255);
const MOUTH_INSIDE: Rgba = Rgba::new(150, 62, 60, 255);
const MOUTH: Rgba = Rgba::new(112, 56, 54, 255);
const BLUSH: Rgba = Rgba::new(255, 168, 146, 255);
const SWEAT: Rgba = Rgba::new(150, 210, 240, 255);
const GOURD: Rgba = Rgba::new(222, 196, 142, 255);
const GOURD_LIGHT: Rgba = Rgba::new(244, 226, 186, 255);
const GOURD_DARK: Rgba = Rgba::new(176, 146, 96, 255);
const GOURD_STOPPER: Rgba = Rgba::new(150, 64, 52, 255);
const SLASH: Rgba = Rgba::new(238, 248, 255, 255);
const SLASH_FAINT: Rgba = Rgba::new(188, 220, 244, 255);
const TURN: Rgba = Rgba::new(220, 232, 244, 255);

const BASE_FEET_Y: i32 = 63;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..4).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::SwordTraining => (0..5).map(sword_training).collect(),
        BehaviorState::Lost => (0..5).map(lost).collect(),
        BehaviorState::Meditate => (0..5).map(meditate).collect(),
        BehaviorState::DrinkSake => (0..5).map(drink_sake).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ZoroEyes {
    Open,
    Blink,
    Narrow,
    Closed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ZoroMouth {
    Smirk,
    Frown,
    Shout,
    Open,
    Drink,
}

#[derive(Clone, Copy)]
struct Face {
    eyes: ZoroEyes,
    mouth: ZoroMouth,
    look: i32,
    head_dx: i32,
    head_dy: i32,
    sweat: bool,
    blush: bool,
}

impl Face {
    fn new(eyes: ZoroEyes, mouth: ZoroMouth) -> Self {
        Self {
            eyes,
            mouth,
            look: 0,
            head_dx: 0,
            head_dy: 0,
            sweat: false,
            blush: false,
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

    fn sweat(self, sweat: bool) -> Self {
        Self { sweat, ..self }
    }

    fn blush(self, blush: bool) -> Self {
        Self { blush, ..self }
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

/// Draws a 2px-thick straight band: one 1px line in `edge` (offset towards the
/// outside of the sprite) and one in `body`. Used for slim katana blades,
/// hilts and scabbards instead of fat capsules.
fn band(canvas: &mut Canvas, a: (f64, f64), b: (f64, f64), edge: Rgba, body: Rgba) {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / len, dy / len);
    // Offset perpendicular to the line by one pixel along its dominant axis.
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

fn draw_tsuba(canvas: &mut Canvas, center: (i32, i32)) {
    canvas.fill_circle(center.0, center.1, 1, GOLD);
    canvas.set(center.0, center.1, GOLD_DARK);
}

/// Three slim katanas tucked together at his left hip (viewer's right side):
/// short distinct hilts (white Wado Ichimonji, black, dark red), small round
/// gold tsuba and 2px dark scabbards with a subtle highlight. The hilts touch
/// the haramaki/hip and the scabbards hang along the leg line so the swords
/// never float away from the body (S13). Nothing sticks out on the other side.
fn draw_hip_katanas(canvas: &mut Canvas, cx: i32, oy: i32, dy: i32) {
    let y = oy + dy;
    // (tsuba, pommel, tip, hilt edge, hilt body). The three blades are spaced
    // ~5px apart so they read as three separate swords.
    let swords = [
        (
            (cx + 12, 44 + y),
            (cx + 9, 41 + y),
            (cx + 22, 58 + y),
            HILT_WHITE,
            HILT_WHITE_SHADE,
        ),
        (
            (cx + 11, 47 + y),
            (cx + 8, 44 + y),
            (cx + 17, 61 + y),
            HILT_BLACK_LIGHT,
            HILT_BLACK,
        ),
        (
            (cx + 8, 51 + y),
            (cx + 6, 47 + y),
            (cx + 10, 62 + y),
            HILT_RED_LIGHT,
            HILT_RED,
        ),
    ];
    for (tsuba, pommel, tip, hilt_edge, hilt_body) in swords {
        let tsuba_f = (tsuba.0 as f64, tsuba.1 as f64);
        let tip_f = (tip.0 as f64, tip.1 as f64);
        // Slim scabbard: dark body with a lighter edge.
        band(canvas, tsuba_f, tip_f, SWORD_LIGHT, SWORD_DARK);
        // Short hilt with a small gold pommel cap.
        band(
            canvas,
            (pommel.0 as f64, pommel.1 as f64),
            tsuba_f,
            hilt_edge,
            hilt_body,
        );
        canvas.set(pommel.0, pommel.1, GOLD_DARK);
        draw_tsuba(canvas, tsuba);
    }
}

fn draw_boot(canvas: &mut Canvas, foot_x: i32, bottom_y: i32) {
    let top = bottom_y - 5;
    // Boot shaft with a light cuff and a subtle highlight.
    canvas.fill_rect(foot_x - 3, top, foot_x + 2, bottom_y - 2, BOOT);
    canvas.fill_rect(foot_x - 3, top, foot_x + 2, top, BOOT_LIGHT);
    canvas.set(foot_x + 2, top + 1, BOOT_LIGHT);
    // Toe extending slightly forward (+x) and dark sole.
    canvas.fill_rect(foot_x - 3, bottom_y - 2, foot_x + 3, bottom_y - 1, BOOT);
    canvas.fill_rect(foot_x - 3, bottom_y, foot_x + 3, bottom_y, BOOT_DARK);
    canvas.set(foot_x + 3, bottom_y - 1, BOOT_DARK);
    canvas.set(foot_x - 3, bottom_y - 2, BOOT_DARK);
}

fn draw_legs(canvas: &mut Canvas, cx: i32, feet_y: i32, oy: i32, legs: [Leg; 2]) {
    for (index, leg) in legs.iter().enumerate() {
        let side = if index == 0 { -1 } else { 1 };
        let hip_x = cx + side * 4 + leg.hip_dx;
        let foot_x = cx + side * 4 + leg.foot_dx;
        let bottom = feet_y - leg.lift;
        // Slimmer pants legs (5px thick) so both legs read as separate.
        canvas.capsule_shaded(
            (hip_x, 53 + oy),
            (foot_x, bottom - 6),
            2,
            PANTS,
            PANTS_LIGHT,
            PANTS_DARK,
        );
        draw_boot(canvas, foot_x, bottom);
    }
}

fn draw_hips(canvas: &mut Canvas, cx: i32, oy: i32) {
    let top = 51 + oy;
    let bottom = 54 + oy;
    canvas.fill_rect(cx - 7, top, cx + 7, bottom, PANTS);
    canvas.fill_rect(cx - 7, top, cx + 7, top, PANTS_DARK);
    canvas.fill_rect(cx - 6, top + 1, cx - 4, top + 1, PANTS_LIGHT);
    canvas.fill_rect(cx, top + 1, cx, bottom, PANTS_DARK);
    canvas.fill_rect(cx + 5, top + 1, cx + 6, bottom, PANTS_DARK);
}

fn draw_torso(canvas: &mut Canvas, cx: i32, top: i32) {
    // White shirt body with rounded shoulders and light-grey shading.
    canvas.fill_ellipse(cx, top + 5, 9, 7, SHIRT);
    canvas.fill_rect(cx - 8, top, cx + 8, top + 11, SHIRT);
    canvas.fill_rect(cx + 5, top + 2, cx + 7, top + 8, SHIRT_SHADOW);
    canvas.fill_ellipse(cx + 6, top + 6, 2, 4, SHIRT_SHADOW);
    canvas.fill_rect(cx - 7, top + 1, cx - 5, top + 2, HIGHLIGHT);
    // Soft fold lines.
    canvas.fill_rect(cx - 3, top + 3, cx - 2, top + 6, SHIRT_SHADOW);
    canvas.set(cx + 2, top + 5, SHIRT_SHADOW);
    // Small open V-neck showing only a little chest.
    canvas.fill_triangle(
        (cx - 2, top - 1),
        (cx + 2, top - 1),
        (cx, top + 2),
        SKIN_SHADOW,
    );
    canvas.fill_triangle((cx - 1, top - 1), (cx + 1, top - 1), (cx, top + 1), SKIN);
    // Neck.
    canvas.fill_rect(cx - 2, top - 3, cx + 2, top, SKIN_SHADOW);
    canvas.fill_rect(cx - 2, top - 3, cx + 1, top - 1, SKIN);
    // Green haramaki belly band wrapping the waist.
    canvas.fill_ellipse(cx, top + 11, 8, 3, HARAMAKI);
    canvas.fill_rect(cx - 8, top + 9, cx + 8, top + 14, HARAMAKI);
    canvas.fill_rect(cx - 8, top + 9, cx + 8, top + 9, HARAMAKI_LIGHT);
    canvas.fill_rect(cx - 8, top + 14, cx + 8, top + 14, HARAMAKI_DARK);
    canvas.fill_rect(cx - 3, top + 10, cx - 3, top + 13, HARAMAKI_DARK);
    canvas.fill_rect(cx + 3, top + 10, cx + 3, top + 13, HARAMAKI_DARK);
    canvas.fill_rect(cx - 7, top + 10, cx - 5, top + 10, HARAMAKI_LIGHT);
}

fn draw_head(canvas: &mut Canvas, details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    // Short spiky green hair.
    canvas.fill_ellipse(cx, cy - 2, 11, 8, HAIR);
    canvas.fill_triangle((cx - 8, cy - 5), (cx - 4, cy - 5), (cx - 7, cy - 10), HAIR);
    canvas.fill_triangle((cx - 3, cy - 6), (cx + 2, cy - 6), (cx - 1, cy - 11), HAIR);
    canvas.fill_triangle((cx + 3, cy - 5), (cx + 7, cy - 5), (cx + 6, cy - 10), HAIR);
    canvas.fill_triangle(
        (cx - 11, cy - 2),
        (cx - 8, cy - 2),
        (cx - 12, cy + 2),
        HAIR_DARK,
    );
    canvas.fill_triangle(
        (cx + 11, cy - 2),
        (cx + 8, cy - 2),
        (cx + 12, cy + 2),
        HAIR_DARK,
    );
    canvas.set(cx - 5, cy - 7, HAIR_LIGHT);
    canvas.set(cx + 3, cy - 6, HAIR_LIGHT);
    // Ears.
    canvas.fill_ellipse(cx - 10, cy + 1, 2, 3, SKIN);
    canvas.fill_ellipse(cx + 10, cy + 1, 2, 3, SKIN);
    canvas.set(cx - 10, cy + 2, SKIN_SHADOW);
    canvas.set(cx + 10, cy + 2, SKIN_SHADOW);
    // Face.
    canvas.fill_ellipse(cx, cy + 1, 9, 9, SKIN);
    canvas.fill_ellipse(cx, cy + 5, 7, 4, SKIN_LIGHT);
    // Fringe spikes and sideburns, kept above the eyes.
    canvas.fill_triangle(
        (cx - 8, cy - 6),
        (cx - 4, cy - 6),
        (cx - 6, cy - 3),
        HAIR_DARK,
    );
    canvas.fill_triangle((cx - 2, cy - 7), (cx + 2, cy - 7), (cx, cy - 4), HAIR);
    canvas.fill_triangle(
        (cx + 4, cy - 6),
        (cx + 8, cy - 6),
        (cx + 6, cy - 3),
        HAIR_DARK,
    );
    canvas.fill_rect(cx - 10, cy - 2, cx - 9, cy + 2, HAIR_DARK);
    canvas.fill_rect(cx + 9, cy - 2, cx + 10, cy + 2, HAIR_DARK);
    // Eyes, brows, the scarred closed eye and the earrings live on the
    // post-flip details layer so they keep their anatomical side when the
    // sprite is mirrored (S12).
    draw_face_details(details, cx, cy, face);
    draw_earrings(details, cx, cy);
    draw_face(canvas, cx, cy, face);
}

/// Three gold earrings hanging from his left ear (viewer's right), drawn on
/// the details layer together with the eyelid/eye pixels they hang next to.
/// The small dark ring around each drop matches the outline the shared
/// silhouette pass used to add around them.
fn draw_earrings(details: &mut Canvas, cx: i32, cy: i32) {
    for x in [cx + 9, cx + 11, cx + 13] {
        details.set(x, cy + 4, OUTLINE);
        details.set(x, cy + 5, GOLD);
        details.set(x, cy + 6, GOLD_DARK);
        details.set(x, cy + 7, OUTLINE);
    }
    // Neighbours the shared silhouette pass used to outline; (cx + 8, cy + 5)
    // is already face skin in the base art, so only the transparent ones are
    // drawn here.
    for x in [cx + 10, cx + 12, cx + 14] {
        details.set(x, cy + 5, OUTLINE);
        details.set(x, cy + 6, OUTLINE);
    }
    details.set(cx + 8, cy + 6, OUTLINE);
}

fn draw_face_details(details: &mut Canvas, cx: i32, cy: i32, face: &Face) {
    let eye_y = cy;
    // Open (viewer's left) eye, his right eye.
    let ex = cx - 4;
    match face.eyes {
        ZoroEyes::Open => {
            details.fill_ellipse(ex, eye_y, 3, 2, TEETH);
            details.fill_rect(ex - 1 + face.look, eye_y - 1, ex + face.look, eye_y, EYE);
            details.set(ex - 1 + face.look, eye_y - 1, HIGHLIGHT);
        }
        ZoroEyes::Narrow => {
            details.fill_ellipse(ex, eye_y + 1, 3, 1, TEETH);
            details.fill_rect(ex - 1 + face.look, eye_y, ex + face.look, eye_y + 1, EYE);
        }
        ZoroEyes::Blink | ZoroEyes::Closed => {
            details.fill_rect(ex - 3, eye_y + 1, ex + 3, eye_y + 1, EYE);
            details.set(ex - 4, eye_y, EYE);
            details.set(ex + 4, eye_y, EYE);
        }
    }
    // Confident angled brow (relaxed when meditating).
    if face.eyes == ZoroEyes::Closed {
        details.fill_rect(ex - 3, eye_y - 4, ex + 2, eye_y - 4, HAIR_DARK);
    } else {
        details.set(ex - 3, eye_y - 3, HAIR_DARK);
        details.fill_rect(ex - 2, eye_y - 4, ex + 1, eye_y - 4, HAIR_DARK);
        details.set(ex + 2, eye_y - 3, HAIR_DARK);
    }
    // Closed scarred eye (viewer's right = his left eye) with a thin scar.
    details.set(cx + 4, cy - 3, SCAR);
    details.set(cx + 4, cy - 2, SCAR);
    details.set(cx + 4, cy + 2, SCAR);
    details.set(cx + 4, cy + 3, SCAR);
    closed_eye(details, cx + 4, eye_y);
}

fn draw_face(canvas: &mut Canvas, cx: i32, cy: i32, face: &Face) {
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
}

fn draw_mouth(canvas: &mut Canvas, cx: i32, cy: i32, mouth: ZoroMouth) {
    let my = cy + 6;
    match mouth {
        ZoroMouth::Smirk => {
            canvas.fill_rect(cx - 1, my, cx + 2, my, EYE);
            canvas.set(cx - 2, my - 1, EYE);
            canvas.set(cx + 3, my - 1, EYE);
        }
        ZoroMouth::Frown => {
            canvas.fill_rect(cx - 1, my, cx + 1, my, EYE);
            canvas.set(cx - 2, my + 1, EYE);
            canvas.set(cx + 2, my + 1, EYE);
        }
        ZoroMouth::Shout => {
            canvas.fill_ellipse(cx, my, 4, 3, EYE);
            canvas.fill_ellipse(cx, my + 1, 3, 2, MOUTH_INSIDE);
            canvas.fill_rect(cx - 3, my - 3, cx + 3, my - 3, TEETH);
        }
        ZoroMouth::Open => {
            canvas.fill_ellipse(cx, my, 2, 2, EYE);
            canvas.set(cx, my, MOUTH_INSIDE);
        }
        ZoroMouth::Drink => {
            canvas.fill_ellipse(cx, my, 2, 1, MOUTH);
            canvas.set(cx, my, MOUTH_INSIDE);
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
        // Short white sleeve covering most of the upper arm so the shirt reads
        // clearly against the skin-tone forearms.
        let mid = (
            (shoulder.0 + (elbow.0 - shoulder.0) * 2 / 3),
            (shoulder.1 + (elbow.1 - shoulder.1) * 2 / 3),
        );
        canvas.capsule_shaded(shoulder, mid, 3, SHIRT, HIGHLIGHT, SHIRT_SHADOW);
    }
    canvas.capsule_shaded(shoulder, elbow, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
    canvas.capsule_shaded(elbow, hand, 2, SKIN, SKIN_LIGHT, SKIN_SHADOW);
}

fn draw_fist(canvas: &mut Canvas, pos: (i32, i32)) {
    canvas.fill_circle(pos.0, pos.1, 2, SKIN);
    canvas.set(pos.0 - 1, pos.1 - 1, SKIN_LIGHT);
    canvas.set(pos.0 + 1, pos.1 + 1, SKIN_SHADOW);
}

fn crossed_arms(canvas: &mut Canvas, cx: i32, oy: i32) {
    let t = 37 + oy;
    let (l_sh, r_sh) = shoulders(cx, oy);
    // Two clearly separated crossed forearms in skin tone over the white
    // shirt: the right arm crosses lower, a 1px shade line separates it from
    // the higher left forearm, and the fists tuck at opposite biceps.
    draw_arm(canvas, r_sh, (cx + 11, t + 11), (cx - 6, t + 12), true);
    canvas.capsule((cx - 7, t + 8), (cx + 5, t + 7), 0, SKIN_SHADOW);
    draw_arm(canvas, l_sh, (cx - 11, t + 8), (cx + 6, t + 7), true);
    draw_fist(canvas, (cx - 6, t + 12));
    draw_fist(canvas, (cx + 6, t + 7));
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

fn idle(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let spec = match index % 4 {
        0 => (0, ZoroEyes::Open, 0),
        1 => (-1, ZoroEyes::Open, 0),
        2 => (0, ZoroEyes::Blink, 0),
        _ => (-1, ZoroEyes::Open, 1),
    };
    let (bob, eyes, head_dx) = spec;
    let face = Face::new(eyes, ZoroMouth::Smirk).head(head_dx, 0);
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
    crossed_arms(&mut canvas, 32, oy);
    draw_hip_katanas(&mut canvas, 32, oy, 0);
    finish_layered(canvas, None, Some((details, 32 + face.head_dx)), |_| {})
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    // Alternating steps that keep the two boots apart (never crossing into a
    // single blob) with bouncy bob and swinging arm.
    let (bob, legs, swing, sword_dy) = match phase % 4 {
        0 => (-1, [Leg::step(-2, 2), Leg::step(2, 0)], 3, 0),
        1 => (0, [Leg::step(-2, 0), Leg::step(2, 2)], 1, -1),
        2 => (-1, [Leg::step(-3, 2), Leg::step(3, 0)], -3, 0),
        _ => (0, [Leg::step(-3, 0), Leg::step(3, 2)], -1, 1),
    };
    let face = Face::new(ZoroEyes::Open, ZoroMouth::Smirk);
    draw_core(&mut canvas, &mut details, 32, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    draw_hip_katanas(&mut canvas, 32, oy, sword_dy);
    let (l_sh, r_sh) = shoulders(32, oy);
    // Left arm swings; right hand rests on the katana hilts at his hip.
    let l_hand = (22 + swing, 48 + oy);
    draw_arm(&mut canvas, l_sh, (22, 43 + oy), l_hand, true);
    draw_fist(&mut canvas, l_hand);
    let r_hand = (45, 47 + oy);
    draw_arm(&mut canvas, r_sh, (44, 43 + oy), r_hand, true);
    draw_fist(&mut canvas, r_hand);
    finish_layered(canvas, None, Some((details, 32 + face.head_dx)), |_| {})
}

/// Slim drawn katana for SwordTraining: 2px light-grey blade with a white
/// edge, short white hilt and a small round gold tsuba.
fn draw_katana(canvas: &mut Canvas, hand: (i32, i32), tip: (i32, i32)) {
    let dx = (tip.0 - hand.0) as f64;
    let dy = (tip.1 - hand.1) as f64;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let ux = dx / len;
    let uy = dy / len;
    let at = |distance: f64| -> (i32, i32) {
        round_point((hand.0 as f64 + ux * distance, hand.1 as f64 + uy * distance))
    };
    let guard = at(4.0);
    let pommel = at(-5.0);
    band(
        canvas,
        (pommel.0 as f64, pommel.1 as f64),
        (guard.0 as f64, guard.1 as f64),
        HILT_WHITE,
        HILT_WHITE_SHADE,
    );
    canvas.set(pommel.0, pommel.1, GOLD_DARK);
    draw_tsuba(canvas, guard);
    band(
        canvas,
        (guard.0 as f64, guard.1 as f64),
        (tip.0 as f64, tip.1 as f64),
        BLADE_LIGHT,
        BLADE,
    );
}

fn draw_slash_arc(
    canvas: &mut Canvas,
    center: (i32, i32),
    radius: f64,
    start_deg: f64,
    end_deg: f64,
    width: i32,
    color: Rgba,
) {
    let steps = 80;
    for step in 0..=steps {
        let t = step as f64 / steps as f64;
        let angle = (start_deg + (end_deg - start_deg) * t).to_radians();
        let x = center.0 as f64 + radius * angle.cos();
        let y = center.1 as f64 + radius * angle.sin();
        canvas.fill_circle(x.round() as i32, y.round() as i32, width, color);
    }
}

fn sword_training(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let legs = [Leg::step(-4, 0), Leg::step(5, 0)];
    // (bob, right elbow, right hand, blade tip, left hand, eyes, mouth)
    let spec = match index {
        0 => (
            0,
            (cx + 12, 44),
            (cx + 9, 50),
            (cx + 24, 30),
            (cx - 9, 42),
            ZoroEyes::Open,
            ZoroMouth::Smirk,
        ),
        1 => (
            -1,
            (cx + 14, 27),
            (cx + 10, 18),
            (cx - 12, 3),
            (cx - 7, 40),
            ZoroEyes::Open,
            ZoroMouth::Smirk,
        ),
        2 => (
            0,
            (cx + 12, 39),
            (cx + 10, 34),
            (cx + 30, 44),
            (cx - 10, 44),
            ZoroEyes::Narrow,
            ZoroMouth::Shout,
        ),
        3 => (
            -1,
            (cx + 12, 43),
            (cx + 8, 46),
            (cx + 22, 62),
            (cx - 10, 44),
            ZoroEyes::Narrow,
            ZoroMouth::Shout,
        ),
        _ => (
            0,
            (cx + 12, 47),
            (cx + 10, 52),
            (cx + 24, 44),
            (cx - 9, 45),
            ZoroEyes::Open,
            ZoroMouth::Smirk,
        ),
    };
    let (bob, elbow, hand, tip, left_hand, eyes, mouth) = spec;
    let face = Face::new(eyes, mouth);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    draw_hip_katanas(&mut canvas, cx, oy, 0);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let hand = (hand.0, hand.1 + oy);
    let tip = (tip.0, tip.1 + oy);
    let elbow = (elbow.0, elbow.1 + oy);
    let left_hand = (left_hand.0, left_hand.1 + oy);
    draw_arm(&mut canvas, l_sh, (cx - 11, 42 + oy), left_hand, true);
    draw_fist(&mut canvas, left_hand);
    draw_arm(&mut canvas, r_sh, elbow, hand, true);
    draw_katana(&mut canvas, hand, tip);
    draw_fist(&mut canvas, hand);
    let anchor = cx + face.head_dx;
    match index {
        2 => finish_layered(canvas, None, Some((details, anchor)), |canvas| {
            draw_slash_arc(canvas, (cx + 2, 40 + oy), 22.0, -70.0, 25.0, 2, SLASH);
            draw_slash_arc(canvas, (cx + 2, 40 + oy), 17.0, -45.0, 10.0, 1, SLASH_FAINT);
        }),
        3 => finish_layered(canvas, None, Some((details, anchor)), |canvas| {
            draw_slash_arc(canvas, (cx + 2, 38 + oy), 24.0, 8.0, 84.0, 2, SLASH);
            draw_slash_arc(canvas, (cx + 2, 38 + oy), 19.0, 20.0, 76.0, 1, SLASH_FAINT);
        }),
        4 => finish_layered(canvas, None, Some((details, anchor)), |canvas| {
            draw_slash_arc(canvas, (cx + 2, 38 + oy), 24.0, 66.0, 88.0, 1, SLASH_FAINT);
            draw_slash_arc(canvas, (cx + 2, 38 + oy), 19.0, 70.0, 86.0, 1, SLASH_FAINT);
        }),
        _ => finish_layered(canvas, None, Some((details, anchor)), |_| {}),
    }
}

fn lost(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut details = Canvas::new(64, 80);
    let feet_y = 79;
    let cx = 32;
    let legs = [Leg::stand(), Leg::stand()];
    // (look, head_dx, eyes, mouth, sweat, left_hand, right_hand)
    let spec = match index {
        0 => (
            -2,
            -1,
            ZoroEyes::Open,
            ZoroMouth::Frown,
            false,
            (22, 48),
            (42, 48),
        ),
        1 => (
            -2,
            -2,
            ZoroEyes::Open,
            ZoroMouth::Frown,
            true,
            (22, 34),
            (42, 48),
        ),
        2 => (
            2,
            1,
            ZoroEyes::Open,
            ZoroMouth::Frown,
            false,
            (22, 48),
            (42, 48),
        ),
        3 => (
            2,
            2,
            ZoroEyes::Open,
            ZoroMouth::Open,
            true,
            (22, 48),
            (41, 22),
        ),
        _ => (
            0,
            0,
            ZoroEyes::Open,
            ZoroMouth::Open,
            false,
            (21, 44),
            (43, 44),
        ),
    };
    let (look, head_dx, eyes, mouth, sweat, left_hand, right_hand) = spec;
    let face = Face::new(eyes, mouth)
        .look(look)
        .head(head_dx, 0)
        .sweat(sweat);
    draw_core(&mut canvas, &mut details, cx, feet_y, 0, legs, &face);
    let oy = oy_of(feet_y, 0);
    draw_hip_katanas(&mut canvas, cx, oy, 0);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let l_elbow = if left_hand.1 < 40 { (21, 40) } else { (22, 43) };
    let r_elbow = if right_hand.1 < 28 {
        (44, 31)
    } else {
        (42, 43)
    };
    let l_hand = (left_hand.0, left_hand.1 + oy);
    let r_hand = (right_hand.0, right_hand.1 + oy);
    draw_arm(&mut canvas, l_sh, (l_elbow.0, l_elbow.1 + oy), l_hand, true);
    draw_fist(&mut canvas, l_hand);
    draw_arm(&mut canvas, r_sh, (r_elbow.0, r_elbow.1 + oy), r_hand, true);
    draw_fist(&mut canvas, r_hand);
    // "?" bubble on its own unmirrored layer (never reads backwards facing left).
    let mut bubble = Canvas::new(64, 80);
    text::draw_bubble(&mut bubble, 42, 10, "?");
    let lx = 18;
    finish_layered(
        canvas,
        Some(bubble),
        Some((details, cx + face.head_dx)),
        move |canvas| {
            if index == 4 {
                for offset in 0..3 {
                    let x = lx - offset * 3;
                    canvas.fill_rect(x, 56 + oy, x, 68 + oy, TURN);
                }
            }
        },
    )
}

fn draw_seated_legs(canvas: &mut Canvas, cx: i32) {
    // Cross-legged pose folded in front of the seated torso: hips sit on the
    // floor, thighs angle out to the knees at his sides, shins cross over
    // each other and the boots tuck at the bottom front. Normal limb
    // thickness (no blob), with the green haramaki kept visible above.
    canvas.fill_ellipse(cx, 78, 6, 2, PANTS);
    for side in [-1, 1] {
        // Thigh from the seat up and out to the knee at his side.
        canvas.capsule_shaded(
            (cx + side * 4, 79),
            (cx + side * 11, 75),
            3,
            PANTS,
            PANTS_LIGHT,
            PANTS_DARK,
        );
    }
    // Back shin (left leg folds across to the right), then front shin over it.
    canvas.capsule_shaded(
        (cx - 8, 77),
        (cx + 5, 79),
        2,
        PANTS,
        PANTS_LIGHT,
        PANTS_DARK,
    );
    canvas.capsule_shaded(
        (cx + 8, 77),
        (cx - 5, 79),
        2,
        PANTS,
        PANTS_LIGHT,
        PANTS_DARK,
    );
    // Dark seam where the front shin crosses the back one.
    canvas.capsule((cx - 3, 78), (cx + 2, 78), 0, PANTS_DARK);
    // Boots tucked at the bottom front, toes towards the centre.
    for (x, dir) in [(cx + 5, -1), (cx - 5, 1)] {
        let x0 = if dir > 0 { x - 2 } else { x - 1 };
        canvas.fill_rect(x0, 77, x0 + 3, 77, BOOT_LIGHT);
        canvas.fill_rect(x0, 78, x0 + 3, 78, BOOT);
        canvas.fill_rect(x0, 79, x0 + 3, 79, BOOT_DARK);
        let toe_x = if dir > 0 { x0 + 4 } else { x0 - 1 };
        canvas.fill_rect(toe_x, 78, toe_x, 79, BOOT);
        canvas.set(toe_x, 79, BOOT_DARK);
    }
}

fn meditate(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut details = Canvas::new(64, 80);
    let cx = 32;
    let sit_bob = [0, -1, 0, -1, 0][index % 5];
    let dots = [1, 2, 3, 3, 2][index % 5];
    // Three slim katanas lying fanned on the floor at his right side, hilts
    // touching his hip/knee so they stay attached to the body (S13).
    let hilts = [
        (HILT_WHITE, HILT_WHITE_SHADE),
        (HILT_BLACK_LIGHT, HILT_BLACK),
        (HILT_RED_LIGHT, HILT_RED),
    ];
    let swords = [
        ((43, 69), (47, 71), (60, 78)),
        ((42, 72), (46, 74), (61, 79)),
        ((41, 75), (45, 77), (58, 79)),
    ];
    for ((pommel, tsuba, tip), (hilt_edge, hilt_body)) in swords.iter().zip(hilts.iter()) {
        band(
            &mut canvas,
            (tsuba.0 as f64, tsuba.1 as f64),
            (tip.0 as f64, tip.1 as f64),
            SWORD_LIGHT,
            SWORD_DARK,
        );
        band(
            &mut canvas,
            (pommel.0 as f64, pommel.1 as f64),
            (tsuba.0 as f64, tsuba.1 as f64),
            *hilt_edge,
            *hilt_body,
        );
        canvas.set(pommel.0, pommel.1, GOLD_DARK);
        draw_tsuba(&mut canvas, *tsuba);
    }
    // Sitting torso and calm head, lowered clearly versus standing Idle.
    let top = 62 + sit_bob;
    draw_torso(&mut canvas, cx, top);
    let face = Face::new(ZoroEyes::Closed, ZoroMouth::Smirk);
    draw_head(&mut canvas, &mut details, cx, top - 11, &face);
    draw_seated_legs(&mut canvas, cx);
    // Arms resting on the knees.
    let l_sh = (cx - 7, top + 1);
    let r_sh = (cx + 7, top + 1);
    let l_hand = (cx - 8, top + 11);
    let r_hand = (cx + 8, top + 11);
    draw_arm(&mut canvas, l_sh, (cx - 12, top + 7), l_hand, true);
    draw_arm(&mut canvas, r_sh, (cx + 12, top + 7), r_hand, true);
    draw_fist(&mut canvas, l_hand);
    draw_fist(&mut canvas, r_hand);
    // "..." bubble on its own unmirrored layer.
    let mut bubble = Canvas::new(64, 80);
    text::draw_dots_bubble(&mut bubble, 42, 8, dots);
    finish_layered(
        canvas,
        Some(bubble),
        Some((details, cx + face.head_dx)),
        |_| {},
    )
}

fn draw_gourd(canvas: &mut Canvas, center: (i32, i32)) {
    let (cx, cy) = center;
    canvas.fill_circle(cx, cy + 3, 5, GOURD);
    canvas.fill_circle(cx, cy - 3, 3, GOURD);
    canvas.fill_circle(cx - 2, cy + 2, 2, GOURD_LIGHT);
    canvas.set(cx + 3, cy + 5, GOURD_DARK);
    canvas.fill_rect(cx - 2, cy, cx + 2, cy, GOURD_DARK);
    canvas.fill_rect(cx - 1, cy - 7, cx + 1, cy - 6, GOURD_STOPPER);
}

fn drink_sake(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let legs = [Leg::stand(), Leg::stand()];
    // (bob, head_dy, gourd_center, right_hand, eyes, mouth, blush, left_on_hip)
    let spec = match index {
        0 => (
            0,
            0,
            (cx + 9, 44),
            (cx + 7, 43),
            ZoroEyes::Open,
            ZoroMouth::Smirk,
            false,
            false,
        ),
        1 => (
            0,
            0,
            (cx + 8, 32),
            (cx + 7, 31),
            ZoroEyes::Open,
            ZoroMouth::Open,
            false,
            false,
        ),
        2 => (
            0,
            -1,
            (cx + 7, 22),
            (cx + 7, 26),
            ZoroEyes::Closed,
            ZoroMouth::Drink,
            false,
            true,
        ),
        3 => (
            -1,
            -1,
            (cx + 6, 19),
            (cx + 6, 24),
            ZoroEyes::Closed,
            ZoroMouth::Drink,
            true,
            true,
        ),
        _ => (
            0,
            0,
            (cx + 9, 42),
            (cx + 8, 41),
            ZoroEyes::Open,
            ZoroMouth::Smirk,
            true,
            false,
        ),
    };
    let (bob, head_dy, gourd, right_hand, eyes, mouth, blush, left_on_hip) = spec;
    let face = Face::new(eyes, mouth).head(0, head_dy).blush(blush);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    draw_hip_katanas(&mut canvas, cx, oy, 0);
    let (l_sh, r_sh) = shoulders(cx, oy);
    let gourd = (gourd.0, gourd.1 + oy);
    let right_hand = (right_hand.0, right_hand.1 + oy);
    // Left arm.
    let l_hand = if left_on_hip {
        (cx - 8, 46 + oy)
    } else {
        (cx - 10, 48 + oy)
    };
    let l_elbow = if left_on_hip {
        (cx - 12, 42 + oy)
    } else {
        (cx - 10, 43 + oy)
    };
    draw_arm(&mut canvas, l_sh, l_elbow, l_hand, true);
    draw_fist(&mut canvas, l_hand);
    // Right arm holding the gourd.
    let r_elbow = if gourd.1 < 34 + oy {
        (cx + 14, 32 + oy)
    } else {
        (cx + 13, 42 + oy)
    };
    draw_arm(&mut canvas, r_sh, r_elbow, right_hand, true);
    draw_gourd(&mut canvas, gourd);
    draw_fist(&mut canvas, right_hand);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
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
    let face = Face::new(ZoroEyes::Narrow, ZoroMouth::Frown);
    draw_core(&mut canvas, &mut details, 32 + dx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    crossed_arms(&mut canvas, 32 + dx, oy);
    draw_hip_katanas(&mut canvas, 32 + dx, oy, 0);
    finish_layered(
        canvas,
        None,
        Some((details, 32 + dx + face.head_dx)),
        |_| {},
    )
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut details = character_canvas();
    let feet_y = BASE_FEET_Y;
    let cx = 32;
    let spec = match index % 3 {
        0 => (0, [Leg::step(-2, 3), Leg::step(2, 0)], -1, 0, false),
        1 => (-1, [Leg::step(2, 0), Leg::step(-2, 3)], 1, 0, true),
        _ => (-1, [Leg::step(-3, 2), Leg::step(3, 2)], 0, 1, false),
    };
    let (bob, legs, sword_dy, head_dx, sweat) = spec;
    let face = Face::new(ZoroEyes::Narrow, ZoroMouth::Frown)
        .head(head_dx, 0)
        .sweat(sweat);
    draw_core(&mut canvas, &mut details, cx, feet_y, bob, legs, &face);
    let oy = oy_of(feet_y, bob);
    crossed_arms(&mut canvas, cx, oy);
    draw_hip_katanas(&mut canvas, cx, oy, sword_dy);
    finish_layered(canvas, None, Some((details, cx + face.head_dx)), |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv1a(sprite: &Sprite) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for y in 0..sprite.height() {
            for x in 0..sprite.width() {
                let p = sprite.pixel(x, y);
                for byte in [p.r, p.g, p.b, p.a] {
                    hash ^= byte as u64;
                    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        hash
    }

    fn topmost_base_row(sprite: &Sprite) -> u32 {
        for y in 0..sprite.height() {
            for x in 0..sprite.width() {
                if sprite.base_pixel(x, y).a != 0 || sprite.detail_pixel(x, y).a != 0 {
                    return y;
                }
            }
        }
        panic!("sprite has no opaque pixels");
    }

    fn height_above_floor(sprite: &Sprite) -> u32 {
        sprite.height() - 1 - topmost_base_row(sprite)
    }

    /// S24: Zoro's Meditate is a real seated cross-legged pose: his head and
    /// torso sit clearly lower than in standing Idle (at least 8px measured
    /// from the floor, since Meditate has bubble headroom), and the folded
    /// legs keep normal proportions instead of a wide dark blob.
    #[test]
    fn meditate_frames_sit_lower_with_normal_proportions() {
        let idle = frames(BehaviorState::Idle);
        let meditate = frames(BehaviorState::Meditate);
        assert_eq!(meditate.len(), 5, "Meditate keeps its 5 frames");
        let idle_height = idle
            .iter()
            .map(height_above_floor)
            .max()
            .expect("idle frames");
        for (index, frame) in meditate.iter().enumerate() {
            let seated_height = height_above_floor(frame);
            assert!(
                idle_height >= seated_height + 8,
                "Meditate frame {index} must sit at least 8px lower than Idle: idle {idle_height}px, meditate {seated_height}px"
            );
            let bottom = frame.height() - 1;
            let leg_colors = [PANTS, PANTS_DARK, PANTS_LIGHT, BOOT, BOOT_DARK, BOOT_LIGHT];
            let mut min_x = frame.width();
            let mut max_x = 0u32;
            let mut found = 0;
            for y in (bottom - 9)..=bottom {
                for x in 0..frame.width() {
                    if leg_colors.contains(&frame.base_pixel(x, y)) {
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                        found += 1;
                    }
                }
            }
            assert!(found > 0, "Meditate frame {index} must draw legs");
            let leg_width = max_x - min_x + 1;
            assert!(
                leg_width <= 30,
                "Meditate frame {index} legs are a {leg_width}px-wide blob (bound 30)"
            );
            assert_eq!(
                frame.base_pixel(32, bottom).a,
                255,
                "Meditate frame {index} must rest on the bottom row"
            );
        }
    }

    /// Every other Zoro state stays pixel-identical to the pre-T26 art.
    #[test]
    fn non_meditate_states_match_base_hashes() {
        let expected: &[(BehaviorState, &[u64])] = &[
            (
                BehaviorState::Idle,
                &[
                    0xf32eb3edd38d4d7b,
                    0x4448b42b0f5d6b4e,
                    0x3c778fb15374dc50,
                    0xdd55beb7bad0da4b,
                ],
            ),
            (
                BehaviorState::Walk,
                &[
                    0xe0fd70f976fcdd26,
                    0x3b4e1a4b569d0bf3,
                    0x4ff8a2ee67df0859,
                    0xbcd23e26a9568268,
                ],
            ),
            (
                BehaviorState::SwordTraining,
                &[
                    0x1c9f6ba2f3359eb1,
                    0x4a311538081a3fa7,
                    0xf9d530481c022d46,
                    0xb96333f71a1c09f9,
                    0xa754538cbc333d31,
                ],
            ),
            (
                BehaviorState::Lost,
                &[
                    0x18f31ffa93f73512,
                    0x91762bb851f86130,
                    0xfeaf3cfd4320e679,
                    0xcc5ac825aef0e953,
                    0xdb3b07e3e20b5717,
                ],
            ),
            (
                BehaviorState::DrinkSake,
                &[
                    0x28d5de91a91a8b0d,
                    0x89b4f9e4e253d43f,
                    0xb957b52589206574,
                    0x2ff65d6284624e45,
                    0x27573a1c0234633b,
                ],
            ),
            (
                BehaviorState::Dragged,
                &[0xb32288ad4aced31f, 0xced028c59d177d15, 0xd14e4e8cf55bbca9],
            ),
            (
                BehaviorState::Falling,
                &[0xc64a5d17cdf2b853, 0xf8e6973831979b67, 0xfea5821559347dc4],
            ),
        ];
        for (state, hashes) in expected {
            let actual = frames(*state);
            assert_eq!(actual.len(), hashes.len(), "{state:?} frame count");
            for (index, (frame, expected_hash)) in actual.iter().zip(hashes.iter()).enumerate() {
                assert_eq!(
                    fnv1a(frame),
                    *expected_hash,
                    "Zoro {state:?} frame {index} must stay unchanged"
                );
            }
        }
    }
}
