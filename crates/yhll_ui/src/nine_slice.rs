//! Nine-slice rendering from the sprite sheet.
//!
//! Every visual element in the launcher comes from `assets/yhll_ui.png`, sliced
//! with the rects in `assets/yhll_ui.json`:
//!
//! * `cube_*`        — bordered orange button (TL/TR/BL/BR/T/B/L/R/C, 8 px border)
//! * `blank_cube_*`  — plain paper panel, same nine-slice layout
//! * `tool_tip_*`    — tooltip, same layout, no pointer states
//! * `option_box_yes/no_*` — 16×18 checkbox
//! * `option_slider_yes/no` — 20×11 toggle switch
//! * `slider_ttack` + `slider_thumb_*` — 56×11 track with a 10×11 thumb
//! * `icon_*`        — 16 icons
//!
//! Paint order matters: centre → edges → corners → content. The centre tile is
//! opaque, so anything drawn after it would be hidden.
//!
//! This module also decodes the sheet (once, at start-up) into a tile cache.

use gpui::{
    div, img, prelude::*, px, AnyElement, IntoElement, ObjectFit, Pixels, RenderImage,
};
use std::collections::HashMap;
use std::sync::Arc;

use crate::scaling::Scale;
use crate::sheet::Sheet;
use crate::tile::{Component, State};

/// `(tile width, tile height, image)` for every named tile.
pub static mut TILE_CACHE: Option<HashMap<String, (u32, u32, Arc<RenderImage>)>> = None;

// ─────────────────────────────────────────────────────────────────────────────
// Initialisation
// ─────────────────────────────────────────────────────────────────────────────

/// Decode the sprite sheet once. Safe to call more than once.
///
/// Never panics: this runs inside `Launcher::new`, which AppKit calls from
/// `applicationDidFinishLaunching` — a panic there is converted to an
/// Objective-C exception and aborts the process (`objc_exception_rethrow` →
/// `std::terminate`). A broken sheet must degrade, not crash.
pub fn init() {
    if unsafe { TILE_CACHE.is_some() } {
        return;
    }
    let cache = build_cache();
    unsafe {
        TILE_CACHE = Some(cache);
    }
}

fn build_cache() -> HashMap<String, (u32, u32, Arc<RenderImage>)> {
    let mut out: HashMap<String, (u32, u32, Arc<RenderImage>)> = HashMap::new();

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

    let png_bytes = include_bytes!("../assets/yhll_ui.png");
    let rgba = match image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png) {
        Ok(dynamic) => dynamic.to_rgba8(),
        Err(error) => {
            eprintln!("yhll_ui: cannot decode yhll_ui.png ({error}); drawing unskinned UI");
            return out;
        }
    };

    let (sheet_w, sheet_h) = rgba.dimensions();
    for (name, rect) in sheet.tiles() {
        if rect.w == 0 || rect.h == 0 {
            continue;
        }
        // The sheet was exported with slice guides drawn between the tiles: a
        // `#00ff1a` row above each tile, `#ff0000` below, `#001aff` to the left
        // and `#ffe380` to the right. They are annotations, not art, and the
        // tile's `y` points at the green one. Step over it, or every button and
        // panel would paint a bright green line along its top edge.
        let y0 = if starts_with_guide_row(&rgba, rect) {
            rect.y + 1
        } else {
            rect.y
        };
        if rect.x + rect.w > sheet_w || y0 + rect.h > sheet_h {
            eprintln!(
                "yhll_ui: tile {name} ({}x{} at {}, {}) exceeds the {sheet_w}x{sheet_h} sheet",
                rect.w, rect.h, rect.x, rect.y
            );
            continue;
        }

        let mut cropped = image::RgbaImage::new(rect.w, rect.h);
        for y in 0..rect.h {
            for x in 0..rect.w {
                *cropped.get_pixel_mut(x, y) = *rgba.get_pixel(rect.x + x, y0 + y);
            }
        }
        let render = RenderImage::new([image::Frame::new(cropped)]);
        out.insert(name, (rect.w, rect.h, Arc::new(render)));
    }

    out
}

/// True when the sheet row at `rect.y` is the packer's green slice guide rather
/// than part of the tile.
fn starts_with_guide_row(image: &image::RgbaImage, rect: crate::sheet::Rect) -> bool {
    let (width, height) = image.dimensions();
    if rect.y >= height || rect.x >= width {
        return false;
    }
    let end = (rect.x + rect.w).min(width);
    let mut guide = 0u32;
    for x in rect.x..end {
        let p = image.get_pixel(x, rect.y).0;
        if p[0] == 0 && p[1] == 255 && p[2] == 26 {
            guide += 1;
        }
    }
    guide * 2 >= rect.w
}

