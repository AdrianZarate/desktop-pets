//! Charles Leclerc (Formula 1) chibi pixel art.
//!
//! T17 placeholder: a neutral tinted silhouette in Leclerc's colours. Replace
//! the drawing bodies below with the real art; keep `frames(state)` as the
//! only public surface this module exposes.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 3 (helmet under arm, waving), Walk 4,
//!   Drive 5 (the red F1 car), Celebrate 5 (fist pump, trophy, champagne),
//!   Dragged 3, Falling 3. `frames` returns `Vec::new()` for any state Leclerc
//!   does not own (he never Sits or Sleeps).
//! - Direction rule (enforced by `pet.rs`): moving rightwards is always
//!   `Drive` (faster, 2.5x walk speed) and moving leftwards is always `Walk`.
//!   The Drive art is drawn facing right; Walk/Celebrate are drawn front-facing
//!   like the other characters and are mirrored automatically when facing left.
//! - Canvas: the base canvas is 64x64 at scale 2, but the Drive frames are
//!   112x48: wider (car body + speed lines to the right) and shorter than the
//!   base box. `frame_origin` anchors the bottom row on the pet box floor for
//!   both facings, so the wheels must touch the last row (47) and the corners
//!   must stay transparent.
//! - Anchoring: feet (and wheels for Drive) on the bottom row for Idle, Walk,
//!   Drive and Celebrate; Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Leclerc has no speech bubble in the spec;
//!   if one is added it MUST live on the overlay canvas so it never mirrors.
//!   Asymmetric details (#16, helmet visor) go on the details canvas with the
//!   face-centre anchor when they must keep their side when flipped.
//! - Colours: red Ferrari-style race suit, red cap/helmet with dark visor,
//!   #16, red F1 car with black tyres and white/red wings. Every frame needs
//!   transparent corners and >= 100 opaque pixels.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(250, 208, 164, 255);
const SKIN_SHADOW: Rgba = Rgba::new(206, 160, 118, 255);
const RED: Rgba = Rgba::new(224, 44, 48, 255);
const RED_DARK: Rgba = Rgba::new(164, 28, 34, 255);
const RED_LIGHT: Rgba = Rgba::new(250, 92, 88, 255);
const WHITE: Rgba = Rgba::new(250, 250, 252, 255);
const WHITE_SHADE: Rgba = Rgba::new(206, 210, 224, 255);
const VISOR: Rgba = Rgba::new(32, 34, 44, 255);
const TYRE: Rgba = Rgba::new(30, 30, 36, 255);
const TYRE_LIGHT: Rgba = Rgba::new(74, 74, 86, 255);
const METAL: Rgba = Rgba::new(176, 182, 196, 255);
const GOLD: Rgba = Rgba::new(248, 208, 84, 255);
const GOLD_DARK: Rgba = Rgba::new(192, 148, 44, 255);
const EXHAUST: Rgba = Rgba::new(224, 228, 238, 255);
const MOUTH: Rgba = Rgba::new(150, 78, 76, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Drive => (0..5).map(drive).collect(),
        BehaviorState::Celebrate => (0..5).map(celebrate).collect(),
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

fn figure(pose: Pose, extra: impl FnOnce(&mut Canvas, i32, i32, i32)) -> Sprite {
    let mut canvas = character_canvas();
    let cx = 32;
    let floor = 63;
    let uy = pose.bob;

    // Red race suit legs and dark boots; the left leg reaches the floor row.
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
            RED,
            RED_LIGHT,
            RED_DARK,
        );
        canvas.fill_rect(foot_x - 4, bottom - 2, foot_x + 4, bottom, VISOR);
    }

    // Red race suit with white chest stripe and the #16.
    let top = floor - 27 + uy;
    canvas.fill_rect(cx - 10, top, cx + 10, top + 13, RED);
    canvas.fill_rect(cx - 10, top, cx - 8, top + 13, RED_LIGHT);
    canvas.fill_rect(cx + 8, top, cx + 10, top + 13, RED_DARK);
    canvas.fill_rect(cx - 10, top + 5, cx + 10, top + 7, WHITE);
    canvas.fill_rect(cx - 3, top + 8, cx + 3, top + 12, WHITE_SHADE);
    canvas.fill_rect(cx - 1, top + 9, cx + 1, top + 11, VISOR);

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
        canvas.capsule(shoulder, hand, 2, RED);
        canvas.fill_circle(hand.0, hand.1, 2, SKIN);
    }

    // Head with the red cap and visor.
    let head_y = floor - 36 + uy;
    canvas.fill_ellipse(cx, head_y, 11, 10, SKIN);
    canvas.fill_ellipse(cx, head_y + 4, 8, 5, SKIN_SHADOW);
    canvas.fill_ellipse(cx, head_y - 7, 12, 7, RED);
    canvas.fill_rect(cx - 12, head_y - 4, cx + 12, head_y - 3, RED_DARK);
    canvas.fill_rect(cx - 10, head_y - 3, cx + 14, head_y - 2, VISOR);
    canvas.fill_rect(cx - 4, head_y + 1, cx - 2, head_y + 3, VISOR);
    canvas.fill_rect(cx + 2, head_y + 1, cx + 4, head_y + 3, VISOR);
    canvas.fill_rect(cx - 2, head_y + 6, cx + 2, head_y + 6, MOUTH);

    extra(&mut canvas, cx, top, head_y);
    finish_layered(canvas, None, None, |_| {})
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
            arm_up: 1,
        },
        Pose {
            bob: 0,
            stride: 0,
            arm: 2,
            arm_up: 2,
        },
    ];
    figure(poses[index % 3], move |canvas, cx, top, _| {
        // Helmet tucked under the left arm and a waving right hand.
        canvas.fill_ellipse(cx - 14, top + 10, 5, 5, WHITE);
        canvas.fill_ellipse(cx - 14, top + 10, 3, 3, RED);
        canvas.fill_rect(cx - 17, top + 9, cx - 11, top + 10, VISOR);
        let wave = index as i32;
        canvas.fill_circle(cx + 15 + wave, top + 2 - wave, 2, SKIN);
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
    figure(pose, |_, _, _, _| {})
}

fn drive(index: usize) -> Sprite {
    // Wide, low frame: 112x48. The bottom row is the floor the wheels touch.
    let mut canvas = Canvas::new(112, 48);
    let phase = index as i32;
    let bob = [0, -1, 0, -1, 0][index % 5];

    // Speed lines and exhaust trailing behind the car (left side).
    for line in 0..3 {
        let x0 = 2 + line * 2 + phase % 3;
        let y = 14 + line * 8 + bob;
        canvas.fill_rect(x0, y, x0 + 8 + phase % 4 * 2, y, EXHAUST);
    }
    canvas.fill_circle(18 + phase % 2, 28 + bob, 3, EXHAUST);

    // Rear wing, engine cover and nose.
    canvas.fill_rect(14, 20 + bob, 24, 24 + bob, RED_DARK);
    canvas.fill_rect(16, 22 + bob, 28, 26 + bob, RED);
    canvas.fill_rect(24, 28 + bob, 96, 37 + bob, RED);
    canvas.fill_rect(26, 30 + bob, 92, 34 + bob, RED_LIGHT);
    canvas.fill_rect(40, 34 + bob, 92, 37 + bob, RED_DARK);
    canvas.fill_triangle((96, 30 + bob), (108, 36 + bob), (96, 37 + bob), RED);
    canvas.fill_rect(96, 36 + bob, 108, 37 + bob, RED_DARK);
    canvas.fill_rect(100, 38, 106, 41, WHITE_SHADE);
    canvas.fill_rect(70, 24 + bob, 76, 28 + bob, RED_DARK);

    // Cockpit with Leclerc's red helmet and dark visor.
    canvas.fill_ellipse(58, 28 + bob, 8, 8, RED_DARK);
    canvas.fill_ellipse(58, 26 + bob, 5, 5, RED);
    canvas.fill_rect(55, 24 + bob, 63, 26 + bob, VISOR);

    // Side pods and floor.
    canvas.fill_rect(36, 26 + bob, 70, 30 + bob, RED_DARK);
    canvas.fill_rect(30, 38, 98, 40, VISOR);

    // Wheels: the bottom row stays opaque on both tyres.
    for (wheel, x) in [(0, 28), (1, 86)] {
        canvas.fill_circle(x, 42, 5, TYRE);
        canvas.fill_circle(x, 42, 3, TYRE_LIGHT);
        canvas.fill_circle(x, 42, 1, METAL);
        let spoke = (phase + wheel) % 4;
        match spoke {
            0 => canvas.fill_rect(x - 2, 40, x + 2, 40, TYRE),
            1 => canvas.fill_rect(x, 39, x, 45, TYRE),
            2 => canvas.fill_rect(x - 2, 44, x + 2, 44, TYRE),
            _ => canvas.fill_rect(x - 1, 40, x + 1, 44, TYRE),
        }
    }
    finish_layered(canvas, None, None, |_| {})
}

fn celebrate(index: usize) -> Sprite {
    let bones = [0, -1, -1, 0, 0];
    let pose = Pose {
        bob: bones[index % 5],
        stride: 0,
        arm: [0, 1, 2, 1, 0][index % 5],
        arm_up: 4 + (index as i32 % 2),
    };
    figure(pose, move |canvas, cx, top, _| {
        // Fist pump, raised trophy and champagne spray.
        let phase = index as i32;
        canvas.fill_rect(cx - 16, top - 8 - phase % 2, cx - 14, top + 2, SKIN);
        if index < 3 {
            let ty = top - 18 - phase;
            canvas.fill_rect(cx - 5, ty, cx + 5, ty + 6, GOLD);
            canvas.fill_rect(cx - 5, ty + 6, cx + 5, ty + 7, GOLD_DARK);
            canvas.fill_rect(cx - 2, ty + 7, cx + 2, ty + 10, GOLD_DARK);
            canvas.fill_rect(cx - 6, ty + 10, cx + 6, ty + 11, GOLD);
        } else {
            for spray in 0..5 {
                let sx = cx + 8 + spray * 2 + phase;
                let sy = top - 6 - (spray * 3 + phase) % 12;
                canvas.fill_circle(sx, sy, 1, WHITE);
            }
        }
        for spark in 0..3 {
            canvas.set(cx - 12 + spark * 6, top - 4 - spark - phase, GOLD);
        }
    })
}

fn dragged(index: usize) -> Sprite {
    let pose = Pose {
        bob: [0, -1, 0][index % 3],
        stride: [1, 0, -1][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(pose, |_, _, _, _| {})
}

fn falling(index: usize) -> Sprite {
    let pose = Pose {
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
    fn drive_frames_are_wide_and_wheel_anchored() {
        let frames = frames(BehaviorState::Drive);
        assert_eq!(frames.len(), 5);
        for (index, frame) in frames.iter().enumerate() {
            assert_eq!(
                (frame.width(), frame.height()),
                (112, 48),
                "Drive frame {index}"
            );
            let bottom = frame.height() - 1;
            assert!(
                (0..frame.width()).any(|x| frame.pixel(x, bottom).a == 255),
                "Drive frame {index} wheels must touch the bottom row"
            );
        }
    }

    #[test]
    fn placeholder_frames_have_declared_sizes() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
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
