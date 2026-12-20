use super::*;
use crate::behavior::BehaviorState;

const FUR: Rgba = Rgba::new(226, 164, 96, 255);
const FUR_DARK: Rgba = Rgba::new(184, 118, 64, 255);
const FUR_LIGHT: Rgba = Rgba::new(250, 212, 150, 255);
const EAR: Rgba = Rgba::new(146, 88, 58, 255);
const EAR_DARK: Rgba = Rgba::new(112, 66, 44, 255);
const COLLAR: Rgba = Rgba::new(72, 132, 214, 255);
const COLLAR_DARK: Rgba = Rgba::new(48, 96, 174, 255);
const TAG: Rgba = Rgba::new(255, 208, 84, 255);
const TONGUE: Rgba = Rgba::new(255, 140, 156, 255);
const TONGUE_DARK: Rgba = Rgba::new(222, 94, 118, 255);

pub(super) fn frames(state: BehaviorState) -> Vec<Sprite> {
    match state {
        BehaviorState::Idle => vec![idle(false), idle(true)],
        BehaviorState::Walk => (0..4).map(walk).collect(),
        BehaviorState::Sit => vec![sit(false), sit(true)],
        BehaviorState::Bark => (0..5).map(bark).collect(),
        BehaviorState::Dragged => vec![dragged(false), dragged(true)],
        BehaviorState::Falling => (0..2).map(falling).collect(),
        _ => Vec::new(),
    }
}

fn draw_tail(canvas: &mut Canvas, dx: i32, dy: i32, wag_left: bool) {
    let tip_dx = if wag_left { -1 } else { 1 };
    let points = [(5, 18), (4 + tip_dx, 15), (5 + tip_dx, 12)];
    for &(x, y) in &points {
        canvas.fill_ellipse(x + dx, y + dy, 2, 2, FUR_DARK);
    }
    canvas.fill_ellipse(5 + tip_dx + dx, 12 + dy, 1, 1, FUR_LIGHT);
    canvas.set(4 + dx, 16 + dy, FUR);
}

fn draw_leg(canvas: &mut Canvas, x: i32, top: i32, paw_y: i32, color: Rgba, paw: Rgba) {
    canvas.fill_rect(x - 1, top, x + 1, paw_y - 1, color);
    canvas.fill_ellipse(x, paw_y, 2, 1, paw);
}

fn draw_head(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    blink: bool,
    flying_ears: bool,
    tongue: bool,
    tongue_dx: i32,
) {
    if flying_ears {
        canvas.fill_ellipse(cx - 7, cy - 2, 2, 4, EAR);
        canvas.fill_ellipse(cx + 7, cy - 2, 2, 4, EAR);
        canvas.fill_ellipse(cx - 7, cy - 3, 1, 2, EAR_DARK);
        canvas.fill_ellipse(cx + 7, cy - 3, 1, 2, EAR_DARK);
    } else {
        canvas.fill_ellipse(cx - 6, cy + 1, 2, 5, EAR);
        canvas.fill_ellipse(cx - 6, cy + 3, 1, 3, EAR_DARK);
        canvas.fill_ellipse(cx + 6, cy + 1, 2, 5, EAR);
        canvas.fill_ellipse(cx + 6, cy + 3, 1, 3, EAR_DARK);
    }

    canvas.fill_ellipse(cx, cy, 7, 6, FUR);
    canvas.fill_ellipse(cx - 2, cy - 3, 4, 2, FUR_LIGHT);
    // Lighter eyebrow patches.
    canvas.fill_rect(cx - 3, cy - 2, cx - 1, cy - 2, FUR_LIGHT);
    canvas.fill_rect(cx + 1, cy - 2, cx + 3, cy - 2, FUR_LIGHT);

    canvas.fill_ellipse(cx + 1, cy + 3, 4, 3, CREAM);
    canvas.fill_ellipse(cx + 1, cy + 4, 3, 2, CREAM);

    if blink {
        closed_eye(canvas, cx - 2, cy - 1);
        closed_eye(canvas, cx + 2, cy - 1);
    } else {
        open_eye(canvas, cx - 2, cy - 1);
        open_eye(canvas, cx + 2, cy - 1);
    }

    canvas.fill_ellipse(cx + 2, cy + 1, 1, 1, OUTLINE);
    canvas.fill_rect(cx, cy + 3, cx + 3, cy + 3, OUTLINE);

    if tongue {
        canvas.fill_ellipse(cx + 1 + tongue_dx, cy + 5, 1, 2, TONGUE);
        canvas.set(cx + 1 + tongue_dx, cy + 5, TONGUE_DARK);
    }
}

