//! Classic yellow rubber duck (Pato) pixel art, drawn facing the viewer.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 4 (gentle bob + blink), Dragged 3,
//!   Squash 4 (click reaction with "¡Cuac!"), HeadTilt 4 (listening), Nod 4,
//!   Preen 4, Quack 4 (with "¡Cuac!"), DuckThink 4 (one short Spanish
//!   thinking phrase per frame). `frames` returns `Vec::new()` for states the
//!   duck does not own: it never Walks, Sits, Sleeps or Falls.
//! - Front view: both eyes visible, beak centred pointing at the viewer and a
//!   symmetric body, drawn as centred shapes and mirror pairs so a flipped
//!   frame shows the same duck. The only intentional one-sided detail is the
//!   small white plastic gleam on the upper-left of the head (a 4 px arc, like
//!   light hitting the plastic from one side): the body silhouette, eyes and
//!   bill stay exactly symmetric and the flip test only allows that gleam to
//!   move. The body is kept small (~29 logical px tall, about 58 screen px at
//!   scale 2) inside the padded 64x64 box so it reads about the size of the
//!   animals while bubbles, hit-testing, saved positions and edge clamping
//!   keep their box.
//! - Canvas: base 64x64 logical px at scale 2, bottom anchored (`feet_y` is
//!   the last row). Bubble frames add headroom (64x80) and DuckThink is 80x80
//!   wide so even the longest phrase bubble fits with a margin.
//! - Layers: use `finish_layered`; every speech bubble MUST live on the
//!   overlay canvas so facing left relocates it without mirroring the text.
//! - Colours: classic bright yellow body with light/shade, orange beak, white
//!   plastic highlight, dark eyes with white glint, clean shared outline.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

pub(super) const DUCK_YELLOW: Rgba = Rgba::new(255, 214, 64, 255);
pub(super) const DUCK_YELLOW_LIGHT: Rgba = Rgba::new(255, 236, 134, 255);
pub(super) const DUCK_YELLOW_SHADE: Rgba = Rgba::new(232, 172, 36, 255);
pub(super) const DUCK_YELLOW_DARK: Rgba = Rgba::new(196, 132, 24, 255);
pub(super) const BEAK_ORANGE: Rgba = Rgba::new(246, 146, 36, 255);
pub(super) const BEAK_ORANGE_DARK: Rgba = Rgba::new(204, 104, 22, 255);
pub(super) const BEAK_ORANGE_LIGHT: Rgba = Rgba::new(255, 186, 96, 255);
pub(super) const BLUSH: Rgba = Rgba::new(255, 172, 154, 255);
pub(super) const BEAK_MOUTH: Rgba = Rgba::new(122, 54, 26, 255);

/// Short Spanish thinking phrases shown by the DuckThink gesture, one per
/// animation frame. Kept short so every bubble fits inside the 80x80 frame.
pub(super) const THINK_PHRASES: [&str; 4] = [
    "CONTAME…",
    "¿Y ESO POR QUÉ?",
    "PASO A PASO",
    "TOMATE UN AGUA",
];

pub(super) const QUACK_TEXT: &str = "¡Cuac!";

/// First row of a speech bubble in the tall (80 px) frames. The smaller duck
/// leaves the top of the canvas empty, so the bubble sits just above its head.
const BUBBLE_TOP: i32 = 30;

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..4).map(idle).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Squash => (0..4).map(squash).collect(),
        BehaviorState::HeadTilt => (0..4).map(head_tilt).collect(),
        BehaviorState::Nod => (0..4).map(nod).collect(),
        BehaviorState::Preen => (0..4).map(preen).collect(),
        BehaviorState::Quack => (0..4).map(quack).collect(),
        BehaviorState::DuckThink => THINK_PHRASES
            .iter()
            .enumerate()
            .map(|(index, phrase)| duck_think(index, phrase))
            .collect(),
        // Placeholder attention frames without a bubble: the app swaps in the
        // bubble frames for the pending reminder text at runtime.
        BehaviorState::DuckReminder => (0..4)
            .map(|index| reminder_frame(64, index, None))
            .collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eye {
    Open,
    Closed,
    Wide,
}

#[derive(Clone, Copy)]
struct DuckPose {
    /// Right-hand centre of the duck's vertical axis (`cx - 1` is the left
    /// one): the front-facing body is symmetric about the half pixel between
    /// them. All states keep the same `cx` so the duck stays anchored in place.
    cx: i32,
    feet_y: i32,
    /// Gentle bob: raises the whole body/head while the base stays on the
    /// floor row.
    lift: i32,
    /// Positive flattens and widens (squash), negative stretches tall.
    squash: i32,
    head_dx: i32,
    head_dy: i32,
    eye: Eye,
    beak_open: i32,
    wing_lift: i32,
    wing_dx: i32,
    /// Preen step (1..4) lifts the wing on the screen-left side to the cheek.
    preen: i32,
    /// Preen feather fleck animation step, negative for none.
    feather_phase: i32,
}

impl DuckPose {
    fn new(cx: i32, feet_y: i32) -> Self {
        Self {
            cx,
            feet_y,
            lift: 0,
            squash: 0,
            head_dx: 0,
            head_dy: 0,
            eye: Eye::Open,
            beak_open: 0,
            wing_lift: 0,
            wing_dx: 0,
            preen: 0,
            feather_phase: -1,
        }
    }
}

/// Mirror of `x` across the duck's vertical axis (for `cx = 32`, x + mirror =
/// 63), so paired front-view features stay exactly symmetric.
fn mirror_x(cx: i32, x: i32) -> i32 {
    2 * cx - 1 - x
}

/// Half width (in pixels) of a `front_ellipse` row at vertical offset `dy`.
fn front_half_width(rx: i32, ry: i32, dy: i32) -> i32 {
    if rx <= 0 || ry <= 0 || dy.abs() >= ry {
        return 0;
    }
    let limit = rx as f64 * (1.0 - (dy as f64 * dy as f64) / (ry as f64 * ry as f64)).sqrt();
    ((limit - 0.5).floor() as i32) + 1
}

