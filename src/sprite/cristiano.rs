//! Cristiano Ronaldo (Portugal national team) chibi pixel art.
//!
//! T17 placeholder: a neutral tinted silhouette in Cristiano's colours.
//! Replace the drawing bodies below with the real art; keep `frames(state)` as
//! the only public surface this module exposes.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 4 (bouncing ball), Walk 4 (dribbling with
//!   stepovers), FreeKickStance 4 (legs apart, deep breath), Shot 6 (the kick
//!   itself, always reached from FreeKickStance), Siuuu 6 (jump with spin,
//!   lands arms out with the "¡SIUUU!" bubble), Dragged 3, Falling 3.
//!   `frames` returns `Vec::new()` for any state Cristiano does not own (he
//!   never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; Siuuu frames are 64x80 for the
//!   bubble headroom and `frame_origin` bottom-anchors taller frames.
//! - Anchoring: feet on the bottom row for Idle, Walk, FreeKickStance and
//!   Shot. Siuuu starts and ends on the floor (its middle frames are airborne);
//!   Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Siuuu's "¡SIUUU!" speech bubble MUST live
//!   on the overlay canvas (`Some(bubble)`) so facing left never mirrors it.
//!   Asymmetric details go on the details canvas with the face-centre anchor.
//! - Colours: Portugal home kit (red shirt, #7, green shorts, red socks), dark
//!   hair. Every frame needs transparent corners and >= 100 opaque pixels.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(232, 178, 136, 255);
const SKIN_SHADOW: Rgba = Rgba::new(190, 136, 98, 255);
const HAIR: Rgba = Rgba::new(52, 38, 30, 255);
const HAIR_LIGHT: Rgba = Rgba::new(84, 64, 50, 255);
const SHIRT: Rgba = Rgba::new(208, 44, 52, 255);
const SHIRT_DARK: Rgba = Rgba::new(160, 32, 40, 255);
const SHIRT_LIGHT: Rgba = Rgba::new(238, 84, 82, 255);
const SHORTS: Rgba = Rgba::new(44, 132, 76, 255);
const SHORTS_LIGHT: Rgba = Rgba::new(78, 168, 106, 255);
const WHITE: Rgba = Rgba::new(250, 250, 252, 255);
const SOCKS: Rgba = Rgba::new(208, 44, 52, 255);
const BOOT: Rgba = Rgba::new(30, 30, 40, 255);
const BALL: Rgba = Rgba::new(250, 250, 250, 255);
const BALL_SHADE: Rgba = Rgba::new(206, 210, 222, 255);
const BALL_PATCH: Rgba = Rgba::new(46, 44, 56, 255);
const MOUTH: Rgba = Rgba::new(150, 78, 72, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..4).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::FreeKickStance => (0..4).map(free_kick_stance).collect(),
        BehaviorState::Shot => (0..6).map(shot).collect(),
        BehaviorState::Siuuu => (0..6).map(siuuu).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy)]
struct Pose {
    lift: i32,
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

fn figure(
    height: u32,
    pose: Pose,
    overlay: Option<Canvas>,
    extra: impl FnOnce(&mut Canvas, i32, i32, i32),
) -> Sprite {
    let mut canvas = Canvas::new(64, height);
    let cx = 32;
    let floor = (height - 1) as i32 - pose.lift;
    let uy = pose.bob;

    // Red socks and dark boots; the left leg always reaches the floor row.
    for (index, side) in [-5, 5].iter().enumerate() {
        let step_lift = if index == 1 && pose.stride != 0 { 2 } else { 0 };
        let foot_x = cx
            + side
            + if index == 0 {
                pose.stride
            } else {
                -pose.stride
            };
        let bottom = floor - step_lift;
        canvas.capsule_shaded(
            (cx + side, floor - 14),
            (foot_x, bottom - 4),
            3,
            SOCKS,
            SHIRT_LIGHT,
            SHIRT_DARK,
        );
        canvas.fill_rect(foot_x - 4, bottom - 2, foot_x + 4, bottom, BOOT);
    }

    // Green shorts and red #7 shirt.
    let top = floor - 27 + uy;
    canvas.fill_rect(cx - 10, top + 10, cx + 10, top + 15, SHORTS);
    canvas.fill_rect(cx - 10, top + 10, cx - 8, top + 15, SHORTS_LIGHT);
    canvas.fill_rect(cx - 10, top, cx + 10, top + 10, SHIRT);
    canvas.fill_rect(cx - 10, top, cx - 8, top + 10, SHIRT_LIGHT);
    canvas.fill_rect(cx + 8, top, cx + 10, top + 10, SHIRT_DARK);
    canvas.fill_rect(cx - 1, top + 2, cx + 3, top + 8, WHITE);
    canvas.fill_rect(cx, top + 3, cx + 2, top + 7, SHIRT_DARK);
    canvas.fill_rect(cx - 4, top, cx + 4, top + 1, SHORTS);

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
        canvas.capsule(shoulder, hand, 2, SHIRT);
        canvas.fill_circle(hand.0, hand.1, 2, SKIN);
    }

    // Head with short dark hair.
    let head_y = floor - 36 + uy;
    canvas.fill_ellipse(cx, head_y, 11, 10, SKIN);
    canvas.fill_ellipse(cx, head_y + 4, 8, 5, SKIN_SHADOW);
    canvas.fill_ellipse(cx, head_y - 6, 12, 7, HAIR);
    canvas.fill_rect(cx - 11, head_y - 4, cx - 8, head_y + 1, HAIR_LIGHT);
    open_eye(&mut canvas, cx - 4, head_y);
    open_eye(&mut canvas, cx + 4, head_y);
    canvas.fill_rect(cx - 2, head_y + 5, cx + 2, head_y + 5, MOUTH);

