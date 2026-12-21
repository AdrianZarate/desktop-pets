//! Stationary Christmas tree "Arbolito" pixel art.
//!
//! 64x64 logical px at scale 2 (same box as the chibi characters), bottom
//! anchored on the floor. Front-facing layered green pine with a brown trunk
//! in a red pot, a golden star on top, red/yellow/blue/green/white bulbs,
//! baubles, a tinsel garland and three gift boxes with bows at the base.
//!
//! Lights twinkle gently by modulating brightness shades (never hard on/off):
//! - Twinkle: every bulb shimmers softly out of phase.
//! - Chase: a brighter wave runs along each string left to right.
//! - Alternate: warm and cool colour groups trade brightness smoothly.
//!
//! The pattern and twinkle phase advance on the tree's lifetime clock, so
//! state changes (click Shake, drag, fall) never restart the lights. The
//! pattern changes every 15 s, deterministically for tests. Gifts are always
//! the same three boxes (no date or clock input).

use super::*;
use crate::behavior::{BehaviorState, TICKS_PER_SECOND};

pub(super) const GIFTS: usize = 3;
pub(super) const PATTERN_SECONDS: u32 = 15;
pub(super) const PATTERN_COUNT: usize = 3;
pub(super) const PATTERN_PHASES: usize = 4;
pub(super) const SHAKE_PHASES: usize = 4;
pub(super) const POSE_PHASES: usize = 2;
#[cfg(test)]
pub(super) const IDLE_FRAME_COUNT: usize = PATTERN_COUNT * PATTERN_PHASES;
#[cfg(test)]
pub(super) const SHAKE_FRAME_COUNT: usize = SHAKE_PHASES;
#[cfg(test)]
pub(super) const DRAGGED_FRAME_COUNT: usize = POSE_PHASES;
#[cfg(test)]
pub(super) const FALLING_FRAME_COUNT: usize = POSE_PHASES;

const PHASE_TICKS: u32 = 8;
const FALL_PHASE_TICKS: u32 = 4;

const PINE_DARK: Rgba = Rgba::new(24, 96, 58, 255);
const PINE: Rgba = Rgba::new(44, 136, 78, 255);
const PINE_LIGHT: Rgba = Rgba::new(86, 178, 102, 255);
const PINE_HIGHLIGHT: Rgba = Rgba::new(140, 216, 132, 255);
const TRUNK: Rgba = Rgba::new(132, 82, 48, 255);
const TRUNK_LIGHT: Rgba = Rgba::new(172, 116, 70, 255);
const TRUNK_DARK: Rgba = Rgba::new(92, 54, 32, 255);
const POT_RED: Rgba = Rgba::new(210, 58, 58, 255);
const POT_RED_LIGHT: Rgba = Rgba::new(246, 102, 88, 255);
const POT_RED_DARK: Rgba = Rgba::new(150, 32, 40, 255);
const GOLD: Rgba = Rgba::new(255, 214, 74, 255);
const GOLD_LIGHT: Rgba = Rgba::new(255, 246, 170, 255);
const GOLD_DARK: Rgba = Rgba::new(214, 154, 38, 255);
const TINSEL: Rgba = Rgba::new(238, 232, 206, 255);
const TINSEL_LIGHT: Rgba = Rgba::new(255, 248, 222, 255);
const TINSEL_SHADE: Rgba = Rgba::new(182, 174, 144, 255);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LightPattern {
    Twinkle,
    Chase,
    Alternate,
}

impl LightPattern {
    pub const ALL: [LightPattern; PATTERN_COUNT] =
        [LightPattern::Twinkle, LightPattern::Chase, LightPattern::Alternate];

    pub fn from_index(index: usize) -> Self {
        Self::ALL[index % PATTERN_COUNT]
    }
}

#[derive(Clone, Copy)]
struct Bulb {
    x: i32,
    y: i32,
    /// 0 red, 1 yellow, 2 blue, 3 green, 4 white.
    color: usize,
    string: usize,
    order: usize,
}

