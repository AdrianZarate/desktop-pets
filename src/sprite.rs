#[path = "sprite/cat.rs"]
mod cat;
#[path = "sprite/chicken.rs"]
mod chicken;
#[path = "sprite/cow.rs"]
mod cow;
#[path = "sprite/dog.rs"]
mod dog;
#[path = "sprite/horse.rs"]
mod horse;
#[path = "sprite/luffy.rs"]
mod luffy;
#[path = "sprite/zoro.rs"]
mod zoro;

use crate::behavior::BehaviorState;

pub const SPRITE_WIDTH: u32 = 32;
pub const SPRITE_HEIGHT: u32 = 32;
pub const SPRITE_SCALE: u32 = 3;

// Each species has its own procedural pixel-art module under src/sprite/.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Species {
    #[default]
    Cat,
    Dog,
    Cow,
    Horse,
    Chicken,
    Luffy,
    Zoro,
}

impl Species {
    pub const ALL: [Species; 7] = [
        Species::Cat,
        Species::Dog,
        Species::Cow,
        Species::Horse,
        Species::Chicken,
        Species::Luffy,
        Species::Zoro,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Species::Cat => "Gato",
            Species::Dog => "Perro",
            Species::Cow => "Vaca",
            Species::Horse => "Caballo",
            Species::Chicken => "Pollo",
            Species::Luffy => "Luffy",
            Species::Zoro => "Zoro",
        }
    }

    pub fn keyword(self) -> &'static str {
        match self {
            Species::Cat => "gato",
            Species::Dog => "perro",
            Species::Cow => "vaca",
            Species::Horse => "caballo",
            Species::Chicken => "pollo",
            Species::Luffy => "luffy",
            Species::Zoro => "zoro",
        }
    }

    pub fn from_keyword(keyword: &str) -> Option<Species> {
        match keyword.trim().to_ascii_lowercase().as_str() {
            "gato" | "cat" => Some(Species::Cat),
            "perro" | "dog" => Some(Species::Dog),
            "vaca" | "cow" => Some(Species::Cow),
            "caballo" | "horse" => Some(Species::Horse),
            "pollo" | "chicken" => Some(Species::Chicken),
            "luffy" => Some(Species::Luffy),
            "zoro" => Some(Species::Zoro),
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Species::Cat => 0,
            Species::Dog => 1,
            Species::Cow => 2,
            Species::Horse => 3,
            Species::Chicken => 4,
            Species::Luffy => 5,
            Species::Zoro => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn transparent() -> Self {
        Self::new(0, 0, 0, 0)
    }

    /// Converts straight-alpha RGBA to premultiplied BGRA bytes, as required
    /// by `UpdateLayeredWindow` with `AC_SRC_ALPHA`.
    pub fn premultiplied_bgra(self) -> [u8; 4] {
        [
            premultiply(self.b, self.a),
            premultiply(self.g, self.a),
            premultiply(self.r, self.a),
            self.a,
        ]
    }
}

fn premultiply(channel: u8, alpha: u8) -> u8 {
    ((channel as u16 * alpha as u16 + 127) / 255) as u8
}

pub const ORANGE: Rgba = Rgba::new(242, 164, 74, 255);
pub(super) const ORANGE_DARK: Rgba = Rgba::new(217, 127, 46, 255);
pub(super) const ORANGE_LIGHT: Rgba = Rgba::new(255, 200, 120, 255);
pub(super) const CREAM: Rgba = Rgba::new(255, 243, 223, 255);
pub(super) const CREAM_SHADOW: Rgba = Rgba::new(232, 213, 184, 255);
pub(super) const PINK: Rgba = Rgba::new(255, 157, 176, 255);
pub(super) const OUTLINE: Rgba = Rgba::new(45, 35, 40, 255);
pub const EYE: Rgba = Rgba::new(28, 28, 36, 255);
pub(super) const HIGHLIGHT: Rgba = Rgba::new(255, 255, 255, 255);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    width: u32,
    height: u32,
    pixels: Vec<Rgba>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

impl Sprite {
    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixel(&self, x: u32, y: u32) -> Rgba {
        if x >= self.width || y >= self.height {
            return Rgba::transparent();
        }
        self.pixels[(y * self.width + x) as usize]
    }

    pub fn flip_horizontal(&self) -> Sprite {
        let mut pixels = vec![Rgba::transparent(); self.pixels.len()];
        for y in 0..self.height {
            for x in 0..self.width {
                let src = (y * self.width + x) as usize;
                let dst = (y * self.width + (self.width - 1 - x)) as usize;
                pixels[dst] = self.pixels[src];
            }
        }
        Sprite {
            width: self.width,
            height: self.height,
            pixels,
        }
    }

    pub fn render_premultiplied_bgra(&self, scale: u32) -> Image {
        let scale = scale.max(1);
        let width = self.width * scale;
        let height = self.height * scale;
        let mut bgra = vec![0u8; (width * height * 4) as usize];

        for sy in 0..self.height {
            for sx in 0..self.width {
                let rgba = self.pixel(sx, sy).premultiplied_bgra();
                for dy in 0..scale {
                    let y = sy * scale + dy;
                    for dx in 0..scale {
                        let x = sx * scale + dx;
                        let offset = ((y * width + x) * 4) as usize;
                        bgra[offset..offset + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }

        Image {
            width,
            height,
            bgra,
        }
    }
}

pub(super) struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<Rgba>,
}

impl Canvas {
    pub(super) fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Rgba::transparent(); (width * height) as usize],
        }
    }

    pub(super) fn set(&mut self, x: i32, y: i32, color: Rgba) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        self.pixels[(y as u32 * self.width + x as u32) as usize] = color;
    }

    pub(super) fn fill_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, color);
            }
        }
    }

    pub(super) fn fill_ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgba) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        let rx2 = rx as i64 * rx as i64;
        let ry2 = ry as i64 * ry as i64;
        let limit = rx2 * ry2;
        for y in (cy - ry)..=(cy + ry) {
            let dy = (y - cy) as i64;
            for x in (cx - rx)..=(cx + rx) {
                let dx = (x - cx) as i64;
                if dx * dx * ry2 + dy * dy * rx2 <= limit {
                    self.set(x, y, color);
                }
            }
        }
    }

    pub(super) fn fill_triangle_peak(
        &mut self,
        peak_x: i32,
        peak_y: i32,
        height: i32,
        half_base: i32,
        color: Rgba,
    ) {
        if height <= 1 || half_base <= 0 {
            return;
        }
        for i in 0..height {
            let y = peak_y + i;
            let half = (i * half_base) / (height - 1);
            for x in (peak_x - half)..=(peak_x + half) {
                self.set(x, y, color);
            }
        }
    }

    pub(super) fn fill_triangle(
        &mut self,
        a: (i32, i32),
        b: (i32, i32),
        c: (i32, i32),
        color: Rgba,
    ) {
        let min_x = a.0.min(b.0).min(c.0);
        let max_x = a.0.max(b.0).max(c.0);
        let min_y = a.1.min(b.1).min(c.1);
        let max_y = a.1.max(b.1).max(c.1);
        let edge = |p: (i32, i32), q: (i32, i32), x: i32, y: i32| -> i64 {
            (q.0 - p.0) as i64 * (y - p.1) as i64 - (q.1 - p.1) as i64 * (x - p.0) as i64
        };
        let area = edge(a, b, c.0, c.1);
        if area == 0 {
            return;
        }
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let e0 = edge(a, b, x, y);
                let e1 = edge(b, c, x, y);
                let e2 = edge(c, a, x, y);
                let inside = if area > 0 {
                    e0 >= 0 && e1 >= 0 && e2 >= 0
                } else {
                    e0 <= 0 && e1 <= 0 && e2 <= 0
                };
                if inside {
                    self.set(x, y, color);
                }
            }
        }
    }

    /// Adds a 1px outline around the current opaque silhouette. Drawing
    /// shapes first and outlining once keeps the art consistent across
    /// species and avoids dark seams between overlapping body parts.
    pub(super) fn add_outline(&mut self, color: Rgba) {
        let source = self.pixels.clone();
        let width = self.width as i32;
        let height = self.height as i32;
        for y in 0..height {
            for x in 0..width {
                let index = (y * width + x) as usize;
                if source[index].a != 0 {
                    continue;
                }
                let mut neighbor_opaque = false;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx < 0 || ny < 0 || nx >= width || ny >= height {
                        continue;
                    }
                    if source[(ny * width + nx) as usize].a != 0 {
                        neighbor_opaque = true;
                        break;
                    }
                }
                if neighbor_opaque {
                    self.pixels[index] = color;
                }
            }
        }
    }

    fn into_sprite(self) -> Sprite {
        Sprite {
            width: self.width,
            height: self.height,
            pixels: self.pixels,
        }
    }
}

