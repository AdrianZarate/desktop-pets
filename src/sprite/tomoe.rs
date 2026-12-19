//! Tomoe (Kamisama Hajimemashita) chibi pixel art.
//!
//! T17 placeholder: a neutral tinted silhouette in Tomoe's colours. Replace
//! the drawing bodies below with the real art; keep `frames(state)` as the
//! only public surface this module exposes.
//!
//! Contract for the art writer:
//! - States and frame counts: Idle 3, Walk 4, FoxFire 6, SweepShrine 5,
//!   Pout 5, Dragged 3, Falling 3. `frames` returns `Vec::new()` for any state
//!   Tomoe does not own (he never Sits or Sleeps).
//! - Canvas: 64x64 logical px at scale 2; Pout frames are 64x80 to leave
//!   headroom for the speech bubble, and `frame_origin` bottom-anchors taller
//!   frames on the base box.
//! - Anchoring: feet on the bottom row for Idle, Walk, FoxFire, SweepShrine
//!   and Pout; Dragged/Falling are free poses.
//! - Layers: use `finish_layered`. Pout's "¡Hmph!" speech bubble MUST live on
//!   the overlay canvas (`Some(bubble)`) so facing left never mirrors the
//!   text. Asymmetric details (tail side, fox ears) go on the details canvas
//!   with the face-centre anchor if they must keep their side when flipped.
//! - Colours: long silver-white hair, fox ears, fluffy fox tail, dark
//!   kimono/hakama, blue-violet kitsunebi. Every frame needs transparent
//!   corners and >= 100 opaque pixels.
//! - Module-local `#[cfg(test)] mod tests` are supported and picked up by
//!   `cargo test`.

use super::*;
use crate::behavior::BehaviorState;

const SKIN: Rgba = Rgba::new(255, 226, 204, 255);
const SKIN_SHADOW: Rgba = Rgba::new(214, 178, 152, 255);
const HAIR: Rgba = Rgba::new(230, 232, 244, 255);
const HAIR_SHADE: Rgba = Rgba::new(176, 180, 204, 255);
const KIMONO: Rgba = Rgba::new(58, 46, 88, 255);
const KIMONO_LIGHT: Rgba = Rgba::new(96, 80, 136, 255);
const KIMONO_DARK: Rgba = Rgba::new(38, 30, 60, 255);
const TAIL: Rgba = Rgba::new(244, 244, 252, 255);
const TAIL_SHADE: Rgba = Rgba::new(206, 210, 226, 255);
const EAR_INNER: Rgba = Rgba::new(255, 176, 196, 255);
const FOXFIRE: Rgba = Rgba::new(120, 160, 255, 255);
const FOXFIRE_CORE: Rgba = Rgba::new(196, 184, 255, 255);
const BROOM: Rgba = Rgba::new(166, 120, 74, 255);
const BRISTLE: Rgba = Rgba::new(226, 196, 120, 255);
const LEAF: Rgba = Rgba::new(120, 170, 90, 255);
const MOUTH: Rgba = Rgba::new(160, 84, 92, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::FoxFire => (0..6).map(fox_fire).collect(),
        BehaviorState::SweepShrine => (0..5).map(sweep_shrine).collect(),
        BehaviorState::Pout => (0..5).map(pout).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy)]
struct Pose {
    head_dx: i32,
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

    // Dark hakama and feet.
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
            KIMONO_DARK,
            KIMONO,
            OUTLINE,
        );
        canvas.fill_rect(foot_x - 4, bottom - 2, foot_x + 4, bottom, KIMONO_DARK);
    }

    // Fluffy fox tail behind the body.
    canvas.fill_ellipse(cx - 14, floor - 24 + uy, 7, 9, TAIL);
    canvas.fill_ellipse(cx - 17, floor - 26 + uy, 4, 5, TAIL_SHADE);

    // Dark kimono with a lighter collar and sash.
    let top = floor - 27 + uy;
    canvas.fill_rect(cx - 10, top, cx + 10, top + 13, KIMONO);
    canvas.fill_rect(cx - 10, top, cx - 8, top + 13, KIMONO_LIGHT);
    canvas.fill_rect(cx - 10, top + 8, cx + 10, top + 10, KIMONO_LIGHT);
    canvas.fill_rect(cx - 4, top, cx + 4, top + 2, HAIR);

    // Wide sleeves and hands tucked inside them.
    for (index, side) in [-1, 1].iter().enumerate() {
        let swing = if index == 0 { pose.arm } else { -pose.arm };
        let shoulder = (cx + side * 11, top + 3);
        let hand = (
            cx + side * (13 + swing),
            top + 12
                - if index == 1 {
                    pose.arm_up
                } else {
                    pose.arm_up / 2
                },
        );
        canvas.capsule_shaded(shoulder, hand, 3, KIMONO, KIMONO_LIGHT, KIMONO_DARK);
        canvas.fill_circle(hand.0, hand.1, 2, SKIN);
    }

    // Head with long silver-white hair and fox ears.
    let head_y = floor - 36 + uy;
    let hx = cx + pose.head_dx;
    canvas.fill_ellipse(hx, head_y, 11, 10, SKIN);
    canvas.fill_ellipse(hx, head_y + 4, 8, 5, SKIN_SHADOW);
    canvas.fill_ellipse(hx, head_y - 6, 12, 8, HAIR);
    canvas.fill_rect(hx - 12, head_y - 4, hx - 8, head_y + 14, HAIR);
    canvas.fill_rect(hx + 8, head_y - 4, hx + 12, head_y + 14, HAIR_SHADE);
    canvas.fill_triangle_peak(hx - 9, head_y - 16, 8, 4, HAIR);
    canvas.fill_triangle_peak(hx + 9, head_y - 16, 8, 4, HAIR);
    canvas.fill_triangle_peak(hx - 9, head_y - 13, 5, 2, EAR_INNER);
    canvas.fill_triangle_peak(hx + 9, head_y - 13, 5, 2, EAR_INNER);
    open_eye(&mut canvas, hx - 4, head_y);
    open_eye(&mut canvas, hx + 4, head_y);
    canvas.fill_rect(hx - 2, head_y + 5, hx + 2, head_y + 5, MOUTH);

    extra(&mut canvas, cx, top, head_y);
    finish_layered(canvas, overlay, None, |_| {})
}

