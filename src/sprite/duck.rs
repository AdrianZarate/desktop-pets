//! Classic yellow rubber duck (Pato) pixel art.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 4 (gentle bob + blink), Dragged 3,
//!   Squash 4 (click reaction with "¡Cuac!"), HeadTilt 4 (listening), Nod 4,
//!   Preen 4, Quack 4 (with "¡Cuac!"), DuckThink 4 (one short Spanish
//!   thinking phrase per frame). `frames` returns `Vec::new()` for states the
//!   duck does not own: it never Walks, Sits, Sleeps or Falls.
//! - Canvas: base 64x64 logical px at scale 2, bottom anchored (`feet_y` is
//!   the last row). Bubble frames add headroom (64x80) and DuckThink is 80x80
//!   wide so even the longest phrase bubble fits with a margin.
//! - Layers: use `finish_layered`; every speech bubble MUST live on the
//!   overlay canvas so facing left relocates it without mirroring the text.
//! - Colours: classic bright yellow body with light/shade, orange beak, white
//!   plastic highlight, dark eye with white glint, clean shared outline.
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

/// Short Spanish thinking phrases shown by the DuckThink gesture, one per
/// animation frame. Kept short so every bubble fits inside the 80x80 frame.
pub(super) const THINK_PHRASES: [&str; 4] = [
    "CONTAME…",
    "¿Y ESO POR QUÉ?",
    "PASO A PASO",
    "TOMATE UN AGUA",
];

pub(super) const QUACK_TEXT: &str = "¡Cuac!";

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
    cx: i32,
    feet_y: i32,
    /// Gentle bob: raises the top of the body/head while the base stays on
    /// the floor row.
    lift: i32,
    /// Positive flattens and widens (squash), negative stretches tall.
    squash: i32,
    head_dx: i32,
    head_dy: i32,
    eye: Eye,
    beak_open: i32,
    wing_lift: i32,
    wing_dx: i32,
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
            feather_phase: -1,
        }
    }
}

