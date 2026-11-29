//! JSON manifest for the sprite sheet.
//!
//! Matches the structure emitted by whatever tool produced `yhll_ui.json`.
//! The tile sheet is authored at 1× (257 × 234 px) so Scale multiplies
//! these values at render time.

use serde::{Deserialize, Serialize};

/// Single tile rectangle.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Rect {
    #[serde(rename = "x")]
    pub x: u32,
    #[serde(rename = "y")]
    pub y: u32,
    #[serde(rename = "w")]
    pub w: u32,
    #[serde(rename = "h")]
    pub h: u32,
}

/// Root JSON document: a map of tile name → rect.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Sheet {
    /// Map of tile name (e.g. `"cube_normal_TL"`) → source rectangle.
    pub tiles: std::collections::HashMap<String, Rect>,
}
