//! Lionel Messi (Argentina national team) chibi pixel art.
//!
//! T17 placeholder: a neutral tinted silhouette in Messi's colours. Replace
//! the drawing bodies below with the real art; keep `frames(state)` as the
//! only public surface this module exposes.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 4 (juggling the ball), Walk 4 (dribbling),
//!   Shot 6 (kicks the ball, it flies off and returns), Celebrate 4 (points
//!   both index fingers to the sky), Dragged 3, Falling 3. `frames` returns
//!   `Vec::new()` for any state Messi does not own (he never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; Shot frames may be widened so the
//!   ball can leave the base box, `frame_origin` bottom-anchors them.
//! - Anchoring: feet on the bottom row for Idle, Walk, Shot and Celebrate;
//!   Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Messi has no speech bubble in the spec; if
//!   one is added it MUST live on the overlay canvas so it never mirrors.
//!   Asymmetric details go on the details canvas with the face-centre anchor.
//! - Colours: Argentina home kit (light-blue/white vertical stripes, #10),
//!   black shorts, white socks, short dark beard. Every frame needs
//!   transparent corners and >= 100 opaque pixels.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(240, 196, 150, 255);
const SKIN_SHADOW: Rgba = Rgba::new(198, 150, 112, 255);
const HAIR: Rgba = Rgba::new(70, 48, 36, 255);
const HAIR_LIGHT: Rgba = Rgba::new(104, 74, 56, 255);
const STRIPE_BLUE: Rgba = Rgba::new(116, 184, 238, 255);
const WHITE: Rgba = Rgba::new(250, 250, 252, 255);
const STRIPE_SHADE: Rgba = Rgba::new(204, 214, 228, 255);
const SHORTS: Rgba = Rgba::new(38, 38, 46, 255);
const SHORTS_LIGHT: Rgba = Rgba::new(70, 70, 84, 255);
const SOCKS: Rgba = Rgba::new(250, 250, 252, 255);
const BOOT: Rgba = Rgba::new(34, 32, 42, 255);
const BALL: Rgba = Rgba::new(250, 250, 250, 255);
const BALL_SHADE: Rgba = Rgba::new(206, 210, 222, 255);
const BALL_PATCH: Rgba = Rgba::new(48, 46, 58, 255);
const MOUTH: Rgba = Rgba::new(150, 84, 78, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..4).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Shot => (0..6).map(shot).collect(),
        BehaviorState::Celebrate => (0..4).map(celebrate).collect(),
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

fn draw_ball(canvas: &mut Canvas, x: i32, y: i32, r: i32) {
    canvas.fill_circle(x, y, r, BALL);
    canvas.fill_ellipse(x + 1, y + 1, r - 1, r - 1, BALL_SHADE);
    canvas.fill_circle(x, y, r - 1, BALL);
    canvas.fill_circle(x, y, 1, BALL_PATCH);
    canvas.set(x - r + 1, y - 1, BALL_PATCH);
    canvas.set(x + r - 1, y + 1, BALL_PATCH);
}

