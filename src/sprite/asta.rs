//! Asta (Black Clover) chibi pixel art.

use super::*;
use crate::behavior::BehaviorState;

const HAIR: Rgba = Rgba::new(29, 30, 37, 255);
const HAIR_LIGHT: Rgba = Rgba::new(82, 84, 98, 255);
const SKIN: Rgba = Rgba::new(239, 185, 143, 255);
const SKIN_SHADE: Rgba = Rgba::new(190, 123, 92, 255);
const BAND: Rgba = Rgba::new(198, 208, 220, 255);
const BLACK: Rgba = Rgba::new(31, 31, 39, 255);
const ROBE: Rgba = Rgba::new(45, 45, 55, 255);
const ROBE_LIGHT: Rgba = Rgba::new(82, 83, 98, 255);
const ROBE_SHADE: Rgba = Rgba::new(24, 25, 32, 255);
const GOLD: Rgba = Rgba::new(225, 175, 72, 255);
const GOLD_LIGHT: Rgba = Rgba::new(255, 220, 123, 255);
const BOOT: Rgba = Rgba::new(42, 39, 46, 255);
const BOOT_LIGHT: Rgba = Rgba::new(91, 83, 91, 255);
const SWORD: Rgba = Rgba::new(43, 45, 54, 255);
const SWORD_LIGHT: Rgba = Rgba::new(139, 151, 166, 255);
const AURA: Rgba = Rgba::new(91, 35, 53, 255);
const AURA_LIGHT: Rgba = Rgba::new(183, 54, 71, 255);

const FEET_Y: i32 = 63;

#[derive(Clone, Copy)]
enum Expression {
    Calm,
    Fierce,
    Shouting,
}

#[derive(Clone, Copy)]
enum ArmPose {
    Relaxed,
    Shout,
    Dragged,
    Falling,
}

#[derive(Clone, Copy)]
enum SwordPose {
    Resting,
    Raised,
    Slash(usize),
}

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..3).map(idle).collect(),
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::AstaSlash => (0..6).map(slash).collect(),
        BehaviorState::AstaBlackForm => (0..6).map(black_form).collect(),
        BehaviorState::AstaShout => (0..4).map(shout).collect(),
        BehaviorState::Dragged => (0..3).map(dragged).collect(),
        BehaviorState::Falling => (0..3).map(falling).collect(),
        _ => Vec::new(),
    }
}

fn boot(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.fill_rect(x - 4, y - 6, x + 3, y - 1, BOOT);
    canvas.fill_rect(x - 4, y - 2, x + 5, y, BOOT);
    canvas.fill_rect(x - 3, y - 6, x + 2, y - 6, BOOT_LIGHT);
    canvas.fill_rect(x + 2, y - 5, x + 4, y - 2, BLACK);
}

fn draw_head(canvas: &mut Canvas, bob: i32, index: usize, expression: Expression) {
    let y = 22 + bob;
    canvas.fill_ellipse(32, y, 10, 10, SKIN);
    canvas.fill_rect(24, y - 2, 40, y + 6, SKIN);
    canvas.fill_rect(37, y - 2, 40, y + 4, SKIN_SHADE);
    // Jagged black spikes keep the silhouette distinct from the silver headband.
    canvas.fill_triangle_peak(22, 16 + bob, 8, 5, HAIR);
    canvas.fill_triangle_peak(27, 12 + bob, 8, 8, HAIR);
    canvas.fill_triangle_peak(32, 10 + bob, 9, 10, HAIR);
    canvas.fill_triangle_peak(38, 13 + bob, 9, 8, HAIR);
    canvas.fill_triangle_peak(44, 17 + bob, 8, 5, HAIR);
    canvas.fill_rect(24, 16 + bob, 41, 18 + bob, HAIR);
    canvas.fill_rect(27, 16 + bob, 29, 16 + bob, HAIR_LIGHT);
    canvas.fill_rect(33, 14 + bob, 35, 15 + bob, HAIR_LIGHT);
    canvas.fill_rect(38, 16 + bob, 40, 16 + bob, HAIR_LIGHT);
    // Forehead band with a compact clover instead of a cross-shaped mark.
    canvas.fill_rect(23, 18 + bob, 41, 20 + bob, BAND);
    canvas.fill_rect(23, 18 + bob, 41, 18 + bob, SWORD_LIGHT);
    canvas.fill_circle(31, 18 + bob, 1, BLACK);
    canvas.fill_circle(34, 18 + bob, 1, BLACK);
    canvas.fill_circle(32, 20 + bob, 1, BLACK);
    canvas.set(32, 19 + bob, BLACK);

    let eyes_open = match expression {
        Expression::Calm | Expression::Shouting => true,
        Expression::Fierce => index % 2 == 0,
    };
    if eyes_open {
        open_eye(canvas, 28, 24 + bob);
        open_eye(canvas, 36, 24 + bob);
    } else {
        canvas.fill_rect(26, 24 + bob, 30, 25 + bob, BLACK);
        canvas.fill_rect(34, 24 + bob, 38, 25 + bob, BLACK);
    }
    canvas.fill_rect(29, 29 + bob, 35, 30 + bob, SKIN_SHADE);
    if matches!(expression, Expression::Shouting) {
        canvas.fill_rect(30, 29 + bob, 34, 32 + bob, BLACK);
        canvas.fill_rect(31, 29 + bob, 33, 29 + bob, BAND);
        if index % 2 == 0 {
            canvas.fill_rect(31, 31 + bob, 33, 31 + bob, AURA_LIGHT);
        }
    } else {
        canvas.set(32, 30 + bob, BLACK);
    }
}

