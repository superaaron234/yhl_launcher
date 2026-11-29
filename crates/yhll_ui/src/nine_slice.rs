//! Nine-slice tiling + single-tile helpers.
//!
//! GPUI 2 layout primitives are used directly — each corner / edge / center
//! is a separate absolute-positioned `img` with no box-drawing overhead.
//!
//! This module also performs the `init()` call that decodes and caches the
//! sprite sheet once at startup.

use gpui::{
    div, img, prelude::*, AnyElement, IntoElement, ObjectFit, RenderImage,
};
use std::collections::HashMap;
use std::sync::Arc;

use crate::scaling::Scale;
use crate::sheet::Sheet;
use crate::tile::{Component, State};

/// Cache: `(tile_width, tile_height, RenderImage)` for every named tile.
pub static mut TILE_CACHE: Option<HashMap<String, (u32, u32, Arc<RenderImage>)>> = None;

// ─────────────────────────────────────────────────────────────────────────
// Initialisation
// ─────────────────────────────────────────────────────────────────────────

/// Decode the sprite sheet PNG once and populate the tile cache.
///
/// Call this exactly once from `Launcher::new()` (or wherever your app starts).
pub fn init() {
    let already_done = unsafe { TILE_CACHE.is_some() };
    if already_done {
        return;
    }
    let cache = build_cache();
    unsafe {
        TILE_CACHE = Some(cache);
    }
}

fn build_cache() -> HashMap<String, (u32, u32, Arc<RenderImage>)> {
    let json_bytes = include_bytes!("../assets/yhll_ui.json");
    let json_str = std::str::from_utf8(json_bytes).expect("yhll_ui.json is not UTF-8");
    let sheet: Sheet = serde_json::from_str(json_str).expect("yhll_ui.json parse failed");

    let png_bytes = include_bytes!("../assets/yhll_ui.png");
    let img = image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png)
        .expect("yhll_ui.png failed to load");
    let rgba = img.to_rgba8();

    let mut out = HashMap::with_capacity(sheet.tiles.len());
    for (name, rect) in &sheet.tiles {
        if rect.w == 0 || rect.h == 0 {
            continue;
        }
        let mut cropped = image::RgbaImage::new(rect.w, rect.h);
        for y in 0..rect.h {
            for x in 0..rect.w {
                let p = rgba.get_pixel(rect.x + x, rect.y + y);
                *cropped.get_pixel_mut(x, y) = *p;
            }
        }
        let frame = image::Frame::new(cropped);
        let ri = RenderImage::new([frame]);
        out.insert(name.clone(), (rect.w, rect.h, Arc::new(ri)));
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────
// Tile lookup
// ─────────────────────────────────────────────────────────────────────────

/// Look up a tile by name, returning a reference into the process-lifetime cache.
fn get_tile(name: &str) -> Option<&'static (u32, u32, Arc<RenderImage>)> {
    unsafe {
        let cache: *mut Option<HashMap<String, (u32, u32, Arc<RenderImage>)>> =
            &mut TILE_CACHE;
        (*cache).as_ref().and_then(|map| map.get(name)).map(|t| {
            std::mem::transmute::<&(u32, u32, Arc<RenderImage>), &'static (u32, u32, Arc<RenderImage>)>(t)
        })
    }
}

fn tile_name(comp: Component, state: State, part: &str) -> String {
    let state_str = match state {
        State::NoClick => "noclick",
        State::Click => "click",
        State::Normal => "normal",
    };
    format!("{}_{}_{}", comp.as_str(), state_str, part)
}

/// Build a tile name for a *simple* component (no 9-slice suffix — used for
/// checkboxes, icons, sliders, …).
pub fn tile_name_simple(comp: Component, state: State) -> String {
    let state_str = match state {
        State::NoClick => "noclick",
        State::Click => "click",
        State::Normal => "normal",
    };
    format!("{}_{}", comp.as_str(), state_str)
}

// ─────────────────────────────────────────────────────────────────────────
// Individual tile renderers — each returns an absolute-positioned AnyElement
// ─────────────────────────────────────────────────────────────────────────

