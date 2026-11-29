//! Horizontal slider rendered as track + thumb.

use gpui::{div, prelude::*, AnyElement, px};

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

    let ratio = scale.0;
    let target_w_px = px(state.width * ratio);
    let track_h_px = px(11.0 * ratio);
    let thumb_w_f = 10.0 * ratio;
    let max_x_f = (state.width * ratio - thumb_w_f).max(0.0);
    let x_px = px(state.value.clamp(0.0, 1.0) * max_x_f);

    div()
        .relative()
        .flex_none()
        .w(target_w_px)
        .h(track_h_px)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(target_w_px)
                .h_full()
                .child(track),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left(x_px)
                .child(thumb),
        )
        .into_any_element()
}
