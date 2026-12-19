pub const SPRITE_WIDTH: u32 = 32;
pub const SPRITE_HEIGHT: u32 = 32;
pub const SPRITE_SCALE: u32 = 3;

// T6 draws the other species and adds selection UI (CLI/tray).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Species {
    #[default]
    Cat,
    Dog,
    Cow,
    Horse,
    Chicken,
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
const ORANGE_DARK: Rgba = Rgba::new(217, 127, 46, 255);
const ORANGE_LIGHT: Rgba = Rgba::new(255, 200, 120, 255);
const CREAM: Rgba = Rgba::new(255, 243, 223, 255);
const CREAM_SHADOW: Rgba = Rgba::new(232, 213, 184, 255);
const PINK: Rgba = Rgba::new(255, 157, 176, 255);
const OUTLINE: Rgba = Rgba::new(45, 35, 40, 255);
pub const EYE: Rgba = Rgba::new(28, 28, 36, 255);
const HIGHLIGHT: Rgba = Rgba::new(255, 255, 255, 255);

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

struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<Rgba>,
}

impl Canvas {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Rgba::transparent(); (width * height) as usize],
        }
    }

    fn set(&mut self, x: i32, y: i32, color: Rgba) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        self.pixels[(y as u32 * self.width + x as u32) as usize] = color;
    }

    fn fill_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, color);
            }
        }
    }

    fn fill_ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgba) {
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

    fn fill_triangle_peak(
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

    fn into_sprite(self) -> Sprite {
        Sprite {
            width: self.width,
            height: self.height,
            pixels: self.pixels,
        }
    }
}

pub fn frames_for(species: Species) -> Vec<Sprite> {
    match species {
        // T6 draws the other species; T1 reuses the cat art for all of them.
        Species::Cat | Species::Dog | Species::Cow | Species::Horse | Species::Chicken => {
            vec![draw_cat(false), draw_cat(true)]
        }
    }
}

fn draw_cat(blink: bool) -> Sprite {
    let mut canvas = Canvas::new(SPRITE_WIDTH, SPRITE_HEIGHT);

    // Tail curling up on the right (also makes the sprite asymmetric).
    let tail_points = [(22, 25), (25, 23), (27, 20), (27, 17), (25, 14)];
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 3, 3, OUTLINE);
    }
    for &(x, y) in &tail_points {
        canvas.fill_ellipse(x, y, 2, 2, ORANGE_DARK);
    }
    canvas.fill_ellipse(25, 14, 1, 1, ORANGE_LIGHT);

    // Body.
    canvas.fill_ellipse(16, 22, 8, 8, OUTLINE);
    canvas.fill_ellipse(16, 22, 7, 7, ORANGE);
    canvas.fill_ellipse(20, 24, 4, 5, ORANGE_DARK);
    canvas.fill_ellipse(16, 23, 4, 5, CREAM);
    // Front paws.
    for paw_x in [12, 20] {
        canvas.fill_ellipse(paw_x, 28, 3, 2, OUTLINE);
        canvas.fill_ellipse(paw_x, 28, 2, 1, CREAM);
    }

    // Ears (drawn before the head so its outline overlaps their base).
    for ear_x in [9, 23] {
        canvas.fill_triangle_peak(ear_x, 2, 8, 4, OUTLINE);
        canvas.fill_triangle_peak(ear_x, 3, 7, 3, ORANGE);
        canvas.fill_ellipse(ear_x, 7, 1, 2, PINK);
    }

    // Head.
    canvas.fill_ellipse(16, 12, 10, 8, OUTLINE);
    canvas.fill_ellipse(16, 12, 9, 7, ORANGE);
    canvas.fill_ellipse(12, 8, 3, 1, ORANGE_LIGHT);

    // Muzzle.
    canvas.fill_ellipse(16, 16, 4, 3, CREAM_SHADOW);
    canvas.fill_ellipse(16, 16, 3, 2, CREAM);

    // Eyes.
    if blink {
        canvas.fill_rect(10, 12, 13, 12, EYE);
        canvas.fill_rect(18, 12, 21, 12, EYE);
    } else {
        canvas.fill_ellipse(12, 11, 2, 2, EYE);
        canvas.fill_ellipse(20, 11, 2, 2, EYE);
        canvas.set(11, 10, HIGHLIGHT);
        canvas.set(19, 10, HIGHLIGHT);
    }

    // Nose and mouth.
    canvas.fill_rect(15, 14, 16, 14, PINK);
    canvas.fill_rect(15, 16, 17, 16, EYE);

    canvas.into_sprite()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat_frames() -> Vec<Sprite> {
        frames_for(Species::Cat)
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
    fn cat_frames_have_dimensions_and_transparency() {
        let frames = cat_frames();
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
    fn cat_has_blink_animation_frame() {
        let frames = cat_frames();
        assert_eq!(frames.len(), 2);
        assert_ne!(frames[0].pixels, frames[1].pixels);
        assert_eq!(frames[0].pixel(12, 10), EYE);
        assert_eq!(frames[1].pixel(12, 10), ORANGE, "eye closed in blink frame");
    }

    #[test]
    fn every_species_has_drawable_frames() {
        for species in [
            Species::Cat,
            Species::Dog,
            Species::Cow,
            Species::Horse,
            Species::Chicken,
        ] {
            let frames = frames_for(species);
            assert!(frames.len() >= 2, "{species:?} needs two frames");
            assert_eq!((frames[0].width(), frames[0].height()), (32, 32));
            assert!(frames[0].pixels.iter().any(|p| p.a == 255));
            assert!(frames[0].pixels.iter().any(|p| p.a == 0));
        }
    }

    #[test]
    fn flip_horizontal_mirrors_pixels() {
        let cat = cat_frames().remove(0);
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
    fn render_scales_and_premultiplies_bgra() {
        let cat = cat_frames().remove(0);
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
