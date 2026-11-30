//! Checkboxes and toggle switches.

use gpui::AnyElement;

use crate::nine_slice::{single_tile, tile_name_simple};
use crate::scaling::Scale;
use crate::tile::{Component, State};

/// 16×18 checkbox: `option_box_yes_*` when on, `option_box_no_*` when off.
pub fn checkbox(checked: bool, state: State, scale: Scale) -> AnyElement {
    let comp = if checked {
        Component::OptionBoxYes
    } else {
        Component::OptionBoxNo
    };
    single_tile(&tile_name_simple(comp, state), scale)
}

/// 20×11 toggle switch.
pub fn toggle(on: bool, state: State, scale: Scale) -> AnyElement {
    let comp = if on {
        Component::OptionSliderYes
    } else {
        Component::OptionSliderNo
    };
    single_tile(&tile_name_simple(comp, state), scale)
}
