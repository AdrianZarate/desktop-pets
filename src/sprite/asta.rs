//! Asta (Black Clover) chibi pixel art.

use super::*;
use crate::behavior::BehaviorState;

const HAIR: Rgba = Rgba::new(54, 57, 68, 255);
const HAIR_LIGHT: Rgba = Rgba::new(104, 109, 124, 255);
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

fn draw_head(canvas: &mut Canvas, bob: i32, eyes: bool) {
    let y = 22 + bob;
    canvas.fill_ellipse(32, y, 10, 10, SKIN);
    canvas.fill_rect(24, y - 2, 40, y + 6, SKIN);
    canvas.fill_rect(37, y - 2, 40, y + 4, SKIN_SHADE);
    // Wild, uneven ash-gray spikes frame the face.
    canvas.fill_triangle_peak(25, 15 + bob, 10, 5, HAIR);
    canvas.fill_triangle_peak(31, 12 + bob, 12, 5, HAIR_LIGHT);
    canvas.fill_triangle_peak(37, 14 + bob, 11, 5, HAIR);
    canvas.fill_triangle_peak(22, 18 + bob, 8, 4, HAIR);
    canvas.fill_triangle_peak(42, 18 + bob, 8, 4, HAIR);
    canvas.fill_rect(24, 16 + bob, 40, 18 + bob, HAIR);
    canvas.fill_rect(25, 16 + bob, 29, 17 + bob, HAIR_LIGHT);
    // Forehead band and the small Black Bulls clover mark.
    canvas.fill_rect(23, 18 + bob, 41, 20 + bob, BAND);
    canvas.fill_rect(23, 18 + bob, 41, 18 + bob, SWORD_LIGHT);
    canvas.fill_rect(30, 18 + bob, 34, 20 + bob, BLACK);
    canvas.fill_rect(31, 17 + bob, 33, 21 + bob, BLACK);
    canvas.set(30, 17 + bob, BLACK);
    canvas.set(34, 17 + bob, BLACK);
    if eyes {
        open_eye(canvas, 28, 24 + bob);
        open_eye(canvas, 36, 24 + bob);
    } else {
        canvas.fill_rect(26, 24 + bob, 30, 25 + bob, BLACK);
        canvas.fill_rect(34, 24 + bob, 38, 25 + bob, BLACK);
    }
    canvas.fill_rect(29, 29 + bob, 35, 30 + bob, SKIN_SHADE);
    canvas.set(32, 30 + bob, BLACK);
}

fn body(index: usize, bob: i32, step: i32, fierce: bool) -> Canvas {
    let mut canvas = character_canvas();
    let left_foot = 27 - step;
    let right_foot = 37 + step;
    // Legs and heavy boots stay anchored to the bottom row.
    canvas.capsule_shaded(
        (28, 48 + bob),
        (left_foot, FEET_Y - 6),
        3,
        ROBE,
        ROBE_LIGHT,
        ROBE_SHADE,
    );
    canvas.capsule_shaded(
        (36, 48 + bob),
        (right_foot, FEET_Y - 6),
        3,
        ROBE,
        ROBE_LIGHT,
        ROBE_SHADE,
    );
    boot(&mut canvas, left_foot, FEET_Y);
    boot(&mut canvas, right_foot, FEET_Y);
    // Black Bulls robe, white collar, gold piping and waist sash.
    canvas.fill_rect(23, 33 + bob, 41, 51 + bob, ROBE);
    canvas.fill_triangle((23, 35 + bob), (18, 49 + bob), (25, 48 + bob), ROBE_SHADE);
    canvas.fill_triangle((41, 35 + bob), (46, 49 + bob), (39, 48 + bob), ROBE_LIGHT);
    canvas.fill_rect(28, 33 + bob, 36, 36 + bob, BAND);
    canvas.fill_triangle((29, 34 + bob), (32, 40 + bob), (35, 34 + bob), SWORD_LIGHT);
    canvas.fill_rect(23, 47 + bob, 41, 49 + bob, GOLD);
    canvas.fill_rect(30, 47 + bob, 34, 49 + bob, GOLD_LIGHT);
    canvas.fill_rect(24, 36 + bob, 26, 46 + bob, GOLD);
    canvas.fill_rect(38, 36 + bob, 40, 46 + bob, ROBE_SHADE);
    canvas.fill_rect(27, 38 + bob, 37, 42 + bob, BLACK);
    canvas.fill_rect(31, 38 + bob, 33, 42 + bob, GOLD);
    // Sleeves and small hands.
    canvas.capsule_shaded(
        (23, 36 + bob),
        (18, 44 + bob),
        3,
        ROBE,
        ROBE_LIGHT,
        ROBE_SHADE,
    );
    canvas.capsule_shaded(
        (41, 36 + bob),
        (46, 44 + bob),
        3,
        ROBE,
        ROBE_LIGHT,
        ROBE_SHADE,
    );
    canvas.fill_circle(18, 45 + bob, 3, SKIN);
    canvas.fill_circle(46, 45 + bob, 3, SKIN);
    draw_head(&mut canvas, bob, !fierce || index % 2 == 0);
    canvas
}

