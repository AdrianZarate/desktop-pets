//! Trafalgar Law (One Piece) chibi pixel art.
//!
//! T17 placeholder: a neutral tinted silhouette in Law's colours. Replace the
//! drawing bodies below with the real art; keep `frames(state)` as the only
//! public surface this module exposes.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 3, Walk 4, Room 6, Shambles 5,
//!   LeanOnSword 4, Dragged 3, Falling 3. `frames` returns `Vec::new()` for
//!   any state Law does not own (he never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; Room frames are 64x80 for the
//!   bubble headroom and `frame_origin` bottom-anchors taller frames.
//! - Anchoring: feet on the bottom row for Idle, Walk, Room and LeanOnSword.
//!   Shambles is the teleport: the pet is relocated at `pet::SHAMBLES_REAPPEAR_TICK`
//!   (16 ticks = two animation frames after entering the state), so frames 0-1
//!   should read as vanish/flash and frames 2+ as the reappear (with blue
//!   sparkles). Dragged/Falling are free poses.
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
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(250, 206, 166, 255);
const SKIN_SHADOW: Rgba = Rgba::new(210, 162, 124, 255);
const HOODIE: Rgba = Rgba::new(244, 208, 72, 255);
const HOODIE_SHADE: Rgba = Rgba::new(196, 158, 44, 255);
const HOODIE_DARK: Rgba = Rgba::new(44, 42, 54, 255);
const HAT: Rgba = Rgba::new(250, 250, 252, 255);
const HAT_SHADE: Rgba = Rgba::new(206, 210, 224, 255);
const SPOT: Rgba = Rgba::new(44, 44, 56, 255);
const JEANS: Rgba = Rgba::new(58, 84, 146, 255);
const JEANS_LIGHT: Rgba = Rgba::new(88, 116, 182, 255);
const BOOT: Rgba = Rgba::new(40, 36, 46, 255);
const SWORD: Rgba = Rgba::new(206, 216, 230, 255);
const SWORD_DARK: Rgba = Rgba::new(54, 52, 66, 255);
const ROOM: Rgba = Rgba::new(110, 190, 255, 150);
const ROOM_EDGE: Rgba = Rgba::new(196, 232, 255, 220);
const FLASH: Rgba = Rgba::new(176, 220, 255, 255);
const MOUTH: Rgba = Rgba::new(150, 84, 78, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Room => (0..6).map(room).collect(),
        BehaviorState::Shambles => (0..5).map(shambles).collect(),
        BehaviorState::LeanOnSword => (0..4).map(lean_on_sword).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy)]
struct Pose {
    bob: i32,
    stride: i32,
    arm: i32,
    arm_up: i32,
}

