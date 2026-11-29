//! Horizontal slider rendered as track + thumb.

use gpui::{div, prelude::*, px, AnyElement, Pixels};

use crate::nine_slice::single_tile;
use crate::scaling::Scale;
use crate::tile::{Component, State};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderState {
    pub value: f32,    // 0.0 ..= 1.0
    pub width: f32,    // logical target width in unscaled pixels
    pub dragging: bool,
}

/// A slider fills the given width. `value` ∈ [0, 1] positions the thumb.
pub fn slider(state: SliderState, scale: Scale) -> AnyElement {
    let track_name = crate::nine_slice::tile_name_simple(Component::SliderTrack, State::Normal);
    let thumb_name = if state.dragging {
        crate::nine_slice::tile_name_simple(Component::SliderThumb, State::Click)
    } else {
        crate::nine_slice::tile_name_simple(Component::SliderThumb, State::Normal)
    };

    let track = single_tile(&track_name, scale);
    let thumb = single_tile(&thumb_name, scale);

    let thumb_w = scale.scale(10.0);
    let target_w = scale.scale(state.width);

    // Thumb position: clamped to track minus one thumb-width.
    let max_x = target_w - thumb_w;
    let x = Pixels((state.value.clamp(0.0, 1.0)) * f32::from(max_x));

    div()
        .relative()
        .flex_none()
        .w(px(target_w))
        .h(px(scale.scale(11.0)))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(target_w))
                .h_full()
                .child(track),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left(x)
                .child(thumb),
        )
        .into_any_element()
}