// ─────────────────────────────────────────────────────────────────────────────
// Tile lookup
// ─────────────────────────────────────────────────────────────────────────────

fn get_tile(name: &str) -> Option<&'static (u32, u32, Arc<RenderImage>)> {
    unsafe {
        let cache: *mut Option<HashMap<String, (u32, u32, Arc<RenderImage>)>> = &mut TILE_CACHE;
        (*cache).as_ref().and_then(|map| map.get(name)).map(|tile| {
            // The cache lives for the whole process, so widening the lifetime is sound.
            std::mem::transmute::<
                &(u32, u32, Arc<RenderImage>),
                &'static (u32, u32, Arc<RenderImage>),
            >(tile)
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

/// Tile name of a single-tile component (checkbox, toggle, thumb, track, icon).
pub fn tile_name_simple(comp: Component, state: State) -> String {
    if comp.has_states() {
        format!("{}_{}", comp.as_str(), state.as_str())
    } else {
        comp.as_str().to_string()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tile painters
// ─────────────────────────────────────────────────────────────────────────────

fn corner(name: &str, scale: Scale, top: bool, left: bool) -> AnyElement {
    let mut wrapper = div().absolute();
    wrapper = if top { wrapper.top_0() } else { wrapper.bottom_0() };
    wrapper = if left { wrapper.left_0() } else { wrapper.right_0() };

    match get_tile(name) {
        Some((w, h, image)) => wrapper
            .child(
                img(image.clone())
                    .flex_none()
                    .w(scale.scale(*w as f32))
                    .h(scale.scale(*h as f32)),
            )
            .into_any_element(),
        None => wrapper.into_any_element(),
    }
}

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

fn centre_fill(name: &str) -> AnyElement {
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

/// Border thickness on each side, straight from the sheet's edge tiles.
fn insets(comp: Component, state: State, scale: Scale) -> (Pixels, Pixels, Pixels, Pixels) {
    let size = |part: &str, horizontal: bool| -> f32 {
        match get_tile(&tile_name(comp, state, part)) {
            Some((w, h, _)) => {
                if horizontal {
                    *w as f32 * scale.0
                } else {
                    *h as f32 * scale.0
                }
            }
            None => 8.0 * scale.0,
        }
    };
    // (top, right, bottom, left)
    (px(size("T", false)), px(size("R", true)), px(size("B", false)), px(size("L", true)))
}

// ─────────────────────────────────────────────────────────────────────────────
// Public API
// ─────────────────────────────────────────────────────────────────────────────

/// Build a nine-slice box. `inner` is laid out in the stretched centre region.
pub fn nine_slice(
    comp: Component,
    state: State,
    scale: Scale,
    inner: impl IntoElement,
) -> AnyElement {
    let c = tile_name(comp, state, "C");
    let t = tile_name(comp, state, "T");
    let b = tile_name(comp, state, "B");
    let l = tile_name(comp, state, "L");
    let r = tile_name(comp, state, "R");
    let tl = tile_name(comp, state, "TL");
    let tr = tile_name(comp, state, "TR");
    let bl = tile_name(comp, state, "BL");
    let br = tile_name(comp, state, "BR");

    let (top, right, bottom, left) = insets(comp, state, scale);

    div()
        .relative()
        // Centre first: it is opaque and everything else is drawn over it.
        .child(centre_fill(&c))
        .child(edge_top(&t, scale))
        .child(edge_bottom(&b, scale))
        .child(edge_left(&l, scale))
        .child(edge_right(&r, scale))
        .child(corner(&tl, scale, true, true))
        .child(corner(&tr, scale, true, false))
        .child(corner(&bl, scale, false, true))
        .child(corner(&br, scale, false, false))
        // Content sits in normal flow so the box sizes to it.
        .child(div().relative().pt(top).pr(right).pb(bottom).pl(left).child(inner))
        .into_any_element()
}

/// A single tile (icon, checkbox, toggle, slider thumb, slider track).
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

/// Natural (unscaled) width/height of a tile, for layout maths.
pub fn tile_size(name: &str) -> Option<(f32, f32)> {
    get_tile(name).map(|(w, h, _)| (*w as f32, *h as f32))
}

/// One tile stretched to an explicit size (used for the slider track).
pub fn stretched_tile(name: &str, width: Pixels, height: Pixels) -> AnyElement {
    match get_tile(name) {
        Some((_, _, image)) => img(image.clone())
            .flex_none()
            .w(width)
            .h(height)
            .object_fit(ObjectFit::Fill)
            .into_any_element(),
        None => div().flex_none().w(width).h(height).into_any_element(),
    }
}