    extra(&mut canvas, cx, top, head_y);
    finish_layered(canvas, overlay, None, |_| {})
}

fn idle(index: usize) -> Sprite {
    let heights = [54, 40, 28, 42];
    let pose = Pose {
        lift: 0,
        bob: [0, -1, -1, 0][index % 4],
        stride: 0,
        arm: [0, 1, 2, 1][index % 4],
        arm_up: 1,
    };
    figure(64, pose, None, move |canvas, cx, _, _| {
        // Bouncing the ball on the right foot.
        draw_ball(canvas, cx + 13, heights[index % 4], 5);
    })
}

fn walk(index: usize) -> Sprite {
    let strides = [2, 1, -2, -1];
    let bones = [0, -1, 0, -1];
    let arms = [-2, 0, 2, 0];
    let pose = Pose {
        lift: 0,
        bob: bones[index % 4],
        stride: strides[index % 4],
        arm: arms[index % 4],
        arm_up: 0,
    };
    figure(64, pose, None, move |canvas, cx, _, _| {
        // Dribbling with stepovers: the ball shifts with the step.
        let roll = [2, 1, 0, 1][index % 4];
        draw_ball(canvas, cx + 15 + roll, 58, 5);
        // Stepover marker: the raised foot crosses in front of the ball.
        canvas.fill_ellipse(cx + 4 - roll, 61, 3, 1, SKIN);
    })
}

fn free_kick_stance(index: usize) -> Sprite {
    let pose = Pose {
        lift: 0,
        bob: [0, -1, -1, 0][index % 4],
        stride: [1, 1, 0, 0][index % 4],
        arm: [-2, -1, -1, 0][index % 4],
        arm_up: 0,
    };
    figure(64, pose, None, move |canvas, cx, _, _| {
        // Legs apart and the ball waiting on the ground ahead.
        canvas.fill_ellipse(cx - 9, 61, 4, 2, SOCKS);
        canvas.fill_ellipse(cx + 9, 61, 4, 2, SOCKS);
        draw_ball(canvas, cx + 18, 58, 5);
        let breath = index as i32;
        canvas.fill_circle(cx + 6 + breath, 26 - breath * 2, 2, HIGHLIGHT);
    })
}

fn shot(index: usize) -> Sprite {
    let arcs = [(46, 58), (52, 46), (56, 32), (56, 20), (58, 32), (46, 54)];
    let pose = Pose {
        lift: 0,
        bob: [0, -1, -1, 0, 0, -1][index % 6],
        stride: [0, 1, 2, 2, 1, 0][index % 6],
        arm: [0, 2, 3, 3, 2, 0][index % 6],
        arm_up: 2,
    };
    figure(64, pose, None, move |canvas, _, _, _| {
        let (bx, by) = arcs[index % 6];
        draw_ball(canvas, bx, by, 5);
    })
}

fn siuuu(index: usize) -> Sprite {
    let lift = [0, 4, 6, 4, 2, 0][index % 6];
    let pose = Pose {
        lift,
        bob: [0, -1, -1, 0, 0, 1][index % 6],
        stride: [0, 1, 1, 0, -1, 0][index % 6],
        arm: [0, 1, 2, 3, 2, 1][index % 6],
        arm_up: [1, 2, 3, 4, 5, 2][index % 6],
    };
    let mut bubble = Canvas::new(64, 80);
    super::text::draw_bubble(&mut bubble, 18, 2, "¡SIUUU!");
    figure(80, pose, Some(bubble), move |canvas, cx, top, _| {
        // Spin trail while airborne.
        if lift > 0 {
            canvas.fill_ellipse(cx - 12, top + 6, 3, 7, SHIRT_LIGHT);
            canvas.fill_ellipse(cx + 12, top + 6, 3, 7, SHIRT_LIGHT);
        }
        // Landed, arms out wide.
        if index == 5 {
            canvas.fill_circle(cx - 16, top + 9, 2, SKIN);
            canvas.fill_circle(cx + 16, top + 9, 2, SKIN);
        }
    })
}

fn dragged(index: usize) -> Sprite {
    let pose = Pose {
        lift: 0,
        bob: [0, -1, 0][index % 3],
        stride: [1, 0, -1][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(64, pose, None, |canvas, cx, _, _| {
        draw_ball(canvas, cx + 18, 22 + index as i32 * 4, 4);
    })
}

fn falling(index: usize) -> Sprite {
    let pose = Pose {
        lift: 0,
        bob: [1, 0, 1][index % 3],
        stride: [-2, 0, 2][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(64, pose, None, |canvas, cx, _, _| {
        draw_ball(canvas, cx - 18, 24 + index as i32 * 4, 4);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_frames_have_declared_sizes_and_siuuu_overlay() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::FreeKickStance,
            BehaviorState::Shot,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            let frames = frames(state);
            assert!(!frames.is_empty(), "{state:?}");
            for frame in frames {
                assert_eq!((frame.width(), frame.height()), (64, 64), "{state:?}");
            }
        }
        let siuuu = frames(BehaviorState::Siuuu);
        assert_eq!(siuuu.len(), 6);
        for frame in siuuu {
            assert_eq!((frame.width(), frame.height()), (64, 80));
            assert!(frame.has_overlay());
        }
    }
}