fn draw_duck(canvas: &mut Canvas, pose: &DuckPose) {
    let cx = pose.cx;
    let feet = pose.feet_y;
    let lift = pose.lift;
    let squash = pose.squash;

    let body_rx = (22 + squash - lift / 2).max(12);
    let body_ry = (16 - squash + lift).max(8);
    let body_bottom = feet - 1;
    let body_cy = body_bottom - body_ry;
    let body_top = body_cy - body_ry;

    // Upturned tail behind the body.
    let tail_x = (cx - body_rx + 4).max(10);
    let tail_y = body_cy - body_ry / 2;
    canvas.fill_ellipse(tail_x, tail_y, 5, 4, DUCK_YELLOW);
    canvas.fill_ellipse(tail_x - 3, tail_y - 4, 3, 3, DUCK_YELLOW);
    canvas.fill_ellipse(tail_x - 4, tail_y - 5, 2, 1, DUCK_YELLOW_LIGHT);
    canvas.set(tail_x - 1, tail_y + 3, DUCK_YELLOW_DARK);

    // Rounded sitting base on the floor row plus the big rubber body.
    canvas.fill_ellipse(cx, feet - 6, (body_rx - 3).max(8), 6, DUCK_YELLOW);
    canvas.fill_ellipse(cx, body_cy, body_rx, body_ry, DUCK_YELLOW);

    // Soft plastic shading: darker belly and a broad light band up top.
    canvas.fill_ellipse(
        cx + 4,
        body_cy + body_ry / 2 + 1,
        (body_rx - 7).max(4),
        (body_ry / 2).max(3),
        DUCK_YELLOW_SHADE,
    );
    canvas.fill_ellipse(
        cx - body_rx / 3,
        body_cy - body_ry / 3,
        (body_rx / 3).max(4),
        (body_ry / 4).max(2),
        DUCK_YELLOW_LIGHT,
    );
    // White plastic highlight on the back.
    canvas.fill_ellipse(cx - body_rx / 2, body_cy - body_ry / 2 - 1, 2, 1, HIGHLIGHT);
    canvas.set(cx - body_rx / 2 - 2, body_cy - body_ry / 2, HIGHLIGHT);

    // Wing patch on the visible side.
    let wing_x = cx - 5 + pose.wing_dx;
    let wing_y = body_cy - 1 + pose.wing_lift + squash / 2;
    let wing_rx = (9 + squash / 2 - lift / 3).max(5);
    let wing_ry = (5 - squash / 3 + lift / 2).max(3);
    canvas.fill_ellipse(wing_x, wing_y, wing_rx, wing_ry, DUCK_YELLOW_SHADE);
    canvas.fill_ellipse(
        wing_x - 1,
        wing_y - 1,
        (wing_rx - 3).max(2),
        (wing_ry - 2).max(1),
        DUCK_YELLOW_LIGHT,
    );
    canvas.set(wing_x + wing_rx - 2, wing_y, DUCK_YELLOW_DARK);
    canvas.set(wing_x + wing_rx - 3, wing_y + 1, DUCK_YELLOW_DARK);

    // Neck joins the head and body into one silhouette even when it leans.
    let head_rx = (12 + squash / 2 - lift / 3).max(8);
    let head_ry = (11 - squash / 2 + lift / 2).max(6);
    let head_cx = cx + 9 + pose.head_dx;
    let head_cy = body_top - 5 + pose.head_dy;
    canvas.fill_ellipse(
        (cx + 4 + pose.head_dx / 2).clamp(8, cx + 16),
        body_top + 2 + pose.head_dy / 2,
        9,
        6,
        DUCK_YELLOW,
    );

    // Head with its own light band and white plastic shine.
    canvas.fill_ellipse(head_cx, head_cy, head_rx, head_ry, DUCK_YELLOW);
    canvas.fill_ellipse(
        head_cx - head_rx / 3,
        head_cy - head_ry / 3,
        (head_rx / 2).max(3),
        (head_ry / 4).max(2),
        DUCK_YELLOW_LIGHT,
    );
    canvas.fill_ellipse(
        head_cx - head_rx / 2 - 1,
        head_cy - head_ry / 2 - 1,
        2,
        2,
        HIGHLIGHT,
    );

    // Cheek blush just before the beak.
    canvas.fill_ellipse(head_cx + 2, head_cy + head_ry / 2, 2, 1, BLUSH);

    // Eye with glint (or a calm closed arc).
    let eye_x = head_cx + head_rx / 3 + 1;
    let eye_y = head_cy - head_ry / 3 - 1;
    match pose.eye {
        Eye::Open | Eye::Wide => {
            let radius = if pose.eye == Eye::Wide { 3 } else { 2 };
            canvas.fill_circle(eye_x, eye_y, radius, EYE);
            canvas.set(eye_x - 1, eye_y - 1, HIGHLIGHT);
            if pose.eye == Eye::Wide {
                canvas.set(eye_x - 2, eye_y - 2, HIGHLIGHT);
            }
        }
        Eye::Closed => {
            canvas.fill_rect(eye_x - 2, eye_y, eye_x + 2, eye_y, EYE);
            canvas.set(eye_x - 3, eye_y - 1, EYE);
            canvas.set(eye_x + 3, eye_y - 1, EYE);
        }
    }

    // Orange beak: rounded upper bill, darker lower bill that opens for quacks.
    let beak_x = head_cx + head_rx + 1;
    let beak_y = head_cy + 2;
    canvas.fill_ellipse(
        beak_x - 1,
        beak_y + 3 + pose.beak_open,
        4,
        2,
        BEAK_ORANGE_DARK,
    );
    canvas.fill_ellipse(beak_x, beak_y, 5, 3, BEAK_ORANGE);
    canvas.fill_ellipse(beak_x - 1, beak_y - 1, 3, 1, BEAK_ORANGE_LIGHT);

    // Tiny preening feather flecks moving near the wing.
    if pose.feather_phase >= 0 {
        let phase = pose.feather_phase;
        let fx = wing_x - 7 - phase;
        let fy = wing_y - 5 - phase;
        canvas.fill_ellipse(fx, fy, 2, 1, DUCK_YELLOW_LIGHT);
        canvas.set(fx, fy, HIGHLIGHT);
        let fx2 = wing_x + 3 - phase / 2;
        let fy2 = wing_y - 7 - (phase % 2);
        canvas.fill_ellipse(fx2, fy2, 1, 2, DUCK_YELLOW_LIGHT);
        canvas.set(fx2, fy2, HIGHLIGHT);
    }
}

