//! Procedural app icon: the same pixel-art pet used by the tray, the selector
//! window and the `.exe` icon resource (see `examples/make_icon.rs`).

// The `.ico` encoder and size list are consumed by `examples/make_icon.rs`; the
// binary itself ships the generated `assets/icon.ico` and only renders pixels.
#![allow(dead_code)]

use crate::behavior::BehaviorState;
use crate::sprite::{frames_for, Species, Sprite};

/// Sizes embedded in `assets/icon.ico` and therefore in the `.exe` resource.
pub const ICON_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];

/// The procedural pixel-art cat, shared by the exe icon, tray and selector.
pub fn app_icon_sprite() -> Sprite {
    frames_for(Species::Cat, BehaviorState::Idle).remove(0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconPixels {
    pub size: u32,
    /// Straight (non-premultiplied) RGBA, row-major, top-down.
    pub rgba: Vec<u8>,
}

pub fn render_icon(sprite: &Sprite, size: u32) -> IconPixels {
    let size = size.max(1);
    let src_width = sprite.width().max(1);
    let src_height = sprite.height().max(1);
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        let src_y = ((y as u64 * src_height as u64) / size as u64) as u32;
        for x in 0..size {
            let src_x = ((x as u64 * src_width as u64) / size as u64) as u32;
            let pixel = sprite.pixel(src_x, src_y);
            rgba.extend_from_slice(&[pixel.r, pixel.g, pixel.b, pixel.a]);
        }
    }
    IconPixels { size, rgba }
}

/// Encodes the sprite as a multi-size `.ico` file (DIB entries up to 128 px,
/// PNG-compressed entries for larger sizes).
pub fn encode_ico(sprite: &Sprite, sizes: &[u32]) -> Vec<u8> {
    let payloads: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&size| {
            let icon = render_icon(sprite, size);
            (size, encode_entry(&icon))
        })
        .collect();

    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // resource type: icon
    ico.extend_from_slice(&(payloads.len() as u16).to_le_bytes());

    let mut offset = 6 + 16 * payloads.len();
    for (size, data) in &payloads {
        let dimension = if *size >= 256 { 0 } else { *size as u8 };
        ico.push(dimension);
        ico.push(dimension);
        ico.push(0); // palette size
        ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes()); // color planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
        ico.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for (_, data) in &payloads {
        ico.extend_from_slice(data);
    }
    ico
}

fn encode_entry(icon: &IconPixels) -> Vec<u8> {
    if icon.size >= 256 {
        encode_png(icon)
    } else {
        encode_dib(icon)
    }
}