fn idle(index: usize) -> Sprite {
    let poses = [
        Pose {
            head_dx: 0,
            bob: 0,
            stride: 0,
            arm: -2,
            arm_up: 0,
        },
        Pose {
            head_dx: 0,
            bob: -1,
            stride: 0,
            arm: -1,
            arm_up: 0,
        },
        Pose {
            head_dx: 0,
            bob: 0,
            stride: 0,
            arm: -2,
            arm_up: 1,
        },
    ];
    figure(64, poses[index % 3], None, move |canvas, cx, _, _| {
        // Tail swish highlight moving with the frame.
        let swish = index as i32 * 2 - 2;
        canvas.fill_ellipse(cx - 14 + swish, 30, 5, 6, TAIL);
        canvas.fill_circle(cx - 15 + swish, 26, 2, HIGHLIGHT);
    })
}

fn walk(index: usize) -> Sprite {
    let strides = [2, 1, -2, -1];
    let bones = [0, -1, 0, -1];
    let arms = [-1, 0, 1, 0];
    let pose = Pose {
        head_dx: 0,
        bob: bones[index % 4],
        stride: strides[index % 4],
        arm: arms[index % 4],
        arm_up: 0,
    };
    figure(64, pose, None, |_, _, _, _| {})
}

fn fox_fire(index: usize) -> Sprite {
    let bones = [0, -1, -1, 0, -1, 0];
    let arms = [1, 2, 3, 2, 1, 0];
    let pose = Pose {
        head_dx: 0,
        bob: bones[index % 6],
        stride: 0,
        arm: arms[index % 6],
        arm_up: 2,
    };
    figure(64, pose, None, move |canvas, cx, top, _| {
        // Kitsunebi orbiting the raised hand.
        let hand = (cx + 14, top - 2);
        let orbit = [(8, -4), (4, -9), (-4, -9), (-8, -4), (-4, 2), (4, 2)];
        for step in 0..3 {
            let (dx, dy) = orbit[(index + step * 2) % 6];
            let x = hand.0 + dx;
            let y = hand.1 + dy;
            canvas.fill_circle(x, y, 3, FOXFIRE);
            canvas.fill_circle(x, y, 1, FOXFIRE_CORE);
        }
    })
}

fn sweep_shrine(index: usize) -> Sprite {
    let bones = [0, -1, 0, 0, -1];
    let arms = [-1, 0, 1, 2, 1];
    let pose = Pose {
        head_dx: 0,
        bob: bones[index % 5],
        stride: [0, 1, 0, -1, 0][index % 5],
        arm: arms[index % 5],
        arm_up: 0,
    };
    figure(64, pose, None, move |canvas, cx, top, _| {
        // Broom held diagonally, sweeping with the frame phase.
        let angle = index as i32 - 1;
        let hand = (cx + 11, top + 8);
        let tip = (cx + 18 + angle * 2, 58 + index as i32 % 2);
        canvas.capsule(hand, tip, 2, BROOM);
        canvas.fill_ellipse(tip.0 + 2, tip.1 + 1, 6, 3, BRISTLE);
        for leaf in 0..3 {
            let lx = cx - 20 + leaf * 6 + index as i32 * 2;
            let ly = 60 - leaf;
            canvas.fill_ellipse(lx, ly, 2, 1, LEAF);
        }
    })
}

fn pout(index: usize) -> Sprite {
    let bones = [0, -1, 0, -1, -1];
    let head_dx = [2, 3, 4, 3, 2];
    let arms = [-2, -1, -2, 0, -1];
    let pose = Pose {
        head_dx: head_dx[index % 5],
        bob: bones[index % 5],
        stride: 0,
        arm: arms[index % 5],
        arm_up: 0,
    };
    let mut bubble = Canvas::new(64, 80);
    super::text::draw_bubble(&mut bubble, 22, 2, "¡Hmph!");
    figure(80, pose, Some(bubble), |_, _, _, _| {})
}

fn dragged(index: usize) -> Sprite {
    let pose = Pose {
        head_dx: 0,
        bob: [0, -1, 0][index % 3],
        stride: [1, 0, -1][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(64, pose, None, |_, _, _, _| {})
}

fn falling(index: usize) -> Sprite {
    let pose = Pose {
        head_dx: [-1, 0, 1][index % 3],
        bob: [1, 0, 1][index % 3],
        stride: [-2, 0, 2][index % 3],
        arm: 0,
        arm_up: 5 + index as i32,
    };
    figure(64, pose, None, |_, _, _, _| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_frames_have_declared_sizes_and_bubble_overlay() {
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::FoxFire,
            BehaviorState::SweepShrine,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            let frames = frames(state);
            assert!(!frames.is_empty(), "{state:?}");
            for frame in frames {
                assert_eq!((frame.width(), frame.height()), (64, 64), "{state:?}");
            }
        }
        let pout = frames(BehaviorState::Pout);
        assert_eq!(pout.len(), 5);
        for frame in pout {
            assert_eq!((frame.width(), frame.height()), (64, 80));
            assert!(frame.has_overlay());
        }
    }
}