/// Centred front-view ellipse on the duck's half-pixel axis: total width is
/// `2 * rx` pixels and the row profile is rounded with wide caps, so the
/// outline follows a smooth curve instead of pinching to a 2 px stem at the
/// top and bottom. Every row is mirror-symmetric about the axis.
fn front_ellipse(canvas: &mut Canvas, cx_hi: i32, cy: i32, rx: i32, ry: i32, color: Rgba) {
    for dy in -(ry - 1)..=(ry - 1) {
        let count = front_half_width(rx, ry, dy);
        if count <= 0 {
            continue;
        }
        canvas.fill_rect(cx_hi - count, cy + dy, cx_hi - 1 + count, cy + dy, color);
    }
}

/// Draws the same circle at `x` and its mirror across the duck axis.
fn mirrored_circle(canvas: &mut Canvas, cx: i32, x: i32, cy: i32, r: i32, color: Rgba) {
    canvas.fill_circle(x, cy, r, color);
    canvas.fill_circle(mirror_x(cx, x), cy, r, color);
}

fn draw_wing(canvas: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32, outer: i32) {
    canvas.fill_ellipse(cx, cy, rx, ry, DUCK_YELLOW_SHADE);
    canvas.fill_ellipse(
        cx,
        cy - 1,
        (rx - 1).max(1),
        (ry - 2).max(1),
        DUCK_YELLOW_LIGHT,
    );
    canvas.set(cx + outer * (rx - 1), cy, DUCK_YELLOW_DARK);
    canvas.set(cx + outer * (rx - 1), cy + 1, DUCK_YELLOW_DARK);
}

/// Front-view eye: a compact rounded dark oval (3 px wide) with a 1 px white
/// glint at the top, or a short curved lid line for blinks. Never a plus or
/// sparkle shape. `eye` is the eye column centre, `head_cy` the face centre
/// row.
fn draw_eye(canvas: &mut Canvas, eye: i32, head_cy: i32, eye_kind: Eye) {
    match eye_kind {
        Eye::Open => {
            let top = head_cy - 3;
            canvas.set(eye, top, EYE);
            canvas.fill_rect(eye - 1, top + 1, eye + 1, top + 2, EYE);
            canvas.set(eye, top + 3, EYE);
            canvas.set(eye, top + 1, HIGHLIGHT);
        }
        Eye::Wide => {
            let top = head_cy - 4;
            canvas.set(eye, top, EYE);
            canvas.fill_rect(eye - 1, top + 1, eye + 1, top + 3, EYE);
            canvas.set(eye, top + 4, EYE);
            canvas.set(eye, top + 2, HIGHLIGHT);
        }
        Eye::Closed => {
            let top = head_cy - 3;
            canvas.set(eye - 1, top + 1, EYE);
            canvas.set(eye, top + 2, EYE);
            canvas.set(eye + 1, top + 1, EYE);
        }
    }
}

/// Wide rounded front bill centred on the face: lighter upper mandible, a
/// slightly darker lower edge and, when `open` > 0, a dark mouth gap between
/// the upper mandible and the dropped lower mandible. `head_cy + 2` is the
/// first bill row.
fn draw_bill(canvas: &mut Canvas, head_hi: i32, head_cy: i32, open: i32) {
    // Upper mandible: rows head_cy+2..head_cy+4, lighter on top.
    front_ellipse(canvas, head_hi, head_cy + 3, 6, 2, BEAK_ORANGE_LIGHT);
    front_ellipse(canvas, head_hi, head_cy + 4, 5, 1, BEAK_ORANGE);
    if open <= 0 {
        // Closed bill: the rounded lower mandible tucks under the upper one.
        front_ellipse(canvas, head_hi, head_cy + 5, 6, 2, BEAK_ORANGE);
        front_ellipse(canvas, head_hi, head_cy + 6, 5, 1, BEAK_ORANGE_DARK);
        return;
    }
    // Open bill: dark mouth between the mandibles, lower one dropped by `open`.
    let mouth_cy = head_cy + 5 + open / 2;
    let mouth_ry = open / 2 + 1;
    front_ellipse(canvas, head_hi, mouth_cy, 5, mouth_ry, BEAK_MOUTH);
    let lower_cy = head_cy + 6 + open;
    front_ellipse(canvas, head_hi, lower_cy, 5, 2, BEAK_ORANGE);
    front_ellipse(canvas, head_hi, lower_cy + 1, 4, 1, BEAK_ORANGE_DARK);
}

