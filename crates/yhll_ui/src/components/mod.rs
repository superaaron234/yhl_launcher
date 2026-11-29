//! Concrete UI components built on top of [`nine_slice`].

pub mod button;
pub mod checkbox;
pub mod icon;
pub mod panel;
pub mod slider;
pub mod tooltip;

// Re-export the one-time init call so callers don't have to import nine_slice.
pub use crate::nine_slice::init;
