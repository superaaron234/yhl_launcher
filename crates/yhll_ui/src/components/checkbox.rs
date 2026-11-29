//! Checkbox (yes/no option box) rendered as a single 16×16 tile.

use gpui::{div, prelude::*, AnyElement};

use crate::nine_slice::single_tile;
use crate::scaling::Scale;
use crate::tile::{Component, State};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckboxState {
    Checked,
    Unchecked,
    Disabled,
}

pub fn checkbox(state: CheckboxState, scale: Scale) -> AnyElement {
    let (comp, tile_state) = match state {
        CheckboxState::Checked => (Component::OptionBoxYes, State::Normal),
        CheckboxState::Unchecked => (Component::OptionBoxNo, State::Normal),
        CheckboxState::Disabled => (Component::OptionBoxNo, State::NoClick),
    };
    let name = crate::nine_slice::tile_name_simple(comp, tile_state);
    single_tile(&name, scale)
}