fn draw_duck(canvas: &mut Canvas, pose: &DuckPose) {
    let axis = pose.cx;
    let feet = pose.feet_y;
    let lift = pose.lift;
    let squash = pose.squash;
    let head_dx = pose.head_dx;
    let head_dy = pose.head_dy;

    // Front-facing rubber duck: a round head ball sitting on a pear-shaped
    // body with a rounded sitting base, two round eyes and a wide bill
    // pointing at the viewer. Everything is centred on the duck's half-pixel
    // axis (mirror-symmetric silhouettes); the only one-sided detail is the
    // white plastic gleam on the upper-left of the head.
    let base_rx = 13 + squash;
    let base_ry = (7 - squash / 2).max(4);
    let base_cy = feet - base_ry;

    let body_rx = (11 + squash).max(7);
    let body_ry = (9 - squash / 2).max(5);
    let body_cy = base_cy - 6 - lift;

    // Sitting base resting on the floor row (its outline fills the last row).
    front_ellipse(canvas, axis, base_cy, base_rx, base_ry, DUCK_YELLOW);
    let base_shade_dy = 3;
    let base_shade_rx = (base_rx - 3).min(front_half_width(base_rx, base_ry, base_shade_dy));
    front_ellipse(
        canvas,
        axis,
        base_cy + base_shade_dy,
        base_shade_rx,
        3,
        DUCK_YELLOW_SHADE,
    );

    // Pear-shaped body with a soft light chest patch and a darker belly.
    front_ellipse(canvas, axis, body_cy, body_rx, body_ry, DUCK_YELLOW);
    let chest_rx = (body_rx - 6)
        .max(2)
        .min(front_half_width(body_rx, body_ry, 1));
    front_ellipse(canvas, axis, body_cy + 1, chest_rx, 2, DUCK_YELLOW_LIGHT);
    let belly_ry = (body_ry / 3).max(2);
    let belly_dy = belly_ry + 2;
    let belly_rx = (body_rx - 4)
        .max(3)
        .min(front_half_width(body_rx, body_ry, belly_dy));
    front_ellipse(
        canvas,
        axis,
        body_cy + belly_dy,
        belly_rx,
        belly_ry,
        DUCK_YELLOW_SHADE,
    );

    // Small rounded wings painted on both sides of the body; the screen-left
    // one lifts to the cheek while preening.
    let wing_rx = (3 + squash / 2).max(2);
    let wing_ry = (4 - squash / 3).max(2);
    let wing_cy = body_cy + squash / 2 + pose.wing_lift;
    let wing_left_x = axis - 7 - pose.wing_dx;
    let left_wing_cy = wing_cy - pose.preen * 2;
    draw_wing(canvas, wing_left_x, left_wing_cy, wing_rx, wing_ry, -1);
    draw_wing(
        canvas,
        mirror_x(axis, wing_left_x),
        wing_cy,
        wing_rx,
        wing_ry,
        1,
    );

    // Round head ball sitting on the body's shoulders, with a lighter top rim.
    let head_rx = (9 + squash / 2).max(6);
    let head_ry = (7 - squash / 3).max(5);
    let head_hi = axis + head_dx;
    let head_cy = body_cy - 8 + head_dy;
    front_ellipse(canvas, head_hi, head_cy, head_rx, head_ry, DUCK_YELLOW);
    let rim_rx = front_half_width(head_rx, head_ry, -(head_ry - 1)).min(head_rx - 2);
    front_ellipse(
        canvas,
        head_hi,
        head_cy - head_ry + 1,
        rim_rx,
        1,
        DUCK_YELLOW_LIGHT,
    );

    // Cheek blush on both sides of the bill.
    mirrored_circle(canvas, head_hi, head_hi - 7, head_cy + 1, 1, BLUSH);

    // Two round dark eyes with a white glint on top of each one.
    let eye_left_x = head_hi - 4;
    let eye_right_x = mirror_x(head_hi, eye_left_x);
    draw_eye(canvas, eye_left_x, head_cy, pose.eye);
    draw_eye(canvas, eye_right_x, head_cy, pose.eye);

    // Wide rounded bill centred on the face, pointing at the viewer.
    draw_bill(canvas, head_hi, head_cy, pose.beak_open);

    // Small curved plastic gleam on the upper-left of the head (the only
    // one-sided detail of the front view: light comes from the upper left).
    for (dx, dy) in [(-6, -5), (-7, -4), (-7, -3), (-6, -2)] {
        canvas.set(head_hi + dx, head_cy + dy, HIGHLIGHT);
    }

    // Tiny preening feather flecks floating up from the raised wing.
    if pose.feather_phase >= 0 {
        let phase = pose.feather_phase;
        let fx = (wing_left_x - 4 - phase).clamp(3, canvas.width as i32 - 4);
        let fy = (left_wing_cy - 4 - phase).clamp(3, canvas.height as i32 - 4);
        canvas.fill_ellipse(fx, fy, 2, 1, DUCK_YELLOW_LIGHT);
        canvas.set(fx, fy, HIGHLIGHT);
        let fx2 = (wing_left_x - 8 + phase / 2).clamp(3, canvas.width as i32 - 4);
        let fy2 = (left_wing_cy - 1 - phase % 2).clamp(3, canvas.height as i32 - 4);
        canvas.fill_ellipse(fx2, fy2, 1, 1, DUCK_YELLOW_LIGHT);
    }
}

fn finish_with_bubble(canvas: Canvas, text: &str) -> Sprite {
    let width = canvas.width;
    let height = canvas.height;
    let mut bubble = Canvas::new(width, height);
    let x0 = (width as i32 - text::bubble_width(text)) / 2;
    // The bubble sits just above the smaller duck's head so it reads as
    // coming from the duck.
    text::draw_bubble(&mut bubble, x0, BUBBLE_TOP, text);
    finish_layered(canvas, Some(bubble), None, |_| {})
}

fn idle(index: usize) -> Sprite {
    let lifts = [0, 1, 2, 1];
    let eyes = [Eye::Open, Eye::Open, Eye::Open, Eye::Closed];
    let mut canvas = character_canvas();
    let mut pose = DuckPose::new(32, 63);
    pose.lift = lifts[index % 4];
    pose.eye = eyes[index % 4];
    draw_duck(&mut canvas, &pose);
    finish(canvas)
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut pose = DuckPose::new(32, 63);
    pose.eye = Eye::Wide;
    match index % 3 {
        0 => {
            pose.lift = 1;
            pose.wing_lift = -6;
            pose.head_dy = -1;
            pose.beak_open = 1;
        }
        1 => {
            pose.wing_lift = -8;
            pose.beak_open = 2;
        }
        _ => {
            pose.lift = 1;
            pose.wing_lift = -6;
            pose.head_dy = 1;
        }
    }
    draw_duck(&mut canvas, &pose);
    finish(canvas)
}

fn squash(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut pose = DuckPose::new(32, 79);
    match index % 4 {
        0 => {
            pose.squash = 3;
            pose.beak_open = 1;
            pose.eye = Eye::Closed;
        }
        1 => {
            pose.squash = 5;
            pose.beak_open = 2;
            pose.wing_lift = -1;
            pose.eye = Eye::Closed;
        }
        2 => {
            pose.squash = -2;
            pose.head_dy = -1;
            pose.wing_lift = 2;
        }
        _ => {}
    }
    draw_duck(&mut canvas, &pose);
    finish_with_bubble(canvas, QUACK_TEXT)
}

