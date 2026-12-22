//! Classic yellow rubber duck (Pato) pixel art, drawn in side profile.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 4 (gentle bob + blink), Dragged 3,
//!   Squash 4 (click reaction with "¡Cuac!"), HeadTilt 4 (listening), Nod 4,
//!   Preen 4, Quack 4 (with "¡Cuac!"), DuckThink 3 (one short Spanish
//!   thinking phrase per frame). `frames` returns `Vec::new()` for states the
//!   duck does not own: it never Walks, Sits, Sleeps or Falls.
//! - Side view: classic rubber-duck profile looking right, with the orange
//!   bill in profile on the facing side, a raised tail on the back-left, one
//!   dark eye with a white glint, cheek blush and a white plastic highlight.
//!   Proportions follow the big c1083b4 duck as a miniature: a chubby round
//!   body about as tall as wide, a big round head in front, a short rounded
//!   bill and a small raised tail. The body is hand-placed small (~29 logical
//!   px tall, about 58 screen px at scale 2) inside the padded 64x64 box so it
//!   reads about the size of the animals while bubbles, hit-testing, saved
//!   positions and edge clamping keep their box. Frames are asymmetric and
//!   flip cleanly as a side view.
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
pub(super) const THINK_PHRASES: [&str; 3] = [
    "CONTAME…",
    "¿Y ESO POR QUÉ?",
    "PASO A PASO",
];

pub(super) const QUACK_TEXT: &str = "¡Cuac!";

/// First row of a speech bubble in the tall (80 px) frames. The smaller duck
/// leaves the top of the canvas empty, so the bubble sits just above its head.
/// Duck bubbles have no tail, so this is four rows lower than the old tailed
/// bubble to keep the same gap between the bubble's bottom edge and the head.
const BUBBLE_TOP: i32 = 34;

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
    /// Horizontal centre of the body (the head sits to its right and the
    /// raised tail to its left). All states keep the same anchor so the duck
    /// stays in place.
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
    /// Preen step lifts the visible wing toward the cheek.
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

/// Soft rounded ellipse with wide rounded caps so the head, body and tail
/// curve smoothly instead of pinching to a 1 px stem at the top and bottom.
fn soft_ellipse(canvas: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgba) {
    if rx <= 0 || ry <= 0 {
        return;
    }
    for dy in -(ry - 1)..=(ry - 1) {
        let limit = rx as f64 * (1.0 - (dy as f64 * dy as f64) / (ry as f64 * ry as f64)).sqrt();
        let count = ((limit - 0.5).floor() as i32) + 1;
        if count <= 0 {
            continue;
        }
        let half = count - 1;
        canvas.fill_rect(cx - half, cy + dy, cx + half, cy + dy, color);
    }
}

fn draw_wing(canvas: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32) {
    soft_ellipse(canvas, cx, cy, rx, ry, DUCK_YELLOW_SHADE);
    soft_ellipse(
        canvas,
        cx - 1,
        cy - 1,
        (rx - 2).max(2),
        (ry - 2).max(1),
        DUCK_YELLOW_LIGHT,
    );
    canvas.set(cx + rx - 2, cy, DUCK_YELLOW_DARK);
    canvas.set(cx + rx - 3, cy + 1, DUCK_YELLOW_DARK);
}

/// Side-view eye on the facing side: a compact dark oval with a white glint
/// at the top, a taller startled version, or a short closed lid line.
fn draw_eye(canvas: &mut Canvas, eye_x: i32, eye_y: i32, eye: Eye) {
    match eye {
        Eye::Open => {
            canvas.fill_rect(eye_x - 1, eye_y - 1, eye_x, eye_y + 1, EYE);
            canvas.set(eye_x - 1, eye_y - 1, HIGHLIGHT);
        }
        Eye::Wide => {
            canvas.fill_rect(eye_x - 1, eye_y - 2, eye_x, eye_y + 1, EYE);
            canvas.set(eye_x - 1, eye_y - 2, HIGHLIGHT);
            canvas.set(eye_x - 1, eye_y - 1, HIGHLIGHT);
        }
        Eye::Closed => {
            canvas.fill_rect(eye_x - 1, eye_y, eye_x + 1, eye_y, EYE);
        }
    }
}

