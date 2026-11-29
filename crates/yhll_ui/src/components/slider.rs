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
/// All numeric work is done in f32; `px()` wraps the final values.
pub fn slider(state: SliderState, scale: Scale) -> AnyElement {
    let track_name = crate::nine_slice::tile_name_simple(Component::SliderTrack, State::Normal);
    let thumb_name = if state.dragging {
        crate::nine_slice::tile_name_simple(Component::SliderThumb, State::Click)
    } else {
        crate::nine_slice::tile_name_simple(Component::SliderThumb, State::Normal)
    };

    let track = single_tile(&track_name, scale);
    let thumb = single_tile(&thumb_name, scale);

    let thumb_w_f = scale.scale(10.0).into();
    let target_w_f: f32 = scale.scale(state.width).into();
    let max_x_f = (target_w_f - thumb_w_f).max(0.0);
    let x_f = state.value.clamp(0.0, 1.0) * max_x_f;
    let h_f = scale.scale(11.0).into();

    div()
        .relative()
        .flex_none()
        .w(px(target_w_f))
        .h(px(h_f))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(target_w_f))
                .h_full()
                .child(track),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left(px(x_f))
                .child(thumb),
        )
        .into_any_element()
}
