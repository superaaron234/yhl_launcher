//! yhll_ui — YHLMC 9-slice pixel-art UI kit for GPUI 2.
//!
//! This crate provides pixel-art UI components built from a single sprite sheet
//! (`assets/yhll_ui.png` + `assets/yhll_ui.json`). It follows a strict 9-slice
//! stretch model where:
//!
//! | Position    | Horizontal | Vertical |
//! |-------------|-----------|----------|
//! | C (center)   | stretch   | stretch  |
//! | L / R        | fixed     | stretch  |
//! | T / B        | stretch   | fixed    |
//! | TL/TR/BL/BR  | fixed     | fixed    |
//!
//! # Usage
//!
//! ```ignore
//! // Register the tile sheet once at app startup.
//! yhll_ui::init();
//!
//! // Build UI elements inside a GPUI render closure.
//! use yhll_ui::{button, panel, checkbox, slider, tile::{Component, State}};
//! let btn = button::button(button::ButtonKind::Cube, "开始游戏", cx.scale());
//! ```

pub mod components;
pub mod nine_slice;
pub mod scaling;
pub mod sheet;
pub mod tile;

// Re-export submodules so callers can use `yh::button::button(...)` etc.
pub use components::button;
pub use components::checkbox;
pub use components::icon;
pub use components::panel;
pub use components::slider;
pub use components::tooltip;

// Re-export the types every caller needs, so pages can say `yh::State::Click`.
pub use nine_slice::init;
pub use scaling::Scale;
pub use tile::{Component, Icon, Pos, State};

// One-time initialization — call from App::new before rendering anything.
pub use nine_slice::init;

// Top-level convenience re-exports.
pub use components::button::{button, ButtonKind};
pub use components::checkbox::{checkbox, CheckboxState};
pub use components::icon::icon;
pub use components::panel::{cube_panel, panel};
pub use components::slider::{slider, SliderState};
pub use components::tooltip::tooltip;
pub use scaling::Scale;
pub use tile::{Component, Icon, Pos, State};
