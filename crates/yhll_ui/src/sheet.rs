//! JSON manifest for the sprite sheet.
//!
//! The sheet is described by the tool that produced `yhll_ui.json`, which emits
//!
//! ```json
//! {
//!   "source": "unknown",
//!   "colors": { "left": "#001aff", ... },
//!   "image": { "width": 257, "height": 234 },
//!   "parts": [
//!     { "name": "blank_cube_noclick_TL", "x": 24, "y": 49, "w": 8, "h": 8, "box": { ... } }
//!   ]
//! }
//! ```
//!
//! Only `parts` matters at runtime: each entry becomes one sprite. Unknown keys
//! (`colors`, `box`, …) are ignored by serde.

use serde::Deserialize;
use std::collections::HashMap;

/// Single tile rectangle, in source-image pixels (1×).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// One sprite in the sheet.
#[derive(Debug, Clone, Deserialize)]
pub struct Part {
    pub name: String,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Declared size of the source image.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SheetImage {
    pub width: u32,
    pub height: u32,
}

/// Root document. Every field is optional so an unexpected manifest can never
/// fail deserialisation outright — a missing `parts` array just yields no tiles.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Sheet {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub image: Option<SheetImage>,
    #[serde(default)]
    pub parts: Vec<Part>,
}

impl Sheet {
    /// Flatten `parts` into a name → rect lookup.
    pub fn tiles(&self) -> HashMap<String, Rect> {
        self.parts
            .iter()
            .map(|p| {
                (
                    p.name.clone(),
                    Rect {
                        x: p.x,
                        y: p.y,
                        w: p.w,
                        h: p.h,
                    },
                )
            })
            .collect()
    }
}