/// Orange duck bill in profile pointing right: rounded upper mandible with a
/// glossy top edge over a darker lower mandible; the lower one drops and a
/// dark mouth opens between them for quacks.
fn draw_beak(canvas: &mut Canvas, bx: i32, by: i32, open: i32) {
    if open > 0 {
        soft_ellipse(
            canvas,
            bx - 3,
            by + open / 2,
            3,
            1 + (open + 1) / 2,
            BEAK_MOUTH,
        );
    }
    soft_ellipse(canvas, bx - 1, by + 2 + open, 3, 2, BEAK_ORANGE_DARK);
    soft_ellipse(canvas, bx, by, 4, 2, BEAK_ORANGE);
    canvas.fill_rect(bx - 1, by - 1, bx + 1, by - 1, BEAK_ORANGE_LIGHT);
}

fn draw_duck(canvas: &mut Canvas, pose: &DuckPose) {
    let cx = pose.cx;
    let feet = pose.feet_y;
    let base_y = feet - 1;
    let lift = pose.lift;
    let squash = pose.squash;

    let body_rx = (11 + squash).max(7);
    let body_ry = (10 - squash + lift).max(5);
    let body_cy = base_y - body_ry + 1;
    let body_top = body_cy - (body_ry - 1);

    // Small upturned tail on the back-left, merged into the rubber body.
    let tail_tip_x = cx - 9;
    let tail_tip_y = body_cy - 8;
    soft_ellipse(canvas, tail_tip_x, tail_tip_y, 3, 3, DUCK_YELLOW);
    canvas.fill_rect(
        tail_tip_x - 1,
        tail_tip_y - 2,
        tail_tip_x,
        tail_tip_y - 2,
        DUCK_YELLOW_LIGHT,
    );
    let tail_low_x = cx - 5;
    let tail_low_y = body_cy - 5;
    soft_ellipse(canvas, tail_low_x, tail_low_y, 4, 3, DUCK_YELLOW);
    canvas.set(tail_low_x - 1, tail_low_y + 2, DUCK_YELLOW_DARK);

    // Rounded sitting base on the floor row plus a chubby, tall body roughly
    // as tall as it is wide.
    soft_ellipse(canvas, cx, base_y - 2, 8, 3, DUCK_YELLOW);
    soft_ellipse(canvas, cx, body_cy, body_rx, body_ry, DUCK_YELLOW);

    // Soft plastic shading: darker belly and a broad light band up top.
    soft_ellipse(
        canvas,
        cx + 1,
        body_cy + body_ry / 2,
        (body_rx * 3 / 5).max(3),
        (body_ry / 2).max(3),
        DUCK_YELLOW_SHADE,
    );
    soft_ellipse(
        canvas,
        cx - body_rx / 3,
        body_cy - body_ry / 3,
        (body_rx / 3).max(3),
        (body_ry / 4).max(2),
        DUCK_YELLOW_LIGHT,
    );
    // White plastic highlight on the back.
    let shine_x = cx - body_rx / 2;
    let shine_y = body_top + 3;
    canvas.set(shine_x, shine_y, HIGHLIGHT);
    canvas.set(shine_x + 1, shine_y, HIGHLIGHT);

    // Wing patch on the visible side of the body.
    let wing_x = cx - 3 + pose.wing_dx;
    let wing_y = body_cy - 1 + pose.wing_lift - pose.preen * 2 + squash / 2;
    let wing_rx = (5 + squash / 2).max(3);
    let wing_ry = (3 - squash / 3 - lift / 2).max(2);
    draw_wing(canvas, wing_x, wing_y, wing_rx, wing_ry);

    // Neck/shoulder joins the head and body into one smooth S-shaped
    // silhouette even when the head leans.
    let head_rx = (7 + squash / 2).max(5);
    let head_ry = (7 - squash / 2).clamp(5, 7);
    let head_cx = cx + 6 + pose.head_dx;
    let head_cy = body_top - 2 + pose.head_dy;
    soft_ellipse(
        canvas,
        cx + 3 + pose.head_dx / 2,
        body_top + 2 + pose.head_dy / 2,
        5,
        4,
        DUCK_YELLOW,
    );

    // Big round head with its own light band and white plastic shine.
    soft_ellipse(canvas, head_cx, head_cy, head_rx, head_ry, DUCK_YELLOW);
    soft_ellipse(
        canvas,
        head_cx - head_rx / 3,
        head_cy - head_ry / 3,
        (head_rx / 2).max(3),
        (head_ry / 4).max(2),
        DUCK_YELLOW_LIGHT,
    );
    canvas.fill_rect(
        head_cx - 4,
        head_cy - 5,
        head_cx - 3,
        head_cy - 4,
        HIGHLIGHT,
    );

    // Eye on the facing side with a cheek blush just before the bill.
    let eye_x = head_cx + 3;
    let eye_y = head_cy - 2;
    canvas.fill_rect(eye_x - 1, eye_y + 4, eye_x, eye_y + 4, BLUSH);
    draw_eye(canvas, eye_x, eye_y, pose.eye);

    // Short rounded orange bill in profile pointing right.
    let beak_x = head_cx + head_rx;
    let beak_y = head_cy + 2;
    draw_beak(canvas, beak_x, beak_y, pose.beak_open);

    // Tiny preening feather flecks moving near the wing.
    if pose.feather_phase >= 0 {
        let phase = pose.feather_phase;
        let fx = (wing_x - 7 - phase).clamp(3, canvas.width as i32 - 4);
        let fy = (wing_y - 5 - phase).clamp(3, canvas.height as i32 - 4);
        canvas.fill_ellipse(fx, fy, 2, 1, DUCK_YELLOW_LIGHT);
        canvas.set(fx, fy, HIGHLIGHT);
        let fx2 = (wing_x + 3 - phase / 2).clamp(3, canvas.width as i32 - 4);
        let fy2 = (wing_y - 7 - phase % 2).clamp(3, canvas.height as i32 - 4);
        canvas.fill_ellipse(fx2, fy2, 1, 2, DUCK_YELLOW_LIGHT);
        canvas.set(fx2, fy2, HIGHLIGHT);
    }
}

