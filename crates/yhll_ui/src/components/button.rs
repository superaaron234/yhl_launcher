//! A labelled 9-slice button with pointer state feedback.

use gpui::{div, prelude::*, AnyElement, Hsla, Styled};

use crate::nine_slice::nine_slice;
use crate::scaling::Scale;
use crate::tile::{Component, State};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// Decorated orange-bordered "cube" button (the most common style).
    Cube,
    /// Plain "blank cube" (subtle, for secondary actions).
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

/// Build a button element.
///
/// The button is `flex_none()` sized to its intrinsic text height; wire
/// interactive behaviour at the call site (`.on_click(cx.listener(...))`).
pub fn button(
    kind: ButtonKind,
    text: impl Into<gpui::SharedString>,
    text_color: Hsla,
    scale: Scale,
) -> AnyElement {
    let text: gpui::SharedString = text.into();
    nine_slice(kind.component(), State::Normal, scale, {
        div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .px(px(scale.scale(8.0)))
            .py(px(scale.scale(4.0)))
            .text_color(text_color)
            .child(text)
    })
    .into_any_element()
}
