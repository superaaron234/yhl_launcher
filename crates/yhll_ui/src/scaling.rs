//! UI scale support.
//!
//! The user-facing "UI scale" setting (50%, 100%, 200%) multiplies pixel
//! values before they're handed to GPUI. The base values inside `Scale::scale`
//! are always the original sprite sheet values (the PNG is authored at 1×).

use gpui::px;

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

    /// Convert a sprite-sheet pixel value (at 1×) into GPUI `Pixels`.
    ///
    /// Use this for positions and sizes that get passed to `.top()`, `.left()`,
    /// `.w()`, `.h()`, `.size()`, etc. — they all accept `Pixels`, so the
    /// caller does **not** need to wrap the result with `px()` again.
    pub fn scale(self, pixels: f32) -> gpui::Pixels {
        px(pixels * self.0)
    }

    /// Same as [`Self::scale`], but returns raw `f32` for callers that need
    /// it (e.g. `.px()` / `.py()` padding methods on div, which take `f32`).
    pub fn scale_f(self, pixels: f32) -> f32 {
        pixels * self.0
    }
}

impl Default for Scale {
    fn default() -> Self {
        Self::ONE
    }
}