fn draw_collar(canvas: &mut Canvas, y: i32) {
    canvas.fill_rect(14, y, 20, y + 2, COLLAR);
    canvas.fill_rect(15, y + 2, 19, y + 2, COLLAR_DARK);
    canvas.fill_ellipse(16, y + 3, 1, 1, TAG);
}

fn draw_body(canvas: &mut Canvas, bob: i32) {
    let cy = 20 + bob;
    canvas.fill_ellipse(12, cy, 8, 5, FUR);
    canvas.fill_ellipse(10, cy - 3, 4, 2, FUR_LIGHT);
    canvas.fill_ellipse(9, cy + 2, 4, 3, FUR_DARK);
    canvas.fill_ellipse(15, cy + 3, 4, 2, CREAM);
}

fn idle(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    draw_tail(&mut canvas, 0, 0, false);
    draw_leg(&mut canvas, 8, 21, 28, FUR_DARK, CREAM_SHADOW);
    draw_leg(&mut canvas, 17, 21, 28, FUR_DARK, CREAM_SHADOW);
    draw_body(&mut canvas, 0);
    draw_leg(&mut canvas, 11, 22, 28, FUR, CREAM);
    draw_leg(&mut canvas, 20, 22, 28, FUR, CREAM);
    draw_collar(&mut canvas, 17);
    draw_head(&mut canvas, 21, 11, blink, false, true, 0);
    finish(canvas)
}

fn walk(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let phase = phase % 4;
    let bob = if phase % 2 == 1 { -1 } else { 0 };
    let (back_far, back_near, front_far, front_near) = match phase {
        0 => ((1, 0), (-1, 0), (1, 0), (-1, 0)),
        1 => ((0, -1), (0, 0), (0, 0), (0, -1)),
        2 => ((-1, 0), (1, 0), (-1, 0), (1, 0)),
        _ => ((0, 0), (0, -1), (0, -1), (0, 0)),
    };
    draw_tail(&mut canvas, 0, bob, phase % 2 == 1);
    draw_leg(
        &mut canvas,
        8 + back_far.0,
        21 + bob,
        28 + back_far.1,
        FUR_DARK,
        CREAM_SHADOW,
    );
    draw_leg(
        &mut canvas,
        17 + front_far.0,
        21 + bob,
        28 + front_far.1,
        FUR_DARK,
        CREAM_SHADOW,
    );
    draw_body(&mut canvas, bob);
    draw_leg(
        &mut canvas,
        11 + back_near.0,
        22 + bob,
        28 + back_near.1,
        FUR,
        CREAM,
    );
    draw_leg(
        &mut canvas,
        20 + front_near.0,
        22 + bob,
        28 + front_near.1,
        FUR,
        CREAM,
    );
    draw_collar(&mut canvas, 17 + bob);
    draw_head(
        &mut canvas,
        21,
        11 + bob,
        false,
        false,
        true,
        if phase % 2 == 1 { -1 } else { 1 },
    );
    finish(canvas)
}

