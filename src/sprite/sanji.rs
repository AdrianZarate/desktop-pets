//! Sanji (One Piece) chibi pixel art.
//!
//! T17 placeholder: a neutral tinted silhouette in Sanji's colours. Replace
//! the drawing bodies below with the real art; keep `frames(state)` as the
//! only public surface this module exposes.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 3, Walk 4, DiableJambe 6, Cooking 5,
//!   LoveStruck 5, Dragged 3, Falling 3. `frames` returns `Vec::new()` for any
//!   state Sanji does not own (he never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; action frames may be wider or taller
//!   (and `frames_for`/`frame_origin` bottom-anchor them on the base box).
//! - Anchoring: feet on the bottom row for grounded states (Idle, Walk,
//!   DiableJambe, Cooking, LoveStruck); Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Speech bubbles go on the overlay canvas so
//!   they never mirror (Sanji has none in the spec). Asymmetric face details
//!   (his visible curly eyebrow, the eye his fringe covers) go on the details
//!   canvas with the face-centre anchor so they keep their side when flipped.
//! - Colours: black suit, blue shirt, red tie, blond fringe covering one eye,
//!   curly eyebrow. Every frame needs transparent corners and >= 100 opaque
//!   pixels so clicks pass through empty areas.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(255, 214, 170, 255);
const SKIN_SHADOW: Rgba = Rgba::new(214, 158, 112, 255);
const HAIR: Rgba = Rgba::new(248, 214, 96, 255);
const HAIR_SHADE: Rgba = Rgba::new(206, 164, 58, 255);
const SUIT: Rgba = Rgba::new(42, 40, 52, 255);
const SUIT_LIGHT: Rgba = Rgba::new(74, 72, 92, 255);
const SHIRT: Rgba = Rgba::new(64, 118, 196, 255);
const TIE: Rgba = Rgba::new(198, 58, 58, 255);
const SHOE: Rgba = Rgba::new(26, 24, 32, 255);
const FLAME: Rgba = Rgba::new(255, 150, 48, 255);
const FLAME_HOT: Rgba = Rgba::new(255, 222, 112, 255);
const PAN: Rgba = Rgba::new(76, 76, 92, 255);
const PAN_LIGHT: Rgba = Rgba::new(128, 128, 146, 255);
const HEART: Rgba = Rgba::new(255, 112, 148, 255);
const NOODLE: Rgba = Rgba::new(250, 230, 160, 255);
const SMOKE: Rgba = Rgba::new(220, 224, 234, 255);
const MOUTH: Rgba = Rgba::new(150, 72, 72, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::DiableJambe => (0..6).map(diable_jambe).collect(),
        BehaviorState::Cooking => (0..5).map(cooking).collect(),
        BehaviorState::LoveStruck => (0..5).map(love_struck).collect(),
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

fn figure(pose: Pose, extra: impl FnOnce(&mut Canvas, i32, i32, i32)) -> Sprite {
    let mut canvas = character_canvas();
    let cx = 32;
    let feet_y = 63 - pose.lift;
    let floor = feet_y;
    let uy = pose.bob;

    // Legs and shoes (the left leg always touches the floor row).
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
            SUIT,
            SUIT_LIGHT,
            OUTLINE,
        );
        canvas.fill_rect(foot_x - 4, bottom - 2, foot_x + 4, bottom, SHOE);
        canvas.fill_rect(foot_x - 4, bottom, foot_x + 4, bottom, SHOE);
    }

    // Black suit with blue shirt and red tie.
    let top = floor - 27 + uy;
    canvas.fill_rect(cx - 10, top, cx + 10, top + 13, SUIT);
    canvas.fill_rect(cx - 10, top, cx - 8, top + 13, SUIT_LIGHT);
    canvas.fill_rect(cx - 4, top, cx + 4, top + 13, SHIRT);
    canvas.fill_rect(cx - 1, top + 2, cx + 1, top + 11, TIE);
    canvas.fill_rect(cx - 10, top + 13, cx + 10, top + 13, SUIT_LIGHT);

    // Arms.
    for (index, side) in [-1, 1].iter().enumerate() {
        let swing = if index == 0 { pose.arm } else { -pose.arm };
        let shoulder = (cx + side * 11, top + 3);
        let hand = (
            cx + side * (15 + swing),
            top + 11
                - if index == 1 {
                    pose.arm_up
                } else {
                    pose.arm_up / 2
                },
        );
        canvas.capsule(shoulder, hand, 2, SUIT);
        canvas.fill_circle(hand.0, hand.1, 2, SKIN);
    }

    // Head, blond fringe covering the right eye and curly eyebrow.
    let head_y = floor - 36 + uy;
    canvas.fill_ellipse(cx, head_y, 11, 10, SKIN);
    canvas.fill_ellipse(cx, head_y + 4, 8, 5, SKIN_SHADOW);
    canvas.fill_ellipse(cx, head_y - 6, 12, 8, HAIR);
    canvas.fill_rect(cx + 2, head_y - 5, cx + 11, head_y + 2, HAIR);
    canvas.fill_rect(cx + 8, head_y - 6, cx + 12, head_y - 2, HAIR_SHADE);
    open_eye(&mut canvas, cx - 4, head_y);
    canvas.fill_rect(cx - 6, head_y - 5, cx - 2, head_y - 5, HAIR_SHADE);
    canvas.set(cx - 7, head_y - 6, HAIR_SHADE);
    canvas.fill_rect(cx - 2, head_y + 5, cx + 2, head_y + 5, MOUTH);

    extra(&mut canvas, cx, top, head_y);
    finish_layered(canvas, None, None, |_| {})
}