fn figure(
    height: u32,
    pose: Pose,
    overlay: Option<Canvas>,
    extra: impl FnOnce(&mut Canvas, i32, i32, i32),
) -> Sprite {
    let mut canvas = Canvas::new(64, height);
    let cx = 32;
    let floor = (height - 1) as i32;
    let uy = pose.bob;

    // Jeans and boots.
    for (index, side) in [-5, 5].iter().enumerate() {
        let lift = if index == 1 && pose.stride != 0 { 2 } else { 0 };
        let foot_x = cx
            + side
            + if index == 0 {
                pose.stride
            } else {
                -pose.stride
            };
        let bottom = floor - lift;
        canvas.capsule_shaded(
            (cx + side, floor - 14),
            (foot_x, bottom - 3),
            3,
            JEANS,
            JEANS_LIGHT,
            HOODIE_DARK,
        );
        canvas.fill_rect(foot_x - 4, bottom - 2, foot_x + 4, bottom, BOOT);
    }

    // Yellow hoodie with the dark Jolly Roger panel on the chest.
    let top = floor - 27 + uy;
    canvas.fill_rect(cx - 10, top, cx + 10, top + 13, HOODIE);
    canvas.fill_rect(cx - 10, top, cx - 8, top + 13, HOODIE_SHADE);
    canvas.fill_rect(cx + 8, top, cx + 10, top + 13, HOODIE_SHADE);
    canvas.fill_rect(cx - 4, top + 3, cx + 4, top + 10, HOODIE_DARK);
    canvas.fill_circle(cx, top + 6, 2, HOODIE);

    // Sleeves and hands.
    for (index, side) in [-1, 1].iter().enumerate() {
        let swing = if index == 0 { pose.arm } else { -pose.arm };
        let shoulder = (cx + side * 11, top + 3);
        let hand = (
            cx + side * (14 + swing),
            top + 11
                - if index == 1 {
                    pose.arm_up
                } else {
                    pose.arm_up / 2
                },
        );
        canvas.capsule(shoulder, hand, 2, HOODIE);
        canvas.fill_circle(hand.0, hand.1, 2, SKIN);
    }

    // Head and the white spotted fuzzy hat.
    let head_y = floor - 36 + uy;
    canvas.fill_ellipse(cx, head_y, 11, 10, SKIN);
    canvas.fill_ellipse(cx, head_y + 4, 8, 5, SKIN_SHADOW);
    canvas.fill_ellipse(cx, head_y - 8, 13, 7, HAT);
    canvas.fill_ellipse(cx, head_y - 2, 14, 4, HAT);
    canvas.fill_rect(cx - 14, head_y - 3, cx + 14, head_y - 1, HAT_SHADE);
    for (dx, dy) in [(-7, -9), (5, -10), (1, -4), (-10, -3)] {
        canvas.fill_circle(cx + dx, head_y + dy, 2, SPOT);
    }
    open_eye(&mut canvas, cx - 4, head_y + 2);
    open_eye(&mut canvas, cx + 4, head_y + 2);
    canvas.fill_rect(cx - 2, head_y + 6, cx + 2, head_y + 6, MOUTH);

    extra(&mut canvas, cx, top, head_y);
    finish_layered(canvas, overlay, None, |_| {})
}

fn idle(index: usize) -> Sprite {
    let poses = [
        Pose {
            bob: 0,
            stride: 0,
            arm: 0,
            arm_up: 0,
        },
        Pose {
            bob: -1,
            stride: 0,
            arm: 1,
            arm_up: 0,
        },
        Pose {
            bob: 0,
            stride: 0,
            arm: 0,
            arm_up: 1,
        },
    ];
    figure(64, poses[index % 3], None, move |canvas, cx, top, _| {
        // Kikoku resting on the shoulder, tilting with the frame.
        let tilt = index as i32;
        canvas.capsule(
            (cx + 12, top + 10),
            (cx + 2 - tilt, top - 14),
            2,
            SWORD_DARK,
        );
        canvas.capsule(
            (cx + 2 - tilt, top - 14),
            (cx - 10 - tilt, top - 20),
            2,
            SWORD,
        );
    })
}

fn walk(index: usize) -> Sprite {
    let strides = [2, 1, -2, -1];
    let bones = [0, -1, 0, -1];
    let arms = [-1, 0, 1, 0];
    let pose = Pose {
        bob: bones[index % 4],
        stride: strides[index % 4],
        arm: arms[index % 4],
        arm_up: 0,
    };
    figure(64, pose, None, |canvas, cx, top, _| {
        // Sword on the shoulder while walking.
        canvas.capsule((cx + 12, top + 10), (cx + 1, top - 14), 2, SWORD_DARK);
        canvas.capsule((cx + 1, top - 14), (cx - 10, top - 20), 2, SWORD);
    })
}

