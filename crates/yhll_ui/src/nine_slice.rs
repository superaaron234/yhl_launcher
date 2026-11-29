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
use std::path::Path;
use std::sync::Arc;

use crate::scaling::Scale;
use crate::sheet::{Sheet, Rect};
use crate::tile::{Component, State};

/// Width/height of the cached sprite sheet PNG (declared once, used everywhere).
const SHEET_W: u32 = 257;
const SHEET_H: u32 = 234;

/// Cache: `(tile_width, tile_height, RenderImage)` for every named tile.
///
/// Stored as a plain `HashMap` (not `OnceLock`) so it's hot-swappable for
/// theme reloading in the future.
pub static mut TILE_CACHE: Option<HashMap<String, (u32, u32, Arc<RenderImage>)>> = None;

// ─────────────────────────────────────────────────────────────────────────
// Initialisation
// ─────────────────────────────────────────────────────────────────────────

/// Decode the sprite sheet PNG once and populate the tile cache.
///
/// Call this exactly once from `Launcher::new()` (or wherever your app starts).
/// Safe to call multiple times — subsequent calls are no-ops because we check
/// whether the cache is already populated.
pub fn init() {
    // Double-check we haven't already done this (useful in debug builds where
    // init() might be called twice during live reload).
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
    // 1. Load the JSON manifest
    let json_bytes = include_bytes!("assets/yhll_ui.json");
    let json_str = std::str::from_utf8(json_bytes).expect("yhll_ui.json is not UTF-8");
    let sheet: Sheet = serde_json::from_str(json_str).expect("yhll_ui.json parse failed");

    // 2. Load the PNG
    let png_bytes = include_bytes!("assets/yhll_ui.png");
    let img = image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png)
        .expect("yhll_ui.png failed to load");
    let rgba = img.to_rgba8();

    // 3. Build per-tile RenderImage values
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
// Tile + component name helpers
// ─────────────────────────────────────────────────────────────────────────

fn tile_for(name: &str) -> Option<&'static (u32, u32, Arc<RenderImage>)> {
    unsafe {
        TILE_CACHE
            .as_ref()
            .and_then(|map| map.get(name))
            .map(|t| Box::leak(Box::new(t.clone())))
            .and_then(|boxed_static_ref| {
                // we just leaked a &(u32,u32,Arc<RenderImage>) — now coerce
                // it to the right lifetime
                Some(*boxed_static_ref)
            })
    }
}

// Simpler approach — just use a direct function that returns reference
// from the mutable static via transmute (safe as long as we only read)
fn get_tile(name: &str) -> Option<&'static (u32, u32, Arc<RenderImage>)> {
    unsafe {
        let cache: *mut Option<HashMap<String, (u32, u32, Arc<RenderImage>)>> =
            &mut TILE_CACHE;
        let maybe_map = (*cache).as_ref();
        match maybe_map {
            Some(map) => {
                // 'static lifetime on the cache's contents is valid because
                // we never free TILE_CACHE (it's a static mut, effectively
                // 'static for the lifetime of the process).
                map.get(name).map(|t| {
                    // transmute 'a -> 'static — safe because TILE_CACHE lives
                    // for the whole process
                    std::mem::transmute::<
                        &(u32, u32, Arc<RenderImage>),
                        &'static (u32, u32, Arc<RenderImage>),
                    >(t)
                })
            }
            None => None,
        }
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

// ─────────────────────────────────────────────────────────────────────────
// Individual tile rendering
// ─────────────────────────────────────────────────────────────────────────

fn edge(
    name_horiz: &str,
    name_vert: &str,
    name_center: &str,
    scale: Scale,
    vertical: bool,
) -> AnyElement {
    let horizontal_resized = vertical; // edges resize perpendicular to their direction
    let primary = tile_any_edge(name_horiz, scale, horizontal_resized);
    let secondary = tile_any_edge(name_vert, scale, !horizontal_resized);
    let center = tile_any_center(name_center, scale);

    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .right_0()
        .child(primary)
        .child(secondary)
        .child(center)
        .into_any_element()
}

fn corner(name: &str, scale: Scale, top: bool, left: bool) -> AnyElement {
    let (t1, t2) = if top {
        (tile_top(name, scale), div())
    } else {
        (div(), tile_bottom(name, scale))
    };
    let (l1, l2) = if left {
        (tile_left(name, scale), div())
    } else {
        (div(), tile_right(name, scale))
    };
    div()
        .absolute()
        .top(if top { scale.scale(0.0) } else { scale.scale(0.0) })
        .left(if left { scale.scale(0.0) } else { scale.scale(0.0) })
        .child(t1)
        .child(t2)
        .child(l1)
        .child(l2)
        .into_any_element()
}

// Simplified corner: a single corner tile that doesn't stretch, positioned absolutely.
fn corner_tile(name: &str, scale: Scale, top: bool, left: bool) -> AnyElement {
    match get_tile(name) {
        Some((w, h, image)) => {
            let el = img(image.clone())
                .flex_none()
                .w(scale.scale(*w as f32))
                .h(scale.scale(*h as f32))
                .into_any_element();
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
            d.child(el).into_any_element()
        }
        None => div().into_any_element(),
    }
}

fn tile_top(name: &str, scale: Scale) -> AnyElement {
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

fn tile_bottom(name: &str, scale: Scale) -> AnyElement {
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

fn tile_left(name: &str, scale: Scale) -> AnyElement {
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

fn tile_right(name: &str, scale: Scale) -> AnyElement {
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

fn tile_any_edge(_name: &str, _scale: Scale, _horizontal: bool) -> AnyElement {
    // Helper placeholder — real edges handled by corner_top/bottom/left/right
    div().into_any_element()
}

fn tile_any_center(name: &str, scale: Scale) -> AnyElement {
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
    inner: AnyElement,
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

    let outer = div()
        .relative()
        .child(corner_tile(&tl, scale, true, true))
        .child(corner_tile(&tr, scale, true, false))
        .child(corner_tile(&bl, scale, false, true))
        .child(corner_tile(&br, scale, false, false))
        .child(tile_top(&t, scale))
        .child(tile_bottom(&b, scale))
        .child(tile_left(&l, scale))
        .child(tile_right(&r, scale));

    let center = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .right_0()
        .child(tile_any_center(&c, scale))
        .child(inner);

    outer.child(center).into_any_element()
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