fn idle(index: usize) -> Sprite {
    let poses = [
        Pose {
            lift: 0,
            bob: 0,
            stride: 0,
            arm: 0,
            arm_up: 0,
        },
        Pose {
            lift: 0,
            bob: -1,
            stride: 0,
            arm: 1,
            arm_up: 0,
        },
        Pose {
            lift: 0,
            bob: 0,
            stride: 0,
            arm: 0,
            arm_up: 1,
        },
    ];
    figure(poses[index % 3], move |canvas, cx, top, head_y| {
        // Smoke puffs drifting up from the cigarette.
        let puff = index as i32;
        canvas.fill_circle(cx + 9 + puff, head_y - 9 - puff * 2, 2, SMOKE);
        canvas.fill_circle(cx + 12 + puff, head_y - 15 - puff * 2, 2, SMOKE);
        canvas.fill_rect(cx + 5, head_y + 3, cx + 8, head_y + 3, HIGHLIGHT);
        let _ = (top, index);
    })
}

fn walk(index: usize) -> Sprite {
    let strides = [2, 1, -2, -1];
    let bones = [0, -1, 0, -1];
    let arms = [-1, 0, 1, 0];
    let pose = Pose {
        lift: 0,
        bob: bones[index % 4],
        stride: strides[index % 4],
        arm: arms[index % 4],
        arm_up: 0,
    };
    figure(pose, |canvas, cx, top, _| {
        // Hands in pockets.
        canvas.fill_rect(cx - 12, top + 10, cx - 9, top + 12, SUIT_LIGHT);
        canvas.fill_rect(cx + 9, top + 10, cx + 12, top + 12, SUIT_LIGHT);
    })
}

fn diable_jambe(index: usize) -> Sprite {
    let phase = index as i32;
    let bones = [0, -2, -1, 0, -1, 0];
    let arms = [0, 2, 3, 2, 1, 0];
    let pose = Pose {
        lift: 0,
        bob: bones[index % 6],
        stride: 0,
        arm: arms[index % 6],
        arm_up: 2,
    };
    figure(pose, move |canvas, cx, _, _| {
        // Flaming spinning kick: fire arc around the raised leg.
        let radius = 6 + phase % 3 * 2;
        canvas.fill_ellipse(cx + 10, 46 - phase % 2 * 4, radius, 3, FLAME);
        canvas.fill_ellipse(cx + 12, 45 - phase % 2 * 4, radius - 2, 2, FLAME_HOT);
        canvas.fill_circle(cx - 4, 58 - phase % 3, 2, FLAME_HOT);
    })
}

fn cooking(index: usize) -> Sprite {
    let bones = [0, -1, -1, 0, 0];
    let arms = [0, 1, 2, 2, 1];
    let pose = Pose {
        lift: 0,
        bob: bones[index % 5],
        stride: 0,
        arm: arms[index % 5],
        arm_up: 3,
    };
    figure(pose, move |canvas, cx, top, _| {
        // Frying pan held up with flames and a flipped piece of food.
        let pan_x = cx + 15;
        let pan_y = top - 2;
        canvas.fill_ellipse(pan_x, pan_y, 7, 3, PAN);
        canvas.fill_rect(pan_x - 4, pan_y - 2, pan_x + 4, pan_y - 2, PAN_LIGHT);
        canvas.fill_rect(pan_x - 9, pan_y + 1, pan_x - 5, pan_y + 2, PAN_LIGHT);
        let food_y = pan_y - 5 - (index as i32 % 3) * 3;
        canvas.fill_circle(pan_x + index as i32 - 1, food_y, 2, NOODLE);
        canvas.fill_circle(pan_x, pan_y + 5, 2, FLAME);
        canvas.fill_circle(pan_x - 3, pan_y + 4, 2, FLAME_HOT);
    })
}

fn love_struck(index: usize) -> Sprite {
    let bones = [0, -1, 0, -1, 0];
    let arms = [-2, 0, 2, 0, -2];
    let pose = Pose {
        lift: 0,
        bob: bones[index % 5],
        stride: 0,
        arm: arms[index % 5],
        arm_up: 2,
    };
    figure(pose, move |canvas, cx, _, head_y| {
        // Heart eyes and floating hearts.
        canvas.fill_ellipse(cx - 4, head_y, 2, 2, HEART);
        canvas.fill_ellipse(cx + 4, head_y, 2, 2, HEART);
        let drift = index as i32;
        for step in 0..3 {
            let hx = cx - 12 + step * 12 + drift - 1;
            let hy = head_y - 16 - step * 3 - drift;
            canvas.fill_circle(hx - 1, hy, 1, HEART);
            canvas.fill_circle(hx + 1, hy, 1, HEART);
            canvas.set(hx, hy + 1, HEART);
            canvas.set(hx, hy + 2, HEART);
        }
    })
}

fn dragged(index: usize) -> Sprite {
    let pose = Pose {
        lift: 0,
        bob: [0, -1, 0][index % 3],
        stride: [1, 0, -1][index % 3],
        arm: 0,
        arm_up: 6 + index as i32,
    };
    figure(pose, |_, _, _, _| {})
}

fn falling(index: usize) -> Sprite {
    let pose = Pose {
        lift: 0,
        bob: [1, 0, 1][index % 3],
        stride: [-2, 0, 2][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(pose, |_, _, _, _| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_frames_have_declared_sizes() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::DiableJambe,
            BehaviorState::Cooking,
            BehaviorState::LoveStruck,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            let frames = frames(state);
            assert!(!frames.is_empty(), "{state:?}");
            for frame in frames {
                assert_eq!((frame.width(), frame.height()), (64, 64), "{state:?}");
            }
        }
        assert!(frames(BehaviorState::Sit).is_empty());
    }
}