fn room(index: usize) -> Sprite {
    let radii = [22, 26, 30, 33, 30, 26];
    let radii = radii[index % 6];
    let pose = Pose {
        bob: [0, -1, -1, 0, -1, 0][index % 6],
        stride: 0,
        arm: [0, 1, 2, 3, 2, 1][index % 6],
        arm_up: 2,
    };
    let mut bubble = Canvas::new(64, 80);
    super::text::draw_bubble(&mut bubble, 26, 2, "ROOM");
    figure(80, pose, Some(bubble), move |canvas, cx, top, _| {
        // Translucent expanding blue dome drawn as a ring around him so it
        // never paints over the character.
        let center_y = top + 8;
        let steps = 56;
        for step in 0..steps {
            let angle = step as f64 * std::f64::consts::TAU / steps as f64;
            let x = cx + (angle.cos() * radii as f64).round() as i32;
            let y = center_y + (angle.sin() * (radii - 4) as f64).round() as i32;
            if x < 0 || y < 0 || x >= 64 || y > 79 {
                continue;
            }
            canvas.set(x, y, ROOM_EDGE);
            if step % 2 == 0 && y + 1 < 80 {
                canvas.set(x, y + 1, ROOM);
            }
        }
        for spark in 0..8 {
            let dx = (spark * 17 + index as i32 * 5) % (radii * 2) - radii;
            let dy = (spark * 11 + index as i32 * 3) % ((radii - 4) * 2) - (radii - 4);
            if dx * dx + dy * dy < (radii - 6) * (radii - 6) {
                canvas.set(cx + dx, center_y + dy, FLASH);
            }
        }
    })
}

fn shambles(index: usize) -> Sprite {
    let bones = [0, -1, 0, -1, 0];
    let pose = Pose {
        bob: bones[index % 5],
        stride: [0, 1, 0, -1, 0][index % 5],
        arm: [0, 2, 3, 2, 0][index % 5],
        arm_up: 1,
    };
    figure(64, pose, None, move |canvas, cx, top, _| {
        // Blue flash: two vanish frames then reappearing sparkles.
        let phase = index as i32;
        let radius = if phase < 2 {
            18 - phase * 4
        } else {
            6 + (phase - 2) * 4
        };
        canvas.fill_ellipse(cx, top + 6, radius, radius, Rgba::new(176, 220, 255, 130));
        for spark in 0..6 {
            let sx = cx + (spark * 13 + phase * 5) % 36 - 18;
            let sy = top + (spark * 7 + phase * 3) % 26 - 4;
            canvas.fill_circle(sx, sy, 2, FLASH);
        }
    })
}

fn lean_on_sword(index: usize) -> Sprite {
    let pose = Pose {
        bob: [0, -1, 0, -1][index % 4],
        stride: [1, 1, 2, 1][index % 4],
        arm: [2, 3, 2, 3][index % 4],
        arm_up: 0,
    };
    figure(64, pose, None, move |canvas, cx, _, _| {
        // Nodachi planted on the ground, Law leaning on it.
        let lean = index as i32;
        let top_point = (cx + 18 - lean, 24);
        let ground = (cx + 22, 62);
        canvas.capsule(top_point, ground, 2, SWORD_DARK);
        canvas.capsule(top_point, (cx + 15 - lean, 16), 2, SWORD);
        canvas.fill_rect(ground.0 - 3, ground.1, ground.0 + 3, ground.1, SWORD_DARK);
    })
}

fn dragged(index: usize) -> Sprite {
    let pose = Pose {
        bob: [0, -1, 0][index % 3],
        stride: [1, 0, -1][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(64, pose, None, |canvas, cx, top, _| {
        // Sword dangling beside him.
        canvas.capsule((cx + 12, top + 4), (cx + 16, top + 22), 2, SWORD);
    })
}

fn falling(index: usize) -> Sprite {
    let pose = Pose {
        bob: [1, 0, 1][index % 3],
        stride: [-2, 0, 2][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(64, pose, None, |canvas, cx, top, _| {
        canvas.capsule((cx - 12, top + 4), (cx - 16, top + 22), 2, SWORD);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_frames_have_declared_sizes_and_room_overlay() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Shambles,
            BehaviorState::LeanOnSword,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            let frames = frames(state);
            assert!(!frames.is_empty(), "{state:?}");
            for frame in frames {
                assert_eq!((frame.width(), frame.height()), (64, 64), "{state:?}");
            }
        }
        let room = frames(BehaviorState::Room);
        assert_eq!(room.len(), 6);
        for frame in room {
            assert_eq!((frame.width(), frame.height()), (64, 80));
            assert!(frame.has_overlay());
        }
    }
}
