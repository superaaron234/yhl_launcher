//! Tile position, component kind, and visual state enums.
//!
//! The sprite sheet is organized by component kind (cube, blank_cube, option_box,
//! option_slider, slider_track, slider_thumb, tool_tip, icons) and visual state
//! (noclick, click, normal). Each 9-slice component is then further indexed by
//! position (TL, T, TR, L, C, R, BL, B, BR).

use std::fmt;

/// Position within a 9-slice grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pos {
    TL, // top-left corner (fixed)
    T,  // top-middle border (horizontally stretchable)
    TR, // top-right corner (fixed)
    L,  // left-middle border (vertically stretchable)
    C,  // center (freely stretchable both axes)
    R,  // right-middle border (vertically stretchable)
    BL, // bottom-left corner (fixed)
    B,  // bottom-middle border (horizontally stretchable)
    BR, // bottom-right corner (fixed)
}

impl Pos {
    /// Stretch rule: may this position stretch along the horizontal axis?
    pub fn stretches_h(self) -> bool {
        matches!(self, Pos::C | Pos::T | Pos::B)
    }
    /// Stretch rule: may this position stretch along the vertical axis?
    pub fn stretches_v(self) -> bool {
        matches!(self, Pos::C | Pos::L | Pos::R)
    }
    pub const ALL_9: [Pos; 9] = [
        Pos::TL, Pos::T, Pos::TR,
        Pos::L,  Pos::C, Pos::R,
        Pos::BL, Pos::B, Pos::BR,
    ];
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Pos::TL => "TL", Pos::T => "T", Pos::TR => "TR",
            Pos::L => "L",  Pos::C => "C", Pos::R => "R",
            Pos::BL => "BL", Pos::B => "B", Pos::BR => "BR",
        };
        f.write_str(s)
    }
}

/// Visual state of a tile (pointer / press state).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// Not clickable (decorative, default)
    NoClick,
    /// Mouse is pressed down
    Click,
    /// Normal / hover / default interactive state
    Normal,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::NoClick => "noclick",
            State::Click => "click",
            State::Normal => "normal",
        }
    }
}

/// A named 9-slice component or icon from the sprite sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Component {
    /// A blank 9-slice cube (no border decoration, used for panels)
    BlankCube,
    /// A decorated 9-slice cube (buttons, prominent boxes)
    Cube,
    /// Yes-checked option box (state: NoClick/Click/Normal; also Animation variants)
    OptionBoxYes,
    /// No-checked option box
    OptionBoxNo,
    /// Yes state slider (toggle)
    OptionSliderYes,
    /// No state slider (toggle)
    OptionSliderNo,
    /// Slider track (background of slider bar)
    SliderTrack,
    /// Slider thumb (draggable handle)
    SliderThumb,
    /// Tooltip 9-slice panel
    ToolTip,
}

impl Component {
    pub fn as_str(self) -> &'static str {
        match self {
            Component::BlankCube => "blank_cube",
            Component::Cube => "cube",
            Component::OptionBoxYes => "option_box_yes",
            Component::OptionBoxNo => "option_box_no",
            Component::OptionSliderYes => "option_slider_yes",
            Component::OptionSliderNo => "option_slider_no",
            Component::SliderTrack => "slider_ttack", // sic — matches JSON typo
            Component::SliderThumb => "slider_thumb",
            Component::ToolTip => "tool_tip",
        }
    }

    /// Whether the sheet stores `noclick` / `click` / `normal` variants.
    ///
    /// `tool_tip` and `slider_ttack` are drawn once, with no state suffix, so their
    /// tile names are `tool_tip_C` / `slider_ttack` instead of `tool_tip_normal_C`.
    pub fn has_states(self) -> bool {
        !matches!(self, Component::ToolTip | Component::SliderTrack)
    }
}

/// Named pixel icon from the sprite sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Up,
    Down,
    Fullscreen,
    Windo,
    King,
    Gem,
    Lift,
    Right,
    Start,
    Stop,
    Msg,
    File,
    Information,
    Server,
    Alert,
    Sort,
    Part,
}

impl Icon {
    pub fn as_str(self) -> &'static str {
        match self {
            Icon::Up => "icon_up",
            Icon::Down => "icon_down",
            Icon::Fullscreen => "icon_fullscreen",
            Icon::Windo => "icon_windo",
            Icon::King => "icon_king",
            Icon::Gem => "icon_gem",
            Icon::Lift => "icon_lift",
            Icon::Right => "icon_right",
            Icon::Start => "icon_start",
            Icon::Stop => "icon_stop",
            Icon::Msg => "icon_msg",
            Icon::File => "icon_file",
            Icon::Information => "icon_infomation",
            Icon::Server => "icon_server",
            Icon::Alert => "icon_alert",
            Icon::Sort => "icon_sort",
            Icon::Part => "part",
        }
    }

    pub const ALL: [Icon; 17] = [
        Icon::Up, Icon::Down, Icon::Fullscreen, Icon::Windo, Icon::King, Icon::Gem,
        Icon::Lift, Icon::Right, Icon::Start, Icon::Stop, Icon::Msg, Icon::File,
        Icon::Information, Icon::Server, Icon::Alert, Icon::Sort, Icon::Part,
    ];
}