fn draw_arm(canvas: &mut Canvas, shoulder: (i32, i32), wrist: (i32, i32), fist: (i32, i32)) {
    canvas.capsule_shaded(shoulder, wrist, 3, ROBE, ROBE_LIGHT, ROBE_SHADE);
    canvas.fill_circle(fist.0, fist.1, 3, SKIN);
    canvas.set(fist.0 - 1, fist.1 - 1, SKIN_SHADE);
}

fn draw_arms(canvas: &mut Canvas, bob: i32, pose: ArmPose) {
    match pose {
        ArmPose::Relaxed => {
            draw_arm(canvas, (23, 36 + bob), (18, 44 + bob), (18, 45 + bob));
            draw_arm(canvas, (41, 36 + bob), (46, 44 + bob), (46, 45 + bob));
        }
        ArmPose::Shout => {
            draw_arm(canvas, (23, 36 + bob), (18, 44 + bob), (18, 45 + bob));
            draw_arm(canvas, (41, 36 + bob), (47, 28 + bob), (47, 27 + bob));
        }
        ArmPose::Dragged => {
            draw_arm(canvas, (23, 36 + bob), (15, 29), (13, 27));
            draw_arm(canvas, (41, 36 + bob), (49, 30), (51, 28));
        }
        ArmPose::Falling => {
            draw_arm(canvas, (23, 36 + bob), (15, 31), (13, 29));
            draw_arm(canvas, (41, 36 + bob), (50, 36), (52, 35));
        }
    }
}

fn body(
    canvas: &mut Canvas,
    index: usize,
    bob: i32,
    step: i32,
    expression: Expression,
    arms: ArmPose,
    walking: bool,
) {
    let left_foot = 27 - step;
    let right_foot = 37 + step;
    let (left_lift, right_lift) = if walking {
        match index % 4 {
            0 => (2, 0),
            1 => (1, 0),
            2 => (0, 2),
            _ => (0, 1),
        }
    } else {
        (0, 0)
    };
    canvas.capsule_shaded(
        (28, 48 + bob),
        (left_foot, FEET_Y - 6 - left_lift),
        3,
        ROBE,
        ROBE_LIGHT,
        ROBE_SHADE,
    );
    canvas.capsule_shaded(
        (36, 48 + bob),
        (right_foot, FEET_Y - 6 - right_lift),
        3,
        ROBE,
        ROBE_LIGHT,
        ROBE_SHADE,
    );
    boot(canvas, left_foot, FEET_Y - left_lift);
    boot(canvas, right_foot, FEET_Y - right_lift);

    // Rounded three-tone robe, bright collar, gold trim and Black Bulls sash.
    canvas.capsule_shaded(
        (32, 38 + bob),
        (32, 46 + bob),
        9,
        ROBE,
        ROBE_LIGHT,
        ROBE_SHADE,
    );
    canvas.fill_triangle((28, 34 + bob), (32, 40 + bob), (36, 34 + bob), BAND);
    canvas.fill_triangle((30, 34 + bob), (32, 38 + bob), (34, 34 + bob), SWORD_LIGHT);
    canvas.fill_rect(24, 39 + bob, 25, 46 + bob, GOLD);
    canvas.fill_rect(38, 39 + bob, 39, 46 + bob, GOLD);
    canvas.fill_rect(24, 47 + bob, 40, 49 + bob, GOLD);
    canvas.fill_rect(30, 47 + bob, 34, 49 + bob, GOLD_LIGHT);
    canvas.fill_rect(28, 39 + bob, 36, 43 + bob, BLACK);
    canvas.fill_rect(31, 39 + bob, 33, 43 + bob, GOLD);

    draw_arms(canvas, bob, arms);
    draw_head(canvas, bob, index, expression);
}