fn sit(blink: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let tail_points = [(8, 27), (5, 25), (4, 22), (6, 19)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 2, 2, FUR_DARK);
    }
    canvas.fill_ellipse(6, 19, 1, 1, FUR_LIGHT);

    canvas.fill_ellipse(10, 23, 4, 4, FUR_DARK);
    canvas.fill_ellipse(13, 19, 6, 6, FUR);
    canvas.fill_ellipse(10, 21, 3, 4, FUR_DARK);
    canvas.fill_ellipse(15, 20, 3, 4, CREAM);
    canvas.fill_ellipse(10, 28, 2, 1, CREAM_SHADOW);
    draw_leg(&mut canvas, 15, 22, 28, FUR, CREAM);
    draw_leg(&mut canvas, 18, 22, 28, FUR, CREAM);
    draw_collar(&mut canvas, 15);
    draw_head(&mut canvas, 20, 10, blink, false, true, 0);
    finish(canvas)
}

/// The bark frames are taller than the 32x32 base box so the "¡Guau!"
/// bubble fits above the dog; the dog itself is shifted down by `BARK_DY`.
const BARK_DY: i32 = 14;
const BARK_WIDTH: u32 = 44;
const BARK_HEIGHT: u32 = 46;

fn bark(index: usize) -> Sprite {
    let mut canvas = Canvas::new(BARK_WIDTH, BARK_HEIGHT);
    let dy = BARK_DY;
    // (head bob, mouth openness, tail wag side)
    let spec = [
        (0, 2, false),
        (-1, 3, true),
        (-1, 2, false),
        (0, 3, true),
        (0, 1, false),
    ];
    let (head_bob, open, wag) = spec[index % 5];
    draw_tail(&mut canvas, 0, dy, wag);
    draw_leg(&mut canvas, 8, 21 + dy, 28 + dy, FUR_DARK, CREAM_SHADOW);
    draw_leg(&mut canvas, 17, 21 + dy, 28 + dy, FUR_DARK, CREAM_SHADOW);
    draw_body(&mut canvas, dy);
    draw_leg(&mut canvas, 11, 22 + dy, 28 + dy, FUR, CREAM);
    draw_leg(&mut canvas, 20, 22 + dy, 28 + dy, FUR, CREAM);
    draw_collar(&mut canvas, 17 + dy);
    draw_bark_head(&mut canvas, 21, 11 + dy + head_bob, open);
    // The bubble lives on the unmirrored overlay layer so "¡Guau!" never
    // reads backwards when the dog faces left.
    let mut bubble = Canvas::new(BARK_WIDTH, BARK_HEIGHT);
    text::draw_bubble(&mut bubble, 5, 2, "¡Guau!");
    finish_layered(canvas, Some(bubble), None, |_| {})
}

fn draw_bark_head(canvas: &mut Canvas, cx: i32, cy: i32, open: i32) {
    canvas.fill_ellipse(cx - 6, cy + 1, 2, 5, EAR);
    canvas.fill_ellipse(cx - 6, cy + 3, 1, 3, EAR_DARK);
    canvas.fill_ellipse(cx + 6, cy + 1, 2, 5, EAR);
    canvas.fill_ellipse(cx + 6, cy + 3, 1, 3, EAR_DARK);

    canvas.fill_ellipse(cx, cy, 7, 6, FUR);
    canvas.fill_ellipse(cx - 2, cy - 3, 4, 2, FUR_LIGHT);
    canvas.fill_rect(cx - 3, cy - 2, cx - 1, cy - 2, FUR_LIGHT);
    canvas.fill_rect(cx + 1, cy - 2, cx + 3, cy - 2, FUR_LIGHT);

    // Upper snout and dark open mouth cavity; the jaw drops with `open`.
    canvas.fill_ellipse(cx + 1, cy + 2, 4, 2, CREAM);
    let cavity_y = cy + 4 + open / 2;
    canvas.fill_ellipse(cx + 1, cavity_y, 2, open, OUTLINE);
    canvas.fill_rect(cx, cavity_y, cx + 2, cavity_y, TONGUE);
    canvas.fill_ellipse(cx + 1, cy + 4 + open, 3, 1, CREAM);
    canvas.set(cx + 1, cy + 4 + open, CREAM_SHADOW);

    open_eye(canvas, cx - 2, cy - 1);
    open_eye(canvas, cx + 2, cy - 1);
    canvas.fill_ellipse(cx + 2, cy + 1, 1, 1, OUTLINE);
}