const fn bulb(x: i32, y: i32, color: usize, string: usize, order: usize) -> Bulb {
    Bulb {
        x,
        y,
        color,
        string,
        order,
    }
}

/// 17 bulbs along three strings draped over the pine tiers.
const BULBS: [Bulb; 17] = [
    bulb(26, 21, 0, 0, 0),
    bulb(30, 23, 1, 0, 1),
    bulb(35, 21, 2, 0, 2),
    bulb(39, 23, 3, 0, 3),
    bulb(19, 32, 1, 1, 0),
    bulb(24, 30, 2, 1, 1),
    bulb(29, 33, 0, 1, 2),
    bulb(34, 31, 3, 1, 3),
    bulb(39, 33, 4, 1, 4),
    bulb(44, 31, 1, 1, 5),
    bulb(12, 46, 0, 2, 0),
    bulb(18, 43, 1, 2, 1),
    bulb(24, 47, 2, 2, 2),
    bulb(30, 44, 3, 2, 3),
    bulb(37, 47, 4, 2, 4),
    bulb(44, 44, 0, 2, 5),
    bulb(50, 47, 1, 2, 6),
];
const STRING_LENGTHS: [usize; 3] = [4, 6, 7];

/// Brightness palette per bulb colour: dim, base, bright.
const BULB_COLORS: [(Rgba, Rgba, Rgba); 5] = [
    (
        Rgba::new(148, 34, 48, 255),
        Rgba::new(226, 64, 72, 255),
        Rgba::new(255, 148, 144, 255),
    ),
    (
        Rgba::new(186, 132, 28, 255),
        Rgba::new(250, 198, 62, 255),
        Rgba::new(255, 244, 170, 255),
    ),
    (
        Rgba::new(36, 84, 156, 255),
        Rgba::new(72, 140, 226, 255),
        Rgba::new(152, 208, 255, 255),
    ),
    (
        Rgba::new(30, 108, 62, 255),
        Rgba::new(72, 180, 94, 255),
        Rgba::new(156, 236, 156, 255),
    ),
    (
        Rgba::new(172, 180, 194, 255),
        Rgba::new(230, 236, 244, 255),
        Rgba::new(255, 255, 255, 255),
    ),
];

#[derive(Clone, Copy)]
struct Bauble {
    x: i32,
    y: i32,
    base: Rgba,
    light: Rgba,
    dark: Rgba,
}

const BAUBLE_RED: Bauble = Bauble {
    x: 40,
    y: 31,
    base: Rgba::new(226, 64, 72, 255),
    light: Rgba::new(255, 148, 144, 255),
    dark: Rgba::new(148, 34, 48, 255),
};
const BAUBLE_GOLD: Bauble = Bauble {
    x: 24,
    y: 29,
    base: Rgba::new(250, 198, 62, 255),
    light: Rgba::new(255, 244, 170, 255),
    dark: Rgba::new(186, 132, 28, 255),
};
const BAUBLE_BLUE: Bauble = Bauble {
    x: 16,
    y: 40,
    base: Rgba::new(72, 140, 226, 255),
    light: Rgba::new(160, 212, 255, 255),
    dark: Rgba::new(38, 84, 156, 255),
};
const BAUBLE_PURPLE: Bauble = Bauble {
    x: 46,
    y: 42,
    base: Rgba::new(166, 82, 208, 255),
    light: Rgba::new(224, 170, 248, 255),
    dark: Rgba::new(104, 42, 146, 255),
};
const BAUBLE_SECOND_GOLD: Bauble = Bauble {
    x: 33,
    y: 37,
    base: Rgba::new(250, 198, 62, 255),
    light: Rgba::new(255, 244, 170, 255),
    dark: Rgba::new(186, 132, 28, 255),
};
const BAUBLES: [Bauble; 5] = [
    BAUBLE_GOLD,
    BAUBLE_RED,
    BAUBLE_BLUE,
    BAUBLE_PURPLE,
    BAUBLE_SECOND_GOLD,
];

#[derive(Clone, Copy)]
struct GiftSpec {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    base: Rgba,
    light: Rgba,
    dark: Rgba,
    ribbon: Rgba,
    ribbon_light: Rgba,
}