fn finish_with_bubble(canvas: Canvas, text: &str) -> Sprite {
    let width = canvas.width;
    let height = canvas.height;
    let mut bubble = Canvas::new(width, height);
    let x0 = (width as i32 - text::bubble_width(text)) / 2;
    // Keep the bubble close to the duck's head (rows 30+ in tall frames) so
    // it reads as coming from the duck rather than floating near the row above.
    text::draw_bubble(&mut bubble, x0, 8, text);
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
    match index % 3 {
        0 => {
            pose.cx = 30;
            pose.wing_lift = -10;
            pose.wing_dx = -2;
            pose.head_dx = -1;
            pose.beak_open = 2;
            pose.eye = Eye::Wide;
        }
        1 => {
            pose.cx = 32;
            pose.wing_lift = -13;
            pose.wing_dx = 0;
            pose.lift = 1;
            pose.beak_open = 0;
            pose.eye = Eye::Wide;
        }
        _ => {
            pose.cx = 34;
            pose.wing_lift = -10;
            pose.wing_dx = 2;
            pose.head_dx = 1;
            pose.beak_open = 2;
            pose.eye = Eye::Wide;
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
            pose.wing_lift = -2;
            pose.eye = Eye::Closed;
        }
        2 => {
            pose.squash = -2;
            pose.head_dy = -1;
            pose.wing_lift = 2;
        }
        _ => {
            pose.squash = 0;
            pose.head_dy = 0;
            pose.beak_open = 0;
        }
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
            pose.head_dx = 1;
            pose.head_dy = -1;
            pose.wing_dx = 1;
        }
        2 => {
            pose.head_dx = 2;
            pose.head_dy = -2;
            pose.wing_dx = 2;
            pose.wing_lift = -1;
        }
        _ => {
            pose.head_dx = 1;
            pose.head_dy = -2;
            pose.wing_dx = 1;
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
            pose.head_dy = 5;
            pose.head_dx = -1;
            pose.lift = 1;
            pose.eye = Eye::Closed;
        }
        _ => {
            pose.head_dy = 3;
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
    pose.head_dx = -3 - seq as i32;
    pose.head_dy = 3 + seq as i32;
    pose.wing_lift = -4 - seq as i32;
    pose.wing_dx = 1 + seq as i32 / 2;
    pose.feather_phase = seq as i32;
    pose.eye = if seq == 2 { Eye::Closed } else { Eye::Open };
    draw_duck(&mut canvas, &pose);
    finish(canvas)
}

fn quack(index: usize) -> Sprite {
    let mut canvas = Canvas::new(64, 80);
    let mut pose = DuckPose::new(32, 79);
    match index % 4 {
        0 => {
            pose.head_dy = 0;
            pose.beak_open = 0;
        }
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
            pose.head_dx = 1;
            pose.head_dy = -1;
        }
        1 => {
            pose.head_dx = 2;
            pose.head_dy = -2;
            pose.wing_lift = -1;
        }
        2 => {
            pose.head_dx = 1;
            pose.head_dy = -2;
            pose.lift = 1;
        }
        _ => {
            pose.head_dx = 0;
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
            pose.wing_dx = 2;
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
            text::draw_bubble(&mut bubble, x0, 8, text);
            finish_layered(canvas, Some(bubble), None, |_| {})
        }
        None => finish(canvas),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