/// ICO-embedded DIB: BITMAPINFOHEADER, bottom-up 32bpp BGRA pixels with
/// straight alpha, then the bottom-up 1bpp AND mask (bit 1 = transparent).
fn encode_dib(icon: &IconPixels) -> Vec<u8> {
    let size = icon.size;
    let xor_len = size * size * 4;
    let mask_row = size.div_ceil(32) * 4;
    let mask_len = mask_row * size;

    let mut dib = Vec::with_capacity((40 + xor_len + mask_len) as usize);
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight: XOR + AND
    dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression: BI_RGB
    dib.extend_from_slice(&(xor_len + mask_len).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&[0u8; 16]); // resolution and color counts

    for y in (0..size).rev() {
        for x in 0..size {
            let offset = ((y * size + x) * 4) as usize;
            let pixel = &icon.rgba[offset..offset + 4];
            dib.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }

    let mut mask = vec![0u8; mask_len as usize];
    for y in 0..size {
        for x in 0..size {
            let offset = ((y * size + x) * 4) as usize;
            if icon.rgba[offset + 3] == 0 {
                let row = (size - 1 - y) as usize;
                mask[row * mask_row as usize + (x / 8) as usize] |= 0x80 >> (x % 8);
            }
        }
    }
    dib.extend_from_slice(&mask);
    dib
}

fn encode_png(icon: &IconPixels) -> Vec<u8> {
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, icon.size, icon.size);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("write icon png header");
        writer
            .write_image_data(&icon.rgba)
            .expect("write icon png data");
        writer.finish().expect("finish icon png");
    }
    png
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(ico: &[u8], index: usize) -> (u8, u8, u8, u16, u16, u32, u32) {
        let start = 6 + index * 16;
        let bytes = &ico[start..start + 16];
        (
            bytes[0],
            bytes[1],
            bytes[2],
            u16::from_le_bytes([bytes[4], bytes[5]]),
            u16::from_le_bytes([bytes[6], bytes[7]]),
            u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
        )
    }

    #[test]
    fn ico_header_lists_every_size_with_contiguous_payloads() {
        let ico = encode_ico(&app_icon_sprite(), &ICON_SIZES);
        assert_eq!(&ico[0..6], &[0, 0, 1, 0, 6, 0], "ICONDIR header");
        let mut expected_offset = 6 + 16 * ICON_SIZES.len();
        for (index, size) in ICON_SIZES.iter().copied().enumerate() {
            let (width, height, colors, planes, bits, bytes, offset) = entry(&ico, index);
            let dim = if size >= 256 { 0 } else { size as u8 };
            assert_eq!((width, height), (dim, dim), "entry {index} dimensions");
            assert_eq!(colors, 0, "entry {index} color count");
            assert_eq!(planes, 1, "entry {index} planes");
            assert_eq!(bits, 32, "entry {index} bit count");
            assert_eq!(offset as usize, expected_offset, "entry {index} offset");
            assert!(bytes > 0, "entry {index} must have payload");
            assert!(
                offset as usize + bytes as usize <= ico.len(),
                "entry {index} payload inside file"
            );
            expected_offset += bytes as usize;
        }
        assert_eq!(expected_offset, ico.len(), "payloads fill the file");
    }

    #[test]
    fn ico_small_entries_are_32bpp_dib_with_and_mask() {
        let ico = encode_ico(&app_icon_sprite(), &ICON_SIZES);
        let (_, _, _, _, bits, bytes, offset) = entry(&ico, 2); // 32 px
        assert_eq!(bits, 32);
        let size = 32u32;
        let mask_row = size.div_ceil(32) * 4;
        assert_eq!(bytes, 40 + size * size * 4 + mask_row * size);
        let dib = &ico[offset as usize..offset as usize + bytes as usize];
        assert_eq!(u32::from_le_bytes(dib[0..4].try_into().unwrap()), 40);
        assert_eq!(i32::from_le_bytes(dib[4..8].try_into().unwrap()), 32);
        assert_eq!(i32::from_le_bytes(dib[8..12].try_into().unwrap()), 64);
        assert_eq!(u16::from_le_bytes(dib[12..14].try_into().unwrap()), 1);
        assert_eq!(u16::from_le_bytes(dib[14..16].try_into().unwrap()), 32);
        assert_eq!(u32::from_le_bytes(dib[16..20].try_into().unwrap()), 0);

        // Top-left pixel is transparent: bottom-up XOR row for y=0, x=0.
        let xor = &dib[40..];
        let corner = (size as usize - 1) * size as usize * 4;
        assert_eq!(&xor[corner..corner + 4], &[0, 0, 0, 0]);
        // Head center pixel (16,12) is opaque cat orange as BGRA.
        let head = ((size as usize - 1 - 12) * size as usize + 16) * 4;
        assert_eq!(&xor[head..head + 4], &[74, 164, 242, 255]);

        // AND mask: transparent top-left pixel is masked (row y=0 is last row).
        let mask = &dib[40 + size as usize * size as usize * 4..];
        assert_ne!(mask[(size as usize - 1) * mask_row as usize] & 0x80, 0);
        // Opaque head pixel is not masked.
        assert_eq!(
            mask[(size as usize - 1 - 12) * mask_row as usize + 16 / 8] & 0x80,
            0
        );
    }

    #[test]
    fn ico_256_entry_is_png_compressed() {
        let ico = encode_ico(&app_icon_sprite(), &ICON_SIZES);
        let (_, _, _, _, _, bytes, offset) = entry(&ico, 5);
        let png = &ico[offset as usize..offset as usize + bytes as usize];
        assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
        assert_eq!(&png[12..16], b"IHDR", "PNG must start with an IHDR chunk");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 256);
        assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 256);
        assert!(
            (bytes as usize) < 256 * 256 * 4,
            "256px entry must be compressed"
        );
    }

    #[test]
    fn icon_pixels_have_transparent_background_and_opaque_center() {
        let sprite = app_icon_sprite();
        for size in ICON_SIZES {
            let icon = render_icon(&sprite, size);
            assert_eq!(icon.size, size);
            assert_eq!(icon.rgba.len(), (size * size * 4) as usize, "size {size}");
            assert_eq!(icon.rgba[3], 0, "size {size} corner must be transparent");
            let center = ((size / 2 * size + size / 2) * 4) as usize;
            assert_eq!(icon.rgba[center + 3], 255, "size {size} center opaque");
            for pixel in icon.rgba.as_chunks::<4>().0 {
                assert!(
                    pixel[3] == 0 || pixel[3] == 255,
                    "size {size} must stay crisp (no blended alpha)"
                );
            }
        }
    }

    #[test]
    fn icon_pixels_keep_contrast_on_light_and_dark_backgrounds() {
        let sprite = app_icon_sprite();
        for size in ICON_SIZES {
            let icon = render_icon(&sprite, size);
            let mut has_light = false;
            let mut has_dark = false;
            for pixel in icon.rgba.as_chunks::<4>().0 {
                if pixel[3] != 255 {
                    continue;
                }
                let max = pixel[0].max(pixel[1]).max(pixel[2]);
                let min = pixel[0].min(pixel[1]).min(pixel[2]);
                if min > 190 {
                    has_light = true;
                }
                if max < 80 {
                    has_dark = true;
                }
            }
            assert!(
                has_light,
                "size {size} needs a light tone for dark backgrounds"
            );
            assert!(
                has_dark,
                "size {size} needs a dark tone for light backgrounds"
            );
        }
    }

    #[test]
    fn icon_scaling_is_nearest_neighbour_pixel_art() {
        let sprite = app_icon_sprite();
        let small = render_icon(&sprite, 32);
        let large = render_icon(&sprite, 64);
        for y in 0..64 {
            for x in 0..64 {
                let from_large = &large.rgba[((y * 64 + x) * 4) as usize..][..4];
                let from_small = &small.rgba[(((y / 2) * 32 + x / 2) * 4) as usize..][..4];
                assert_eq!(from_large, from_small, "pixel ({x},{y}) must be replicated");
            }
        }
    }
}