fn head_tilt(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut pose = DuckPose::new(32, 63);
    match index % 4 {
        0 => {}
        1 => {
            pose.head_dx = 2;
            pose.head_dy = -1;
            pose.wing_dx = 1;
        }
        2 => {
            pose.head_dx = 3;
            pose.head_dy = -1;
            pose.wing_dx = 1;
            pose.wing_lift = -1;
        }
        _ => {
            pose.head_dx = 2;
            pose.head_dy = -2;
            pose.eye = Eye::Closed;
        }
    }
    draw_duck(&mut canvas, &pose);
    finish(canvas)
}

fn nod(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut pose = DuckPose::new(32, 63);
    match index % 4 {
        0 => {}
        1 => {
            pose.head_dy = 2;
            pose.wing_lift = 1;
        }
        2 => {
            pose.head_dy = 4;
            pose.head_dx = -1;
            pose.eye = Eye::Closed;
        }
        _ => {
            pose.head_dy = 3;
            pose.head_dx = 1;
            pose.wing_lift = 1;
        }
    }
    draw_duck(&mut canvas, &pose);
    finish(canvas)
}

fn preen(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut pose = DuckPose::new(32, 63);
    let seq = index % 4;
    pose.head_dx = -2 - seq as i32;
    pose.head_dy = 3 + seq as i32;
    pose.preen = 1 + seq as i32;
    pose.feather_phase = seq as i32;
    pose.eye = if seq == 2 { Eye::Closed } else { Eye::Open };
    draw_duck(&mut canvas, &pose);
    finish(canvas)
}

fn quack(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut pose = DuckPose::new(32, 79);
    match index % 4 {
        0 => {}
        1 => {
            pose.head_dy = -1;
            pose.beak_open = 2;
            pose.wing_lift = -2;
        }
        2 => {
            pose.head_dy = -2;
            pose.lift = 1;
            pose.beak_open = 4;
            pose.wing_lift = -3;
            pose.wing_dx = 1;
        }
        _ => {
            pose.head_dy = -1;
            pose.beak_open = 2;
            pose.head_dx = 1;
        }
    }
    draw_duck(&mut canvas, &pose);
    finish_with_bubble(canvas, QUACK_TEXT)
}

fn duck_think(index: usize, phrase: &str) -> Sprite {
    let mut canvas = Canvas::new(80, 80);
    let mut pose = DuckPose::new(32, 79);
    match index % 4 {
        0 => {
            pose.head_dy = -1;
        }
        1 => {
            pose.head_dx = 2;
            pose.head_dy = -2;
            pose.wing_lift = -1;
        }
        2 => {
            pose.head_dx = 1;
            pose.head_dy = -1;
            pose.lift = 1;
        }
        _ => {
            pose.head_dy = -1;
            pose.eye = Eye::Closed;
        }
    }
    draw_duck(&mut canvas, &pose);
    finish_with_bubble(canvas, phrase)
}

/// Duck health reminder frames: an attention animation under an unmirrored
/// bubble wide enough for `text` (the frame grows sideways, never clipping
/// the text; the duck stays on its base box anchor at the bottom).
pub(super) fn reminder_frames(text: &str) -> Vec<Sprite> {
    let width = 64u32.max(text::bubble_width(text) as u32 + 8);
    (0..4)
        .map(|index| reminder_frame(width, index, Some(text)))
        .collect()
}

