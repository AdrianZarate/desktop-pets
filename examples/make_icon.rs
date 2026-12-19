//! Generates the multi-size app icon (`assets/icon.ico`) from the procedural
//! pixel-art cat, so no hand-drawn binary asset is needed.
//!
//! Usage: `cargo run --example make_icon -- assets/icon.ico`

#![allow(dead_code)]

#[path = "../src/behavior.rs"]
mod behavior;
#[path = "../src/icon.rs"]
mod icon;
#[path = "../src/sprite.rs"]
mod sprite;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: make_icon <output.ico>")?;
    let ico = icon::encode_ico(&icon::app_icon_sprite(), &icon::ICON_SIZES);
    std::fs::write(&path, &ico)?;
    println!(
        "wrote {} bytes ({} sizes) to {path}",
        ico.len(),
        icon::ICON_SIZES.len()
    );
    Ok(())
}