/// Fixed three gift boxes with bows at the foot of the tree.
const GIFT_SPECS: [GiftSpec; GIFTS] = [
    GiftSpec {
        x0: 7,
        y0: 53,
        x1: 18,
        y1: 63,
        base: Rgba::new(206, 56, 66, 255),
        light: Rgba::new(244, 106, 106, 255),
        dark: Rgba::new(150, 32, 44, 255),
        ribbon: GOLD,
        ribbon_light: GOLD_LIGHT,
    },
    GiftSpec {
        x0: 45,
        y0: 52,
        x1: 56,
        y1: 63,
        base: Rgba::new(64, 120, 214, 255),
        light: Rgba::new(122, 176, 248, 255),
        dark: Rgba::new(38, 78, 156, 255),
        ribbon: Rgba::new(255, 243, 223, 255),
        ribbon_light: Rgba::new(255, 255, 255, 255),
    },
    GiftSpec {
        x0: 25,
        y0: 57,
        x1: 38,
        y1: 63,
        base: Rgba::new(166, 74, 188, 255),
        light: Rgba::new(216, 132, 232, 255),
        dark: Rgba::new(112, 42, 140, 255),
        ribbon: GOLD,
        ribbon_light: GOLD_LIGHT,
    },
];

pub(super) fn pattern_at(state_ticks: u32) -> usize {
    let period = PATTERN_SECONDS * TICKS_PER_SECOND;
    ((state_ticks / period) as usize) % PATTERN_COUNT
}

pub(super) fn pattern_frames(pattern: usize) -> Vec<Sprite> {
    let pattern = LightPattern::from_index(pattern);
    (0..PATTERN_PHASES)
        .map(|phase| idle_frame(pattern, phase as u32))
        .collect()
}

pub(super) fn frame_index(
    state: BehaviorState,
    state_ticks: u32,
    lifetime_ticks: u32,
    frame_count: usize,
) -> usize {
    if frame_count == 0 {
        return 0;
    }
    let index = match state {
        BehaviorState::Idle => {
            let pattern = pattern_at(lifetime_ticks);
            let phase = ((lifetime_ticks / PHASE_TICKS) as usize) % PATTERN_PHASES;
            pattern * PATTERN_PHASES + phase
        }
        BehaviorState::Shake => {
            (((state_ticks / PHASE_TICKS) as usize).min(SHAKE_PHASES - 1)).min(frame_count - 1)
        }
        BehaviorState::Dragged => ((state_ticks / PHASE_TICKS) as usize) % POSE_PHASES,
        BehaviorState::Falling => ((state_ticks / FALL_PHASE_TICKS) as usize) % POSE_PHASES,
        _ => 0,
    };
    index % frame_count
}

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => (0..PATTERN_COUNT)
            .flat_map(pattern_frames)
            .collect(),
        BehaviorState::Shake => (0..SHAKE_PHASES)
            .map(|phase| shake_frame(phase as u32))
            .collect(),
        BehaviorState::Dragged => (0..POSE_PHASES)
            .map(|phase| dragged_frame(phase as u32))
            .collect(),
        BehaviorState::Falling => (0..POSE_PHASES)
            .map(|phase| falling_frame(phase as u32))
            .collect(),
        _ => Vec::new(),
    }
}

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Rgba::new(lerp(a.r, b.r), lerp(a.g, b.g), lerp(a.b, b.b), 255)
}

fn bulb_shade(color: usize, level: u8) -> Rgba {
    let (dim, base, bright) = BULB_COLORS[color % BULB_COLORS.len()];
    match level {
        0 | 1 => mix(dim, base, 0.45),
        2 => base,
        _ => mix(base, bright, 0.72),
    }
}