pub(super) fn reminder_frame(width: u32, index: usize, text: Option<&str>) -> Sprite {
    let mut canvas = Canvas::new(width, 80);
    let mut pose = DuckPose::new(32, 79);
    pose.eye = Eye::Wide;
    match index % 4 {
        0 => {}
        1 => {
            pose.lift = 2;
            pose.wing_lift = -4;
            pose.wing_dx = 1;
            pose.beak_open = 1;
        }
        2 => {
            pose.lift = 3;
            pose.wing_lift = -6;
            pose.wing_dx = 1;
            pose.beak_open = 3;
        }
        _ => {
            pose.lift = 1;
            pose.wing_lift = -2;
            pose.head_dx = 1;
        }
    }
    draw_duck(&mut canvas, &pose);
    match text {
        Some(text) => {
            let height = canvas.height;
            let mut bubble = Canvas::new(width, height);
            let x0 = (width as i32 - text::bubble_width(text)) / 2;
            text::draw_bubble(&mut bubble, x0, BUBBLE_TOP, text);
            finish_layered(canvas, Some(bubble), None, |_| {})
        }
        None => finish(canvas),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Side-view duck measured before T34: Idle frame 0 was 51 logical px
    /// tall (102 screen px at scale 2), the tallest Idle frame was 56 px and
    /// the tallest frame across every state was 57 px (58 px in the reminder
    /// frames). The front view must be at most ~60% of that.
    const PREVIOUS_IDLE_BODY_HEIGHT: u32 = 51;
    const PREVIOUS_MAX_BODY_HEIGHT: u32 = 57;

    fn body_box(frame: &Sprite) -> (u32, u32, u32, u32) {
        let mut min_x = frame.width();
        let mut max_x = 0;
        let mut min_y = frame.height();
        let mut max_y = 0;
        let mut any = false;
        for y in 0..frame.height() {
            for x in 0..frame.width() {
                if frame.base_pixel(x, y).a != 0 {
                    any = true;
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }
        assert!(any, "frame must draw the duck body");
        (min_x, min_y, max_x, max_y)
    }

    fn body_height(frame: &Sprite) -> u32 {
        let (_, top, _, bottom) = body_box(frame);
        bottom - top + 1
    }

    /// Every duck frame that can reach the screen: all behavior states plus
    /// the runtime reminder bubble frames.
    fn all_duck_frames() -> Vec<(String, Sprite)> {
        let mut all = Vec::new();
        for (state, _, _) in STATES {
            for (index, frame) in frames(state).into_iter().enumerate() {
                all.push((format!("{state:?} frame {index}"), frame));
            }
        }
        for (index, frame) in frames(BehaviorState::DuckReminder).into_iter().enumerate() {
            all.push((format!("DuckReminder placeholder frame {index}"), frame));
        }
        for text in [
            "TOMATE UN AGUA",
            "AGUA + VISTA",
            "SENTATE BIEN + ESTIRATE + MIRA LEJOS 20 S",
        ] {
            for (index, frame) in reminder_frames(text).into_iter().enumerate() {
                all.push((format!("reminder {text:?} frame {index}"), frame));
            }
        }
        all
    }

    /// Column groups of dark eye pixels in the base art (the speech bubble
    /// glyphs live on the overlay layer, so they are not counted).
    fn eye_column_groups(frame: &Sprite) -> Vec<Vec<u32>> {
        let mut groups: Vec<Vec<u32>> = Vec::new();
        for x in 0..frame.width() {
            if (0..frame.height()).any(|y| frame.base_pixel(x, y) == EYE) {
                match groups.last_mut() {
                    Some(group) if x == *group.last().unwrap() + 1 => group.push(x),
                    _ => groups.push(vec![x]),
                }
            }
        }
        groups
    }

    #[test]
    fn front_view_duck_is_about_sixty_percent_of_the_previous_height() {
        let idle = frames(BehaviorState::Idle);
        let idle_frame0 = body_height(&idle[0]);
        assert!(
            idle_frame0 * 10 <= PREVIOUS_IDLE_BODY_HEIGHT * 6,
            "Idle frame 0 body is {idle_frame0} px tall, must be <= 60% of the previous {PREVIOUS_IDLE_BODY_HEIGHT} px ({:.1}%)",
            idle_frame0 as f64 * 100.0 / PREVIOUS_IDLE_BODY_HEIGHT as f64
        );
        for (label, frame) in all_duck_frames() {
            let height = body_height(&frame);
            assert!(
                height * 10 <= PREVIOUS_MAX_BODY_HEIGHT * 6,
                "{label} body is {height} px tall, must be <= 60% of the previous {PREVIOUS_MAX_BODY_HEIGHT} px ({:.1}%)",
                height as f64 * 100.0 / PREVIOUS_MAX_BODY_HEIGHT as f64
            );
        }
        // On screen at scale 2 the duck now reads about the size of the
        // animals (32x32 at scale 3).
        let screen_height = idle_frame0 * 2;
        assert!(
            (48..=72).contains(&screen_height),
            "Idle frame 0 is {screen_height} screen px tall, expected about the size of the animals"
        );
    }

    #[test]
    fn front_view_is_symmetric_with_two_eyes_and_centred_beak() {
        // The resting front view is left/right symmetric in silhouette, eyes
        // and bill. The only intentional one-sided detail is the small white
        // plastic gleam on the upper-left of the head: outside the HIGHLIGHT
        // colour every pixel mirrors exactly, and flipping only moves that
        // gleam (a flipped front-facing duck is still the same duck).
        for (index, frame) in frames(BehaviorState::Idle).iter().enumerate() {
            let mut left_gleam = 0;
            let mut right_gleam = 0;
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let pixel = frame.base_pixel(x, y);
                    let mirrored = frame.base_pixel(frame.width() - 1 - x, y);
                    assert_eq!(
                        pixel.a, mirrored.a,
                        "Idle frame {index} silhouette must be left/right symmetric at ({x},{y})"
                    );
                    if pixel == HIGHLIGHT || mirrored == HIGHLIGHT {
                        if pixel == HIGHLIGHT && x < frame.width() / 2 {
                            left_gleam += 1;
                        }
                        if pixel == HIGHLIGHT && x >= frame.width() / 2 {
                            right_gleam += 1;
                        }
                        continue;
                    }
                    assert_eq!(
                        pixel, mirrored,
                        "Idle frame {index} body/eyes/bill must mirror at ({x},{y})"
                    );
                }
            }
            // The plastic gleam is on the upper-left of the head only (the
            // eye glints are mirrored, so both halves still have HIGHLIGHT).
            assert!(
                left_gleam > right_gleam,
                "Idle frame {index} gleam must sit on the upper-left: left {left_gleam}, right {right_gleam}"
            );
            let flipped = frame.flip_horizontal();
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let original = frame.base_pixel(x, y);
                    let flipped_pixel = flipped.base_pixel(x, y);
                    if original == HIGHLIGHT || flipped_pixel == HIGHLIGHT {
                        continue;
                    }
                    assert_eq!(
                        flipped_pixel, original,
                        "Idle frame {index} must look the same when flipped at ({x},{y}) outside the gleam"
                    );
                }
            }
        }
        // Every frame is a front view: two compact rounded eye clusters, one
        // on each side of the face, and the orange beak centred between/below.
        for (label, frame) in all_duck_frames() {
            let groups = eye_column_groups(&frame);
            assert_eq!(
                groups.len(),
                2,
                "{label} must show two separate eye clusters, got {groups:?}"
            );
            let (left, right) = (&groups[0], &groups[1]);
            assert!(
                left.len() >= 3 && right.len() >= 3,
                "{label} eyes too small: {groups:?}"
            );
            let gap = right[0] - *left.last().unwrap() - 1;
            assert!(gap >= 2, "{label} eyes must be separated, gap {gap}");
            // Compact eyes: each cluster is a small vertical oval, never a
            // plus-shaped sparkle with wide arms or a tall spike.
            for (side, group) in [("left", left), ("right", right)] {
                let mut min_y = frame.height();
                let mut max_y = 0;
                let mut widest_row = 0u32;
                let mut eye_count = 0u32;
                for &x in group.iter() {
                    for y in 0..frame.height() {
                        if frame.base_pixel(x, y) == EYE {
                            min_y = min_y.min(y);
                            max_y = max_y.max(y);
                            eye_count += 1;
                        }
                    }
                }
                for y in min_y..=max_y {
                    let run = group
                        .iter()
                        .filter(|&&x| frame.base_pixel(x, y) == EYE)
                        .count() as u32;
                    widest_row = widest_row.max(run);
                }
                let width = group.len() as u32;
                let height = max_y - min_y + 1;
                assert!(
                    width <= 4,
                    "{label} {side} eye cluster is {width} px wide, expected a compact oval"
                );
                assert!(
                    height <= 5,
                    "{label} {side} eye cluster is {height} px tall, expected a compact oval"
                );
                assert!(
                    widest_row <= 3,
                    "{label} {side} eye has a {widest_row} px wide arm (plus shape)"
                );
                assert!(
                    eye_count <= 16,
                    "{label} {side} eye has {eye_count} dark pixels, expected a compact oval"
                );
            }
            let mut beak_min_x = frame.width();
            let mut beak_max_x = 0;
            let mut beak_pixels = 0u32;
            let mut beak_sum_y = 0u32;
            let mut eye_sum_y = 0u32;
            let mut eye_pixels = 0u32;
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let pixel = frame.base_pixel(x, y);
                    if pixel == BEAK_ORANGE
                        || pixel == BEAK_ORANGE_DARK
                        || pixel == BEAK_ORANGE_LIGHT
                    {
                        beak_min_x = beak_min_x.min(x);
                        beak_max_x = beak_max_x.max(x);
                        beak_pixels += 1;
                        beak_sum_y += y;
                    }
                    if pixel == EYE {
                        eye_sum_y += y;
                        eye_pixels += 1;
                    }
                }
            }
            assert!(beak_pixels >= 12, "{label} needs a visible beak");
            let beak_center = (beak_min_x + beak_max_x) / 2;
            let face_center = (left[0] + *right.last().unwrap()) / 2;
            assert!(
                (beak_center as i32 - face_center as i32).abs() <= 2,
                "{label} beak centre {beak_center} must sit between the eyes (face centre {face_center})"
            );
            assert!(
                beak_min_x < face_center && face_center < beak_max_x,
                "{label} beak {beak_min_x}..{beak_max_x} must span the face centre {face_center}"
            );
            let beak_mean_y = beak_sum_y as f64 / beak_pixels as f64;
            let eye_mean_y = eye_sum_y as f64 / eye_pixels as f64;
            assert!(
                beak_mean_y > eye_mean_y + 2.0,
                "{label} beak (mean row {beak_mean_y:.1}) must sit below the eyes (mean row {eye_mean_y:.1})"
            );
        }
    }

    #[test]
    fn idle_silhouette_outline_is_continuous_without_gaps() {
        for (index, frame) in frames(BehaviorState::Idle).iter().enumerate() {
            let width = frame.width();
            let height = frame.height();
            let is_silhouette = |x: u32, y: u32| {
                let pixel = frame.base_pixel(x, y);
                pixel.a != 0 && pixel != OUTLINE
            };
            // Every transparent pixel touching the silhouette is outlined.
            for y in 0..height {
                for x in 0..width {
                    if frame.base_pixel(x, y).a != 0 {
                        continue;
                    }
                    let touches = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        nx >= 0
                            && ny >= 0
                            && (nx as u32) < width
                            && (ny as u32) < height
                            && is_silhouette(nx as u32, ny as u32)
                    });
                    if touches {
                        assert_eq!(
                            frame.base_pixel(x, y),
                            OUTLINE,
                            "Idle frame {index} silhouette edge at ({x},{y}) must be outlined"
                        );
                    }
                }
            }
            // Bottom border: a solid dark outline under the whole base row
            // (no yellow stem poking through a gap in the outline).
            let bottom = height - 1;
            for x in 0..width {
                if is_silhouette(x, bottom - 1) {
                    assert_eq!(
                        frame.base_pixel(x, bottom),
                        OUTLINE,
                        "Idle frame {index} bottom outline missing under ({x},{bottom})"
                    );
                }
            }
            // The top of the head is a rounded ball (wide cap), not a 2 px
            // spike that breaks the outline.
            let top = (0..height)
                .find(|&y| (0..width).any(|x| is_silhouette(x, y)))
                .expect("idle silhouette top row");
            let cap_width = (0..width).filter(|&x| is_silhouette(x, top)).count();
            assert!(
                cap_width >= 6,
                "Idle frame {index} head top row is only {cap_width} px wide (pinched cap)"
            );
            // The outline pixels form one closed 8-connected ring.
            let outline: Vec<(u32, u32)> = (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .filter(|&(x, y)| frame.base_pixel(x, y) == OUTLINE)
                .collect();
            assert!(!outline.is_empty(), "Idle frame {index} has no outline");
            let mut seen = std::collections::HashSet::new();
            let mut stack = vec![outline[0]];
            seen.insert(outline[0]);
            while let Some((x, y)) = stack.pop() {
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx < 0 || ny < 0 || nx as u32 >= width || ny as u32 >= height {
                            continue;
                        }
                        let next = (nx as u32, ny as u32);
                        if frame.base_pixel(next.0, next.1) == OUTLINE && seen.insert(next) {
                            stack.push(next);
                        }
                    }
                }
            }
            assert_eq!(
                seen.len(),
                outline.len(),
                "Idle frame {index} outline must be one connected ring"
            );
            // No row pinches into a neck notch or jumps more than 2 px a side.
            let mut previous: Option<u32> = None;
            for y in 0..height {
                let opaque: Vec<u32> = (0..width)
                    .filter(|&x| frame.base_pixel(x, y).a != 0)
                    .collect();
                if opaque.is_empty() {
                    continue;
                }
                let run = opaque.last().unwrap() - opaque[0] + 1;
                assert_eq!(
                    run,
                    opaque.len() as u32,
                    "Idle frame {index} row {y} silhouette must be one contiguous span"
                );
                if let Some(before) = previous {
                    assert!(
                        (run as i32 - before as i32).abs() <= 4,
                        "Idle frame {index} silhouette jumps from {before} to {run} px at row {y}"
                    );
                }
                previous = Some(run);
            }
        }
    }

    #[test]
    fn every_duck_frame_is_drawable_bottom_anchored_with_fitting_bubbles() {
        for (label, frame) in all_duck_frames() {
            let (min_x, _, max_x, _) = body_box(&frame);
            assert!(
                min_x > 0 && max_x + 1 < frame.width(),
                "{label} body must fit the canvas horizontally (x {min_x}..{max_x})"
            );
            assert!(
                (0..frame.width()).any(|x| frame.pixel(x, frame.height() - 1).a == 255),
                "{label} must stay bottom anchored"
            );
        }
        for (index, frame) in frames(BehaviorState::DuckReminder).iter().enumerate() {
            assert!(
                !frame.has_overlay(),
                "DuckReminder placeholder frame {index} has no bubble"
            );
        }
        for text in ["TOMATE UN AGUA", "AGUA + VISTA", "SENTATE BIEN"] {
            for (index, frame) in reminder_frames(text).iter().enumerate() {
                assert!(
                    frame.has_overlay(),
                    "reminder {text:?} frame {index} must carry its bubble on the overlay"
                );
                let (min_x, min_y, max_x, max_y) = overlay_box(frame);
                assert!(
                    min_x > 0
                        && min_y > 0
                        && max_x + 1 < frame.width()
                        && max_y + 1 < frame.height(),
                    "reminder {text:?} frame {index} bubble must fit inside the frame"
                );
                assert_eq!(
                    max_x - min_x + 1,
                    (text::bubble_width(text) + 2) as u32,
                    "reminder {text:?} frame {index} must show the whole text"
                );
                let flipped = frame.flip_horizontal();
                let flipped_overlay = flipped.overlay.as_ref().expect("flipped overlay");
                let target_min_x = frame.width() - 1 - max_x;
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        let pixel =
                            frame.overlay.as_ref().unwrap()[(y * frame.width() + x) as usize];
                        if pixel.a == 0 {
                            continue;
                        }
                        let target_x = target_min_x + (x - min_x);
                        assert_eq!(
                            flipped_overlay[(y * frame.width() + target_x) as usize],
                            pixel,
                            "reminder {text:?} frame {index} bubble pixel ({x},{y}) must not mirror"
                        );
                    }
                }
            }
        }
    }

    const STATES: [(BehaviorState, usize, (u32, u32)); 8] = [
        (BehaviorState::Idle, 4, (64, 64)),
        (BehaviorState::Dragged, 3, (64, 64)),
        (BehaviorState::Squash, 4, (64, 80)),
        (BehaviorState::HeadTilt, 4, (64, 64)),
        (BehaviorState::Nod, 4, (64, 64)),
        (BehaviorState::Preen, 4, (64, 64)),
        (BehaviorState::Quack, 4, (64, 80)),
        (BehaviorState::DuckThink, 4, (80, 80)),
    ];

    fn overlay_box(frame: &Sprite) -> (u32, u32, u32, u32) {
        let overlay = frame.overlay.as_ref().expect("overlay layer");
        let mut min_x = frame.width();
        let mut max_x = 0;
        let mut min_y = frame.height();
        let mut max_y = 0;
        let mut any = false;
        for y in 0..frame.height() {
            for x in 0..frame.width() {
                if overlay[(y * frame.width() + x) as usize].a != 0 {
                    any = true;
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }
        assert!(any, "overlay must draw a bubble");
        (min_x, min_y, max_x, max_y)
    }

    #[test]
    fn frames_follow_the_module_contract() {
        for (state, count, (width, height)) in STATES {
            let state_frames = frames(state);
            assert_eq!(state_frames.len(), count, "{state:?} frame count");
            for (index, frame) in state_frames.iter().enumerate() {
                assert_eq!(
                    (frame.width(), frame.height()),
                    (width, height),
                    "{state:?} frame {index}"
                );
                let opaque = frame.pixels.iter().filter(|pixel| pixel.a == 255).count();
                assert!(
                    opaque >= 100,
                    "{state:?} frame {index}: {opaque} opaque pixels"
                );
                for (x, y) in [
                    (0, 0),
                    (width - 1, 0),
                    (0, height - 1),
                    (width - 1, height - 1),
                ] {
                    assert_eq!(
                        frame.pixel(x, y).a,
                        0,
                        "{state:?} frame {index} corner ({x},{y}) must be transparent"
                    );
                }
                if state != BehaviorState::Dragged {
                    let bottom = height - 1;
                    assert!(
                        (0..width).any(|x| frame.pixel(x, bottom).a == 255),
                        "{state:?} frame {index} must be bottom anchored"
                    );
                }
                assert!(
                    frame.pixels.contains(&DUCK_YELLOW),
                    "{state:?} frame {index} needs the yellow rubber body"
                );
                assert!(
                    frame.pixels.iter().any(|pixel| *pixel == BEAK_ORANGE
                        || *pixel == BEAK_ORANGE_DARK
                        || *pixel == BEAK_ORANGE_LIGHT),
                    "{state:?} frame {index} needs the orange beak"
                );
                assert!(
                    frame.pixels.contains(&HIGHLIGHT),
                    "{state:?} frame {index} needs a white plastic highlight"
                );
                assert!(
                    frame.pixels.contains(&EYE),
                    "{state:?} frame {index} needs a dark eye"
                );
            }
        }
        for unowned in [
            BehaviorState::Walk,
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::Falling,
        ] {
            assert!(frames(unowned).is_empty(), "duck must not draw {unowned:?}");
        }
    }

    #[test]
    fn every_state_animates_with_distinct_frames() {
        for (state, _, _) in STATES {
            let list = frames(state);
            for first in 0..list.len() {
                for second in (first + 1)..list.len() {
                    assert_ne!(
                        list[first], list[second],
                        "{state:?} frames {first} and {second} are identical"
                    );
                }
            }
        }
    }

    #[test]
    fn idle_loop_has_bob_and_blink_frames() {
        let idle = frames(BehaviorState::Idle);
        assert_eq!(idle.len(), 4);
        let dark_counts: Vec<usize> = idle
            .iter()
            .map(|frame| frame.pixels.iter().filter(|pixel| **pixel == EYE).count())
            .collect();
        assert!(
            dark_counts.iter().max().unwrap() > dark_counts.iter().min().unwrap(),
            "one idle frame must be a blink with fewer dark eye pixels: {dark_counts:?}"
        );
    }

    #[test]
    fn bubble_states_carry_unmirrored_overlays_that_fit_the_canvas() {
        for state in [
            BehaviorState::Squash,
            BehaviorState::Quack,
            BehaviorState::DuckThink,
        ] {
            let state_frames = frames(state);
            assert!(!state_frames.is_empty(), "{state:?} needs frames");
            for (index, frame) in state_frames.iter().enumerate() {
                assert!(
                    frame.has_overlay(),
                    "{state:?} frame {index} must draw its bubble on the overlay layer"
                );
                let (min_x, min_y, max_x, max_y) = overlay_box(frame);
                assert!(
                    min_x > 0
                        && min_y > 0
                        && max_x + 1 < frame.width()
                        && max_y + 1 < frame.height(),
                    "{state:?} frame {index} bubble must fit inside the canvas with a margin"
                );
                let flipped = frame.flip_horizontal();
                let flipped_overlay = flipped.overlay.as_ref().expect("flipped overlay");
                let target_min_x = frame.width() - 1 - max_x;
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        let pixel =
                            frame.overlay.as_ref().unwrap()[(y * frame.width() + x) as usize];
                        if pixel.a == 0 {
                            continue;
                        }
                        let target_x = target_min_x + (x - min_x);
                        assert_eq!(
                            flipped_overlay[(y * frame.width() + target_x) as usize],
                            pixel,
                            "{state:?} frame {index} bubble pixel ({x},{y}) must not mirror"
                        );
                    }
                }
            }
        }
        for frame in frames(BehaviorState::Quack) {
            let (min_x, _, max_x, _) = overlay_box(&frame);
            assert_eq!(
                max_x - min_x + 1,
                (text::bubble_width(QUACK_TEXT) + 2) as u32,
                "Quack bubble must show {QUACK_TEXT:?}"
            );
        }
        for (index, frame) in frames(BehaviorState::DuckThink).iter().enumerate() {
            let (min_x, _, max_x, _) = overlay_box(frame);
            assert_eq!(
                max_x - min_x + 1,
                (text::bubble_width(THINK_PHRASES[index]) + 2) as u32,
                "DuckThink frame {index} must show {:?}",
                THINK_PHRASES[index]
            );
        }
    }

    #[test]
    fn reminder_frames_fit_every_text_with_glyphs_and_animate_attention() {
        use crate::reminder::{bubble_text, ReminderKind};
        let mut texts: Vec<String> = ReminderKind::ALL
            .iter()
            .map(|kind| kind.text().to_string())
            .collect();
        for mask in 1u8..16 {
            let pending: Vec<ReminderKind> = ReminderKind::ALL
                .iter()
                .copied()
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, kind)| kind)
                .collect();
            texts.push(bubble_text(&pending).expect("merged bubble text"));
        }
        assert!(texts.iter().any(|text| text == "AGUA + VISTA"));
        for text in &texts {
            assert!(
                text.chars().all(text::supports),
                "missing glyph in reminder text {text:?}"
            );
            assert!(
                text.chars().all(|ch| !ch.is_lowercase()),
                "reminder text {text:?} must be uppercase"
            );
            let frames = reminder_frames(text);
            assert_eq!(frames.len(), 4, "{text:?} needs 4 attention frames");
            for (index, frame) in frames.iter().enumerate() {
                assert_eq!(frame.height(), 80, "{text:?} frame {index}");
                assert!(frame.has_overlay(), "{text:?} bubble overlay");
                let bubble_w = text::bubble_width(text) as u32;
                assert!(
                    bubble_w + 2 <= frame.width(),
                    "{text:?} bubble {bubble_w} must fit frame width {}",
                    frame.width()
                );
                let (min_x, min_y, max_x, max_y) = overlay_box(frame);
                assert!(
                    min_x > 0
                        && min_y > 0
                        && max_x + 1 < frame.width()
                        && max_y + 1 < frame.height(),
                    "{text:?} frame {index} bubble must fit inside the frame with a margin"
                );
                assert_eq!(
                    max_x - min_x + 1,
                    bubble_w + 2,
                    "{text:?} frame {index} shows the whole text"
                );
                assert!(
                    (0..frame.width()).any(|x| frame.pixel(x, 79).a == 255),
                    "{text:?} frame {index} must stay anchored on the floor"
                );
                // The bubble content is never mirrored when the duck faces left.
                let flipped = frame.flip_horizontal();
                let flipped_overlay = flipped.overlay.as_ref().expect("flipped overlay");
                let target_min_x = frame.width() - 1 - max_x;
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        let pixel =
                            frame.overlay.as_ref().unwrap()[(y * frame.width() + x) as usize];
                        if pixel.a == 0 {
                            continue;
                        }
                        let target_x = target_min_x + (x - min_x);
                        assert_eq!(
                            flipped_overlay[(y * frame.width() + target_x) as usize],
                            pixel,
                            "{text:?} frame {index} bubble pixel ({x},{y}) must not mirror"
                        );
                    }
                }
            }
            for first in 0..frames.len() {
                for second in (first + 1)..frames.len() {
                    assert_ne!(
                        frames[first], frames[second],
                        "{text:?} attention frames {first}/{second} must differ"
                    );
                }
            }
        }
    }

    #[test]
    fn thinking_phrases_are_readable_spanish() {
        for phrase in THINK_PHRASES {
            assert!(
                phrase.chars().all(text::supports),
                "missing glyph in thinking phrase {phrase:?}"
            );
            assert!(
                phrase.chars().all(|ch| !ch.is_lowercase()),
                "thinking phrase {phrase:?} must be uppercase"
            );
            assert!(
                text::bubble_width(phrase) + 2 <= 80 - 2,
                "{phrase:?} must fit the 80px DuckThink frame with a margin"
            );
        }
        assert_eq!(
            THINK_PHRASES,
            [
                "CONTAME…",
                "¿Y ESO POR QUÉ?",
                "PASO A PASO",
                "TOMATE UN AGUA"
            ]
        );
        let mut unique = THINK_PHRASES.to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), THINK_PHRASES.len());
        assert_eq!(QUACK_TEXT, "¡Cuac!");
    }
}