fn figure(pose: Pose, extra: impl FnOnce(&mut Canvas, i32, i32, i32)) -> Sprite {
    let mut canvas = character_canvas();
    let cx = 32;
    let floor = 63;
    let uy = pose.bob;

    // White socks and dark boots.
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
            (foot_x, bottom - 4),
            3,
            SOCKS,
            WHITE,
            STRIPE_SHADE,
        );
        canvas.fill_rect(foot_x - 4, bottom - 2, foot_x + 4, bottom, BOOT);
    }

    // Black shorts.
    let top = floor - 27 + uy;
    canvas.fill_rect(cx - 10, top + 10, cx + 10, top + 15, SHORTS);
    canvas.fill_rect(cx - 10, top + 10, cx - 8, top + 15, SHORTS_LIGHT);
    // Argentina shirt: light-blue and white vertical stripes with the #10.
    for stripe in 0..5 {
        let color = if stripe % 2 == 0 { STRIPE_BLUE } else { WHITE };
        let x0 = cx - 10 + stripe * 4;
        canvas.fill_rect(x0, top, x0 + 3, top + 10, color);
    }
    canvas.fill_rect(cx - 10, top + 10, cx + 10, top + 10, STRIPE_SHADE);
    canvas.fill_rect(cx - 2, top + 3, cx + 2, top + 8, SHORTS);

    // Arms.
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
        canvas.capsule(shoulder, hand, 2, STRIPE_BLUE);
        canvas.fill_circle(hand.0, hand.1, 2, SKIN);
    }

    // Head, short dark hair and beard.
    let head_y = floor - 36 + uy;
    canvas.fill_ellipse(cx, head_y, 11, 10, SKIN);
    canvas.fill_ellipse(cx, head_y - 6, 12, 7, HAIR);
    canvas.fill_rect(cx - 11, head_y - 4, cx - 8, head_y + 2, HAIR_LIGHT);
    canvas.fill_ellipse(cx, head_y + 6, 8, 4, HAIR);
    canvas.fill_ellipse(cx, head_y + 5, 6, 3, SKIN_SHADOW);
    open_eye(&mut canvas, cx - 4, head_y);
    open_eye(&mut canvas, cx + 4, head_y);
    canvas.fill_rect(cx - 2, head_y + 5, cx + 2, head_y + 5, MOUTH);

    extra(&mut canvas, cx, top, head_y);
    finish_layered(canvas, None, None, |_| {})
}

fn idle(index: usize) -> Sprite {
    let heights = [52, 36, 24, 38];
    let bones = [0, -1, -1, 0];
    let pose = Pose {
        bob: bones[index % 4],
        stride: 0,
        arm: [0, 1, 2, 1][index % 4],
        arm_up: 1,
    };
    figure(pose, move |canvas, cx, _, _| {
        // Juggling the ball with the right foot.
        draw_ball(canvas, cx + 13, heights[index % 4], 5);
        let _ = index;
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
    figure(pose, move |canvas, cx, _, _| {
        // Dribbling the ball just ahead of the feet.
        let roll = [1, 2, 0, 1][index % 4];
        draw_ball(canvas, cx + 16 + roll, 58, 5);
    })
}

fn shot(index: usize) -> Sprite {
    let arcs = [(46, 58), (52, 46), (56, 32), (56, 20), (58, 32), (46, 54)];
    let bones = [0, -1, -1, 0, 0, -1];
    let pose = Pose {
        bob: bones[index % 6],
        stride: [0, 1, 2, 2, 1, 0][index % 6],
        arm: [0, 2, 3, 3, 2, 0][index % 6],
        arm_up: 2,
    };
    figure(pose, move |canvas, _, _, _| {
        let (bx, by) = arcs[index % 6];
        draw_ball(canvas, bx, by, 5);
    })
}

fn celebrate(index: usize) -> Sprite {
    let bones = [0, -1, -1, 0];
    let pose = Pose {
        bob: bones[index % 4],
        stride: 0,
        arm: [0, 1, 1, 0][index % 4],
        arm_up: 4 + (index as i32 % 2),
    };
    figure(pose, move |canvas, cx, top, _| {
        // Both index fingers pointing to the sky.
        let finger = top - 10 - (index as i32 % 2);
        canvas.fill_rect(cx - 15, finger, cx - 14, finger + 5, SKIN);
        canvas.fill_rect(cx + 14, finger, cx + 15, finger + 5, SKIN);
    })
}

fn dragged(index: usize) -> Sprite {
    let pose = Pose {
        bob: [0, -1, 0][index % 3],
        stride: [1, 0, -1][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(pose, move |canvas, cx, _, _| {
        draw_ball(canvas, cx + 18, 20 + index as i32 * 4, 4);
    })
}

fn falling(index: usize) -> Sprite {
    let pose = Pose {
        bob: [1, 0, 1][index % 3],
        stride: [-2, 0, 2][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(pose, move |canvas, cx, _, _| {
        draw_ball(canvas, cx - 18, 24 + index as i32 * 4, 4);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_frames_are_64x64_with_a_ball() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Shot,
            BehaviorState::Celebrate,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            let frames = frames(state);
            assert!(!frames.is_empty(), "{state:?}");
            for frame in frames {
                assert_eq!((frame.width(), frame.height()), (64, 64), "{state:?}");
            }
        }
    }
}
