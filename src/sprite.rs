#[path = "sprite/ace.rs"]
mod ace;
#[path = "sprite/arbolito.rs"]
mod arbolito;
#[path = "sprite/asta.rs"]
mod asta;
#[path = "sprite/cat.rs"]
mod cat;
#[path = "sprite/chicken.rs"]
mod chicken;
#[path = "sprite/cow.rs"]
mod cow;
#[path = "sprite/cristiano.rs"]
mod cristiano;
#[path = "sprite/dog.rs"]
mod dog;
#[path = "sprite/duck.rs"]
mod duck;
#[path = "sprite/horse.rs"]
mod horse;
#[path = "sprite/law.rs"]
mod law;
#[path = "sprite/leclerc.rs"]
mod leclerc;
#[path = "sprite/luffy.rs"]
mod luffy;
#[path = "sprite/messi.rs"]
mod messi;
#[path = "sprite/sanji.rs"]
mod sanji;
#[path = "sprite/spiderman.rs"]
mod spiderman;
#[path = "sprite/text.rs"]
mod text;
#[path = "sprite/tomoe.rs"]
mod tomoe;
#[path = "sprite/zoro.rs"]
mod zoro;

use crate::behavior::BehaviorState;

/// Base canvas of the animal sprites (kept as a public constant so animal
/// code and tests stay explicit about the original resolution).
pub const SPRITE_WIDTH: u32 = 32;
pub const SPRITE_HEIGHT: u32 = 32;
pub const SPRITE_SCALE: u32 = 3;

/// Higher logical resolution used by the chibi characters.
pub const CHARACTER_SPRITE_SIZE: u32 = 64;
pub const CHARACTER_SPRITE_SCALE: u32 = 2;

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
    Sanji,
    Tomoe,
    Law,
    Messi,
    Cristiano,
    Leclerc,
    Duck,
    Ace,
    Spiderman,
    Arbolito,
    Asta,
}

impl Species {
    /// Number of species, also the length of the per-species arrays in the
    /// config selection diff.
    pub const COUNT: usize = 18;

    pub const ALL: [Species; Species::COUNT] = [
        Species::Cat,
        Species::Dog,
        Species::Cow,
        Species::Horse,
        Species::Chicken,
        Species::Luffy,
        Species::Zoro,
        Species::Sanji,
        Species::Tomoe,
        Species::Law,
        Species::Messi,
        Species::Cristiano,
        Species::Leclerc,
        Species::Duck,
        Species::Ace,
        Species::Spiderman,
        Species::Arbolito,
        Species::Asta,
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
            Species::Sanji => "Sanji",
            Species::Tomoe => "Tomoe",
            Species::Law => "Law",
            Species::Messi => "Messi",
            Species::Cristiano => "Cristiano",
            Species::Leclerc => "Leclerc",
            Species::Duck => "Pato",
            Species::Ace => "Ace",
            Species::Spiderman => "Spiderman",
            Species::Arbolito => "Arbolito",
            Species::Asta => "Asta",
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
            Species::Sanji => "sanji",
            Species::Tomoe => "tomoe",
            Species::Law => "law",
            Species::Messi => "messi",
            Species::Cristiano => "cristiano",
            Species::Leclerc => "leclerc",
            Species::Duck => "pato",
            Species::Ace => "ace",
            Species::Spiderman => "spiderman",
            Species::Arbolito => "arbolito",
            Species::Asta => "asta",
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
            "sanji" => Some(Species::Sanji),
            "tomoe" => Some(Species::Tomoe),
            "law" => Some(Species::Law),
            "messi" => Some(Species::Messi),
            "cristiano" | "ronaldo" => Some(Species::Cristiano),
            "leclerc" => Some(Species::Leclerc),
            "pato" | "duck" => Some(Species::Duck),
            "ace" => Some(Species::Ace),
            "spiderman" | "spidey" => Some(Species::Spiderman),
            "arbolito" | "arbol" | "tree" => Some(Species::Arbolito),
            "asta" => Some(Species::Asta),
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
            Species::Sanji => 7,
            Species::Tomoe => 8,
            Species::Law => 9,
            Species::Messi => 10,
            Species::Cristiano => 11,
            Species::Leclerc => 12,
            Species::Duck => 13,
            Species::Ace => 14,
            Species::Spiderman => 15,
            Species::Arbolito => 16,
            Species::Asta => 17,
        }
    }

    /// Logical canvas size in sprite pixels. Characters are redrawn at 64x64;
    /// some of their action frames are wider/taller (or, for Leclerc's F1 car,
    /// shorter) but stay anchored at the feet on the base box.
    pub fn canvas_size(self) -> (u32, u32) {
        match self {
            Species::Luffy
            | Species::Zoro
            | Species::Sanji
            | Species::Tomoe
            | Species::Law
            | Species::Messi
            | Species::Cristiano
            | Species::Leclerc
            | Species::Duck
            | Species::Ace
            | Species::Spiderman
            | Species::Arbolito
            | Species::Asta => (CHARACTER_SPRITE_SIZE, CHARACTER_SPRITE_SIZE),
            _ => (SPRITE_WIDTH, SPRITE_HEIGHT),
        }
    }

    /// Integer upscale factor applied when rendering to screen pixels.
    pub fn scale(self) -> u32 {
        match self {
            Species::Luffy
            | Species::Zoro
            | Species::Sanji
            | Species::Tomoe
            | Species::Law
            | Species::Messi
            | Species::Cristiano
            | Species::Leclerc
            | Species::Duck
            | Species::Ace
            | Species::Spiderman
            | Species::Arbolito
            | Species::Asta => CHARACTER_SPRITE_SCALE,
            _ => SPRITE_SCALE,
        }
    }

    /// Behavior states this species can be in (including input-driven
    /// Dragged/Falling). Only the cat sleeps; the characters never sit or
    /// sleep like the animals.
    pub fn states(self) -> &'static [BehaviorState] {
        match self {
            Species::Luffy => &BehaviorState::LUFFY_STATES,
            Species::Zoro => &BehaviorState::ZORO_STATES,
            Species::Sanji => &BehaviorState::SANJI_STATES,
            Species::Tomoe => &BehaviorState::TOMOE_STATES,
            Species::Law => &BehaviorState::LAW_STATES,
            Species::Messi => &BehaviorState::MESSI_STATES,
            Species::Cristiano => &BehaviorState::CRISTIANO_STATES,
            Species::Leclerc => &BehaviorState::LECLERC_STATES,
            Species::Duck => &BehaviorState::DUCK_STATES,
            Species::Ace => &BehaviorState::ACE_STATES,
            Species::Spiderman => &BehaviorState::SPIDERMAN_STATES,
            Species::Arbolito => &BehaviorState::ARBOLITO_STATES,
            Species::Asta => &BehaviorState::ASTA_STATES,
            Species::Cat => &BehaviorState::CAT_STATES,
            Species::Dog => &BehaviorState::DOG_STATES,
            Species::Cow => &BehaviorState::COW_STATES,
            Species::Horse => &BehaviorState::HORSE_STATES,
            Species::Chicken => &BehaviorState::CHICKEN_STATES,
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

/// Post-flip details layer for asymmetric art (eye scar, closed scarred eye,
/// earrings). The characters are drawn front-facing, so a detail's anatomical
/// side is its side relative to the face centre in both facings. The layer
/// keeps its pixel content unmirrored and follows the face centre: flipping
/// mirrors the anchor and moves the details with it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct DetailLayer {
    pixels: Vec<Rgba>,
    /// Face centre x the details are attached to.
    anchor_x: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    width: u32,
    height: u32,
    pixels: Vec<Rgba>,
    /// Extra layer for text overlays (speech bubbles and their glyphs) that
    /// must never be mirrored: when the sprite is flipped only this layer's
    /// position is mirrored, its pixel content keeps its left-to-right order.
    overlay: Option<Vec<Rgba>>,
    /// Asymmetric details that keep their anatomical side when facing left.
    details: Option<DetailLayer>,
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
        let index = (y * self.width + x) as usize;
        if let Some(overlay) = &self.overlay {
            let pixel = overlay[index];
            if pixel.a != 0 {
                return pixel;
            }
        }
        if let Some(details) = &self.details {
            let pixel = details.pixels[index];
            if pixel.a != 0 {
                return pixel;
            }
        }
        self.pixels[index]
    }

    /// True when the sprite carries a text overlay layer (speech bubble).
    #[cfg(test)]
    pub fn has_overlay(&self) -> bool {
        self.overlay.is_some()
    }

    /// The unlayered art pixels, used by tests to check that the body still
    /// mirrors normally while the details layer does not.
    #[cfg(test)]
    pub fn base_pixel(&self, x: u32, y: u32) -> Rgba {
        if x >= self.width || y >= self.height {
            return Rgba::transparent();
        }
        self.pixels[(y * self.width + x) as usize]
    }

    #[cfg(test)]
    pub fn detail_pixel(&self, x: u32, y: u32) -> Rgba {
        if x >= self.width || y >= self.height {
            return Rgba::transparent();
        }
        match &self.details {
            Some(details) => details.pixels[(y * self.width + x) as usize],
            None => Rgba::transparent(),
        }
    }

    #[cfg(test)]
    pub fn detail_anchor(&self) -> Option<i32> {
        self.details.as_ref().map(|details| details.anchor_x)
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
        let overlay = self.overlay.as_ref().map(|source| {
            let mut out = vec![Rgba::transparent(); source.len()];
            let mut min_x = self.width;
            let mut max_x = 0u32;
            let mut has_pixels = false;
            for y in 0..self.height {
                for x in 0..self.width {
                    if source[(y * self.width + x) as usize].a != 0 {
                        has_pixels = true;
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                    }
                }
            }
            if has_pixels {
                // Mirror the overlay's bounding box horizontally, but copy its
                // pixel content left-to-right so text is never reversed.
                let target_min_x = self.width - 1 - max_x;
                for y in 0..self.height {
                    for x in min_x..=max_x {
                        let pixel = source[(y * self.width + x) as usize];
                        let target_x = target_min_x + (x - min_x);
                        out[(y * self.width + target_x) as usize] = pixel;
                    }
                }
            }
            out
        });
        let details = self.details.as_ref().map(|layer| {
            let anchor_x = self.width as i32 - 1 - layer.anchor_x;
            let delta = anchor_x - layer.anchor_x;
            let mut out = vec![Rgba::transparent(); layer.pixels.len()];
            for y in 0..self.height {
                for x in 0..self.width {
                    let pixel = layer.pixels[(y * self.width + x) as usize];
                    if pixel.a == 0 {
                        continue;
                    }
                    let target_x = x as i32 + delta;
                    if target_x < 0 || target_x >= self.width as i32 {
                        continue;
                    }
                    out[(y * self.width + target_x as u32) as usize] = pixel;
                }
            }
            DetailLayer {
                pixels: out,
                anchor_x,
            }
        });
        Sprite {
            width: self.width,
            height: self.height,
            pixels,
            overlay,
            details,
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

    pub(super) fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: Rgba) {
        if r <= 0 {
            self.set(cx, cy, color);
        } else {
            self.fill_ellipse(cx, cy, r, r, color);
        }
    }

    /// Thick line with round caps.
    pub(super) fn capsule(&mut self, a: (i32, i32), b: (i32, i32), r: i32, color: Rgba) {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let steps = dx.abs().max(dy.abs()).max(1);
        for i in 0..=steps {
            let x = a.0 + dx * i / steps;
            let y = a.1 + dy * i / steps;
            self.fill_circle(x, y, r, color);
        }
    }

    /// Capsule with a light edge and a shade edge along opposite sides so
    /// limbs read as rounded volumes with three shade levels.
    pub(super) fn capsule_shaded(
        &mut self,
        a: (i32, i32),
        b: (i32, i32),
        r: i32,
        base: Rgba,
        light: Rgba,
        shade: Rgba,
    ) {
        let dx = (b.0 - a.0) as f64;
        let dy = (b.1 - a.1) as f64;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let nx = -dy / len;
        let ny = dx / len;
        let sign = if nx + ny > 0.0 { -1.0 } else { 1.0 };
        let steps = (dx.abs().max(dy.abs()) as i32).max(1) * 2;
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let x = (a.0 as f64 + dx * t).round() as i32;
            let y = (a.1 as f64 + dy * t).round() as i32;
            self.fill_circle(x, y, r, base);
        }
        if r >= 2 {
            let offset = r as f64 - 0.4;
            for i in 0..=steps {
                let t = i as f64 / steps as f64;
                let x = a.0 as f64 + dx * t;
                let y = a.1 as f64 + dy * t;
                self.set(
                    (x + sign * nx * offset).round() as i32,
                    (y + sign * ny * offset).round() as i32,
                    light,
                );
                self.set(
                    (x - sign * nx * offset).round() as i32,
                    (y - sign * ny * offset).round() as i32,
                    shade,
                );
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
            overlay: None,
            details: None,
        }
    }
}

