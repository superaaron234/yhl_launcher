//! UI scale support.
//!
//! The user-facing "UI scale" setting (50%, 100%, 200%) translates directly
//! into a float multiplier applied to every pixel value emitted by yhll_ui.
//! Base pixel values are always the original sprite sheet values (the PNG is
//! authored at 1×), and multiplying by `scale` gives the final rendered size
//! in logical points.
//!
//! The launcher stores the scale in its global [`Settings`] and passes it into
//! yhll_ui rendering calls. Default is 1.0 (100%).

use gpui::{px, Pixels};

/// Global UI scale multiplier.
#[derive(Debug, Clone, Copy)]
pub struct Scale(pub f32);

impl Scale {
    pub const ONE: Scale = Scale(1.0);
    pub const HALF: Scale = Scale(0.5);
    pub const DOUBLE: Scale = Scale(2.0);

    pub fn new(ratio: f32) -> Self {
        Self(ratio.max(0.25).min(4.0))
    }

    pub fn scale(self, pixels: f32) -> Pixels {
        px(pixels * self.0)
    }
}

impl Default for Scale {
    fn default() -> Self {
        Self::ONE
    }
}
