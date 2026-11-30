//! Nine-slice tiling + single-tile helpers.
//!
//! GPUI 2 layout primitives are used directly — each corner / edge / center
//! is a separate absolute-positioned `img` with no box-drawing overhead.
//!
//! This module also performs the `init()` call that decodes and caches the
//! sprite sheet once at startup.

use gpui::{
    div, img, prelude::*, px, AnyElement, IntoElement, ObjectFit, Pixels, RenderImage,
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
    let mut out: HashMap<String, (u32, u32, Arc<RenderImage>)> = HashMap::new();

    // 1. Load the JSON manifest. A bad manifest must degrade to "no tiles", never panic:
    //    init() runs from Launcher::new inside an ObjC callback, where a Rust panic is
    //    converted into an uncaught NSException and aborts the whole app.
    let json_bytes = include_bytes!("../assets/yhll_ui.json");
    let sheet: Sheet = match std::str::from_utf8(json_bytes)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str::<Sheet>(text).map_err(|e| e.to_string()))
    {
        Ok(sheet) => sheet,
        Err(error) => {
            eprintln!("yhll_ui: cannot parse yhll_ui.json ({error}); drawing unskinned UI");
            return out;
        }
    };

    // 2. Decode the PNG.
    let png_bytes = include_bytes!("../assets/yhll_ui.png");
    let rgba = match image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png) {
        Ok(dynamic) => dynamic.to_rgba8(),
        Err(error) => {
            eprintln!("yhll_ui: cannot decode yhll_ui.png ({error}); drawing unskinned UI");
            return out;
        }
    };

    // 3. Crop every tile. Skip empty or out-of-bounds entries — `get_pixel` panics
    //    outside the image, and a panic here would abort the app.
    let (img_w, img_h) = rgba.dimensions();
    for (name, rect) in sheet.tiles() {
        if rect.w == 0 || rect.h == 0 {
            continue;
        }
        if rect.x + rect.w > img_w || rect.y + rect.h > img_h {
            eprintln!(
                "yhll_ui: tile {name} ({}x{} at {}, {}) exceeds the {img_w}x{img_h} sheet",
                rect.w, rect.h, rect.x, rect.y
            );
            continue;
        }

        let mut cropped = image::RgbaImage::new(rect.w, rect.h);
        for y in 0..rect.h {
            for x in 0..rect.w {
                let pixel = rgba.get_pixel(rect.x + x, rect.y + y);
                *cropped.get_pixel_mut(x, y) = *pixel;
            }
        }
        let frame = image::Frame::new(cropped);
        let render = RenderImage::new([frame]);
        out.insert(name, (rect.w, rect.h, Arc::new(render)));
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
    if comp.has_states() {
        format!("{}_{}_{}", comp.as_str(), state.as_str(), part)
    } else {
        format!("{}_{}", comp.as_str(), part)
    }
}

/// Build a tile name for a *simple* component (no 9-slice suffix — used for
/// checkboxes, icons, sliders, …).
pub fn tile_name_simple(comp: Component, state: State) -> String {
    if comp.has_states() {
        format!("{}_{}", comp.as_str(), state.as_str())
    } else {
        comp.as_str().to_string()
    }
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

    // The content sits in normal flow so the box sizes to what it contains; the nine
    // tiles are absolutely positioned and stretch to that size. Its padding keeps the
    // content clear of the border.
    let inset = corner_inset(&tl, &tr, scale);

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
        .child(center_fill(&c, scale))
        .child(div().relative().p(inset).child(inner))
        .into_any_element()
}

/// Border thickness, taken from the top-left corner tile so odd sheets still work.
fn corner_inset(tl: &str, tr: &str, scale: Scale) -> Pixels {
    let pick = get_tile(tl).or_else(|| get_tile(tr));
    match pick {
        Some((w, h, _)) => px((*w).max(*h) as f32 * scale.0),
        None => scale.scale(8.0),
    }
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
