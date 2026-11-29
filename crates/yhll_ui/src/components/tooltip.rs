//! Tooltip bubble rendered as a dedicated 9-slice component.

use gpui::{AnyElement, IntoElement};

use crate::nine_slice::nine_slice;
use crate::scaling::Scale;
use crate::tile::{Component, State};

pub fn tooltip(children: impl IntoElement, scale: Scale) -> AnyElement {
    nine_slice(Component::ToolTip, State::Normal, scale, children)
}
