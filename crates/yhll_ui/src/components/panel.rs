//! A 9-slice blank-cube panel. Used as the page container, card container,
//! tooltip, or any other padded box in the launcher UI.

use gpui::{AnyElement, IntoElement};

use crate::nine_slice::nine_slice;
use crate::scaling::Scale;
use crate::tile::{Component, State};

pub fn panel(children: impl IntoElement, scale: Scale) -> AnyElement {
    nine_slice(Component::BlankCube, State::Normal, scale, children)
}

pub fn cube_panel(children: impl IntoElement, scale: Scale) -> AnyElement {
    nine_slice(Component::Cube, State::Normal, scale, children)
}