fn finish_with_bubble(canvas: Canvas, text: &str) -> Sprite {
    let width = canvas.width;
    let height = canvas.height;
    let mut bubble = Canvas::new(width, height);
    let x0 = (width as i32 - text::bubble_width(text)) / 2;
    // The bubble sits just above the smaller duck's head so it reads as
    // coming from the duck. Duck bubbles are tail-less plain rounded bubbles.
    text::draw_bubble_without_tail(&mut bubble, x0, BUBBLE_TOP, text);
    finish_layered(canvas, Some(bubble), None, |_| {})
}

fn idle(index: usize) -> Sprite {
    let lifts = [0, 1, 2, 1];
    let eyes = [Eye::Open, Eye::Open, Eye::Open, Eye::Closed];
    let mut canvas = character_canvas();
    let mut pose = DuckPose::new(30, 63);
    pose.lift = lifts[index % 4];
    pose.eye = eyes[index % 4];
    draw_duck(&mut canvas, &pose);
    finish(canvas)
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    let mut pose = DuckPose::new(30, 63);
    pose.eye = Eye::Wide;
    match index % 3 {
        0 => {
            pose.cx = 28;
            pose.wing_lift = -2;
            pose.wing_dx = -1;
            pose.head_dx = -1;
            pose.beak_open = 1;
        }
        1 => {
            pose.cx = 30;
            pose.lift = 1;
            pose.wing_lift = -3;
            pose.head_dy = -1;
            pose.beak_open = 2;
        }
        _ => {
            pose.cx = 32;
            pose.wing_lift = -2;
            pose.wing_dx = 1;
            pose.head_dx = 1;
            pose.beak_open = 1;
        }
    }
    draw_duck(&mut canvas, &pose);
    finish(canvas)
}

