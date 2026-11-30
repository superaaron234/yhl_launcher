//! Buttons and panels, both built from the sheet's nine-slice pieces.

use gpui::{div, prelude::*, AnyElement, Hsla, IntoElement};

use crate::nine_slice::nine_slice;
use crate::scaling::Scale;
use crate::tile::{Component, State};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// `cube` — the bordered orange button used for nav items and actions.
    Cube,
    /// `blank_cube` — the plain paper box used for content panels.
    Blank,
}

impl ButtonKind {
    fn component(self) -> Component {
        match self {
            ButtonKind::Cube => Component::Cube,
            ButtonKind::Blank => Component::BlankCube,
        }
    }
}

/// A button that draws a specific pointer state.
///
/// The sheet has three: `normal` (idle), `click` (pressed / selected) and
/// `noclick` (disabled).
pub fn button_with(
    kind: ButtonKind,
    state: State,
    text: impl Into<gpui::SharedString>,
    text_color: Hsla,
    text_size: f32,
    scale: Scale,
) -> AnyElement {
    let text: gpui::SharedString = text.into();
    nine_slice(kind.component(), state, scale, {
        div()
            .flex()
            .items_center()
            .justify_center()
            .px(scale.scale(12.0))
            .py(scale.scale(6.0))
            .text_color(text_color)
            .text_size(scale.scale(text_size))
            .child(text)
    })
    .into_any_element()
}

/// Idle button.
pub fn button(
    kind: ButtonKind,
    text: impl Into<gpui::SharedString>,
    text_color: Hsla,
    scale: Scale,
) -> AnyElement {
    button_with(kind, State::Normal, text, text_color, 13.0, scale)
}

/// Button with a fixed content width, for a column of equally sized items.
pub fn button_sized(
    kind: ButtonKind,
    state: State,
    text: impl Into<gpui::SharedString>,
    text_color: Hsla,
    text_size: f32,
    width: f32,
    scale: Scale,
) -> AnyElement {
    let text: gpui::SharedString = text.into();
    nine_slice(kind.component(), state, scale, {
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(scale.scale(width))
            .py(scale.scale(8.0))
            .text_color(text_color)
            .text_size(scale.scale(text_size))
            .child(text)
    })
    .into_any_element()
}

/// A paper content panel.
pub fn panel(inner: impl IntoElement, scale: Scale) -> AnyElement {
    nine_slice(Component::BlankCube, State::Normal, scale, inner)
}

/// A content panel drawn with the bordered `cube` piece.
pub fn framed_panel(inner: impl IntoElement, scale: Scale) -> AnyElement {
    nine_slice(Component::Cube, State::Normal, scale, inner)
}
