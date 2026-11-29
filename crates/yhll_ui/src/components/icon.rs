//! 8×8 pixel icons drawn directly from the sprite sheet.

use gpui::{AnyElement, Pixels, px};

use crate::nine_slice::single_tile;
use crate::scaling::Scale;
use crate::tile::Icon;

pub fn icon(which: Icon, scale: Scale) -> AnyElement {
    single_tile(which.as_str(), scale)
}