fn dragged(sway: bool) -> Sprite {
    let mut canvas = circle_canvas();
    let dx = if sway { 1 } else { -1 };

    // The tail comes out of the rump: its base sits inside the body, so the
    // body colours overwrite the joint and the outline only runs around the
    // outer silhouette.
    let tail_base = (20 + dx, 19);
    let tail_bulge = (24 + dx, 22);
    let tail_tip = (25 + dx, 26);
    canvas.capsule(tail_base, tail_bulge, 2, FUR_DARK);
    canvas.capsule(tail_bulge, tail_tip, 2, FUR_DARK);
    canvas.fill_ellipse(tail_tip.0, tail_tip.1, 1, 1, FUR_LIGHT);

    draw_leg(&mut canvas, 12 + dx, 22, 28, FUR_DARK, CREAM_SHADOW);
    draw_leg(&mut canvas, 21 + dx, 22, 28, FUR_DARK, CREAM_SHADOW);
    canvas.fill_ellipse(16 + dx, 18, 6, 7, FUR);
    canvas.fill_ellipse(19 + dx, 20, 3, 5, FUR_DARK);
    canvas.fill_ellipse(16 + dx, 20, 3, 4, CREAM);
    draw_leg(&mut canvas, 15 + dx, 23, 29, FUR, CREAM);
    draw_leg(&mut canvas, 18 + dx, 23, 29, FUR, CREAM);

    canvas.fill_rect(12 + dx, 13, 20 + dx, 15, COLLAR);
    canvas.fill_rect(13 + dx, 15, 19 + dx, 15, COLLAR_DARK);
    canvas.fill_ellipse(16 + dx, 17, 1, 1, TAG);

    draw_head(&mut canvas, 17 + dx, 8, false, false, true, dx);
    finish(canvas)
}

fn falling(phase: u32) -> Sprite {
    let mut canvas = circle_canvas();
    let flip = phase % 2 == 1;

    // The raised tail starts inside the body and swings out from there, so it
    // joins the body with body-coloured pixels and no outline seam.
    let (tail_base, tail_mid, tail_tip) = if flip {
        ((11, 19), (7, 17), (4, 15))
    } else {
        ((11, 17), (7, 14), (4, 11))
    };
    canvas.capsule(tail_base, tail_mid, 2, FUR_DARK);
    canvas.capsule(tail_mid, tail_tip, 2, FUR_DARK);
    canvas.fill_ellipse(tail_tip.0, tail_tip.1, 1, 1, FUR_LIGHT);

    // The dangling legs start high enough to overlap the body (the dark legs
    // are drawn before it, the light ones after), so nothing hangs detached
    // from the body while falling.
    let (back_a, back_b, front_a, front_b) = if flip {
        ((7, 23), (10, 27), (17, 28), (20, 24))
    } else {
        ((8, 23), (11, 28), (18, 27), (21, 24))
    };
    draw_leg(&mut canvas, back_a.0, back_a.1, 28, FUR_DARK, CREAM_SHADOW);
    draw_leg(
        &mut canvas,
        front_a.0,
        front_a.1,
        28,
        FUR_DARK,
        CREAM_SHADOW,
    );
    canvas.fill_ellipse(15, 20, 7, 5, FUR);
    canvas.fill_ellipse(13, 17, 4, 2, FUR_LIGHT);
    canvas.fill_ellipse(12, 22, 4, 3, FUR_DARK);
    canvas.fill_ellipse(15, 23, 4, 2, CREAM);
    draw_leg(&mut canvas, back_b.0, back_b.1, 29, FUR, CREAM);
    draw_leg(&mut canvas, front_b.0, front_b.1, 29, FUR, CREAM);

    canvas.fill_rect(14, 17, 20, 19, COLLAR);
    canvas.fill_rect(15, 19, 19, 19, COLLAR_DARK);
    canvas.fill_ellipse(17, 21, 1, 1, TAG);

    draw_head(
        &mut canvas,
        21,
        12,
        false,
        true,
        true,
        if flip { -1 } else { 1 },
    );
    finish(canvas)
}
