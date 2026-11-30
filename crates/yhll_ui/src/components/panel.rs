//! Content panels.
//!
//! `panel()` and `framed_panel()` live next to the buttons they pair with, so
//! this module only re-exports them to keep `yhll_ui::panel::panel(…)` valid.

pub use super::button::{framed_panel, panel};