fn squash(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut pose = DuckPose::new(30, 79);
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
    let mut pose = DuckPose::new(30, 63);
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
    let mut pose = DuckPose::new(30, 63);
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
    let mut pose = DuckPose::new(30, 63);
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
    let mut pose = DuckPose::new(30, 79);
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
    let mut pose = DuckPose::new(30, 79);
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
    let mut pose = DuckPose::new(30, 79);
    pose.eye = Eye::Wide;
    match index % 4 {
        0 => {}
        1 => {
            pose.lift = 1;
            pose.wing_lift = -2;
            pose.wing_dx = 1;
            pose.beak_open = 1;
        }
        2 => {
            pose.lift = 2;
            pose.wing_lift = -3;
            pose.wing_dx = 1;
            pose.beak_open = 3;
        }
        _ => {
            pose.lift = 1;
            pose.wing_lift = -1;
            pose.head_dx = 1;
        }
    }
    draw_duck(&mut canvas, &pose);
    match text {
        Some(text) => {
            let height = canvas.height;
            let mut bubble = Canvas::new(width, height);
            let x0 = (width as i32 - text::bubble_width(text)) / 2;
            text::draw_bubble_without_tail(&mut bubble, x0, BUBBLE_TOP, text);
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

    #[test]
    fn side_view_duck_is_about_sixty_percent_of_the_previous_height() {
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

    fn is_beak(pixel: Rgba) -> bool {
        pixel == BEAK_ORANGE || pixel == BEAK_ORANGE_DARK || pixel == BEAK_ORANGE_LIGHT
    }

    fn is_yellow(pixel: Rgba) -> bool {
        pixel == DUCK_YELLOW
            || pixel == DUCK_YELLOW_LIGHT
            || pixel == DUCK_YELLOW_SHADE
            || pixel == DUCK_YELLOW_DARK
    }

    #[test]
    fn side_view_duck_is_an_asymmetric_profile_with_beak_and_raised_tail() {
        // The duck looks to the right: its bill sits on the facing side and
        // sticks out past the yellow head, the eye is on the same side, and
        // the raised tail is on the opposite (left) upper back.
        for (index, frame) in frames(BehaviorState::Idle).iter().enumerate() {
            let (min_x, min_y, max_x, max_y) = body_box(frame);
            let center_x = (min_x + max_x) / 2;
            let center_y = (min_y + max_y) / 2;
            let mut beak_min_x = frame.width();
            let mut beak_max_x = 0;
            let mut beak_count = 0u32;
            let mut yellow_max_x = 0;
            let mut eye_sum_x = 0u32;
            let mut eye_count = 0u32;
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let pixel = frame.base_pixel(x, y);
                    if is_beak(pixel) {
                        beak_min_x = beak_min_x.min(x);
                        beak_max_x = beak_max_x.max(x);
                        beak_count += 1;
                    }
                    if is_yellow(pixel) {
                        yellow_max_x = yellow_max_x.max(x);
                    }
                    if pixel == EYE {
                        eye_sum_x += x;
                        eye_count += 1;
                    }
                }
            }
            assert!(beak_count >= 12, "Idle frame {index} needs a visible bill");
            assert!(
                beak_min_x > center_x,
                "Idle frame {index} bill {beak_min_x}..{beak_max_x} must sit on the facing right side (centre {center_x})"
            );
            assert!(
                beak_max_x > yellow_max_x,
                "Idle frame {index} bill must protrude past the face ({beak_max_x} vs {yellow_max_x})"
            );
            assert!(eye_count > 0, "Idle frame {index} needs an eye");
            let eye_mean_x = eye_sum_x as f64 / eye_count as f64;
            assert!(
                eye_mean_x > center_x as f64,
                "Idle frame {index} eye mean x {eye_mean_x:.1} must be on the facing side"
            );
            // Leftmost silhouette column is the raised tail, above the widest
            // part of the body and on the back (opposite) side.
            let silhouette_x = (0..frame.width())
                .find(|&x| {
                    (0..frame.height()).any(|y| {
                        let pixel = frame.base_pixel(x, y);
                        pixel.a != 0 && pixel != OUTLINE
                    })
                })
                .expect("silhouette min x");
            let mut tail_rows = Vec::new();
            for y in 0..frame.height() {
                let pixel = frame.base_pixel(silhouette_x, y);
                if pixel.a != 0 && pixel != OUTLINE {
                    tail_rows.push(y);
                }
            }
            let tail_mean_y = tail_rows.iter().sum::<u32>() as f64 / tail_rows.len() as f64;
            assert!(
                tail_mean_y < center_y as f64,
                "Idle frame {index} tail at x={silhouette_x} must be raised on the upper back (row {tail_mean_y:.1} vs centre {center_y})"
            );
            assert!(
                is_yellow(frame.base_pixel(silhouette_x, tail_rows[0])),
                "Idle frame {index} tail tip must be yellow body plastic"
            );
            let mut has_blush = false;
            let mut has_glossy_bill = false;
            let mut has_lower_bill = false;
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let pixel = frame.base_pixel(x, y);
                    has_blush |= pixel == BLUSH;
                    has_glossy_bill |= pixel == BEAK_ORANGE_LIGHT;
                    has_lower_bill |= pixel == BEAK_ORANGE_DARK;
                }
            }
            assert!(has_blush, "Idle frame {index} needs the cheek blush");
            assert!(
                has_glossy_bill && has_lower_bill,
                "Idle frame {index} bill needs both mandibles and its glossy edge"
            );
            // Chubby, tall rubber-duck proportions (not a long flat boat):
            // the Idle bounding box stays at most 1.3 times wider than tall.
            let box_width = max_x - min_x + 1;
            let box_height = max_y - min_y + 1;
            assert!(
                box_width * 10 <= box_height * 13,
                "Idle frame {index} bbox is {box_width}x{box_height}, expected width <= 1.3 x height"
            );
            // The bill is a short rounded stub: its protrusion past the head
            // is at most one third of the head width (measured on the eye row).
            let eye_row = {
                let mut sum_y = 0u32;
                let mut count = 0u32;
                for y in 0..frame.height() {
                    for x in 0..frame.width() {
                        if frame.base_pixel(x, y) == EYE {
                            sum_y += y;
                            count += 1;
                        }
                    }
                }
                (sum_y as f64 / count as f64).round() as u32
            };
            let eye_xs: Vec<u32> = (0..frame.width())
                .filter(|&x| frame.base_pixel(x, eye_row) == EYE)
                .collect();
            let is_sil = |x: u32, y: u32| {
                let pixel = frame.base_pixel(x, y);
                pixel.a != 0 && pixel != OUTLINE
            };
            let (head_min_x, head_max_x) = {
                let mut start = *eye_xs.first().expect("eye pixels on eye row");
                while start > 0 && is_sil(start - 1, eye_row) {
                    start -= 1;
                }
                let mut end = *eye_xs.last().expect("eye pixels on eye row");
                while end + 1 < frame.width() && is_sil(end + 1, eye_row) {
                    end += 1;
                }
                (start, end)
            };
            let head_width = head_max_x - head_min_x + 1;
            let bill_max_x = (0..frame.width())
                .rev()
                .find(|&x| (0..frame.height()).any(|y| is_beak(frame.base_pixel(x, y))))
                .expect("bill pixels");
            let bill_length = bill_max_x.saturating_sub(head_max_x);
            assert!(
                bill_length >= 2 && bill_length * 3 <= head_width,
                "Idle frame {index} bill protrudes {bill_length} px from head width {head_width}, expected a short bill of about a third of the head"
            );
            let flipped = frame.flip_horizontal();
            assert_ne!(
                flipped, *frame,
                "Idle frame {index} side view must be asymmetric when flipped"
            );
        }
        // Every state keeps the profile: the bill stays on the right of the
        // body box and every frame is asymmetric.
        for (label, frame) in all_duck_frames() {
            let (min_x, _, max_x, _) = body_box(&frame);
            let center_x = (min_x + max_x) / 2;
            let mut beak_min_x = frame.width();
            let mut beak_count = 0u32;
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    if is_beak(frame.base_pixel(x, y)) {
                        beak_min_x = beak_min_x.min(x);
                        beak_count += 1;
                    }
                }
            }
            assert!(beak_count >= 12, "{label} needs a visible bill");
            assert!(
                beak_min_x > center_x,
                "{label} bill must stay on the facing right side"
            );
            assert_ne!(
                frame.flip_horizontal(),
                frame,
                "{label} must be an asymmetric side view"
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
            // The side silhouette is one 4-connected piece (raised tail
            // attached to the body, head joined through the neck).
            let silhouette: Vec<(u32, u32)> = (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .filter(|&(x, y)| is_silhouette(x, y))
                .collect();
            assert!(
                !silhouette.is_empty(),
                "Idle frame {index} has no silhouette"
            );
            let mut seen_silhouette = std::collections::HashSet::new();
            let mut stack = vec![silhouette[0]];
            seen_silhouette.insert(silhouette[0]);
            while let Some((x, y)) = stack.pop() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx as u32 >= width || ny as u32 >= height {
                        continue;
                    }
                    let next = (nx as u32, ny as u32);
                    if is_silhouette(next.0, next.1) && seen_silhouette.insert(next) {
                        stack.push(next);
                    }
                }
            }
            assert_eq!(
                seen_silhouette.len(),
                silhouette.len(),
                "Idle frame {index} silhouette must be one connected piece"
            );
            // Each row is one run (head/tail/body overlap) or at most two runs
            // (head plus the raised tail above the shoulders), and the width
            // changes smoothly row to row without a pinched neck notch. The
            // bill and tail lobes start/end a few pixels at once, so allow a
            // bounded jump there.
            let mut previous: Option<u32> = None;
            for y in 0..height {
                let opaque: Vec<u32> = (0..width).filter(|&x| is_silhouette(x, y)).collect();
                if opaque.is_empty() {
                    continue;
                }
                let mut runs = 1usize;
                for pair in opaque.windows(2) {
                    if pair[1] != pair[0] + 1 {
                        runs += 1;
                    }
                }
                assert!(
                    runs <= 2,
                    "Idle frame {index} row {y} has {runs} silhouette spans, expected head + tail at most"
                );
                let total = opaque.len() as u32;
                if let Some(before) = previous {
                    assert!(
                        (total as i32 - before as i32).abs() <= 12,
                        "Idle frame {index} silhouette jumps from {before} to {total} px at row {y}"
                    );
                }
                previous = Some(total);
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
        for text in [
            "TOMATE UN AGUA",
            "AGUA + VISTA",
            "SENTATE BIEN",
            "PARATE Y ESTIRATE",
        ] {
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
        (BehaviorState::DuckThink, 3, (80, 80)),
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
                let (_, body_min_y, _, _) = body_box(frame);
                assert!(
                    body_min_y > max_y,
                    "{state:?} frame {index} bubble (bottom {max_y}) must stay above the duck head (top {body_min_y})"
                );
                // The flattened squash frames pull the head down; the other
                // bubble states keep the bubble right above the head.
                if state != BehaviorState::Squash {
                    assert!(
                        body_min_y - max_y <= 9,
                        "{state:?} frame {index} bubble (bottom {max_y}) must sit just above the duck head (top {body_min_y})"
                    );
                }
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
            THINK_PHRASES.as_slice(),
            ["CONTAME…", "¿Y ESO POR QUÉ?", "PASO A PASO"].as_slice()
        );
        assert!(
            !THINK_PHRASES.contains(&"TOMATE UN AGUA"),
            "DuckThink must not repeat the water reminder phrase"
        );
        let mut unique = THINK_PHRASES.to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), THINK_PHRASES.len());
        assert_eq!(QUACK_TEXT, "¡Cuac!");
    }
}