fn bulb_level(pattern: LightPattern, phase: u32, bulb: &Bulb) -> u8 {
    let phase = phase as usize;
    match pattern {
        LightPattern::Twinkle => {
            let table = [1u8, 2, 3, 2];
            table[(phase + bulb.order + bulb.string * 2) % table.len()]
        }
        LightPattern::Chase => {
            let n = STRING_LENGTHS[bulb.string % STRING_LENGTHS.len()];
            let wave = phase as f32 * n as f32 / PATTERN_PHASES as f32;
            let distance = (bulb.order as f32 - wave).abs();
            if distance < 0.9 {
                3
            } else if distance < 2.2 {
                2
            } else {
                1
            }
        }
        LightPattern::Alternate => {
            let group = match bulb.color {
                0 | 1 => 0,
                _ => 1,
            };
            let bright_cycle = [3u8, 2, 1, 2];
            let dim_cycle = [1u8, 2, 3, 2];
            if group == 0 {
                bright_cycle[phase % 4]
            } else {
                dim_cycle[phase % 4]
            }
        }
    }
}

fn star_level(pattern: LightPattern, phase: u32, flash: bool) -> u8 {
    if flash {
        return 3;
    }
    let table = [2u8, 3, 2, 1];
    let shift = match pattern {
        LightPattern::Twinkle => 0,
        LightPattern::Chase => 1,
        LightPattern::Alternate => 2,
    };
    table[(phase as usize + shift) % table.len()]
}

fn star_color(level: u8) -> Rgba {
    match level {
        0 | 1 => mix(GOLD_DARK, GOLD, 0.35),
        2 => GOLD,
        _ => mix(GOLD, GOLD_LIGHT, 0.75),
    }
}

fn star_vertices(cx: f32, cy: f32, outer: f32, inner: f32) -> [(f32, f32); 10] {
    let mut vertices = [(0.0, 0.0); 10];
    let start = -std::f32::consts::FRAC_PI_2;
    for (index, vertex) in vertices.iter_mut().enumerate() {
        let radius = if index % 2 == 0 { outer } else { inner };
        let angle = start + index as f32 * std::f32::consts::PI / 5.0;
        *vertex = (cx + radius * angle.cos(), cy + radius * angle.sin());
    }
    vertices
}

fn fill_polygon(canvas: &mut Canvas, vertices: &[(f32, f32)], color: Rgba) {
    let min_x = vertices
        .iter()
        .map(|v| v.0)
        .fold(f32::INFINITY, f32::min)
        .floor() as i32;
    let max_x = vertices
        .iter()
        .map(|v| v.0)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as i32;
    let min_y = vertices
        .iter()
        .map(|v| v.1)
        .fold(f32::INFINITY, f32::min)
        .floor() as i32;
    let max_y = vertices
        .iter()
        .map(|v| v.1)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let mut inside = false;
            let mut previous = vertices.len() - 1;
            for current in 0..vertices.len() {
                let (xi, yi) = vertices[current];
                let (xj, yj) = vertices[previous];
                if (yi > py) != (yj > py)
                    && px < (xj - xi) * (py - yi) / (yj - yi) + xi
                {
                    inside = !inside;
                }
                previous = current;
            }
            if inside {
                canvas.set(x, y, color);
            }
        }
    }
}

fn draw_star(canvas: &mut Canvas, level: u8) {
    let base = star_color(level);
    let outer = star_vertices(32.0, 8.0, 7.0, 3.1);
    fill_polygon(canvas, &outer, base);
    let inner = star_vertices(32.0, 8.0, 3.5, 1.5);
    fill_polygon(canvas, &inner, mix(base, GOLD_LIGHT, 0.72));
    let glint = if level >= 3 {
        HIGHLIGHT
    } else {
        mix(base, GOLD_LIGHT, 0.4)
    };
    canvas.set(31, 4, glint);
    canvas.set(35, 8, glint);
    canvas.set(29, 8, glint);
}

fn draw_bauble(canvas: &mut Canvas, bauble: &Bauble, swing: i32) {
    let cx = bauble.x + swing;
    let cy = bauble.y;
    canvas.fill_rect(cx - 1, cy - 3, cx, cy - 3, GOLD_DARK);
    canvas.set(cx - 1, cy - 4, GOLD_DARK);
    canvas.fill_ellipse(cx, cy, 2, 2, bauble.base);
    canvas.fill_ellipse(cx + 1, cy + 1, 1, 1, bauble.dark);
    canvas.fill_ellipse(cx - 1, cy - 1, 1, 1, bauble.light);
    canvas.set(cx - 1, cy - 1, HIGHLIGHT);
}

