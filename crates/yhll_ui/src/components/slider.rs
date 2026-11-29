//! Horizontal slider rendered as track + thumb.

use gpui::{div, prelude::*, AnyElement};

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
/// All positioning done with Pixels.
pub fn slider(state: SliderState, scale: Scale) -> AnyElement {
    let track_name = crate::nine_slice::tile_name_simple(Component::SliderTrack, State::Normal);
    let thumb_name = if state.dragging {
        crate::nine_slice::tile_name_simple(Component::SliderThumb, State::Click)
    } else {
        crate::nine_slice::tile_name_simple(Component::SliderThumb, State::Normal)
    };

    let track = single_tile(&track_name, scale);
    let thumb = single_tile(&thumb_name, scale);

    let target_w = scale.scale(state.width);
    let track_h = scale.scale(11.0);
    let thumb_w = scale.scale(10.0);
    let max_x = target_w - thumb_w;
    let x = scale.scale(state.value.clamp(0.0, 1.0)) + px(0.0);
    // x is Pixels, but we need value * max_x — do the math in Pixels by
    // multiplying f32 * Pixels
    let x_px = gpui::px(state.value.clamp(0.0, 1.0) * (target_w.0 - thumb_w.0).max(0.0));

    div()
        .relative()
        .flex_none()
        .w(target_w)
        .h(track_h)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(target_w)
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