/// Corner tile (fixed-size, no stretching).
fn corner(name: &str, scale: Scale, top: bool, left: bool) -> AnyElement {
    match get_tile(name) {
        Some((w, h, image)) => {
            let mut d = div().absolute();
            if top {
                d = d.top_0();
            } else {
                d = d.bottom_0();
            }
            if left {
                d = d.left_0();
            } else {
                d = d.right_0();
            }
            d.child(
                img(image.clone())
                    .flex_none()
                    .w(scale.scale(*w as f32))
                    .h(scale.scale(*h as f32))
            ).into_any_element()
        }
        None => div().into_any_element(),
    }
}

/// Edge tile — stretches along one axis only.
fn edge_top(name: &str, scale: Scale) -> AnyElement {
    match get_tile(name) {
        Some((_, h, image)) => img(image.clone())
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(scale.scale(*h as f32))
            .object_fit(ObjectFit::Fill)
            .into_any_element(),
        None => div().into_any_element(),
    }
}

fn edge_bottom(name: &str, scale: Scale) -> AnyElement {
    match get_tile(name) {
        Some((_, h, image)) => img(image.clone())
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .h(scale.scale(*h as f32))
            .object_fit(ObjectFit::Fill)
            .into_any_element(),
        None => div().into_any_element(),
    }
}

fn edge_left(name: &str, scale: Scale) -> AnyElement {
    match get_tile(name) {
        Some((w, _, image)) => img(image.clone())
            .absolute()
            .left_0()
            .top_0()
            .bottom_0()
            .w(scale.scale(*w as f32))
            .object_fit(ObjectFit::Fill)
            .into_any_element(),
        None => div().into_any_element(),
    }
}

fn edge_right(name: &str, scale: Scale) -> AnyElement {
    match get_tile(name) {
        Some((w, _, image)) => img(image.clone())
            .absolute()
            .right_0()
            .top_0()
            .bottom_0()
            .w(scale.scale(*w as f32))
            .object_fit(ObjectFit::Fill)
            .into_any_element(),
        None => div().into_any_element(),
    }
}

fn center_fill(name: &str, _scale: Scale) -> AnyElement {
    match get_tile(name) {
        Some((_, _, image)) => img(image.clone())
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .right_0()
            .object_fit(ObjectFit::Fill)
            .into_any_element(),
        None => div().into_any_element(),
    }
}

// ─────────────────────────────────────────────────────────────────────────
// Public API
// ─────────────────────────────────────────────────────────────────────────

/// Build a 9-slice UI panel from the sprite sheet.
///
/// `comp` selects which sprite ("cube", "blank_cube", "tool_tip", …).
/// `state` picks the pointer state ("normal", "click", "noclick").
/// `inner` is laid out in the stretched center region.
pub fn nine_slice(
    comp: Component,
    state: State,
    scale: Scale,
    inner: impl IntoElement,
) -> AnyElement {
    let tl = tile_name(comp, state, "TL");
    let tr = tile_name(comp, state, "TR");
    let bl = tile_name(comp, state, "BL");
    let br = tile_name(comp, state, "BR");
    let t = tile_name(comp, state, "T");
    let b = tile_name(comp, state, "B");
    let l = tile_name(comp, state, "L");
    let r = tile_name(comp, state, "R");
    let c = tile_name(comp, state, "C");

    let center = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .right_0()
        .child(center_fill(&c, scale))
        .child(inner);

    div()
        .relative()
        .child(corner(&tl, scale, true, true))
        .child(corner(&tr, scale, true, false))
        .child(corner(&bl, scale, false, true))
        .child(corner(&br, scale, false, false))
        .child(edge_top(&t, scale))
        .child(edge_bottom(&b, scale))
        .child(edge_left(&l, scale))
        .child(edge_right(&r, scale))
        .child(center)
        .into_any_element()
}

/// A single non-9-slice tile (icon, checkbox, toggle, slider thumb).
pub fn single_tile(name: &str, scale: Scale) -> AnyElement {
    match get_tile(name) {
        Some((w, h, image)) => img(image.clone())
            .flex_none()
            .w(scale.scale(*w as f32))
            .h(scale.scale(*h as f32))
            .into_any_element(),
        None => div().flex_none().into_any_element(),
    }
}