fn draw_sword(canvas: &mut Canvas, index: usize, pose: SwordPose) {
    let (a, b) = match pose {
        SwordPose::Resting => ((43, 48), (55, 22 + (index as i32 % 3) * 2)),
        SwordPose::Raised => ((47, 42), (54, 10 + (index as i32 % 3) * 2)),
        SwordPose::Slash(phase) => {
            let tips = [(55, 11), (57, 15), (57, 21), (53, 27), (48, 30), (43, 26)];
            ((47, 42), tips[phase % tips.len()])
        }
    };
    canvas.capsule(a, b, 4, SWORD);
    canvas.capsule(a, b, 2, SWORD_LIGHT);
    canvas.capsule((a.0 - 4, a.1 + 1), (a.0 + 4, a.1 - 1), 2, GOLD);
    canvas.capsule((a.0, a.1 + 4), (a.0 - 1, a.1 + 9), 2, ROBE_SHADE);
    canvas.fill_circle(a.0 - 1, a.1 + 10, 2, GOLD);
}

fn draw_black_aura(canvas: &mut Canvas, index: usize) {
    let tips = [(12, 21), (10, 17), (8, 13), (9, 14), (12, 18), (15, 22)];
    let (tip_x, tip_y) = tips[index % tips.len()];
    canvas.fill_triangle((25, 41), (tip_x, tip_y), (26, 29), BLACK);
    canvas.fill_triangle((25, 37), (tip_x + 4, tip_y + 4), (25, 30), AURA);
    canvas.capsule((24, 35), (tip_x + 2, tip_y + 5), 1, AURA_LIGHT);
    canvas.fill_triangle((39, 39), (53 - index as i32 % 4, 25), (40, 31), BLACK);
    canvas.fill_triangle_peak(19 + index as i32 % 3, 10, 9, 5, AURA_LIGHT);
}

fn draw_slash_trail(canvas: &mut Canvas, index: usize) {
    let phase = index as i32;
    canvas.capsule((8 + phase * 2, 22), (54 - phase, 8 + phase), 1, AURA_LIGHT);
    canvas.capsule((10 + phase, 28), (52 - phase, 15 + phase), 1, AURA);
}

fn idle(index: usize) -> Sprite {
    let bob = if index % 3 == 1 { -1 } else { 0 };
    let mut canvas = character_canvas();
    body(
        &mut canvas,
        index,
        bob,
        0,
        Expression::Calm,
        ArmPose::Relaxed,
        false,
    );
    draw_sword(&mut canvas, index, SwordPose::Resting);
    finish(canvas)
}

fn walk(index: usize) -> Sprite {
    let step = match index % 4 {
        0 => -3,
        1 => 2,
        2 => 3,
        _ => -2,
    };
    let bob = if index % 2 == 0 { -1 } else { 0 };
    let mut canvas = character_canvas();
    body(
        &mut canvas,
        index,
        bob,
        step,
        Expression::Calm,
        ArmPose::Relaxed,
        true,
    );
    let sword = if index % 2 == 0 {
        SwordPose::Raised
    } else {
        SwordPose::Resting
    };
    draw_sword(&mut canvas, index, sword);
    finish(canvas)
}

fn slash(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    draw_slash_trail(&mut canvas, index);
    body(
        &mut canvas,
        index,
        if index % 2 == 0 { -1 } else { 0 },
        3,
        Expression::Fierce,
        ArmPose::Relaxed,
        false,
    );
    draw_sword(&mut canvas, index, SwordPose::Slash(index));
    finish(canvas)
}

fn black_form(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    draw_black_aura(&mut canvas, index);
    body(
        &mut canvas,
        index,
        -1,
        0,
        Expression::Fierce,
        ArmPose::Relaxed,
        false,
    );
    draw_sword(&mut canvas, index, SwordPose::Raised);
    finish(canvas)
}