pub(super) fn finish(mut canvas: Canvas) -> Sprite {
    canvas.add_outline(OUTLINE);
    canvas.into_sprite()
}

/// Finishes a sprite that carries an unmirrored text overlay layer (speech
/// bubble with its glyphs) and/or a post-flip details layer (asymmetric face
/// details anchored to `anchor_x`). The overlay is outlined on its own and
/// kept separate so `Sprite::flip_horizontal` mirrors its position but never
/// its content; the details layer never mirrors at all, it only follows the
/// mirrored face anchor.
pub(super) fn finish_layered(
    mut canvas: Canvas,
    overlay: Option<Canvas>,
    details: Option<(Canvas, i32)>,
    effects: impl FnOnce(&mut Canvas),
) -> Sprite {
    canvas.add_outline(OUTLINE);
    effects(&mut canvas);
    let overlay_pixels = overlay.map(|mut layer| {
        layer.add_outline(OUTLINE);
        layer.pixels
    });
    let details = details.map(|(layer, anchor_x)| DetailLayer {
        pixels: layer.pixels,
        anchor_x,
    });
    Sprite {
        width: canvas.width,
        height: canvas.height,
        pixels: canvas.pixels,
        overlay: overlay_pixels,
        details,
    }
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

pub(super) fn character_canvas() -> Canvas {
    Canvas::new(CHARACTER_SPRITE_SIZE, CHARACTER_SPRITE_SIZE)
}

/// Half width of an axis-aligned ellipse at vertical offset `dy`, used for
/// clipping bands (hat ribbon, shading stripes) to the ellipse silhouette.
pub(super) fn ellipse_half_width(rx: i32, ry: i32, dy: i32) -> i32 {
    if rx <= 0 || ry <= 0 || dy.abs() > ry {
        return -1;
    }
    let rx2 = (rx * rx) as f64;
    let ry2 = (ry * ry) as f64;
    let value = rx2 * (1.0 - (dy * dy) as f64 / ry2);
    if value < 0.0 {
        -1
    } else {
        value.sqrt().floor() as i32
    }
}

/// Returns the screen-space top-left of a rendered frame so the character's
/// feet stay anchored on the pet box floor even when an action frame is wider
/// (e.g. Luffy's stretched arm) or taller (speech bubbles). All dimensions are
/// in already-scaled screen pixels; `pet_x`/`pet_y` address the species' base
/// canvas box.
pub fn frame_origin(
    species: Species,
    pet_x: i32,
    pet_y: i32,
    frame_width_px: u32,
    frame_height_px: u32,
    facing_left: bool,
) -> (i32, i32) {
    let scale = species.scale() as i32;
    let (base_w, base_h) = species.canvas_size();
    let base_w_px = base_w as i32 * scale;
    let base_h_px = base_h as i32 * scale;
    let anchor_x = if facing_left {
        frame_width_px as i32 - base_w_px / 2
    } else {
        base_w_px / 2
    };
    let x = pet_x - (anchor_x - base_w_px / 2);
    let y = pet_y - (frame_height_px as i32 - base_h_px);
    (x, y)
}

/// Screen-pixel offset from Spiderman's base-box top-left to the point where
/// the runtime web line meets his hand (WebSwing) or feet (HangUpsideDown).
pub fn spiderman_web_grip_offset(
    state: BehaviorState,
    facing_left: bool,
    frame: usize,
) -> Option<(i32, i32)> {
    let (gx, gy) = spiderman::web_grip(state, frame)?;
    let scale = Species::Spiderman.scale() as i32;
    let (base_w, _) = Species::Spiderman.canvas_size();
    let x = if facing_left {
        base_w as i32 - 1 - gx
    } else {
        gx
    };
    Some((x * scale + scale / 2, gy * scale + scale / 2))
}

fn put_bgra_pixel(image: &mut Image, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= image.width as i32 || y >= image.height as i32 {
        return;
    }
    let offset = ((y as u32 * image.width + x as u32) * 4) as usize;
    image.bgra[offset..offset + 4].copy_from_slice(&color);
}

fn draw_web_line_image(image: &mut Image, from: (i32, i32), to: (i32, i32)) {
    let shade = spiderman::SILK_SHADE.premultiplied_bgra();
    let core = spiderman::SILK.premultiplied_bgra();
    let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
    for step in 0..=steps {
        let x = from.0 + (to.0 - from.0) * step / steps;
        let y = from.1 + (to.1 - from.1) * step / steps;
        for dy in -1..=1 {
            for dx in -1..=1 {
                put_bgra_pixel(image, x + dx, y + dy, shade);
            }
        }
    }
    for step in 0..=steps {
        let x = from.0 + (to.0 - from.0) * step / steps;
        let y = from.1 + (to.1 - from.1) * step / steps;
        put_bgra_pixel(image, x, y, core);
    }
}

fn blit_image(dest: &mut Image, source: &Image, position: (i32, i32)) {
    for sy in 0..source.height {
        let dy = position.1 + sy as i32;
        if dy < 0 || dy >= dest.height as i32 {
            continue;
        }
        for sx in 0..source.width {
            let dx = position.0 + sx as i32;
            if dx < 0 || dx >= dest.width as i32 {
                continue;
            }
            let source_offset = ((sy * source.width + sx) * 4) as usize;
            let pixel = &source.bgra[source_offset..source_offset + 4];
            if pixel[3] == 0 {
                continue;
            }
            let dest_offset = ((dy as u32 * dest.width + dx as u32) * 4) as usize;
            dest.bgra[dest_offset..dest_offset + 4].copy_from_slice(pixel);
        }
    }
}

/// Builds Spiderman's runtime web frame: a transparent `width` x `height`
/// canvas with the full web line drawn from `anchor` to `grip` and the cached
/// pet frame blitted at `sprite_position`. All coordinates are relative to the
/// frame box. The caller sends the same box position and bitmap to the layered
/// window in one atomic `LayeredFrame` update.
pub fn compose_web_frame(
    dest: &mut Image,
    width: u32,
    height: u32,
    sprite: &Image,
    sprite_position: (i32, i32),
    anchor: (i32, i32),
    grip: (i32, i32),
) {
    let expected = (width * height * 4) as usize;
    if dest.width != width || dest.height != height || dest.bgra.len() != expected {
        dest.width = width;
        dest.height = height;
        dest.bgra = vec![0; expected];
    } else {
        dest.bgra.fill(0);
    }
    draw_web_line_image(dest, anchor, grip);
    blit_image(dest, sprite, sprite_position);
}

/// Preview sprite with a runtime web line above Spiderman's WebSwing or
/// HangUpsideDown frame, used by the sprite sheet example. `line_extra` is the
/// extra line length in logical sprite pixels.
#[allow(dead_code)]
pub fn spiderman_web_preview(
    state: BehaviorState,
    frame: usize,
    facing_left: bool,
    line_extra: u32,
) -> Option<Sprite> {
    let state_frames = spiderman::frames(state);
    let base = state_frames.get(frame % state_frames.len().max(1))?;
    let (gx, gy) = spiderman::web_grip(state, frame)?;
    let sprite = if facing_left {
        base.flip_horizontal()
    } else {
        base.clone()
    };
    let grip_x = if facing_left {
        base.width() as i32 - 1 - gx
    } else {
        gx
    };
    let width = base.width();
    let height = base.height() + line_extra;
    let mut pixels = vec![Rgba::transparent(); (width * height) as usize];
    let anchor = (width as i32 / 2, 0);
    let grip = (grip_x, gy + line_extra as i32);
    let steps = (grip.0 - anchor.0)
        .abs()
        .max((grip.1 - anchor.1).abs())
        .max(1);
    let mut plot = |x: i32, y: i32, color: Rgba| {
        if x >= 0 && y >= 0 && x < width as i32 && y < height as i32 {
            pixels[(y as u32 * width + x as u32) as usize] = color;
        }
    };
    for step in 0..=steps {
        let x = anchor.0 + (grip.0 - anchor.0) * step / steps;
        let y = anchor.1 + (grip.1 - anchor.1) * step / steps;
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            plot(x + dx, y + dy, spiderman::SILK_SHADE);
        }
    }
    for step in 0..=steps {
        let x = anchor.0 + (grip.0 - anchor.0) * step / steps;
        let y = anchor.1 + (grip.1 - anchor.1) * step / steps;
        plot(x, y, spiderman::SILK);
    }
    drop(plot);
    for sy in 0..sprite.height() {
        for sx in 0..sprite.width() {
            let pixel = sprite.pixel(sx, sy);
            if pixel.a != 0 {
                pixels[((sy + line_extra) * width + sx) as usize] = pixel;
            }
        }
    }
    Some(Sprite {
        width,
        height,
        pixels,
        overlay: None,
        details: None,
    })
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
        Species::Sanji => sanji::frames(state),
        Species::Tomoe => tomoe::frames(state),
        Species::Law => law::frames(state),
        Species::Messi => messi::frames(state),
        Species::Cristiano => cristiano::frames(state),
        Species::Leclerc => leclerc::frames(state),
        Species::Duck => duck::frames(state),
        Species::Ace => ace::frames(state),
        Species::Spiderman => spiderman::frames(state),
        Species::Arbolito => arbolito::frames(state),
        Species::Asta => asta::frames(state),
    }
}

/// Number of thinking phrases shown by the duck's DuckThink gesture.
pub(crate) const DUCK_THINK_PHRASE_COUNT: usize = duck::THINK_PHRASES.len();

