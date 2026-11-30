//! Slider: the sheet's 56×11 track, stretched to the requested width, plus the
//! 10×11 thumb positioned along it.

use gpui::{div, prelude::*, px, AnyElement};

use crate::nine_slice::{single_tile, stretched_tile, tile_name_simple, tile_size};
use crate::scaling::Scale;
use crate::tile::{Component, State};

/// Slider geometry: `value` in `0.0..=1.0`, `width` in unscaled pixels.
#[derive(Debug, Clone, Copy)]
pub struct SliderState {
    pub value: f32,
    pub width: f32,
    pub dragging: bool,
}

/// Track stretched to `width`, thumb placed at `value`.
pub fn slider(state: SliderState, scale: Scale) -> AnyElement {
    let track_name = tile_name_simple(Component::SliderTrack, State::Normal);
    let thumb_state = if state.dragging { State::Click } else { State::Normal };
    let thumb_name = tile_name_simple(Component::SliderThumb, thumb_state);

    let track_h = tile_size(&track_name).map(|(_, h)| h).unwrap_or(11.0);
    let thumb_w = tile_size(&thumb_name).map(|(w, _)| w).unwrap_or(10.0);

    let width = px(state.width * scale.0);
    let height = px(track_h * scale.0);
    let travel = (state.width - thumb_w).max(0.0) * scale.0;
    let offset = px(state.value.clamp(0.0, 1.0) * travel);

    div()
        .relative()
        .flex_none()
        .w(width)
        .h(height)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .child(stretched_tile(&track_name, width, height)),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left(offset)
                .child(single_tile(&thumb_name, scale)),
        )
        .into_any_element()
}