fn draw_tier(canvas: &mut Canvas, peak_y: i32, bottom_y: i32, half_base: i32) {
    let height = (bottom_y - peak_y).max(1) as f64;
    for y in peak_y..=bottom_y {
        let t = ((y - peak_y) as f64 / height).clamp(0.0, 1.0);
        let half = (t * half_base as f64).round() as i32;
        if half <= 0 {
            canvas.set(32, y, PINE_DARK);
            continue;
        }
        let left = 32 - half;
        let right = 32 + half;
        canvas.fill_rect(left, y, right, y, PINE_DARK);
        let inner_left = left + 1;
        let inner_right = right - 1;
        if inner_left <= inner_right {
            canvas.fill_rect(inner_left, y, inner_right, y, PINE);
            let shade_w = (half / 3).max(1);
            canvas.fill_rect(
                (right - shade_w).max(inner_left),
                y,
                inner_right,
                y,
                PINE_DARK,
            );
            let light_w = (half / 4).max(1);
            canvas.fill_rect(
                inner_left,
                y,
                (inner_left + light_w - 1).min(inner_right),
                y,
                PINE_LIGHT,
            );
            if (y - peak_y) % 3 == 1 && half >= 4 {
                let x = (left + 2).min(inner_right);
                canvas.set(x, y, PINE_HIGHLIGHT);
            }
        }
    }
    let tip_count = 5;
    for tip in 0..tip_count {
        let fraction = (tip as f64 + 0.5) / tip_count as f64;
        let x = 32 - half_base + (2.0 * half_base as f64 * fraction).round() as i32;
        canvas.fill_ellipse(x, bottom_y, 2, 1, PINE);
        canvas.set(x - 1, bottom_y - 1, PINE_LIGHT);
        canvas.set(x, bottom_y, PINE_DARK);
    }
}

fn draw_trunk(canvas: &mut Canvas) {
    canvas.fill_rect(28, 46, 36, 59, TRUNK);
    canvas.fill_rect(28, 46, 30, 59, TRUNK_LIGHT);
    canvas.fill_rect(34, 46, 36, 59, TRUNK_DARK);
    canvas.fill_rect(29, 53, 35, 53, TRUNK_DARK);
}

fn draw_pot(canvas: &mut Canvas) {
    canvas.fill_rect(21, 55, 43, 58, POT_RED);
    canvas.fill_rect(21, 55, 43, 55, POT_RED_LIGHT);
    canvas.fill_rect(21, 58, 43, 58, POT_RED_DARK);
    canvas.fill_rect(21, 56, 22, 58, POT_RED_LIGHT);
    canvas.fill_rect(42, 56, 43, 58, POT_RED_DARK);
    for (index, y) in (59..=63).enumerate() {
        let half = [9, 9, 8, 8, 7][index];
        canvas.fill_rect(32 - half, y, 32 + half, y, POT_RED);
        canvas.fill_rect(32 - half, y, 32 - half + 2, y, POT_RED_LIGHT);
        canvas.fill_rect(32 + half - 2, y, 32 + half, y, POT_RED_DARK);
        if index == 4 {
            canvas.fill_rect(32 - half, y, 32 + half, y, POT_RED_DARK);
            canvas.fill_rect(32 - half + 1, y, 32 + half - 1, y, POT_RED);
        }
    }
    canvas.fill_rect(24, 59, 40, 59, GOLD_DARK);
    canvas.fill_rect(26, 59, 38, 59, GOLD);
}

