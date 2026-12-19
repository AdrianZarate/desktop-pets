#![allow(dead_code)]

#[path = "../src/behavior.rs"]
mod behavior;
#[path = "../src/sprite.rs"]
mod sprite;

use std::fs::File;
use std::io::BufWriter;

use behavior::BehaviorState;
use sprite::{frames_for, Species, Sprite};

const PADDING: u32 = 4;
const ROW_GAP: u32 = 4;
const BACKGROUND_A: [u8; 3] = [247, 244, 238];
const BACKGROUND_B: [u8; 3] = [235, 231, 224];

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowMode {
    Species,
    State,
}

#[derive(Default)]
struct Options {
    output: String,
    species: Vec<Species>,
    states: Vec<BehaviorState>,
    zoom: u32,
    limit: Option<usize>,
    rows: Option<RowMode>,
}

fn parse_options() -> Result<Options, String> {
    let mut args = std::env::args().skip(1);
    let output = args
        .next()
        .ok_or("usage: sprite_sheet <output.png> [--only a,b] [--states idle,walk] [--zoom N] [--rows species|state]")?;
    let mut options = Options {
        output,
        species: Species::ALL.to_vec(),
        states: Vec::new(),
        zoom: 1,
        limit: None,
        rows: None,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--only" => {
                let list = args.next().ok_or("--only needs a species list")?;
                options.species = list
                    .split(',')
                    .map(|keyword| {
                        Species::from_keyword(keyword)
                            .ok_or_else(|| format!("unknown species: {keyword}"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
            }
            "--states" => {
                let list = args.next().ok_or("--states needs a state list")?;
                options.states = list
                    .split(',')
                    .map(|name| {
                        let normalized: String = name
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric())
                            .collect::<String>()
                            .to_ascii_lowercase();
                        BehaviorState::ALL
                            .iter()
                            .copied()
                            .find(|state| format!("{state:?}").to_ascii_lowercase() == normalized)
                            .ok_or_else(|| format!("unknown state: {name}"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
            }
            "--zoom" => {
                let value = args.next().ok_or("--zoom needs a number")?;
                options.zoom = value
                    .parse::<u32>()
                    .ok()
                    .filter(|zoom| *zoom >= 1)
                    .ok_or_else(|| format!("invalid zoom: {value}"))?;
            }
            "--limit" => {
                let value = args.next().ok_or("--limit needs a number")?;
                options.limit = Some(
                    value
                        .parse::<usize>()
                        .ok()
                        .filter(|limit| *limit >= 1)
                        .ok_or_else(|| format!("invalid limit: {value}"))?,
                );
            }
            "--rows" => {
                let value = args.next().ok_or("--rows needs species or state")?;
                options.rows = Some(match value.as_str() {
                    "species" => RowMode::Species,
                    "state" => RowMode::State,
                    other => return Err(format!("invalid --rows value: {other}")),
                });
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(options)
}

struct Cell {
    sprite: Sprite,
    pixel: u32,
}

struct Row {
    cells: Vec<Cell>,
    width: u32,
    height: u32,
}

impl Row {
    fn new(cells: Vec<Cell>) -> Option<Row> {
        if cells.is_empty() {
            return None;
        }
        let mut width = PADDING;
        let mut height = 0;
        for cell in &cells {
            width += cell.sprite.width() * cell.pixel + PADDING;
            height = height.max(cell.sprite.height() * cell.pixel);
        }
        Some(Row {
            cells,
            width,
            height,
        })
    }
}

fn limit_frames(frames: Vec<Sprite>, limit: Option<usize>) -> Vec<Sprite> {
    match limit {
        Some(limit) => frames.into_iter().take(limit).collect(),
        None => frames,
    }
}

fn state_allowed(options: &Options, state: BehaviorState) -> bool {
    options.states.is_empty() || options.states.contains(&state)
}

fn build_rows(options: &Options) -> Vec<Row> {
    let row_mode = options.rows.unwrap_or(RowMode::Species);
    let mut rows = Vec::new();
    for &species in &options.species {
        let pixel = species.scale() * options.zoom;
        if row_mode == RowMode::Species {
            let mut cells = Vec::new();
            for &state in species.states() {
                if !state_allowed(options, state) {
                    continue;
                }
                for frame in limit_frames(frames_for(species, state), options.limit) {
                    cells.push(Cell {
                        sprite: frame,
                        pixel,
                    });
                }
            }
            rows.extend(Row::new(cells));
        } else {
            for &state in species.states() {
                if !state_allowed(options, state) {
                    continue;
                }
                let cells = limit_frames(frames_for(species, state), options.limit)
                    .into_iter()
                    .map(|frame| Cell {
                        sprite: frame,
                        pixel,
                    })
                    .collect();
                rows.extend(Row::new(cells));
            }
        }
    }
    rows
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = parse_options().map_err(|message| format!("error: {message}"))?;
    let rows = build_rows(&options);
    if rows.is_empty() {
        return Err("no frames matched the filters".into());
    }
    let width = rows.iter().map(|row| row.width).max().unwrap_or(PADDING) + PADDING;
    let height: u32 =
        PADDING + rows.iter().map(|row| row.height + ROW_GAP).sum::<u32>() - ROW_GAP + PADDING;

    let mut pixels = vec![0u8; (width * height * 4) as usize];
    paint_checkerboard(&mut pixels, width, height);

    let mut y = PADDING;
    for row in &rows {
        let row_bottom = y + row.height;
        let mut x = PADDING;
        for cell in &row.cells {
            let cell_width = cell.sprite.width() * cell.pixel;
            let cell_height = cell.sprite.height() * cell.pixel;
            // Bottom-align frames in a row so feet line up across states.
            let y0 = row_bottom - cell_height;
            paint_sprite(&mut pixels, width, height, x, y0, &cell.sprite, cell.pixel);
            x += cell_width + PADDING;
        }
        y = row_bottom + ROW_GAP;
    }

    let file = BufWriter::new(File::create(&options.output)?);
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    println!(
        "wrote {width}x{height} sprite sheet ({} rows) to {}",
        rows.len(),
        options.output
    );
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

fn paint_sprite(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    x0: u32,
    y0: u32,
    sprite: &Sprite,
    pixel: u32,
) {
    for sy in 0..sprite.height() {
        for sx in 0..sprite.width() {
            let source = sprite.pixel(sx, sy);
            if source.a == 0 {
                continue;
            }
            for dy in 0..pixel {
                for dx in 0..pixel {
                    let x = x0 + sx * pixel + dx;
                    let y = y0 + sy * pixel + dy;
                    if x >= width || y >= height {
                        continue;
                    }
                    let offset = ((y * width + x) * 4) as usize;
                    let alpha = source.a as u16;
                    let inverse = 255 - alpha;
                    let r = ((source.r as u16 * alpha + pixels[offset] as u16 * inverse + 127)
                        / 255) as u8;
                    let g = ((source.g as u16 * alpha + pixels[offset + 1] as u16 * inverse + 127)
                        / 255) as u8;
                    let b = ((source.b as u16 * alpha + pixels[offset + 2] as u16 * inverse + 127)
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