/// Frames for the duck's pending health reminder: an attention animation
/// under an unmirrored bubble sized so `text` fits inside the frame.
pub fn duck_reminder_frames(text: &str) -> Vec<Sprite> {
    duck::reminder_frames(text)
}

/// Number of light patterns Arbolito cycles through.
#[allow(dead_code)]
pub const ARBOLITO_PATTERN_COUNT: usize = arbolito::PATTERN_COUNT;

/// Deterministic light pattern index for a tree-lifetime tick count.
#[allow(dead_code)]
pub fn arbolito_pattern_at(lifetime_ticks: u32) -> usize {
    arbolito::pattern_at(lifetime_ticks)
}

/// The four animation frames of one light pattern.
#[allow(dead_code)]
pub fn arbolito_pattern_frames(pattern: usize) -> Vec<Sprite> {
    arbolito::pattern_frames(pattern)
}

/// Frame index inside `frames_for(Species::Arbolito, state)` for the current
/// state clock and tree-lifetime clock (Idle lights follow the latter).
pub fn arbolito_frame_index(
    state: BehaviorState,
    state_ticks: u32,
    lifetime_ticks: u32,
    frame_count: usize,
) -> usize {
    arbolito::frame_index(state, state_ticks, lifetime_ticks, frame_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv1a(sprite: &Sprite) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for y in 0..sprite.height() {
            for x in 0..sprite.width() {
                let p = sprite.pixel(x, y);
                for byte in [p.r, p.g, p.b, p.a] {
                    hash ^= byte as u64;
                    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        hash
    }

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
        assert_ne!(frames[0], frames[1]);
        assert_eq!(frames[0].pixel(12, 10), EYE);
        assert_eq!(frames[1].pixel(12, 10), ORANGE, "eye closed in blink frame");
    }

    #[test]
    fn species_labels_are_spanish() {
        let labels: Vec<&str> = Species::ALL.iter().map(|species| species.label()).collect();
        assert_eq!(
            labels,
            vec![
                "Gato",
                "Perro",
                "Vaca",
                "Caballo",
                "Pollo",
                "Luffy",
                "Zoro",
                "Sanji",
                "Tomoe",
                "Law",
                "Messi",
                "Cristiano",
                "Leclerc",
                "Pato",
                "Ace",
                "Spiderman",
                "Arbolito",
                "Asta"
            ]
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
        assert_eq!(Species::ALL.len(), 18);
        assert_eq!(Species::ALL.get(5), Some(&luffy));
        assert_eq!(Species::ALL.get(6), Some(&zoro));
        assert_eq!(Species::ALL.get(17), Some(&Species::Asta));
        assert_eq!(luffy.index(), 5);
        assert_eq!(zoro.index(), 6);
    }

    #[test]
    fn ace_species_parses_keyword_label_canvas_and_states() {
        assert_eq!(Species::from_keyword("ace"), Some(Species::Ace));
        assert_eq!(Species::from_keyword("ACE"), Some(Species::Ace));
        assert_eq!(Species::from_keyword(" Ace "), Some(Species::Ace));
        assert_eq!(Species::Ace.keyword(), "ace");
        assert_eq!(Species::Ace.label(), "Ace");
        assert_eq!(Species::Ace.index(), 14);
        assert_eq!(Species::ALL[14], Species::Ace);
        assert_eq!(Species::Ace.canvas_size(), (64, 64));
        assert_eq!(Species::Ace.scale(), 2);
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Hiken,
            BehaviorState::MeraMera,
            BehaviorState::HatBow,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            assert!(
                Species::Ace.states().contains(&state),
                "Ace needs {state:?}"
            );
        }
        assert_eq!(Species::Ace.states().len(), 7);
        for absent in [
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::GomuPistol,
            BehaviorState::Room,
            BehaviorState::Drive,
            BehaviorState::Squash,
        ] {
            assert!(
                !Species::Ace.states().contains(&absent),
                "Ace must not own {absent:?}"
            );
        }
    }

    #[test]
    fn spiderman_species_parses_keyword_alias_label_canvas_and_states() {
        assert_eq!(Species::from_keyword("spiderman"), Some(Species::Spiderman));
        assert_eq!(Species::from_keyword("SPIDERMAN"), Some(Species::Spiderman));
        assert_eq!(
            Species::from_keyword(" Spiderman "),
            Some(Species::Spiderman)
        );
        assert_eq!(Species::from_keyword("spidey"), Some(Species::Spiderman));
        assert_eq!(Species::from_keyword("SPIDEY"), Some(Species::Spiderman));
        assert_eq!(Species::from_keyword(" Spidey "), Some(Species::Spiderman));
        assert_eq!(Species::Spiderman.keyword(), "spiderman");
        assert_eq!(Species::Spiderman.label(), "Spiderman");
        assert_eq!(Species::Spiderman.index(), 15);
        assert_eq!(Species::ALL[15], Species::Spiderman);
        assert_eq!(Species::Spiderman.canvas_size(), (64, 64));
        assert_eq!(Species::Spiderman.scale(), 2);
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::Pose,
            BehaviorState::WebShoot,
            BehaviorState::ClimbWall,
            BehaviorState::WebSwing,
            BehaviorState::HangUpsideDown,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            assert!(
                Species::Spiderman.states().contains(&state),
                "Spiderman needs {state:?}"
            );
        }
        assert_eq!(Species::Spiderman.states().len(), 9);
        for absent in [
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::Hiken,
            BehaviorState::GomuPistol,
            BehaviorState::Room,
            BehaviorState::Drive,
            BehaviorState::Squash,
        ] {
            assert!(
                !Species::Spiderman.states().contains(&absent),
                "Spiderman must not own {absent:?}"
            );
        }
    }

    #[test]
    fn duck_species_parses_pato_and_duck_aliases() {
        assert_eq!(Species::from_keyword("pato"), Some(Species::Duck));
        assert_eq!(Species::from_keyword("PATO"), Some(Species::Duck));
        assert_eq!(Species::from_keyword("duck"), Some(Species::Duck));
        assert_eq!(Species::from_keyword(" DUCK "), Some(Species::Duck));
        assert_eq!(Species::Duck.keyword(), "pato");
        assert_eq!(Species::Duck.label(), "Pato");
        assert_eq!(Species::Duck.index(), 13);
        assert_eq!(Species::ALL[13], Species::Duck);
        assert_eq!(Species::canvas_size(Species::Duck), (64, 64));
        assert_eq!(Species::Duck.scale(), 2);
        for state in [
            BehaviorState::Idle,
            BehaviorState::Dragged,
            BehaviorState::Squash,
            BehaviorState::HeadTilt,
            BehaviorState::Nod,
            BehaviorState::Preen,
            BehaviorState::Quack,
            BehaviorState::DuckThink,
            BehaviorState::DuckReminder,
        ] {
            assert!(Species::Duck.states().contains(&state), "{state:?}");
        }
        for state in [
            BehaviorState::Walk,
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::Falling,
        ] {
            assert!(!Species::Duck.states().contains(&state), "{state:?}");
        }
        assert_eq!(Species::Duck.states().len(), 9);
    }

    #[test]
    fn six_new_characters_are_registered_with_labels_keywords_and_canvas() {
        let expected = [
            (Species::Sanji, "Sanji", "sanji", 7),
            (Species::Tomoe, "Tomoe", "tomoe", 8),
            (Species::Law, "Law", "law", 9),
            (Species::Messi, "Messi", "messi", 10),
            (Species::Cristiano, "Cristiano", "cristiano", 11),
            (Species::Leclerc, "Leclerc", "leclerc", 12),
        ];
        for (species, label, keyword, index) in expected {
            assert_eq!(species.label(), label);
            assert_eq!(species.keyword(), keyword);
            assert_eq!(species.index(), index);
            assert_eq!(Species::ALL[index], species);
            assert_eq!(
                Species::from_keyword(&keyword.to_ascii_uppercase()),
                Some(species),
                "{keyword} keyword must parse case-insensitively"
            );
            assert_eq!(
                Species::from_keyword(&format!(" {keyword} ")),
                Some(species)
            );
            assert_eq!(species.canvas_size(), (64, 64));
            assert_eq!(species.scale(), 2);
        }
        assert_eq!(
            Species::from_keyword("ronaldo"),
            Some(Species::Cristiano),
            "Cristiano accepts the ronaldo alias"
        );
        assert_eq!(Species::from_keyword("RONALDO"), Some(Species::Cristiano));

        let sanji = Species::Sanji.states();
        for state in [
            BehaviorState::Idle,
            BehaviorState::Walk,
            BehaviorState::DiableJambe,
            BehaviorState::Cooking,
            BehaviorState::LoveStruck,
            BehaviorState::Dragged,
            BehaviorState::Falling,
        ] {
            assert!(sanji.contains(&state), "Sanji needs {state:?}");
        }
        assert!(Species::Tomoe.states().contains(&BehaviorState::FoxFire));
        assert!(Species::Tomoe
            .states()
            .contains(&BehaviorState::SweepShrine));
        assert!(Species::Tomoe.states().contains(&BehaviorState::Pout));
        assert!(Species::Law.states().contains(&BehaviorState::Room));
        assert!(Species::Law.states().contains(&BehaviorState::Shambles));
        assert!(Species::Law.states().contains(&BehaviorState::LeanOnSword));
        assert!(Species::Messi.states().contains(&BehaviorState::Shot));
        assert!(Species::Messi.states().contains(&BehaviorState::Celebrate));
        assert!(Species::Cristiano
            .states()
            .contains(&BehaviorState::FreeKickStance));
        assert!(Species::Cristiano.states().contains(&BehaviorState::Shot));
        assert!(Species::Cristiano.states().contains(&BehaviorState::Siuuu));
        assert!(Species::Leclerc.states().contains(&BehaviorState::Drive));
        assert!(Species::Leclerc
            .states()
            .contains(&BehaviorState::Celebrate));
    }

    /// Hashes were captured from the build before the per-species resolution
    /// change; every animal frame must stay byte-for-byte identical.
    #[test]
    fn animal_frames_match_pre_change_hashes() {
        let expected: &[(Species, BehaviorState, &[u64])] = &[
            (
                Species::Cat,
                BehaviorState::Idle,
                &[0x261cfb6931f7a133, 0xd97788292464ad44],
            ),
            (
                Species::Cat,
                BehaviorState::Walk,
                &[
                    0xefd673ef69078b68,
                    0x32bec36280bbcab2,
                    0x6714c85c5d37bdee,
                    0x67bf5ecc95b7c472,
                ],
            ),
            (
                Species::Cat,
                BehaviorState::Sit,
                &[0x6a67d6bc8c3aa4a6, 0xa3894a09d4e86959],
            ),
            (
                Species::Cat,
                BehaviorState::Sleep,
                &[0x2a9df213210f9e45, 0xcf2da1e1ea254440],
            ),
            (
                Species::Cat,
                BehaviorState::Dragged,
                &[0x9211245e56fe3914, 0x54967e5294b6c428],
            ),
            (
                Species::Cat,
                BehaviorState::Falling,
                &[0xe78ab4ac5589c1df, 0xa03bdc58283752c2],
            ),
            (
                Species::Dog,
                BehaviorState::Idle,
                &[0x584a692a8b63c51c, 0xe35dbdf6551678e7],
            ),
            (
                Species::Dog,
                BehaviorState::Walk,
                &[
                    0x6bcf56b9a37206dc,
                    0x836fe8892c9f439b,
                    0x54cbeef15b01d201,
                    0x76387a65ab6fbe0f,
                ],
            ),
            (
                Species::Dog,
                BehaviorState::Sit,
                &[0xf6b0e8ea7dec634a, 0x2103ebd75c7655a1],
            ),
            (
                Species::Dog,
                BehaviorState::Dragged,
                &[0x4b5e526bc2c7d95b, 0x0d3867f979eb0b97],
            ),
            (
                Species::Dog,
                BehaviorState::Falling,
                &[0x383ea23deaf8e1de, 0x6740e477bbb41047],
            ),
            (
                Species::Cow,
                BehaviorState::Idle,
                &[0xeda658b61c55ab00, 0x6e427d10bd086770],
            ),
            (
                Species::Cow,
                BehaviorState::Walk,
                &[
                    0x6009596048f3fa38,
                    0x8ae2f8dbf2d6b90d,
                    0xf315c87a70a69cd4,
                    0xefe4f56bad8231a5,
                ],
            ),
            (
                Species::Cow,
                BehaviorState::Sit,
                &[0x62769bb8dd758eb6, 0x7e2b4b2f36bcc0c6],
            ),
            (
                Species::Cow,
                BehaviorState::Dragged,
                &[0xd05592c59be0c7b9, 0x23dc0d01b1639cb9],
            ),
            (
                Species::Cow,
                BehaviorState::Falling,
                &[0xe1b40fdfa304e713, 0x0d833bda0093ff3e],
            ),
            (
                Species::Horse,
                BehaviorState::Idle,
                &[0xab21615f872e1ad9, 0x04520f3555521f90],
            ),
            (
                Species::Horse,
                BehaviorState::Walk,
                &[
                    0x6c0ea78f5f072fb7,
                    0xbd25a65a1c5f1f61,
                    0x5d95f28a3733340d,
                    0x3982bc97dd23f527,
                ],
            ),
            (
                Species::Horse,
                BehaviorState::Sit,
                &[0x252774b29dddfea8, 0xdae5a29ade9bee89],
            ),
            (
                Species::Horse,
                BehaviorState::Dragged,
                &[0x581853a9ec39a186, 0xf96783eab6c396e6],
            ),
            (
                Species::Horse,
                BehaviorState::Falling,
                &[0xfaa71de595df95c7, 0x8dd565402f145ba1],
            ),
            (
                Species::Chicken,
                BehaviorState::Idle,
                &[0xc94994ef05f9a12d, 0x14d62cfe7c3df0c6],
            ),
            (
                Species::Chicken,
                BehaviorState::Walk,
                &[
                    0xbe8f0d5c49aab040,
                    0x2557fc3026dceb04,
                    0x68cf4b602e799ab9,
                    0xea1d3354251585d5,
                ],
            ),
            (
                Species::Chicken,
                BehaviorState::Sit,
                &[0xd8b70cea39662471, 0x09ba559b0344d85a],
            ),
            (
                Species::Chicken,
                BehaviorState::Dragged,
                &[0xd84d1ce1e34dfbf3, 0x4cea3b31efd3bb66],
            ),
            (
                Species::Chicken,
                BehaviorState::Falling,
                &[0x6441f0ab250ae5f6, 0x2d66680f02678917],
            ),
        ];
        for (species, state, hashes) in expected {
            let frames = frames_for(*species, *state);
            assert_eq!(frames.len(), hashes.len(), "{species:?} {state:?} frames");
            for (index, (frame, expected_hash)) in frames.iter().zip(hashes.iter()).enumerate() {
                assert_eq!(
                    fnv1a(frame),
                    *expected_hash,
                    "{species:?} {state:?} frame {index} changed"
                );
            }
        }
    }

    /// Frames for the animal actions that replaced Sleep (T14). Dog, cow,
    /// horse and chicken no longer draw Sleep frames; every other animal
    /// frame is still pinned by `animal_frames_match_pre_change_hashes`.
    #[test]
    fn replacement_animal_action_frames_match_hashes() {
        let expected: &[(Species, BehaviorState, &[u64])] = &[
            (
                Species::Dog,
                BehaviorState::Bark,
                &[
                    0xe4492d630781f9bb,
                    0xb7e2bc3e28c68c32,
                    0x3767162e5fea38fc,
                    0x2f649ffa2fa78cc9,
                    0x8e2a9be17a1439d7,
                ],
            ),
            (
                Species::Cow,
                BehaviorState::Graze,
                &[
                    0x7ab0e7882eb6e0cd,
                    0x7f830d7ff4c744e6,
                    0x9ecbce037940880d,
                    0x81a5377c2c95fde3,
                    0x54965cc546fe7112,
                ],
            ),
            (
                Species::Horse,
                BehaviorState::Graze,
                &[
                    0x033ad4d60e61ab4b,
                    0xff4becac862cb238,
                    0x0e0aad520f41a5cc,
                    0x17b54d000dd74873,
                    0xee971a05eadf3e15,
                ],
            ),
            (
                Species::Chicken,
                BehaviorState::PeckCorn,
                &[
                    0x0ec2744ba24b1159,
                    0x5efe8a5ac836c98d,
                    0x69a18041fe9963b6,
                    0xa65305ea1db2aaa0,
                    0xbfdd58f1f80db19f,
                ],
            ),
        ];
        for (species, state, hashes) in expected {
            let frames = frames_for(*species, *state);
            assert_eq!(frames.len(), hashes.len(), "{species:?} {state:?} frames");
            for (index, (frame, expected_hash)) in frames.iter().zip(hashes.iter()).enumerate() {
                assert_eq!(
                    fnv1a(frame),
                    *expected_hash,
                    "{species:?} {state:?} frame {index} changed"
                );
            }
        }
        for species in [Species::Dog, Species::Cow, Species::Horse, Species::Chicken] {
            assert!(
                frames_for(species, BehaviorState::Sleep).is_empty(),
                "{species:?} no longer has Sleep frames"
            );
        }
    }

    #[test]
    fn per_species_canvas_size_and_scale() {
        for species in Species::ALL {
            let (width, height) = species.canvas_size();
            let scale = species.scale();
            match species {
                Species::Cat | Species::Dog | Species::Cow | Species::Horse | Species::Chicken => {
                    assert_eq!((width, height, scale), (32, 32, 3), "{species:?}");
                }
                Species::Luffy
                | Species::Zoro
                | Species::Sanji
                | Species::Tomoe
                | Species::Law
                | Species::Messi
                | Species::Cristiano
                | Species::Leclerc
                | Species::Duck
                | Species::Ace
                | Species::Spiderman
                | Species::Arbolito
                | Species::Asta => {
                    assert_eq!((width, height, scale), (64, 64, 2), "{species:?}");
                }
            }
        }
    }

    fn character_species() -> [Species; 11] {
        [
            Species::Luffy,
            Species::Zoro,
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
            Species::Ace,
            Species::Spiderman,
            Species::Asta,
        ]
    }

    #[test]
    fn characters_never_sit_or_sleep() {
        for species in character_species() {
            let states = species.states();
            assert!(!states.contains(&BehaviorState::Sit));
            assert!(!states.contains(&BehaviorState::Sleep));
            assert!(frames_for(species, BehaviorState::Sit).is_empty());
            assert!(frames_for(species, BehaviorState::Sleep).is_empty());
        }
        for (species, action) in [
            (Species::Cat, BehaviorState::Sleep),
            (Species::Dog, BehaviorState::Bark),
            (Species::Cow, BehaviorState::Graze),
            (Species::Horse, BehaviorState::Graze),
            (Species::Chicken, BehaviorState::PeckCorn),
        ] {
            let states = species.states();
            for state in [
                BehaviorState::Idle,
                BehaviorState::Walk,
                BehaviorState::Sit,
                action,
                BehaviorState::Dragged,
                BehaviorState::Falling,
            ] {
                assert!(states.contains(&state), "{species:?} keeps {state:?}");
            }
            assert_eq!(states.len(), 6, "{species:?} keeps the six animal states");
        }
    }

    #[test]
    fn animals_replace_sleep_with_their_own_action_frames() {
        assert_eq!(
            frames_for(Species::Cat, BehaviorState::Sleep).len(),
            2,
            "cat keeps its Sleep frames"
        );
        for (species, action) in [
            (Species::Dog, BehaviorState::Bark),
            (Species::Cow, BehaviorState::Graze),
            (Species::Horse, BehaviorState::Graze),
            (Species::Chicken, BehaviorState::PeckCorn),
        ] {
            assert!(
                frames_for(species, BehaviorState::Sleep).is_empty(),
                "{species:?} must not draw Sleep frames"
            );
            let frames = frames_for(species, action);
            assert!(
                (3..=6).contains(&frames.len()),
                "{species:?} {action:?} needs 3-6 frames, got {}",
                frames.len()
            );
            assert!(
                frames
                    .iter()
                    .all(|frame| frame.width() >= 32 && frame.height() >= 32),
                "{species:?} {action:?} keeps the 32x32 base canvas"
            );
        }
    }

    #[test]
    fn character_action_states_have_characteristic_frames() {
        let expected = [
            (Species::Luffy, BehaviorState::EatMeat),
            (Species::Luffy, BehaviorState::GomuPistol),
            (Species::Luffy, BehaviorState::Laugh),
            (Species::Luffy, BehaviorState::JumpForJoy),
            (Species::Zoro, BehaviorState::SwordTraining),
            (Species::Zoro, BehaviorState::Lost),
            (Species::Zoro, BehaviorState::Meditate),
            (Species::Zoro, BehaviorState::DrinkSake),
            (Species::Sanji, BehaviorState::DiableJambe),
            (Species::Sanji, BehaviorState::Cooking),
            (Species::Sanji, BehaviorState::LoveStruck),
            (Species::Tomoe, BehaviorState::FoxFire),
            (Species::Tomoe, BehaviorState::SweepShrine),
            (Species::Tomoe, BehaviorState::Pout),
            (Species::Law, BehaviorState::Room),
            (Species::Law, BehaviorState::Shambles),
            (Species::Law, BehaviorState::LeanOnSword),
            (Species::Messi, BehaviorState::Shot),
            (Species::Messi, BehaviorState::Celebrate),
            (Species::Cristiano, BehaviorState::FreeKickStance),
            (Species::Cristiano, BehaviorState::Shot),
            (Species::Cristiano, BehaviorState::Siuuu),
            (Species::Leclerc, BehaviorState::Drive),
            (Species::Leclerc, BehaviorState::Celebrate),
            (Species::Ace, BehaviorState::Hiken),
            (Species::Ace, BehaviorState::MeraMera),
            (Species::Ace, BehaviorState::HatBow),
            (Species::Spiderman, BehaviorState::Pose),
            (Species::Spiderman, BehaviorState::WebShoot),
            (Species::Spiderman, BehaviorState::ClimbWall),
            (Species::Spiderman, BehaviorState::WebSwing),
            (Species::Spiderman, BehaviorState::HangUpsideDown),
        ];
        for (species, state) in expected {
            assert!(
                species.states().contains(&state),
                "{species:?} must declare {state:?}"
            );
            let frames = frames_for(species, state);
            assert!(
                (3..=10).contains(&frames.len()),
                "{species:?} {state:?} has {} frames",
                frames.len()
            );
        }
        assert!(!Species::Luffy
            .states()
            .contains(&BehaviorState::SwordTraining));
        assert!(!Species::Zoro.states().contains(&BehaviorState::GomuPistol));
    }

    #[test]
    fn every_species_and_owned_state_has_drawable_frames() {
        for species in Species::ALL {
            let (base_w, base_h) = species.canvas_size();
            for state in species.states() {
                let frames = frames_for(species, *state);
                assert!(!frames.is_empty(), "{species:?} needs frames for {state:?}");
                for frame in &frames {
                    assert!(frame.width() >= base_w, "{species:?} {state:?} width");
                    let short_vehicle =
                        species == Species::Leclerc && *state == BehaviorState::Drive;
                    let min_height = if short_vehicle { 48 } else { base_h };
                    assert!(frame.height() >= min_height, "{species:?} {state:?} height");
                    let opaque = frame.pixels.iter().filter(|p| p.a == 255).count();
                    assert!(
                        opaque >= 100,
                        "{species:?} {state:?} has only {opaque} opaque pixels"
                    );
                    assert!(
                        frame.pixels.iter().any(|p| p.a == 0),
                        "{species:?} {state:?} must have a transparent background"
                    );
                    for (x, y) in [
                        (0, 0),
                        (frame.width() - 1, 0),
                        (0, frame.height() - 1),
                        (frame.width() - 1, frame.height() - 1),
                    ] {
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
            assert!(frames_for(species, BehaviorState::Idle).len() >= 2);
            if species == Species::Duck {
                assert!(frames_for(species, BehaviorState::Walk).is_empty());
                assert!(frames_for(species, BehaviorState::Falling).is_empty());
            } else if species == Species::Arbolito {
                assert!(frames_for(species, BehaviorState::Walk).is_empty());
                assert!(frames_for(species, BehaviorState::Falling).len() >= 2);
            } else {
                assert_eq!(frames_for(species, BehaviorState::Walk).len(), 4);
                assert!(frames_for(species, BehaviorState::Falling).len() >= 2);
            }
            assert!(frames_for(species, BehaviorState::Dragged).len() >= 2);
            let states = species.states();
            if states.contains(&BehaviorState::Sit) {
                assert_eq!(frames_for(species, BehaviorState::Sit).len(), 2);
            }
            if states.contains(&BehaviorState::Sleep) {
                assert_eq!(frames_for(species, BehaviorState::Sleep).len(), 2);
            }
            for state in states {
                if matches!(
                    state,
                    BehaviorState::Idle
                        | BehaviorState::Walk
                        | BehaviorState::Sit
                        | BehaviorState::Sleep
                        | BehaviorState::Dragged
                        | BehaviorState::Falling
                ) {
                    continue;
                }
                let count = frames_for(species, *state).len();
                assert!(
                    (3..=10).contains(&count),
                    "{species:?} {state:?} has {count}"
                );
            }
        }
    }

    #[test]
    fn every_species_animates_in_every_owned_state() {
        for species in Species::ALL {
            for state in species.states() {
                let frames = frames_for(species, *state);
                assert!(frames.len() >= 2, "{species:?} {state:?}");
                for (index, pair) in frames.windows(2).enumerate() {
                    assert_ne!(
                        pair[0],
                        pair[1],
                        "{species:?} {state:?} frames {index} and {} identical",
                        index + 1
                    );
                }
                for first in 0..frames.len() {
                    for second in (first + 1)..frames.len() {
                        assert_ne!(
                            frames[first], frames[second],
                            "{species:?} {state:?} frames {first} and {second} duplicate"
                        );
                    }
                }
                if *state == BehaviorState::Walk {
                    assert_ne!(frames[0], frames[2], "opposite steps");
                }
            }
        }
    }

    #[test]
    fn grounded_character_frames_keep_feet_on_bottom_row() {
        for species in character_species() {
            for state in species.states() {
                if matches!(
                    state,
                    BehaviorState::JumpForJoy
                        | BehaviorState::Siuuu
                        | BehaviorState::Shambles
                        | BehaviorState::Dragged
                        | BehaviorState::Falling
                        // Spiderman's wall/swing/hang frames attach to the wall
                        // side or the web line at the top edge, not the floor.
                        | BehaviorState::ClimbWall
                        | BehaviorState::WebSwing
                        | BehaviorState::HangUpsideDown
                ) {
                    continue;
                }
                for (index, frame) in frames_for(species, *state).iter().enumerate() {
                    let row = frame.height() - 1;
                    let opaque_on_floor = (0..frame.width()).any(|x| frame.pixel(x, row).a == 255);
                    assert!(
                        opaque_on_floor,
                        "{species:?} {state:?} frame {index} floats above the floor"
                    );
                }
            }
            for airborne in [BehaviorState::JumpForJoy, BehaviorState::Siuuu] {
                let jump = frames_for(species, airborne);
                if jump.is_empty() {
                    continue;
                }
                for frame in [&jump[0], &jump[jump.len() - 1]] {
                    let row = frame.height() - 1;
                    assert!(
                        (0..frame.width()).any(|x| frame.pixel(x, row).a == 255),
                        "{species:?} {airborne:?} starts and ends anchored on the floor"
                    );
                }
            }
        }
    }

    #[test]
    fn leclerc_drive_frames_are_wide_with_wheels_on_the_bottom_row() {
        let frames = frames_for(Species::Leclerc, BehaviorState::Drive);
        assert!(
            (3..=10).contains(&frames.len()),
            "Drive frames: {}",
            frames.len()
        );
        assert_eq!(Species::Leclerc.canvas_size(), (64, 64));
        let scale = Species::Leclerc.scale() as i32;
        for (index, frame) in frames.iter().enumerate() {
            assert!(
                frame.width() >= 112,
                "Leclerc Drive frame {index} must be wide, got {}",
                frame.width()
            );
            assert!(
                frame.height() >= 48,
                "Leclerc Drive frame {index} must be at least 48 tall, got {}",
                frame.height()
            );
            let row = frame.height() - 1;
            assert!(
                (0..frame.width()).any(|x| frame.pixel(x, row).a == 255),
                "Leclerc Drive frame {index} wheels must touch the bottom row"
            );
            for facing_left in [false, true] {
                let (ox, oy) = frame_origin(
                    Species::Leclerc,
                    500,
                    300,
                    frame.width() * scale as u32,
                    frame.height() * scale as u32,
                    facing_left,
                );
                let feet_row = oy + (frame.height() * scale as u32) as i32;
                assert_eq!(
                    feet_row,
                    300 + 64 * scale,
                    "Drive frame {index} wheels must sit on the pet box floor"
                );
                assert!(
                    ox <= 500 && ox + (frame.width() * scale as u32) as i32 >= 500,
                    "wide Drive frame covers the pet box"
                );
            }
            for (x, y) in [
                (0, 0),
                (frame.width() - 1, 0),
                (0, frame.height() - 1),
                (frame.width() - 1, frame.height() - 1),
            ] {
                assert_eq!(
                    frame.pixel(x, y).a,
                    0,
                    "Leclerc Drive frame {index} corner ({x},{y}) must be transparent"
                );
            }
        }
    }

    #[test]
    fn frame_origin_keeps_feet_anchored_for_wide_and_tall_frames() {
        for species in Species::ALL {
            let scale = species.scale() as i32;
            let (base_w, base_h) = species.canvas_size();
            let base_w_px = base_w as i32 * scale;
            let base_h_px = base_h as i32 * scale;
            for facing_left in [false, true] {
                let mut anchored: Option<(i32, i32)> = None;
                for (frame_w, frame_h) in [
                    (base_w, base_h),
                    (base_w * 2, base_h),
                    (base_w * 3, base_h),
                    (base_w, base_h + 16),
                    (base_w * 2, base_h + 16),
                ] {
                    let frame_w_px = frame_w as i32 * scale;
                    let frame_h_px = frame_h as i32 * scale;
                    let (ox, oy) = frame_origin(
                        species,
                        400,
                        300,
                        frame_w_px as u32,
                        frame_h_px as u32,
                        facing_left,
                    );
                    let anchor_x = if facing_left {
                        frame_w_px - base_w_px / 2
                    } else {
                        base_w_px / 2
                    };
                    let feet = (ox + anchor_x, oy + frame_h_px);
                    match anchored {
                        None => anchored = Some(feet),
                        Some(previous) => assert_eq!(
                            feet, previous,
                            "{species:?} facing_left={facing_left} frame {frame_w}x{frame_h} moved the feet"
                        ),
                    }
                }
                assert_eq!(
                    anchored,
                    Some((400 + base_w_px / 2, 300 + base_h_px)),
                    "{species:?} facing_left={facing_left} feet must stay on the pet box floor"
                );
            }
            // Base-canvas frames sit exactly on the pet box, so animals render
            // at the same window position as before per-species resolutions.
            for facing_left in [false, true] {
                assert_eq!(
                    frame_origin(
                        species,
                        400,
                        300,
                        base_w * species.scale(),
                        base_h * species.scale(),
                        facing_left
                    ),
                    (400, 300),
                    "{species:?} base frame origin"
                );
            }
        }
    }

    #[test]
    fn gomu_pistol_stretches_longer_with_a_hold_at_full_extension() {
        let frames = frames_for(Species::Luffy, BehaviorState::GomuPistol);
        assert!(
            frames.len() >= 8,
            "GomuPistol needs a longer sequence, got {} frames",
            frames.len()
        );
        let max_width = frames.iter().map(|frame| frame.width()).max().unwrap();
        assert!(
            max_width >= 180,
            "stretch must reach further, widest frame is {max_width}"
        );
        let hold_frames = frames
            .iter()
            .filter(|frame| frame.width() == max_width)
            .count();
        assert!(
            hold_frames >= 2,
            "there must be a visible hold at full extension, got {hold_frames} widest frames"
        );
    }

    #[test]
    fn gomu_pistol_wide_frame_hit_tests_only_opaque_pixels() {
        let frames = frames_for(Species::Luffy, BehaviorState::GomuPistol);
        let widest = frames
            .iter()
            .max_by_key(|frame| frame.width())
            .expect("gomu pistol frames");
        assert!(
            widest.width() > 64 * 2,
            "arm must stretch beyond the base canvas, got {}",
            widest.width()
        );
        assert_eq!(widest.height(), 64, "arm stretches sideways, feet anchored");
        let scale = Species::Luffy.scale();
        let image = widest.render_premultiplied_bgra(scale);
        let alpha = |x: u32, y: u32| image.bgra[((y * image.width + x) * 4 + 3) as usize];

        // Torso center is opaque.
        assert_eq!(alpha(32 * scale, 40 * scale), 255, "torso must be opaque");
        // The arm reaches well beyond the base canvas along the punch row.
        let row = 38 * scale;
        let mut rightmost_opaque = 0;
        for x in 0..image.width {
            if alpha(x, row) == 255 {
                rightmost_opaque = x;
            }
        }
        assert!(
            rightmost_opaque > 64 * scale,
            "arm/fist must extend beyond the base canvas, rightmost opaque {rightmost_opaque}"
        );
        // Everything past the fist and above the arm stays fully transparent
        // so clicks pass through to the windows below.
        assert!(
            rightmost_opaque + 1 >= image.width || alpha(rightmost_opaque + 1, row) == 0,
            "pixels past the fist must be transparent"
        );
        assert_eq!(alpha(image.width - 1, 0), 0);
        assert_eq!(alpha((64 + 4) * scale, 2 * scale), 0);
        assert_eq!(alpha(image.width - 1, image.height - 1), 0);
    }

    /// S13: Zoro's three katanas sit tight against his body. Every hilt and
    /// scabbard pixel must be 4-connected to the torso silhouette without
    /// relying on the shared outline pass, so there is no transparent gap
    /// between the body and the swords in any state.
    #[test]
    fn zoro_katanas_touch_the_body_without_a_transparent_gap() {
        let sword_colors = [
            zoro::HILT_WHITE,
            zoro::HILT_WHITE_SHADE,
            zoro::HILT_BLACK,
            zoro::HILT_BLACK_LIGHT,
            zoro::HILT_RED,
            zoro::HILT_RED_LIGHT,
            zoro::SWORD_DARK,
            zoro::SWORD_LIGHT,
        ];
        for state in Species::Zoro.states() {
            for (index, frame) in frames_for(Species::Zoro, *state).iter().enumerate() {
                let width = frame.width();
                let height = frame.height();
                let solid = |x: u32, y: u32| {
                    let pixel = frame.pixel(x, y);
                    pixel.a != 0 && pixel != OUTLINE
                };
                let mut component = vec![u32::MAX; (width * height) as usize];
                let mut sizes: Vec<u32> = Vec::new();
                for y in 0..height {
                    for x in 0..width {
                        let start = (y * width + x) as usize;
                        if !solid(x, y) || component[start] != u32::MAX {
                            continue;
                        }
                        let id = sizes.len() as u32;
                        component[start] = id;
                        let mut stack = vec![(x, y)];
                        let mut size = 0u32;
                        while let Some((cx, cy)) = stack.pop() {
                            size += 1;
                            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                                let nx = cx as i32 + dx;
                                let ny = cy as i32 + dy;
                                if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                                    continue;
                                }
                                let (nx, ny) = (nx as u32, ny as u32);
                                let idx = (ny * width + nx) as usize;
                                if component[idx] == u32::MAX && solid(nx, ny) {
                                    component[idx] = id;
                                    stack.push((nx, ny));
                                }
                            }
                        }
                        sizes.push(size);
                    }
                }
                let body = sizes
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, &size)| size)
                    .map(|(id, _)| id as u32)
                    .expect("body component");
                let mut checked = 0;
                for y in 0..height {
                    for x in 0..width {
                        let pixel = frame.pixel(x, y);
                        if sword_colors.contains(&pixel) {
                            assert_eq!(
                                component[(y * width + x) as usize], body,
                                "Zoro {state:?} frame {index}: sword pixel at ({x},{y}) is detached from the body"
                            );
                            checked += 1;
                        }
                    }
                }
                assert!(
                    checked >= 20,
                    "Zoro {state:?} frame {index} needs visible sword pixels, got {checked}"
                );
            }
        }
    }

    /// S17: in the chicken Sit frames the head sits joined to the body by a
    /// short neck of body-coloured pixels, so the whole silhouette stays a
    /// single non-outline component (no dark outline seam between head and
    /// body).
    #[test]
    fn chicken_sit_head_is_connected_to_the_body_without_an_outline_seam() {
        let frames = frames_for(Species::Chicken, BehaviorState::Sit);
        assert_eq!(frames.len(), 2);
        for (index, frame) in frames.iter().enumerate() {
            let width = frame.width();
            let height = frame.height();
            let solid = |x: u32, y: u32| {
                let pixel = frame.pixel(x, y);
                pixel.a != 0 && pixel != OUTLINE
            };
            // The topmost solid pixel of the sprite belongs to the comb, so
            // flooding from it reaches the head first.
            let (start_x, start_y) = (0..height)
                .find_map(|y| (0..width).find(|&x| solid(x, y)).map(|x| (x, y)))
                .expect("chicken Sit frame needs opaque pixels");
            let mut seen = vec![false; (width * height) as usize];
            seen[(start_y * width + start_x) as usize] = true;
            let mut stack = vec![(start_x, start_y)];
            while let Some((x, y)) = stack.pop() {
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                        continue;
                    }
                    let (nx, ny) = (nx as u32, ny as u32);
                    let slot = &mut seen[(ny * width + nx) as usize];
                    if *slot || !solid(nx, ny) {
                        continue;
                    }
                    *slot = true;
                    stack.push((nx, ny));
                }
            }
            for y in 0..height {
                for x in 0..width {
                    if solid(x, y) {
                        assert!(
                            seen[(y * width + x) as usize],
                            "chicken Sit frame {index}: solid pixel at ({x},{y}) is not connected to the head"
                        );
                    }
                }
            }
        }
    }

    /// S19: in the dog Dragged and Falling frames the tail and the hanging
    /// back leg grow out of the body, so the whole silhouette stays a single
    /// 4-connected non-outline component (no dark outline seam or gap between
    /// tail, legs and body).
    #[test]
    fn dog_dragged_and_falling_frames_are_one_connected_silhouette() {
        for state in [BehaviorState::Dragged, BehaviorState::Falling] {
            let frames = frames_for(Species::Dog, state);
            assert_eq!(frames.len(), 2, "dog {state:?} frames");
            for (index, frame) in frames.iter().enumerate() {
                let width = frame.width();
                let height = frame.height();
                let solid = |x: u32, y: u32| {
                    let pixel = frame.pixel(x, y);
                    pixel.a != 0 && pixel != OUTLINE
                };
                // The topmost solid pixel of the sprite belongs to the head,
                // so flooding from it reaches the body first.
                let (start_x, start_y) = (0..height)
                    .find_map(|y| (0..width).find(|&x| solid(x, y)).map(|x| (x, y)))
                    .expect("dog frame needs opaque pixels");
                let mut seen = vec![false; (width * height) as usize];
                seen[(start_y * width + start_x) as usize] = true;
                let mut stack = vec![(start_x, start_y)];
                while let Some((x, y)) = stack.pop() {
                    for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                            continue;
                        }
                        let (nx, ny) = (nx as u32, ny as u32);
                        let slot = &mut seen[(ny * width + nx) as usize];
                        if *slot || !solid(nx, ny) {
                            continue;
                        }
                        *slot = true;
                        stack.push((nx, ny));
                    }
                }
                for y in 0..height {
                    for x in 0..width {
                        if solid(x, y) {
                            assert!(
                                seen[(y * width + x) as usize],
                                "dog {state:?} frame {index}: solid pixel at ({x},{y}) is not connected to the body"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn pixel_font_covers_speech_bubble_text() {
        for ch in "Shishishi?.¡Guau!ROOMHmpIUCPTYcegnortqé¿…AENQÉ¡Cuac!CONTAMEPASOAGUA".chars()
        {
            assert!(text::supports(ch), "missing glyph for {ch:?}");
        }
        assert!(text::supports(' '), "space must advance the cursor");
        assert_eq!(text::text_width("Shishishi"), 35);
        assert!(text::text_width("?") > 0);
        assert_eq!(text::text_width("¡Guau!"), 23);
        for text in [
            "ROOM",
            "¡Hmph!",
            "¡SIUUU!",
            "¡Cuac!",
            "CONTAME…",
            "¿Y ESO POR QUÉ?",
            "PASO A PASO",
            "TOMATE UN AGUA",
        ] {
            assert!(text.chars().all(text::supports), "missing glyph in {text}");
            assert!(text::text_width(text) > 0);
        }
    }

    /// Generic layer check for every species and state: any speech bubble
    /// that a sprite carries must relocate to the mirrored box but keep its
    /// pixels left-to-right, and any details layer must keep its offsets from
    /// the face anchor.
    #[test]
    fn overlays_and_details_survive_flip_for_every_species() {
        for species in Species::ALL {
            for state in species.states() {
                for (index, frame) in frames_for(species, *state).iter().enumerate() {
                    let width = frame.width();
                    let height = frame.height();
                    let flipped = frame.flip_horizontal();
                    if let Some(overlay) = &frame.overlay {
                        let mut min_x = width;
                        let mut max_x = 0u32;
                        for y in 0..height {
                            for x in 0..width {
                                if overlay[(y * width + x) as usize].a != 0 {
                                    min_x = min_x.min(x);
                                    max_x = max_x.max(x);
                                }
                            }
                        }
                        assert!(
                            min_x <= max_x,
                            "{species:?} {state:?} frame {index} has an empty overlay"
                        );
                        let flipped_overlay = flipped
                            .overlay
                            .as_ref()
                            .expect("flipped frame keeps the overlay");
                        for y in 0..height {
                            for x in 0..width {
                                let source = overlay[(y * width + x) as usize];
                                let target_x = width - 1 - max_x + (x.saturating_sub(min_x));
                                let expected = if x >= min_x && x <= max_x {
                                    source
                                } else {
                                    Rgba::transparent()
                                };
                                if x >= min_x && x <= max_x {
                                    assert_eq!(
                                        flipped_overlay[(y * width + target_x) as usize],
                                        expected,
                                        "{species:?} {state:?} frame {index} overlay pixel ({x},{y}) must not mirror"
                                    );
                                } else {
                                    assert_eq!(source, Rgba::transparent());
                                }
                            }
                        }
                    }
                    if let Some(details) = &frame.details {
                        let anchor = details.anchor_x;
                        let flipped_details = flipped.details.as_ref().expect("details kept");
                        let flipped_anchor = flipped_details.anchor_x;
                        assert_eq!(flipped_anchor, width as i32 - 1 - anchor);
                        let collect = |layer: &DetailLayer, layer_anchor: i32| {
                            let mut pixels = Vec::new();
                            for y in 0..height {
                                for x in 0..width {
                                    let pixel = layer.pixels[(y * width + x) as usize];
                                    if pixel.a != 0 {
                                        pixels.push((x as i32 - layer_anchor, y, pixel));
                                    }
                                }
                            }
                            pixels.sort_by_key(|&(dx, y, p)| (dx, y, (p.r, p.g, p.b, p.a)));
                            pixels
                        };
                        assert_eq!(
                            collect(flipped_details, flipped_anchor),
                            collect(details, anchor),
                            "{species:?} {state:?} frame {index} details must keep their offsets from the face centre"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn new_character_bubble_states_carry_an_unmirrored_overlay() {
        for (species, state) in [
            (Species::Tomoe, BehaviorState::Pout),
            (Species::Law, BehaviorState::Room),
            (Species::Cristiano, BehaviorState::Siuuu),
            (Species::Duck, BehaviorState::Squash),
            (Species::Duck, BehaviorState::Quack),
            (Species::Duck, BehaviorState::DuckThink),
        ] {
            let frames = frames_for(species, state);
            assert!(!frames.is_empty(), "{species:?} {state:?} needs frames");
            assert!(
                frames.iter().all(Sprite::has_overlay),
                "{species:?} {state:?} draws its speech bubble on the overlay layer"
            );
        }
    }

    fn assert_bubble_not_mirrored(
        species: Species,
        state: BehaviorState,
        bubble_rows: std::ops::Range<u32>,
    ) {
        let frames = frames_for(species, state);
        assert!(!frames.is_empty(), "{species:?} {state:?} needs frames");
        for (index, frame) in frames.iter().enumerate() {
            let width = frame.width();
            let facing_left = frame.flip_horizontal();
            // Opaque bubble pixels live in the top rows, above the character.
            let mut min_x = width;
            let mut max_x = 0u32;
            let mut has_bubble = false;
            for y in bubble_rows.clone() {
                for x in 0..width {
                    if frame.pixel(x, y).a != 0 {
                        has_bubble = true;
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                    }
                }
            }
            assert!(
                has_bubble,
                "{species:?} {state:?} frame {index} has no bubble"
            );
            let flipped_min_x = (0..width)
                .find(|&x| bubble_rows.clone().any(|y| facing_left.pixel(x, y).a != 0))
                .expect("flipped bubble min x");
            let flipped_max_x = (0..width)
                .rev()
                .find(|&x| bubble_rows.clone().any(|y| facing_left.pixel(x, y).a != 0))
                .expect("flipped bubble max x");
            assert_eq!(
                flipped_min_x,
                width - 1 - max_x,
                "{species:?} {state:?} frame {index} bubble must move to the mirrored position"
            );
            assert_eq!(
                flipped_max_x,
                width - 1 - min_x,
                "{species:?} {state:?} frame {index} bubble box must mirror"
            );
            // Unmirrored content: the bubble (shell, tail and glyphs) keeps its
            // left-to-right pixels, only relocated inside the mirrored box.
            for y in bubble_rows.clone() {
                for x in min_x..=max_x {
                    let expected = frame.pixel(x, y);
                    let tx = flipped_min_x + (x - min_x);
                    assert_eq!(
                        facing_left.pixel(tx, y),
                        expected,
                        "{species:?} {state:?} frame {index} bubble pixel ({x},{y}) must not be mirrored"
                    );
                }
            }
            // Rendered facing-left image (what the pet window shows) must
            // carry the same unmirrored bubble pixels at the mirrored box.
            let scale = species.scale();
            let right_image = frame.render_premultiplied_bgra(scale);
            let left_image = facing_left.render_premultiplied_bgra(scale);
            for y in bubble_rows.clone() {
                for x in min_x..=max_x {
                    let tx = flipped_min_x + (x - min_x);
                    let right_offset = (((y * scale) * right_image.width + x * scale) * 4) as usize;
                    let left_offset = (((y * scale) * left_image.width + tx * scale) * 4) as usize;
                    assert_eq!(
                        &left_image.bgra[left_offset..left_offset + 4],
                        &right_image.bgra[right_offset..right_offset + 4],
                        "{species:?} {state:?} frame {index} facing-left rendered bubble pixel ({x},{y})"
                    );
                }
            }
            // The character art below the bubble is still mirrored normally.
            for y in bubble_rows.end..frame.height() {
                for x in 0..width {
                    if facing_left.detail_pixel(x, y).a != 0
                        || frame.detail_pixel(width - 1 - x, y).a != 0
                    {
                        // Asymmetric face details keep their anatomical side.
                        continue;
                    }
                    assert_eq!(
                        facing_left.pixel(x, y),
                        frame.pixel(width - 1 - x, y),
                        "{species:?} {state:?} frame {index} character art at ({x},{y}) must mirror"
                    );
                }
            }
        }
    }

    #[test]
    fn facing_left_keeps_speech_bubble_text_unmirrored() {
        // Luffy's "Shishishi" bubble, Zoro's "?" and Zoro's "..." bubble must
        // never read backwards when the character walks to the left.
        assert_bubble_not_mirrored(Species::Luffy, BehaviorState::Laugh, 0..16);
        assert_bubble_not_mirrored(Species::Zoro, BehaviorState::Lost, 0..24);
        assert_bubble_not_mirrored(Species::Zoro, BehaviorState::Meditate, 0..24);
        assert_bubble_not_mirrored(Species::Dog, BehaviorState::Bark, 0..18);
        assert_bubble_not_mirrored(Species::Duck, BehaviorState::Quack, 0..46);
        assert_bubble_not_mirrored(Species::Duck, BehaviorState::Squash, 0..46);
        assert_bubble_not_mirrored(Species::Duck, BehaviorState::DuckThink, 0..46);
        assert!(frames_for(Species::Duck, BehaviorState::Quack)[0].has_overlay());
        assert!(frames_for(Species::Luffy, BehaviorState::Laugh)[0].has_overlay());
        assert!(frames_for(Species::Zoro, BehaviorState::Lost)[0].has_overlay());
        assert!(frames_for(Species::Zoro, BehaviorState::Meditate)[0].has_overlay());
        assert!(frames_for(Species::Dog, BehaviorState::Bark)[0].has_overlay());
    }

    fn overlay_bounds(frame: &Sprite) -> (u32, u32, u32, u32) {
        let overlay = frame.overlay.as_ref().expect("overlay layer");
        let mut min_x = frame.width();
        let mut max_x = 0;
        let mut min_y = frame.height();
        let mut max_y = 0;
        let mut any = false;
        for y in 0..frame.height() {
            for x in 0..frame.width() {
                if overlay[(y * frame.width() + x) as usize].a != 0 {
                    any = true;
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }
        assert!(any, "overlay must draw a bubble");
        (min_x, min_y, max_x, max_y)
    }

    fn bottom_row_span(frame: &Sprite, min_x: u32, max_x: u32, y: u32) -> u32 {
        let overlay = frame.overlay.as_ref().expect("overlay layer");
        (min_x..=max_x)
            .filter(|&x| overlay[(y * frame.width() + x) as usize].a != 0)
            .count() as u32
    }

    #[test]
    fn duck_speech_bubbles_have_no_tail() {
        let mut checked = 0;
        for state in [
            BehaviorState::Squash,
            BehaviorState::Quack,
            BehaviorState::DuckThink,
        ] {
            for (index, frame) in frames_for(Species::Duck, state).iter().enumerate() {
                let (min_x, min_y, max_x, max_y) = overlay_bounds(frame);
                let bubble_width = max_x - min_x + 1;
                let bottom_span = bottom_row_span(frame, min_x, max_x, max_y);
                assert!(
                    bottom_span * 2 >= bubble_width,
                    "duck {state:?} frame {index}: bottom row at y={max_y} is only {bottom_span}px wide in a {bubble_width}px bubble; a tail hangs below the rounded outline"
                );
                assert_eq!(
                    max_y - min_y + 1,
                    11,
                    "duck {state:?} frame {index} must draw only the rounded bubble body, with no tail rows"
                );
                checked += 1;
            }
        }
        for text in [
            "TOMATE UN AGUA",
            "MIRÁ LEJOS 20 S",
            "AGUA + ESTIRATE + VISTA + POSTURA",
        ] {
            for (index, frame) in duck_reminder_frames(text).iter().enumerate() {
                let (min_x, min_y, max_x, max_y) = overlay_bounds(frame);
                let bubble_width = max_x - min_x + 1;
                let bottom_span = bottom_row_span(frame, min_x, max_x, max_y);
                assert!(
                    bottom_span * 2 >= bubble_width,
                    "duck reminder {text:?} frame {index}: bottom row at y={max_y} is only {bottom_span}px wide in a {bubble_width}px bubble; a tail hangs below the rounded outline"
                );
                assert_eq!(
                    max_y - min_y + 1,
                    11,
                    "duck reminder {text:?} frame {index} must draw only the rounded bubble body, with no tail rows"
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "no duck bubble frames were checked");
    }

    #[test]
    fn non_duck_speech_bubbles_keep_their_tail() {
        for (species, state) in [
            (Species::Luffy, BehaviorState::Laugh),
            (Species::Zoro, BehaviorState::Lost),
            (Species::Zoro, BehaviorState::Meditate),
            (Species::Dog, BehaviorState::Bark),
            (Species::Tomoe, BehaviorState::Pout),
            (Species::Law, BehaviorState::Room),
            (Species::Cristiano, BehaviorState::Siuuu),
        ] {
            for (index, frame) in frames_for(species, state).iter().enumerate() {
                let (min_x, min_y, max_x, max_y) = overlay_bounds(frame);
                let bubble_width = max_x - min_x + 1;
                let bottom_span = bottom_row_span(frame, min_x, max_x, max_y);
                assert!(
                    bottom_span * 2 < bubble_width,
                    "{species:?} {state:?} frame {index} must keep its narrow bubble tail below the rounded outline"
                );
                assert_eq!(
                    max_y - min_y + 1,
                    15,
                    "{species:?} {state:?} frame {index} bubble tail must stay unchanged"
                );
            }
        }
    }

    #[test]
    fn laugh_frames_include_legible_shishishi_bubble() {
        let frames = frames_for(Species::Luffy, BehaviorState::Laugh);
        assert!(frames.len() >= 3);
        for (index, frame) in frames.iter().enumerate() {
            assert!(
                frame.height() > 64,
                "laugh frame {index} needs headroom for the bubble"
            );
            let mut white = 0;
            let mut glyph = 0;
            for y in 0..16 {
                for x in 0..frame.width() {
                    let pixel = frame.pixel(x, y);
                    if pixel == HIGHLIGHT {
                        white += 1;
                    }
                    if pixel == EYE {
                        glyph += 1;
                    }
                }
            }
            assert!(white > 150, "frame {index} bubble white pixels: {white}");
            assert!(glyph > 40, "frame {index} glyph pixels: {glyph}");
        }
    }

    #[test]
    fn species_art_differs_between_species_in_shared_states() {
        for state in BehaviorState::ALL {
            for species in Species::ALL {
                if !species.states().contains(&state) {
                    continue;
                }
                for frame in frames_for(species, state) {
                    for other in Species::ALL {
                        if other == species || !other.states().contains(&state) {
                            continue;
                        }
                        for other_frame in frames_for(other, state) {
                            assert_ne!(
                                frame, other_frame,
                                "{species:?} {state:?} must differ from {other:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn cat_walk_has_leg_animation_frames() {
        let frames = frames_for(Species::Cat, BehaviorState::Walk);
        assert_eq!(frames.len(), 4);
        for pair in frames.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
        assert_ne!(frames[0], frames[2]);
    }

    #[test]
    fn cat_sit_and_sleep_have_distinct_art() {
        let idle = frames_for(Species::Cat, BehaviorState::Idle);
        let sit = frames_for(Species::Cat, BehaviorState::Sit);
        let sleep = frames_for(Species::Cat, BehaviorState::Sleep);
        assert!(sit.len() >= 2);
        assert_ne!(sit[0], sit[1]);
        assert!(sleep.len() >= 2);
        assert_ne!(sleep[0], sleep[1]);
        assert_ne!(sit[0], idle[0]);
        assert_ne!(sleep[0], idle[0]);
        assert_ne!(sleep[0], sit[0]);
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

    /// S12: asymmetric details (Zoro's closed scarred eye and left-ear
    /// earrings, Luffy's under-eye scar) stay on the same anatomical side when
    /// the character faces left. They live on a post-flip details layer
    /// anchored to the face centre, so their offsets from the face centre are
    /// identical in both facings.
    #[test]
    fn asymmetric_details_stay_on_the_same_anatomical_side_when_facing_left() {
        for species in [Species::Luffy, Species::Zoro] {
            for state in species.states() {
                for (index, frame) in frames_for(species, *state).iter().enumerate() {
                    let flipped = frame.flip_horizontal();
                    let anchor = frame.detail_anchor().unwrap_or_else(|| {
                        panic!("{species:?} {state:?} frame {index} needs a details layer")
                    });
                    let flipped_anchor = flipped.detail_anchor().expect("flipped details anchor");
                    assert_eq!(
                        flipped_anchor,
                        frame.width() as i32 - 1 - anchor,
                        "{species:?} {state:?} frame {index} details must follow the mirrored face"
                    );
                    let collect = |sprite: &Sprite, sprite_anchor: i32| {
                        let mut pixels = Vec::new();
                        for y in 0..sprite.height() {
                            for x in 0..sprite.width() {
                                let pixel = sprite.detail_pixel(x, y);
                                if pixel.a != 0 {
                                    pixels.push((x as i32 - sprite_anchor, y, pixel));
                                }
                            }
                        }
                        pixels.sort_by_key(|&(dx, y, p)| (dx, y, (p.r, p.g, p.b, p.a)));
                        pixels
                    };
                    let base = collect(frame, anchor);
                    let flipped_details = collect(&flipped, flipped_anchor);
                    assert!(
                        !base.is_empty(),
                        "{species:?} {state:?} frame {index} needs details"
                    );
                    assert_eq!(
                        flipped_details, base,
                        "{species:?} {state:?} frame {index} must keep the details at the same offsets from the face centre"
                    );
                    let scar = if species == Species::Luffy {
                        luffy::SCAR
                    } else {
                        zoro::SCAR
                    };
                    let scar_offsets: Vec<i32> = base
                        .iter()
                        .filter(|&&(_, _, p)| p == scar)
                        .map(|&(dx, _, _)| dx)
                        .collect();
                    assert!(
                        !scar_offsets.is_empty(),
                        "{species:?} {state:?} frame {index} must draw the eye scar"
                    );
                    assert!(
                        scar_offsets.iter().all(|&dx| dx > 0),
                        "{species:?} {state:?} frame {index} scar must stay on the viewer-right (his left) side: {scar_offsets:?}"
                    );
                    if species == Species::Zoro {
                        let earring_offsets: Vec<i32> = base
                            .iter()
                            .filter(|&&(_, _, p)| p == zoro::GOLD || p == zoro::GOLD_DARK)
                            .map(|&(dx, _, _)| dx)
                            .collect();
                        assert!(
                            !earring_offsets.is_empty(),
                            "Zoro {state:?} frame {index} must draw the earrings"
                        );
                        assert!(
                            earring_offsets.iter().all(|&dx| dx > 0),
                            "Zoro {state:?} frame {index} earrings must stay on the viewer-right ear: {earring_offsets:?}"
                        );
                    }
                    // Facing left still mirrors the character art underneath.
                    for y in 0..frame.height() {
                        for x in 0..frame.width() {
                            assert_eq!(
                                flipped.base_pixel(x, y),
                                frame.base_pixel(frame.width() - 1 - x, y),
                                "{species:?} {state:?} frame {index} base art at ({x},{y}) must mirror"
                            );
                        }
                    }
                    assert_eq!(
                        flipped.flip_horizontal(),
                        *frame,
                        "{species:?} {state:?} frame {index} must flip back cleanly"
                    );
                }
            }
        }
    }

    #[test]
    fn flip_horizontal_mirrors_every_species() {
        for species in Species::ALL {
            if character_species().contains(&species) {
                // Characters may carry a details layer that keeps its
                // anatomical side; the generic layer test below verifies that
                // whatever layers a character draws survive the flip.
                continue;
            }
            let frame = frames_for(species, BehaviorState::Idle).remove(0);
            let flipped = frame.flip_horizontal();
            assert_eq!(
                (flipped.width(), flipped.height()),
                (frame.width(), frame.height())
            );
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
    fn spiderman_web_composite_draws_the_full_line_from_anchor_to_grip() {
        for state in [BehaviorState::WebSwing, BehaviorState::HangUpsideDown] {
            let scale = Species::Spiderman.scale();
            let sprite = frames_for(Species::Spiderman, state)[0].render_premultiplied_bgra(scale);
            let grip_offset = spiderman_web_grip_offset(state, false, 0).expect("web grip");
            let mut image = Image {
                width: 0,
                height: 0,
                bgra: Vec::new(),
            };
            let anchor = (40, 4);
            let sprite_position = (20, 100);
            let grip = (
                sprite_position.0 + grip_offset.0,
                sprite_position.1 + grip_offset.1,
            );
            compose_web_frame(&mut image, 200, 300, &sprite, sprite_position, anchor, grip);
            assert_eq!((image.width, image.height), (200, 300));
            let alpha_at = |x: i32, y: i32| {
                let offset = ((y as u32 * image.width + x as u32) * 4) as usize;
                image.bgra[offset + 3]
            };
            for step in 1..20 {
                let t = step as f64 / 20.0;
                let x = anchor.0 + ((grip.0 - anchor.0) as f64 * t).round() as i32;
                let y = anchor.1 + ((grip.1 - anchor.1) as f64 * t).round() as i32;
                assert_eq!(
                    alpha_at(x, y),
                    255,
                    "{state:?} web line missing at ({x},{y})"
                );
            }
            assert_eq!(
                alpha_at(sprite_position.0 + 64, sprite_position.1 + 64),
                255,
                "{state:?} pet frame must be blitted into the web frame"
            );
            for (x, y) in [(0, 0), (199, 0), (0, 299), (199, 299)] {
                assert_eq!(alpha_at(x, y), 0, "{state:?} corner ({x},{y})");
            }
        }
    }

    #[test]
    fn spiderman_web_grip_mirrors_with_facing_and_web_preview_shows_the_line() {
        for state in [BehaviorState::WebSwing, BehaviorState::HangUpsideDown] {
            let right = spiderman_web_grip_offset(state, false, 0).expect("grip right");
            let left = spiderman_web_grip_offset(state, true, 0).expect("grip left");
            assert!(right.0 > 0 && right.0 < 128, "{state:?} grip inside frame");
            assert_eq!(
                right.0 + left.0,
                128,
                "{state:?} grip mirrors around centre"
            );
            assert_eq!(right.1, left.1);
            for facing_left in [false, true] {
                let preview =
                    spiderman_web_preview(state, 0, facing_left, 28).expect("web preview sprite");
                assert_eq!((preview.width(), preview.height()), (64, 92));
                let silk = (0..preview.height())
                    .flat_map(|y| (0..preview.width()).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        matches!(preview.pixel(x, y), spiderman::SILK | spiderman::SILK_SHADE)
                    })
                    .count();
                assert!(silk >= 30, "{state:?} preview needs the runtime web line");
            }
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
    #[test]
    fn arbolito_species_parses_keyword_aliases_label_canvas_and_states() {
        for raw in ["arbolito", "ARBOLITO", " Arbolito ", "arbol", "ARBOL", "tree", "Tree"] {
            assert_eq!(
                Species::from_keyword(raw),
                Some(Species::Arbolito),
                "keyword {raw:?}"
            );
        }
        assert_eq!(Species::Arbolito.keyword(), "arbolito");
        assert_eq!(Species::Arbolito.label(), "Arbolito");
        assert_eq!(Species::Arbolito.index(), 16);
        assert_eq!(Species::ALL[16], Species::Arbolito);
        assert_eq!(Species::Arbolito.canvas_size(), (64, 64));
        assert_eq!(Species::Arbolito.scale(), 2);
        for state in [
            BehaviorState::Idle,
            BehaviorState::Dragged,
            BehaviorState::Falling,
            BehaviorState::Shake,
        ] {
            assert!(
                Species::Arbolito.states().contains(&state),
                "Arbolito needs {state:?}"
            );
        }
        assert_eq!(Species::Arbolito.states().len(), 4);
        for absent in [
            BehaviorState::Walk,
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::GomuPistol,
            BehaviorState::Quack,
        ] {
            assert!(
                !Species::Arbolito.states().contains(&absent),
                "Arbolito must not own {absent:?}"
            );
        }
    }

    #[test]
    fn existing_species_stay_registered_unchanged() {
        let expected = [
            (Species::Cat, "Gato", "gato"),
            (Species::Dog, "Perro", "perro"),
            (Species::Cow, "Vaca", "vaca"),
            (Species::Horse, "Caballo", "caballo"),
            (Species::Chicken, "Pollo", "pollo"),
            (Species::Luffy, "Luffy", "luffy"),
            (Species::Zoro, "Zoro", "zoro"),
            (Species::Sanji, "Sanji", "sanji"),
            (Species::Tomoe, "Tomoe", "tomoe"),
            (Species::Law, "Law", "law"),
            (Species::Messi, "Messi", "messi"),
            (Species::Cristiano, "Cristiano", "cristiano"),
            (Species::Leclerc, "Leclerc", "leclerc"),
            (Species::Duck, "Pato", "pato"),
            (Species::Ace, "Ace", "ace"),
            (Species::Spiderman, "Spiderman", "spiderman"),
        ];
        assert_eq!(Species::ALL.len(), 18);
        assert_eq!(Species::ALL[16], Species::Arbolito);
        assert_eq!(Species::ALL[17], Species::Asta);
        assert_eq!(Species::Asta.index(), 17);
        assert_eq!(Species::Asta.label(), "Asta");
        assert_eq!(Species::Asta.keyword(), "asta");
        assert_eq!(Species::from_keyword("ASTA"), Some(Species::Asta));
        assert_eq!(Species::Asta.canvas_size(), (64, 64));
        assert_eq!(Species::Asta.scale(), 2);
        for (index, (species, label, keyword)) in expected.into_iter().enumerate() {
            assert_eq!(Species::ALL[index], species);
            assert_eq!(species.index(), index);
            assert_eq!(species.label(), label);
            assert_eq!(species.keyword(), keyword);
            assert_eq!(
                Species::from_keyword(keyword),
                Some(species),
                "{keyword} keeps parsing"
            );
        }
        assert_eq!(Species::Duck.states().len(), 9);
        assert_eq!(Species::Spiderman.states().len(), 9);
        assert_eq!(Species::Ace.states().len(), 7);
        assert_eq!(Species::Asta.states().len(), 7);
        assert_eq!(frames_for(Species::Asta, BehaviorState::Idle).len(), 3);
        assert_eq!(frames_for(Species::Asta, BehaviorState::Walk).len(), 4);
        assert_eq!(frames_for(Species::Cat, BehaviorState::Walk).len(), 4);
        assert_eq!(frames_for(Species::Duck, BehaviorState::Idle).len(), 4);
        assert_eq!(frames_for(Species::Ace, BehaviorState::Idle).len(), 3);
    }

}