pub(super) fn finish(mut canvas: Canvas) -> Sprite {
    canvas.add_outline(OUTLINE);
    canvas.into_sprite()
}

pub(super) fn open_eye(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.fill_rect(x - 1, y - 1, x + 1, y + 1, EYE);
    canvas.set(x - 1, y - 1, HIGHLIGHT);
}

pub(super) fn closed_eye(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.fill_rect(x - 1, y, x + 1, y, EYE);
    canvas.set(x - 2, y - 1, EYE);
    canvas.set(x + 2, y - 1, EYE);
}

pub(super) fn draw_sleep_z(canvas: &mut Canvas, cx: i32, cy: i32) {
    canvas.fill_ellipse(cx, cy, 4, 4, HIGHLIGHT);
    canvas.fill_rect(cx - 2, cy - 2, cx + 2, cy - 2, EYE);
    canvas.set(cx + 1, cy - 1, EYE);
    canvas.set(cx, cy, EYE);
    canvas.set(cx - 1, cy + 1, EYE);
    canvas.fill_rect(cx - 2, cy + 2, cx + 2, cy + 2, EYE);
}

pub(super) fn circle_canvas() -> Canvas {
    Canvas::new(SPRITE_WIDTH, SPRITE_HEIGHT)
}

pub fn frames_for(species: Species, state: BehaviorState) -> Vec<Sprite> {
    match species {
        Species::Cat => cat::frames(state),
        Species::Dog => dog::frames(state),
        Species::Cow => cow::frames(state),
        Species::Horse => horse::frames(state),
        Species::Chicken => chicken::frames(state),
        Species::Luffy => luffy::frames(state),
        Species::Zoro => zoro::frames(state),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiply_math() {
        assert_eq!(
            Rgba::new(255, 128, 0, 255).premultiplied_bgra(),
            [0, 128, 255, 255]
        );
        assert_eq!(
            Rgba::new(200, 100, 50, 128).premultiplied_bgra(),
            [25, 50, 100, 128]
        );
        assert_eq!(
            Rgba::new(201, 0, 0, 128).premultiplied_bgra(),
            [0, 0, 101, 128]
        );
        assert_eq!(
            Rgba::new(200, 100, 50, 0).premultiplied_bgra(),
            [0, 0, 0, 0]
        );
    }

    #[test]
    fn cat_idle_frames_have_dimensions_and_transparency() {
        let frames = frames_for(Species::Cat, BehaviorState::Idle);
        assert!(frames.len() >= 2, "need at least two animation frames");
        let cat = &frames[0];
        assert_eq!((cat.width(), cat.height()), (32, 32));
        assert_eq!(cat.pixel(0, 0).a, 0, "corner must be transparent");
        assert_eq!(cat.pixel(31, 31).a, 0, "corner must be transparent");
        assert_eq!(cat.pixel(16, 12), ORANGE, "head fill");
        assert_eq!(cat.pixel(16, 15), Rgba::new(255, 243, 223, 255), "muzzle");
        assert_eq!(cat.pixel(12, 10), EYE, "open eye");
    }

    #[test]
    fn cat_idle_has_blink_animation_frame() {
        let frames = frames_for(Species::Cat, BehaviorState::Idle);
        assert_eq!(frames.len(), 2);
        assert_ne!(frames[0].pixels, frames[1].pixels);
        assert_eq!(frames[0].pixel(12, 10), EYE);
        assert_eq!(frames[1].pixel(12, 10), ORANGE, "eye closed in blink frame");
    }

    #[test]
    fn species_labels_are_spanish() {
        let labels: Vec<&str> = Species::ALL.iter().map(|species| species.label()).collect();
        assert_eq!(
            labels,
            vec!["Gato", "Perro", "Vaca", "Caballo", "Pollo", "Luffy", "Zoro"]
        );
    }

    #[test]
    fn new_species_keywords_parse_case_insensitively() {
        let luffy = Species::from_keyword("LuFfY").expect("luffy keyword");
        let zoro = Species::from_keyword(" ZORO ").expect("zoro keyword");
        assert_eq!(luffy.keyword(), "luffy");
        assert_eq!(zoro.keyword(), "zoro");
        assert_eq!(luffy.label(), "Luffy");
        assert_eq!(zoro.label(), "Zoro");
        assert_eq!(Species::ALL.len(), 7);
        assert_eq!(Species::ALL.get(5), Some(&luffy));
        assert_eq!(Species::ALL.get(6), Some(&zoro));
        assert_eq!(luffy.index(), 5);
        assert_eq!(zoro.index(), 6);
    }

    #[test]
    fn new_species_have_full_frames_and_distinct_art() {
        for keyword in ["luffy", "zoro"] {
            let species = Species::from_keyword(keyword).expect("new species keyword");
            assert_eq!(frames_for(species, BehaviorState::Idle).len(), 2);
            assert_eq!(frames_for(species, BehaviorState::Walk).len(), 4);
            assert_eq!(frames_for(species, BehaviorState::Sit).len(), 2);
            assert_eq!(frames_for(species, BehaviorState::Sleep).len(), 2);
            assert_eq!(frames_for(species, BehaviorState::Dragged).len(), 2);
            assert_eq!(frames_for(species, BehaviorState::Falling).len(), 2);

            for state in BehaviorState::ALL {
                let frames = frames_for(species, state);
                assert!(!frames.is_empty());
                for frame in &frames {
                    assert_eq!((frame.width(), frame.height()), (32, 32));
                    let opaque = frame.pixels.iter().filter(|p| p.a == 255).count();
                    assert!(
                        opaque >= 100,
                        "{species:?} {state:?} has only {opaque} opaque pixels"
                    );
                    for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
                        assert_eq!(frame.pixel(x, y).a, 0, "{species:?} corner ({x},{y})");
                    }
                    for other in Species::ALL {
                        if other == species {
                            continue;
                        }
                        for other_frame in &frames_for(other, state) {
                            assert_ne!(
                                frame.pixels, other_frame.pixels,
                                "{species:?} {state:?} must differ from {other:?}"
                            );
                        }
                    }
                }
            }

            let idle = frames_for(species, BehaviorState::Idle);
            assert_ne!(idle[0].pixels, idle[1].pixels);
            let walk = frames_for(species, BehaviorState::Walk);
            for pair in walk.windows(2) {
                assert_ne!(pair[0].pixels, pair[1].pixels);
            }
            assert_ne!(walk[0].pixels, walk[2].pixels);
            assert_ne!(
                frames_for(species, BehaviorState::Sit)[0].pixels,
                frames_for(species, BehaviorState::Sit)[1].pixels
            );
            assert_ne!(
                frames_for(species, BehaviorState::Sleep)[0].pixels,
                frames_for(species, BehaviorState::Sleep)[1].pixels
            );
            assert_ne!(
                frames_for(species, BehaviorState::Dragged)[0].pixels,
                frames_for(species, BehaviorState::Dragged)[1].pixels
            );
            assert_ne!(
                frames_for(species, BehaviorState::Falling)[0].pixels,
                frames_for(species, BehaviorState::Falling)[1].pixels
            );
            let idle_frame = idle[0].clone();
            assert_ne!(idle_frame.flip_horizontal(), idle_frame);
        }
    }

    #[test]
    fn every_species_and_state_has_drawable_frames() {
        for species in Species::ALL {
            for state in BehaviorState::ALL {
                let frames = frames_for(species, state);
                assert!(!frames.is_empty(), "{species:?} needs frames for {state:?}");
                for frame in &frames {
                    assert_eq!(frame.width(), 32);
                    assert_eq!(frame.height(), 32);
                    let opaque = frame.pixels.iter().filter(|p| p.a == 255).count();
                    assert!(
                        opaque >= 100,
                        "{species:?} {state:?} has only {opaque} opaque pixels"
                    );
                    assert!(
                        frame.pixels.iter().any(|p| p.a == 0),
                        "{species:?} {state:?} must have a transparent background"
                    );
                    for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
                        assert_eq!(
                            frame.pixel(x, y).a,
                            0,
                            "{species:?} {state:?} corner ({x},{y}) must be transparent"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_species_has_full_animation_frame_counts() {
        for species in Species::ALL {
            assert_eq!(frames_for(species, BehaviorState::Idle).len(), 2);
            assert_eq!(frames_for(species, BehaviorState::Walk).len(), 4);
            assert_eq!(frames_for(species, BehaviorState::Sit).len(), 2);
            assert_eq!(frames_for(species, BehaviorState::Sleep).len(), 2);
            assert_eq!(frames_for(species, BehaviorState::Dragged).len(), 2);
            assert_eq!(frames_for(species, BehaviorState::Falling).len(), 2);
        }
    }

    #[test]
    fn every_species_animates_in_every_state() {
        for species in Species::ALL {
            let idle = frames_for(species, BehaviorState::Idle);
            assert_ne!(idle[0].pixels, idle[1].pixels, "{species:?} idle blink");

            let walk = frames_for(species, BehaviorState::Walk);
            for pair in walk.windows(2) {
                assert_ne!(pair[0].pixels, pair[1].pixels, "{species:?} walk cycle");
            }
            assert_ne!(walk[0].pixels, walk[2].pixels, "{species:?} opposite steps");

            let sit = frames_for(species, BehaviorState::Sit);
            assert_ne!(sit[0].pixels, sit[1].pixels, "{species:?} sit blink");

            let sleep = frames_for(species, BehaviorState::Sleep);
            assert_ne!(sleep[0].pixels, sleep[1].pixels, "{species:?} sleep z");

            let dragged = frames_for(species, BehaviorState::Dragged);
            assert_ne!(
                dragged[0].pixels, dragged[1].pixels,
                "{species:?} drag sway"
            );

            let falling = frames_for(species, BehaviorState::Falling);
            assert_ne!(falling[0].pixels, falling[1].pixels, "{species:?} falling");
        }
    }

    #[test]
    fn species_art_differs_from_cat_in_every_state() {
        for species in Species::ALL {
            if species == Species::Cat {
                continue;
            }
            for state in BehaviorState::ALL {
                let frames = frames_for(species, state);
                let cat_frames = frames_for(Species::Cat, state);
                assert_eq!(frames.len(), cat_frames.len());
                for (index, (frame, cat_frame)) in frames.iter().zip(&cat_frames).enumerate() {
                    assert_ne!(
                        frame.pixels, cat_frame.pixels,
                        "{species:?} {state:?} frame {index} must not reuse cat art"
                    );
                }
            }
        }
    }

    #[test]
    fn cat_walk_has_leg_animation_frames() {
        let frames = frames_for(Species::Cat, BehaviorState::Walk);
        assert_eq!(frames.len(), 4);
        for pair in frames.windows(2) {
            assert_ne!(pair[0].pixels, pair[1].pixels);
        }
        assert_ne!(frames[0].pixels, frames[2].pixels);
    }

    #[test]
    fn cat_sit_and_sleep_have_distinct_art() {
        let idle = frames_for(Species::Cat, BehaviorState::Idle);
        let sit = frames_for(Species::Cat, BehaviorState::Sit);
        let sleep = frames_for(Species::Cat, BehaviorState::Sleep);
        assert!(sit.len() >= 2);
        assert_ne!(sit[0].pixels, sit[1].pixels);
        assert!(sleep.len() >= 2);
        assert_ne!(sleep[0].pixels, sleep[1].pixels);
        assert_ne!(sit[0].pixels, idle[0].pixels);
        assert_ne!(sleep[0].pixels, idle[0].pixels);
        assert_ne!(sleep[0].pixels, sit[0].pixels);
    }

    #[test]
    fn cat_dragged_and_falling_have_drawable_frames() {
        for state in [BehaviorState::Dragged, BehaviorState::Falling] {
            let frames = frames_for(Species::Cat, state);
            assert!(!frames.is_empty(), "{state:?} needs frames");
            for frame in &frames {
                assert_eq!((frame.width(), frame.height()), (32, 32));
                assert!(frame.pixels.iter().any(|p| p.a == 255));
                assert!(frame.pixels.iter().any(|p| p.a == 0));
            }
        }
    }

    #[test]
    fn flip_horizontal_mirrors_pixels() {
        let cat = frames_for(Species::Cat, BehaviorState::Idle).remove(0);
        let flipped = cat.flip_horizontal();
        assert_eq!((flipped.width(), flipped.height()), (32, 32));
        for y in 0..cat.height() {
            for x in 0..cat.width() {
                assert_eq!(
                    flipped.pixel(x, y),
                    cat.pixel(cat.width() - 1 - x, y),
                    "pixel mismatch at ({x},{y})"
                );
            }
        }
        assert_ne!(
            flipped, cat,
            "sprite should be asymmetric so flip is observable"
        );
        assert_eq!(flipped.flip_horizontal(), cat);
    }

    #[test]
    fn flip_horizontal_mirrors_every_species() {
        for species in Species::ALL {
            let frame = frames_for(species, BehaviorState::Idle).remove(0);
            let flipped = frame.flip_horizontal();
            assert_eq!((flipped.width(), flipped.height()), (32, 32));
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    assert_eq!(
                        flipped.pixel(x, y),
                        frame.pixel(frame.width() - 1 - x, y),
                        "{species:?} mismatch at ({x},{y})"
                    );
                }
            }
            assert_ne!(flipped, frame, "{species:?} should be asymmetric");
            assert_eq!(flipped.flip_horizontal(), frame);
        }
    }

    #[test]
    fn render_scales_and_premultiplies_bgra() {
        let cat = frames_for(Species::Cat, BehaviorState::Idle).remove(0);
        let image = cat.render_premultiplied_bgra(3);
        assert_eq!((image.width, image.height), (96, 96));
        assert_eq!(image.bgra.len(), 96 * 96 * 4);

        // Transparent source pixel (0,0) scales to a zeroed 3x3 block.
        assert_eq!(&image.bgra[0..4], &[0, 0, 0, 0]);

        // Opaque head pixel (16,12) maps to scaled (48,36), top-left of block.
        let offset = (36 * 96 + 48) * 4;
        assert_eq!(&image.bgra[offset..offset + 4], &[74, 164, 242, 255]);
    }
}