fn draw_sword(canvas: &mut Canvas, index: usize, raised: bool) {
    let (a, b) = if raised {
        ((47, 42), (59, 9 + (index as i32 % 3)))
    } else {
        let tip_y = 20 + (index as i32 % 3) * 3;
        ((43, 48), (59, tip_y))
    };
    canvas.capsule(a, b, 4, SWORD);
    canvas.capsule(a, b, 2, SWORD_LIGHT);
    canvas.capsule((a.0 - 4, a.1 + 1), (a.0 + 4, a.1 - 1), 2, GOLD);
    canvas.capsule((a.0, a.1 + 4), (a.0 - 1, a.1 + 9), 2, ROBE_SHADE);
    canvas.fill_circle(a.0 - 1, a.1 + 10, 2, GOLD);
}

fn idle(index: usize) -> Sprite {
    let bob = match index % 3 {
        1 => -1,
        _ => 0,
    };
    let mut canvas = body(index, bob, 0, false);
    // The oversized sword rests diagonally beside him.
    draw_sword(&mut canvas, index, false);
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
    let mut canvas = body(index, bob, step, false);
    draw_sword(&mut canvas, index, index % 2 == 0);
    finish(canvas)
}

fn slash(index: usize) -> Sprite {
    let mut canvas = body(index, if index % 2 == 0 { -1 } else { 0 }, 3, true);
    let phase = index as i32;
    canvas.capsule(
        (17 + phase, 34 - phase / 2),
        (54, 17 + phase / 2),
        1,
        AURA_LIGHT,
    );
    canvas.capsule((18, 39 + phase / 2), (49 - phase, 22), 1, AURA);
    draw_sword(&mut canvas, index, true);
    finish(canvas)
}

fn black_form(index: usize) -> Sprite {
    let mut canvas = body(index, -1, 0, true);
    let phase = index as i32 % 3;
    // Dark wing and a red-black anti-magic aura rise behind the silhouette.
    canvas.fill_triangle((25, 38), (8 - phase, 17), (25, 28), BLACK);
    canvas.fill_triangle((25, 33), (13 - phase, 20), (24, 27), AURA);
    canvas.fill_triangle_peak(17 + phase, 12, 13, 3, AURA_LIGHT);
    canvas.fill_triangle_peak(47 - phase, 18, 17, 3, AURA);
    canvas.fill_rect(30, 7, 34, 13, HAIR);
    draw_sword(&mut canvas, index, true);
    finish(canvas)
}

fn shout(index: usize) -> Sprite {
    let rise = index as i32;
    let mut canvas = body(index, if index % 2 == 0 { -1 } else { 0 }, 0, true);
    let fist_y = 31 - rise * 2;
    canvas.capsule((44, 37), (47 + rise / 2, fist_y + 5), 3, ROBE);
    canvas.fill_circle(47 + rise / 2, fist_y, 4, SKIN);
    canvas.fill_triangle_peak(
        47 + rise / 2,
        fist_y - 9 - rise,
        7 + rise,
        2 + rise / 2,
        GOLD_LIGHT,
    );
    canvas.fill_rect(27, 30, 37, 32, BLACK);
    canvas.fill_rect(29, 29, 35, 30, AURA_LIGHT);
    finish(canvas)
}

fn dragged(index: usize) -> Sprite {
    let mut canvas = body(index, (index as i32 % 3) - 1, 1, true);
    canvas.capsule((19, 39), (16, 29), 3, ROBE);
    canvas.capsule((45, 39), (48, 29), 3, ROBE);
    draw_sword(&mut canvas, index, false);
    finish(canvas)
}

fn falling(index: usize) -> Sprite {
    let mut canvas = body(index, -1, if index % 2 == 0 { -2 } else { 2 }, true);
    canvas.capsule((20, 39), (14, 31 + (index as i32 % 3)), 3, ROBE);
    canvas.capsule((44, 39), (50, 29 - (index as i32 % 3)), 3, ROBE);
    draw_sword(&mut canvas, index, true);
    finish(canvas)
}

#[cfg(test)]
mod tests {
    use super::*;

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
