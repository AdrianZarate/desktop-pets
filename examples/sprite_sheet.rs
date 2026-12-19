#![allow(dead_code)]

#[path = "../src/behavior.rs"]
mod behavior;
#[path = "../src/sprite.rs"]
mod sprite;

use std::fs::File;
use std::io::BufWriter;

use behavior::BehaviorState;
use sprite::{frames_for, Species, Sprite, SPRITE_HEIGHT, SPRITE_SCALE, SPRITE_WIDTH};

const STATES: [BehaviorState; 6] = BehaviorState::ALL;
const CELL_SCALE: u32 = SPRITE_SCALE;
const PADDING: u32 = 4;
const ROW_GAP: u32 = 4;
const BACKGROUND_A: [u8; 3] = [247, 244, 238];
const BACKGROUND_B: [u8; 3] = [235, 231, 224];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: sprite_sheet <output.png>")?;

    let columns: usize = STATES
        .iter()
        .map(|state| frames_for(Species::Cat, *state).len())
        .sum();
    let rows = Species::ALL.len();
    let cell = SPRITE_WIDTH * CELL_SCALE;
    let cell_h = SPRITE_HEIGHT * CELL_SCALE;
    let width = PADDING + columns as u32 * (cell + PADDING);
    let height = PADDING + rows as u32 * (cell_h + PADDING + ROW_GAP) - ROW_GAP;

    let mut pixels = vec![0u8; (width * height * 4) as usize];
    paint_checkerboard(&mut pixels, width, height);

    for (row, species) in Species::ALL.iter().copied().enumerate() {
        let mut column = 0usize;
        for state in STATES {
            for frame in frames_for(species, state) {
                let x0 = PADDING + column as u32 * (cell + PADDING);
                let y0 = PADDING + row as u32 * (cell_h + PADDING + ROW_GAP);
                paint_sprite(&mut pixels, width, height, x0, y0, &frame);
                column += 1;
            }
        }
    }

    let file = BufWriter::new(File::create(&path)?);
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    println!("wrote {width}x{height} sprite sheet to {path}");
    Ok(())
}

fn paint_checkerboard(pixels: &mut [u8], width: u32, height: u32) {
    for y in 0..height {
        for x in 0..width {
            let color = if ((x / 8) + (y / 8)) % 2 == 0 {
                BACKGROUND_A
            } else {
                BACKGROUND_B
            };
            let offset = ((y * width + x) * 4) as usize;
            pixels[offset..offset + 4].copy_from_slice(&[color[0], color[1], color[2], 255]);
        }
    }
}

fn paint_sprite(pixels: &mut [u8], width: u32, height: u32, x0: u32, y0: u32, sprite: &Sprite) {
    for sy in 0..sprite.height() {
        for sx in 0..sprite.width() {
            let pixel = sprite.pixel(sx, sy);
            if pixel.a == 0 {
                continue;
            }
            for dy in 0..CELL_SCALE {
                for dx in 0..CELL_SCALE {
                    let x = x0 + sx * CELL_SCALE + dx;
                    let y = y0 + sy * CELL_SCALE + dy;
                    if x >= width || y >= height {
                        continue;
                    }
                    let offset = ((y * width + x) * 4) as usize;
                    let alpha = pixel.a as u16;
                    let inverse = 255 - alpha;
                    let r = ((pixel.r as u16 * alpha + pixels[offset] as u16 * inverse + 127) / 255)
                        as u8;
                    let g = ((pixel.g as u16 * alpha + pixels[offset + 1] as u16 * inverse + 127)
                        / 255) as u8;
                    let b = ((pixel.b as u16 * alpha + pixels[offset + 2] as u16 * inverse + 127)
                        / 255) as u8;
                    pixels[offset] = r;
                    pixels[offset + 1] = g;
                    pixels[offset + 2] = b;
                    pixels[offset + 3] = 255;
                }
            }
        }
    }
}
