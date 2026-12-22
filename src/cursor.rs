//! Custom mouse cursors for pet windows: an open hand while hovering and a
//! closed (grabbing) hand while pressing/dragging.

use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null_mut;
use std::sync::OnceLock;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, GetDC, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, ICONINFO, HCURSOR, HICON, IDC_HAND, LoadCursorW, SetCursor,
};

/// Pixel-art source resolution; scaled 2x to the 32x32 Windows cursor size.
pub const ART_SIZE: usize = 16;
pub const CURSOR_SCALE: u32 = 2;
pub const CURSOR_SIZE: u32 = ART_SIZE as u32 * CURSOR_SCALE;

/// Open hand: four raised fingers, palm and thumb bump (`#` outline, `W`
/// white fill, `.` transparent).
pub const OPEN_HAND_ART: [&str; ART_SIZE] = [
    "................",
    "..#...#...#...#.",
    ".#W#.#W#.#W#.#W#",
    ".#W#.#W#.#W#.#W#",
    ".#W#.#W#.#W#.#W#",
    ".#W#.#W#.#W#.#W#",
    ".#W#.#W#.#W#.#W#",
    ".###############",
    ".#WWWWWWWWWWWWW#",
    ".#WWWWWWWWWWWWW#",
    "##WWWWWWWWWWWWW#",
    "#WWWWWWWWWWWWWW#",
    ".#WWWWWWWWWWWWW#",
    "..#WWWWWWWWWWW#.",
    "...###########..",
    "................",
];

/// Closed (grabbing) hand: short curled fingers with a fold line across the
/// palm (`#` outline, `W` white fill, `.` transparent).
pub const CLOSED_HAND_ART: [&str; ART_SIZE] = [
    "................",
    "................",
    "..#...#...#...#.",
    ".#W#.#W#.#W#.#W#",
    ".#W#.#W#.#W#.#W#",
    ".###############",
    ".#WWWWWWWWWWWWW#",
    ".#WW##########W#",
    "#WWWWWWWWWWWWWW#",
    "#WWWWWWWWWWWWWW#",
    "#WWWWWWWWWWWWWW#",
    ".#WWWWWWWWWWWWW#",
    "..#WWWWWWWWWWW#.",
    "...###########..",
    "................",
    "................",
];