fn draw_gift(canvas: &mut Canvas, gift: &GiftSpec) {
    let (x0, y0, x1, y1) = (gift.x0, gift.y0, gift.x1, gift.y1);
    canvas.fill_rect(x0, y0, x1, y1, gift.base);
    canvas.fill_rect(x0, y0, x1, y0, gift.light);
    canvas.fill_rect(x0, y0, x0, y1, gift.light);
    canvas.fill_rect(x1, y0, x1, y1, gift.dark);
    canvas.fill_rect(x0, y1, x1, y1, gift.dark);

    let center = (x0 + x1) / 2;
    canvas.fill_rect(center - 1, y0, center, y1, gift.ribbon);
    canvas.fill_rect(center - 1, y0, center - 1, y1, gift.ribbon_light);
    let cross_y = y0 + 2;
    canvas.fill_rect(x0, cross_y, x1, cross_y, gift.ribbon);
    canvas.fill_rect(x0, cross_y + 1, x1, cross_y + 1, gift.ribbon);
    let bow_y = y0 - 2;
    canvas.fill_ellipse(center - 3, bow_y, 2, 2, gift.ribbon);
    canvas.fill_ellipse(center + 4, bow_y, 2, 2, gift.ribbon);
    canvas.fill_ellipse(center - 3, bow_y - 1, 1, 1, gift.ribbon_light);
    canvas.fill_ellipse(center + 4, bow_y - 1, 1, 1, gift.ribbon_light);
    canvas.fill_rect(center - 1, bow_y - 1, center + 1, bow_y + 1, gift.ribbon_light);
    canvas.set(center, bow_y, gift.ribbon);
}

#[derive(Clone, Copy)]
struct TreeOptions {
    pattern: LightPattern,
    phase: u32,
    sway: i32,
    bauble_swing: i32,
    flash: bool,
}

fn render_tree(options: TreeOptions) -> Sprite {
    let mut canvas = Canvas::new(CHARACTER_SPRITE_SIZE, CHARACTER_SPRITE_SIZE);
    draw_trunk(&mut canvas);

    let mut tree = Canvas::new(CHARACTER_SPRITE_SIZE, CHARACTER_SPRITE_SIZE);
    draw_tier(&mut tree, 24, 49, 26);
    draw_tier(&mut tree, 15, 40, 20);
    draw_tier(&mut tree, 8, 27, 13);
    draw_tinsel(&mut tree, 22, 42, 32, 2, options.phase);
    draw_tinsel(&mut tree, 16, 48, 46, 3, options.phase);
    let level = star_level(options.pattern, options.phase, options.flash);
    draw_star(&mut tree, level);
    for bulb in &BULBS {
        let bulb_level = if options.flash {
            3
        } else {
            bulb_level(options.pattern, options.phase, bulb)
        };
        let color = bulb_shade(bulb.color, bulb_level);
        tree.fill_rect(bulb.x - 1, bulb.y - 1, bulb.x + 1, bulb.y, color);
        let highlight = if bulb_level >= 3 {
            HIGHLIGHT
        } else {
            mix(color, HIGHLIGHT, 0.4)
        };
        tree.set(bulb.x - 1, bulb.y - 1, highlight);
        tree.set(bulb.x, bulb.y + 1, mix(color, OUTLINE, 0.45));
    }
    for bauble in &BAUBLES {
        draw_bauble(&mut tree, bauble, options.bauble_swing);
    }

    let shear_height = 53.0;
    for y in 0..CHARACTER_SPRITE_SIZE as i32 {
        let dx = if options.sway == 0 {
            0
        } else {
            let factor = ((shear_height - y as f32) / shear_height).clamp(0.0, 1.0);
            (options.sway as f32 * factor).round() as i32
        };
        for x in 0..CHARACTER_SPRITE_SIZE as i32 {
            let pixel = tree.pixels[(y as u32 * tree.width + x as u32) as usize];
            if pixel.a != 0 {
                canvas.set(x + dx, y, pixel);
            }
        }
    }

    draw_pot(&mut canvas);
    for gift in &GIFT_SPECS {
        draw_gift(&mut canvas, gift);
    }

    finish(canvas)
}