fn shout(index: usize) -> Sprite {
    let rise = index as i32 % 4;
    let mut canvas = character_canvas();
    body(
        &mut canvas,
        index,
        if index % 2 == 0 { -1 } else { 0 },
        0,
        Expression::Shouting,
        ArmPose::Shout,
        false,
    );
    canvas.capsule((51, 24 - rise), (54, 19 - rise), 1, GOLD_LIGHT);
    canvas.capsule((43, 23 - rise), (42, 19 - rise), 1, AURA_LIGHT);
    finish(canvas)
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    body(
        &mut canvas,
        index,
        (index as i32 % 3) - 1,
        1,
        Expression::Fierce,
        ArmPose::Dragged,
        false,
    );
    draw_sword(&mut canvas, index, SwordPose::Resting);
    finish(canvas)
}

fn falling(index: usize) -> Sprite {
    let mut canvas = character_canvas();
    body(
        &mut canvas,
        index,
        -1,
        if index % 2 == 0 { -2 } else { 2 },
        Expression::Fierce,
        ArmPose::Falling,
        false,
    );
    draw_sword(&mut canvas, index, SwordPose::Raised);
    finish(canvas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asta_frames_leave_room_on_horizontal_edges() {
        for state in BehaviorState::ASTA_STATES {
            for (index, frame) in frames(state).iter().enumerate() {
                for y in 0..64 {
                    assert_eq!(frame.pixel(0, y).a, 0, "{state:?} frame {index} left");
                    assert_eq!(frame.pixel(63, y).a, 0, "{state:?} frame {index} right");
                }
            }
        }
    }

    #[test]
    fn slash_blade_sweeps_through_distinct_angles() {
        let mut bounds = Vec::new();
        for frame in frames(BehaviorState::AstaSlash) {
            let mut min_x = 64;
            let mut min_y = 64;
            let mut max_x = 0;
            let mut max_y = 0;
            for y in 0..44 {
                for x in 42..64 {
                    if frame.pixel(x, y) == SWORD_LIGHT {
                        min_x = min_x.min(x);
                        min_y = min_y.min(y);
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
            }
            assert!(min_x <= max_x && min_y <= max_y, "slash frame has no visible blade");
            let blade_bounds = (min_x, min_y, max_x, max_y);
            if !bounds.contains(&blade_bounds) {
                bounds.push(blade_bounds);
            }
        }
        assert!(bounds.len() >= 5, "slash needs a visible blade sweep, got {bounds:?}");
    }

    #[test]
    fn black_form_keeps_a_red_wing_accent_visible() {
        for (index, frame) in frames(BehaviorState::AstaBlackForm).iter().enumerate() {
            assert!(
                (0..24).any(|x| (20..40).any(|y| frame.pixel(x, y) == AURA_LIGHT)),
                "black-form frame {index} needs a visible wing accent"
            );
        }
    }

    #[test]
    fn raised_arm_poses_do_not_keep_relaxed_hands() {
        for frame in frames(BehaviorState::AstaShout) {
            assert_ne!(frame.pixel(46, 45), SKIN, "shout keeps only the raised fist");
        }
        for state in [BehaviorState::Dragged, BehaviorState::Falling] {
            for frame in frames(state) {
                assert_ne!(frame.pixel(18, 45), SKIN, "{state:?} keeps no left relaxed hand");
                assert_ne!(frame.pixel(46, 45), SKIN, "{state:?} keeps no right relaxed hand");
            }
        }
    }

    #[test]
    fn asta_frames_are_distinct_grounded_and_characteristic() {
        for state in BehaviorState::ASTA_STATES {
            let frames = frames(state);
            assert!(frames.len() >= 3, "{state:?} needs animation frames");
            for pair in frames.windows(2) {
                assert_ne!(pair[0], pair[1], "{state:?} frames must differ");
            }
            for (index, frame) in frames.iter().enumerate() {
                assert_eq!((frame.width(), frame.height()), (64, 64));
                assert!(frame.pixel(0, 0).a == 0, "{state:?} corner {index}");
            }
        }
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::AstaSlash,
            BehaviorState::AstaBlackForm,
            BehaviorState::AstaShout,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            let frames = frames(state);
            for frame in frames {
                assert!(
                    (0..64).any(|x| frame.pixel(x, 63).a == 255),
                    "{state:?} must touch the floor"
                );
            }
        }
        assert_eq!(frames(BehaviorState::Idle).len(), 3);
        assert_eq!(frames(BehaviorState::Walk).len(), 4);
        assert!(frames(BehaviorState::AstaSlash).len() >= 5);
        assert!(frames(BehaviorState::AstaBlackForm).len() >= 5);
    }
}
