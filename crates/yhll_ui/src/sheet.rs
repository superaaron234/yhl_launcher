//! Sprite sheet metadata loader.
//!
//! Parses `assets/yhll_ui.json` once and exposes a lookup table from tile name
//! (e.g. `"cube_noclick_TL"`) to its source rectangle inside the 257×234 PNG.
//!
//! The PNG itself is registered once by `register_png` and cached as a
//! `gpui::ImageSource`; rendering code consumes the cached image and uses
//! [`Sheet::rect_of`] to pick source rectangles.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use gpui::{AnyElement, ImageSource};

const SHEET_PNG: &[u8] = include_bytes!("../assets/yhll_ui.png");
const SHEET_JSON: &str = include_str!("../assets/yhll_ui.json");

/// A rectangle inside the sprite sheet (in source pixels).
#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Parsed JSON part entry.
#[derive(Debug, serde::Deserialize)]
struct Part {
    #[serde(default)]
    name: String,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

/// Top-level JSON shape.
#[derive(Debug, serde::Deserialize)]
struct SheetJson {
    parts: Vec<Part>,
}

/// Full parsed sheet. Use [`Sheet::global`] for the singleton.
#[derive(Debug)]
pub struct Sheet {
    /// sprite sheet dimensions (source pixels).
    pub width: u32,
    pub height: u32,
    /// `tile_name → source rect` map. Empty-name entries are discarded.
    tiles: HashMap<String, Rect>,
    /// Global tile registration: register with GPUI once.
    png_bytes: &'static [u8],
}

impl Sheet {
    fn parse() -> Self {
        let parsed: SheetJson = serde_json::from_str(SHEET_JSON)
            .expect("yhll_ui.json failed to parse");
        let mut tiles = HashMap::with_capacity(parsed.parts.len());
        for p in parsed.parts {
            if p.name.is_empty() {
                continue;
            }
            tiles.insert(p.name, Rect { x: p.x, y: p.y, w: p.w, h: p.h });
        }
        Self {
            width: 257,
            height: 234,
            tiles,
            png_bytes: SHEET_PNG,
        }
    }

    pub fn global() -> &'static Sheet {
        static GLOBAL: OnceLock<Sheet> = OnceLock::new();
        GLOBAL.get_or_init(Sheet::parse)
    }

    /// Look up the source rect for a given tile name, or `None` if unknown.
    pub fn rect_of(&self, name: &str) -> Option<Rect> {
        self.tiles.get(name).copied()
    }

    /// Raw PNG bytes (257×234 RGBA).
    pub fn png_bytes(&self) -> &'static [u8] {
        self.png_bytes
    }

    /// The raw sprite sheet as a GPUI ImageSource.
    pub fn image_source(&self) -> ImageSource {
        ImageSource::from_bytes(self.png_bytes)
    }
}