/// Hotspots in final 32x32 cursor coordinates, on an opaque palm pixel.
pub const OPEN_HAND_HOTSPOT: (u32, u32) = (16, 16);
pub const CLOSED_HAND_HOTSPOT: (u32, u32) = (16, 16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pixel {
    Transparent,
    Outline,
    Fill,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PixelBitmap {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Pixel>,
}

impl PixelBitmap {
    pub fn pixel(&self, x: u32, y: u32) -> Option<Pixel> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.pixels
            .get((y * self.width + x) as usize)
            .copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetCursor {
    OpenHand,
    ClosedHand,
}

/// Which cursor a pet window should show: while pressed/dragging the closed
/// hand always wins (even if the mouse left the sprite while captured);
/// otherwise hovering shows the open hand and anything else leaves the
/// system cursor alone.
pub fn cursor_for(hovering: bool, pressed: bool) -> Option<PetCursor> {
    if pressed {
        Some(PetCursor::ClosedHand)
    } else if hovering {
        Some(PetCursor::OpenHand)
    } else {
        None
    }
}

pub fn parse_art(rows: &[&str]) -> Result<PixelBitmap, String> {
    let height = rows.len() as u32;
    if height == 0 {
        return Err("art has no rows".to_string());
    }
    let width = rows[0].chars().count() as u32;
    if width == 0 {
        return Err("art has an empty row".to_string());
    }
    let mut pixels = Vec::with_capacity((width * height) as usize);
    for (y, row) in rows.iter().enumerate() {
        let chars: Vec<char> = row.chars().collect();
        if chars.len() != width as usize {
            return Err(format!(
                "row {y} has {} columns, expected {width}",
                chars.len()
            ));
        }
        for (x, ch) in chars.into_iter().enumerate() {
            let pixel = match ch {
                '.' => Pixel::Transparent,
                '#' => Pixel::Outline,
                'W' => Pixel::Fill,
                other => return Err(format!("unknown pixel {other:?} at ({x}, {y})")),
            };
            pixels.push(pixel);
        }
    }
    Ok(PixelBitmap {
        width,
        height,
        pixels,
    })
}

pub fn scale_bitmap(source: &PixelBitmap, factor: u32) -> PixelBitmap {
    if factor == 0 {
        return PixelBitmap {
            width: 0,
            height: 0,
            pixels: Vec::new(),
        };
    }
    let width = source.width * factor;
    let height = source.height * factor;
    let mut pixels = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        for x in 0..width {
            pixels.push(
                source
                    .pixel(x / factor, y / factor)
                    .unwrap_or(Pixel::Transparent),
            );
        }
    }
    PixelBitmap {
        width,
        height,
        pixels,
    }
}

/// Top-down BGRA pixels for the 32-bit icon color bitmap.
pub fn bgra_pixels(bitmap: &PixelBitmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(bitmap.pixels.len() * 4);
    for pixel in &bitmap.pixels {
        match pixel {
            Pixel::Transparent => out.extend_from_slice(&[0, 0, 0, 0]),
            Pixel::Outline => out.extend_from_slice(&[0, 0, 0, 255]),
            Pixel::Fill => out.extend_from_slice(&[255, 255, 255, 255]),
        }
    }
    out
}

/// Monochrome AND mask (1 bit per pixel, rows padded to 32 bits and stored
/// bottom-up): transparent pixels are 1 so the screen shows through.
pub fn and_mask_bits(bitmap: &PixelBitmap) -> Vec<u8> {
    let stride = ((bitmap.width + 31) / 32 * 4) as usize;
    let mut bytes = vec![0u8; stride * bitmap.height as usize];
    for y in 0..bitmap.height {
        let dest_row = bitmap.height as usize - 1 - y as usize;
        for x in 0..bitmap.width {
            if bitmap.pixel(x, y) == Some(Pixel::Transparent) {
                let index = dest_row * stride + (x / 8) as usize;
                bytes[index] |= 0x80 >> (x % 8);
            }
        }
    }
    bytes
}

struct Handles {
    open: usize,
    closed: usize,
}

static HANDLES: OnceLock<Handles> = OnceLock::new();

/// `(open, closed)` cursor handles, cached after the first call. Falls back
/// to the previous system pointing-hand cursor if custom creation fails.
pub fn hand_cursor_handles() -> (usize, usize) {
    let handles = HANDLES.get_or_init(|| unsafe {
        let fallback = LoadCursorW(None, IDC_HAND)
            .map(|cursor| cursor.0 as usize)
            .unwrap_or(0);
        let open = create_art_cursor(&OPEN_HAND_ART, OPEN_HAND_HOTSPOT)
            .map(|cursor| cursor.0 as usize)
            .unwrap_or(fallback);
        let closed = create_art_cursor(&CLOSED_HAND_ART, CLOSED_HAND_HOTSPOT)
            .map(|cursor| cursor.0 as usize)
            .unwrap_or(fallback);
        Handles { open, closed }
    });
    (handles.open, handles.closed)
}

/// Applies the pet cursor to the current thread's cursor. Returns `false`
/// when no pet cursor applies (left to the system).
pub fn apply_cursor(hovering: bool, pressed: bool) -> bool {
    let Some(kind) = cursor_for(hovering, pressed) else {
        return false;
    };
    let (open, closed) = hand_cursor_handles();
    let handle = match kind {
        PetCursor::OpenHand => open,
        PetCursor::ClosedHand => closed,
    };
    if handle == 0 {
        return false;
    }
    unsafe {
        SetCursor(HCURSOR(handle as *mut c_void));
    }
    true
}

unsafe fn create_art_cursor(art: &[&str], hotspot: (u32, u32)) -> Result<HCURSOR, String> {
    let source = parse_art(art)?;
    let bitmap = scale_bitmap(&source, CURSOR_SCALE);
    if (bitmap.width, bitmap.height) != (CURSOR_SIZE, CURSOR_SIZE) {
        return Err(format!(
            "cursor art is {}x{}, expected {CURSOR_SIZE}x{CURSOR_SIZE}",
            bitmap.width, bitmap.height
        ));
    }
    let bgra = bgra_pixels(&bitmap);
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = bitmap.width as i32;
    info.bmiHeader.biHeight = -(bitmap.height as i32);
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB.0;

    let desktop = HWND(null_mut());
    let screen_dc = GetDC(desktop);
    if screen_dc.is_invalid() {
        return Err("GetDC failed".to_string());
    }
    let mut bits: *mut c_void = null_mut();
    let color = CreateDIBSection(screen_dc, &info, DIB_RGB_COLORS, &mut bits, None, 0);
    let _ = ReleaseDC(desktop, screen_dc);
    let color = color.map_err(|e| format!("CreateDIBSection failed: {e}"))?;
    if bits.is_null() {
        let _ = DeleteObject(HGDIOBJ(color.0));
        return Err("CreateDIBSection returned no pixels".to_string());
    }
    std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());

    let mask_bits = and_mask_bits(&bitmap);
    let mask = CreateBitmap(
        bitmap.width as i32,
        bitmap.height as i32,
        1,
        1,
        Some(mask_bits.as_ptr() as *const c_void),
    );
    let icon_info = ICONINFO {
        fIcon: false.into(),
        xHotspot: hotspot.0,
        yHotspot: hotspot.1,
        hbmMask: mask,
        hbmColor: color,
    };
    let icon = CreateIconIndirect(&icon_info);
    let _ = DeleteObject(HGDIOBJ(mask.0));
    let _ = DeleteObject(HGDIOBJ(color.0));
    icon.map(|icon: HICON| HCURSOR(icon.0))
        .map_err(|e| format!("CreateIconIndirect failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{GetCursor, IDC_HAND, LoadCursorW};

    #[test]
    fn hand_bitmaps_are_well_formed_32px_pixel_art() {
        for (name, art, hotspot) in [
            ("open", &OPEN_HAND_ART, OPEN_HAND_HOTSPOT),
            ("closed", &CLOSED_HAND_ART, CLOSED_HAND_HOTSPOT),
        ] {
            let source = parse_art(art).unwrap_or_else(|e| panic!("{name} art invalid: {e}"));
            assert_eq!((source.width, source.height), (16, 16), "{name}");
            let scaled = scale_bitmap(&source, CURSOR_SCALE);
            assert_eq!(
                (scaled.width, scaled.height),
                (CURSOR_SIZE, CURSOR_SIZE),
                "{name}"
            );
            assert_eq!(
                scaled.pixels.len(),
                (CURSOR_SIZE * CURSOR_SIZE) as usize,
                "{name}"
            );
            assert!(
                scaled.pixels.contains(&Pixel::Fill),
                "{name} has a white fill"
            );
            assert!(
                scaled.pixels.contains(&Pixel::Outline),
                "{name} has a black outline"
            );
            assert!(
                scaled.pixels.contains(&Pixel::Transparent),
                "{name} has transparent background"
            );
            assert!(
                hotspot.0 < scaled.width && hotspot.1 < scaled.height,
                "{name} hotspot {hotspot:?} is inside the cursor"
            );
            assert_eq!(
                scaled.pixel(hotspot.0, hotspot.1),
                Some(Pixel::Fill),
                "{name} hotspot sits on an opaque palm pixel"
            );
        }
        let open = parse_art(&OPEN_HAND_ART).expect("open art");
        let closed = parse_art(&CLOSED_HAND_ART).expect("closed art");
        assert_ne!(open, closed, "open and closed hands must look different");
    }

    #[test]
    fn bgra_and_and_mask_follow_bitmap_pixels() {
        let bitmap = parse_art(&[".#", "W."]).expect("tiny art");
        let bgra = bgra_pixels(&bitmap);
        assert_eq!(
            bgra,
            vec![
                0, 0, 0, 0, // transparent
                0, 0, 0, 255, // black outline
                255, 255, 255, 255, // white fill
                0, 0, 0, 0, // transparent
            ]
        );
        // 1 bit per pixel, rows padded to 32 bits and stored bottom-up;
        // transparent pixels are 1 so the AND mask preserves the screen.
        let mask = and_mask_bits(&bitmap);
        assert_eq!(mask, vec![0x40, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn cursor_selection_shows_open_on_hover_and_closed_while_dragging() {
        assert_eq!(
            cursor_for(true, false),
            Some(PetCursor::OpenHand),
            "hovering a pet shows the open hand"
        );
        assert_eq!(
            cursor_for(true, true),
            Some(PetCursor::ClosedHand),
            "pressing the pet shows the closed hand"
        );
        assert_eq!(
            cursor_for(false, true),
            Some(PetCursor::ClosedHand),
            "dragging stays closed even outside the hover area"
        );
        assert_eq!(
            cursor_for(true, false),
            Some(PetCursor::OpenHand),
            "releasing returns to the open hand"
        );
        assert_eq!(
            cursor_for(false, false),
            None,
            "outside a pet no pet cursor applies"
        );
    }

    #[test]
    fn custom_hand_cursors_are_distinct_from_finger_and_each_other() {
        let (open, closed) = hand_cursor_handles();
        assert_ne!(open, 0, "open hand cursor handle exists");
        assert_ne!(closed, 0, "closed hand cursor handle exists");
        assert_ne!(open, closed, "open and closed cursors are different objects");
        let finger = unsafe { LoadCursorW(None, IDC_HAND) }
            .expect("system finger cursor")
            .0 as usize;
        assert_ne!(open, finger, "open hand is not the system pointing finger");
        assert_ne!(
            closed, finger,
            "closed hand is not the system pointing finger"
        );

        assert!(apply_cursor(true, false));
        assert_eq!(unsafe { GetCursor() }.0 as usize, open);
        assert!(apply_cursor(true, true));
        assert_eq!(unsafe { GetCursor() }.0 as usize, closed);
        assert!(!apply_cursor(false, false));
    }

    #[test]
    fn malformed_art_is_rejected() {
        assert!(parse_art(&["..", "."]).is_err(), "ragged rows rejected");
        assert!(parse_art(&["..", "?."]).is_err(), "unknown pixel rejected");
        assert!(parse_art(&[]).is_err(), "empty art rejected");
    }
}