fn draw_tinsel(
    canvas: &mut Canvas,
    start_x: i32,
    end_x: i32,
    base_y: i32,
    amplitude: i32,
    phase: u32,
) {
    let span = (end_x - start_x).max(1) as f64;
    for x in start_x..=end_x {
        let t = (x - start_x) as f64 / span;
        let wave = (t * std::f64::consts::TAU * 1.5).sin();
        let y = base_y + (wave * amplitude as f64).round() as i32;
        let glint = (x as u32 + phase).is_multiple_of(4);
        canvas.set(x, y, if glint { TINSEL_LIGHT } else { TINSEL });
        canvas.set(x, y + 1, TINSEL_SHADE);
        if glint {
            canvas.set(x, y - 1, TINSEL_SHADE);
        }
    }
}

fn idle_frame(pattern: LightPattern, phase: u32) -> Sprite {
    render_tree(TreeOptions {
        pattern,
        phase,
        sway: 0,
        bauble_swing: 0,
        flash: false,
    })
}

fn shake_frame(phase: u32) -> Sprite {
    let sway = [-4, 4, -3, 2][phase as usize % SHAKE_PHASES];
    let bauble_swing = [2, -3, 1, -1][phase as usize % SHAKE_PHASES];
    render_tree(TreeOptions {
        pattern: LightPattern::Twinkle,
        phase,
        sway,
        bauble_swing,
        flash: true,
    })
}

fn dragged_frame(phase: u32) -> Sprite {
    let sway = if phase == 0 { -2 } else { 2 };
    render_tree(TreeOptions {
        pattern: LightPattern::Twinkle,
        phase: phase * 2,
        sway,
        bauble_swing: -sway,
        flash: false,
    })
}

fn falling_frame(phase: u32) -> Sprite {
    let sway = if phase == 0 { 2 } else { -2 };
    render_tree(TreeOptions {
        pattern: LightPattern::Twinkle,
        phase: phase * 2 + 1,
        sway,
        bauble_swing: sway,
        flash: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::behavior::TICKS_PER_SECOND;
    use std::collections::HashSet;

    fn owned_states() -> [BehaviorState; 4] {
        [
            BehaviorState::Idle,
            BehaviorState::Dragged,
            BehaviorState::Falling,
            BehaviorState::Shake,
        ]
    }

    fn all_frames() -> Vec<(String, Sprite)> {
        let mut all = Vec::new();
        for state in owned_states() {
            for (index, frame) in frames(state).into_iter().enumerate() {
                all.push((format!("{state:?} frame {index}"), frame));
            }
        }
        all
    }

    #[test]
    fn arbolito_frames_are_drawable_bottom_anchored_and_distinct() {
        for (label, frame) in all_frames() {
            assert_eq!((frame.width(), frame.height()), (64, 64), "{label}");
            let opaque = frame.pixels.iter().filter(|pixel| pixel.a == 255).count();
            assert!(opaque >= 200, "{label} has only {opaque} opaque pixels");
            for (x, y) in [(0, 0), (63, 0), (0, 63), (63, 63)] {
                assert_eq!(
                    frame.pixel(x, y).a,
                    0,
                    "{label} corner ({x},{y}) must be transparent"
                );
            }
            assert!(
                (0..64).any(|x| frame.pixel(x, 63).a == 255),
                "{label} must be bottom anchored"
            );
        }
        for state in owned_states() {
            let state_frames = frames(state);
            assert!(!state_frames.is_empty(), "{state:?} needs frames");
            for first in 0..state_frames.len() {
                for second in (first + 1)..state_frames.len() {
                    assert_ne!(
                        state_frames[first], state_frames[second],
                        "{state:?} frames {first}/{second} must differ"
                    );
                }
            }
        }
        for unowned in [
            BehaviorState::Walk,
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::GomuPistol,
        ] {
            assert!(frames(unowned).is_empty(), "Arbolito must not draw {unowned:?}");
        }
    }

    #[test]
    fn light_patterns_differ_and_change_on_the_state_clock() {
        assert_eq!(PATTERN_COUNT, 3);
        assert!(
            (10..=20).contains(&PATTERN_SECONDS),
            "pattern should change every 10-20 s"
        );
        let period = PATTERN_SECONDS * TICKS_PER_SECOND;
        let patterns: HashSet<usize> = (0..PATTERN_COUNT)
            .map(|index| pattern_at(index as u32 * period))
            .collect();
        assert_eq!(
            patterns.len(),
            PATTERN_COUNT,
            "every pattern must be reached deterministically"
        );
        assert_ne!(pattern_at(0), pattern_at(period));
        assert_eq!(pattern_at(0), pattern_at(0), "deterministic for tests");
        assert_eq!(pattern_at(period), pattern_at(period));

        let first_frames: Vec<Sprite> = (0..PATTERN_COUNT)
            .map(|pattern| {
                let first = pattern_frames(pattern);
                assert_eq!(
                    first.len(),
                    PATTERN_PHASES,
                    "pattern {pattern} needs its animation phases"
                );
                first[0].clone()
            })
            .collect();
        for first in 0..first_frames.len() {
            for second in (first + 1)..first_frames.len() {
                assert_ne!(
                    first_frames[first], first_frames[second],
                    "light patterns {first}/{second} must look different"
                );
            }
        }
        for pattern in 0..PATTERN_COUNT {
            let cycle = pattern_frames(pattern);
            for index in 0..cycle.len() {
                assert_ne!(
                    cycle[index],
                    cycle[(index + 1) % cycle.len()],
                    "pattern {pattern} phase frames must advance"
                );
            }
        }
    }

    #[test]
    fn arbolito_has_a_fixed_three_gifts_and_festive_palette() {
        assert_eq!(GIFTS, 3, "the tree always shows three gift boxes");
        let idle = frames(BehaviorState::Idle);
        assert!(!idle.is_empty(), "idle frames");
        for frame in &idle {
            let colors: HashSet<(u8, u8, u8)> = frame
                .pixels
                .iter()
                .filter(|pixel| pixel.a == 255)
                .map(|pixel| (pixel.r, pixel.g, pixel.b))
                .collect();
            assert!(
                colors.len() >= 10,
                "the tree needs rich pixel-art shading, got {} colors",
                colors.len()
            );
            let has_red = colors.iter().any(|&(r, g, b)| r > 170 && g < 110 && b < 110);
            let has_yellow = colors.iter().any(|&(r, g, b)| r > 210 && g > 170 && b < 130);
            let has_blue = colors.iter().any(|&(r, _g, b)| b > 150 && r < 130);
            let has_green = colors.iter().any(|&(r, g, b)| g > 100 && g > r && g > b);
            let has_white = colors.iter().any(|&(r, g, b)| r > 210 && g > 210 && b > 200);
            assert!(has_red, "needs a red bulb/orbauble/gift");
            assert!(has_yellow, "needs yellow/gold lights or star");
            assert!(has_blue, "needs a blue bulb/orbauble");
            assert!(has_green, "needs green pine layers");
            assert!(has_white, "needs a white bulb/highlight");
        }
    }

    #[test]
    fn state_frame_indices_follow_the_state_clock() {
        assert_eq!(frames(BehaviorState::Idle).len(), IDLE_FRAME_COUNT);
        assert_eq!(frames(BehaviorState::Shake).len(), SHAKE_FRAME_COUNT);
        assert_eq!(frames(BehaviorState::Dragged).len(), DRAGGED_FRAME_COUNT);
        assert_eq!(frames(BehaviorState::Falling).len(), FALLING_FRAME_COUNT);
        assert_eq!(frame_index(BehaviorState::Idle, 0, 0, IDLE_FRAME_COUNT), 0);
        assert_eq!(
            frame_index(BehaviorState::Idle, 0, PATTERN_SECONDS * TICKS_PER_SECOND, IDLE_FRAME_COUNT),
            PATTERN_PHASES
        );
        assert_eq!(
            frame_index(BehaviorState::Shake, 0, 0, SHAKE_FRAME_COUNT),
            0
        );
        assert_eq!(
            frame_index(BehaviorState::Dragged, 8, 0, DRAGGED_FRAME_COUNT),
            1
        );
        assert_eq!(
            frame_index(BehaviorState::Falling, 4, 0, FALLING_FRAME_COUNT),
            1
        );
    }
}
