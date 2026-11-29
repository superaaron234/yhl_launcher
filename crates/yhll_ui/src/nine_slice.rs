//! 9-slice rendering engine.
//!
//! Cuts the 257×234 sprite sheet into individual tile images at module init,
//! then assembles a 9-slice component out of 9 absolutely positioned `div`s
//! when rendering. Image tiles are stored as `Arc<RenderImage>` and read
//! from the shared `TileCache`.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use gpui::{div, img, prelude::*, AnyElement, IntoElement, RenderImage};

use crate::scaling::Scale;
use crate::sheet::Sheet;
use crate::tile::{Component, Pos, State};

/// Cached tile images: tile_name → (width, height, Arc<RenderImage>).
type TileCache = HashMap<String, (u32, u32, Arc<RenderImage>)>;

static TILES: OnceLock<TileCache> = OnceLock::new();

/// One-time initialization. Call from your `App::new` before any yhll_ui
/// components are rendered. Safe to call multiple times.
pub fn init() {
    TILES.get_or_init(|| {
        let sheet = Sheet::global();
        let img = image::load_from_memory(sheet.png_bytes())
            .expect("yhll_ui.png failed to decode as PNG");
        let rgba = img.to_rgba8();
        let (sheet_w, sheet_h) = rgba.dimensions();
        let mut cache = HashMap::with_capacity(sheet.tiles.len());
        for (name, rect) in &sheet.tiles {
            if rect.w == 0 || rect.h == 0 {
                continue;
            }
            if rect.x + rect.w > sheet_w || rect.y + rect.h > sheet_h {
                continue;
            }
            let mut cropped = image::RgbaImage::new(rect.w, rect.h);
            for y in 0..rect.h {
                for x in 0..rect.w {
                    let src = rgba.get_pixel(rect.x + x, rect.y + y);
                    *cropped.get_pixel_mut(x, y) = *src;
                }
            }
            let frame = image::Frame::new(cropped);
            let render_image = RenderImage::new([frame]);
            cache.insert(name.clone(), (rect.w, rect.h, Arc::new(render_image)));
        }
        cache
    });
}

fn get_tile(name: &str) -> Option<&'static (u32, u32, Arc<RenderImage>)> {
    TILES.get().and_then(|c| c.get(name))
}

/// Build the canonical 9-slice tile name.
pub fn tile_name(comp: Component, state: State, pos: Pos) -> String {
    let state_str = match state {
        State::NoClick => "noclick",
        State::Click => "click",
        State::Normal => "normal",
    };
    format!("{}_{}_{}", comp.as_str(), state_str, pos)
}

/// Simple single-tile name (option boxes, toggles, sliders, icons).
pub fn tile_name_simple(comp: Component, state: State) -> String {
    let state_str = match state {
        State::NoClick => "noclick",
        State::Click => "click",
        State::Normal => "normal",
    };
    format!("{}_{}", comp.as_str(), state_str)
}

fn tile_any(
    tile: &Option<(u32, u32, Arc<RenderImage>)>,
    scale: Scale,
) -> AnyElement {
    match tile {
        Some((w, h, image)) => img(image.clone())
            .w(px(scale.scale(*w as f32)))
            .h(px(scale.scale(*h as f32)))
            .object_fit(gpui::ObjectFit::Fill)
            .into_any_element(),
        None => div().into_any_element(),
    }
}

fn corner(
    tile: Option<(u32, u32, Arc<RenderImage>)>,
    top_0: bool,
    bottom_0: bool,
    left_0: bool,
    right_0: bool,
    scale: Scale,
) -> AnyElement {
    let mut d = div().absolute();
    if top_0 { d = d.top_0(); }
    if bottom_0 { d = d.bottom_0(); }
    if left_0 { d = d.left_0(); }
    if right_0 { d = d.right_0(); }
    d.child(tile_any(&Some(tile), scale))
}

/// Renders a 9-slice component. Children are placed in the center cell and
/// receive whatever space remains after the 8 border/edge cells are laid out.
pub fn nine_slice(
    comp: Component,
    state: State,
    scale: Scale,
    children: impl IntoElement,
) -> AnyElement {
    let t = |pos| get_tile(&tile_name(comp, state, pos)).cloned();

    let tl = t(Pos::TL);
    let t_tile = t(Pos::T);
    let tr = t(Pos::TR);
    let l_tile = t(Pos::L);
    let c_tile = t(Pos::C);
    let r_tile = t(Pos::R);
    let bl = t(Pos::BL);
    let b_tile = t(Pos::B);
    let br = t(Pos::BR);

    let left_w = l_tile.as_ref().map(|(w, _, _)| scale.scale(*w as f32)).unwrap_or_default();
    let right_w = r_tile.as_ref().map(|(w, _, _)| scale.scale(*w as f32)).unwrap_or_default();
    let top_h = t_tile.as_ref().map(|(_, h, _)| scale.scale(*h as f32)).unwrap_or_default();
    let bottom_h = b_tile.as_ref().map(|(_, h, _)| scale.scale(*h as f32)).unwrap_or_default();

    let tile_any_edge = |tile_ref: &Option<(u32, u32, Arc<RenderImage>)>| {
        tile_any(tile_ref, scale)
    };

    // Edges stretch along their free axis.
    let edge_t = div()
        .absolute()
        .top_0()
        .left(px(left_w))
        .right(px(right_w))
        .child(tile_any_edge(&t_tile));
    let edge_b = div()
        .absolute()
        .bottom_0()
        .left(px(left_w))
        .right(px(right_w))
        .child(tile_any_edge(&b_tile));
    let edge_l = div()
        .absolute()
        .left_0()
        .top(px(top_h))
        .bottom(px(bottom_h))
        .child(tile_any_edge(&l_tile));
    let edge_r = div()
        .absolute()
        .right_0()
        .top(px(top_h))
        .bottom(px(bottom_h))
        .child(tile_any_edge(&r_tile));

    let mut outer = div().relative().size_full();
    outer = outer
        .child(corner(tl, true, false, true, false, scale))
        .child(corner(tr, true, false, false, true, scale))
        .child(corner(bl, false, true, true, false, scale))
        .child(corner(br, false, true, false, true, scale))
        .child(edge_t)
        .child(edge_b)
        .child(edge_l)
        .child(edge_r);

    // Center cell: inset by all edges.
    let center = div()
        .absolute()
        .top(px(top_h))
        .bottom(px(bottom_h))
        .left(px(left_w))
        .right(px(right_w));

    let center = if let Some((_w, _h, cimg)) = &c_tile {
        center
            .child(
                img(cimg.clone())
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .object_fit(gpui::ObjectFit::Fill),
            )
            .child(children)
    } else {
        center.child(children)
    };

    outer.child(center).into_any_element()
}

/// A single non-9-slice tile (icon, checkbox, toggle, slider thumb).
pub fn single_tile(name: &str, scale: Scale) -> AnyElement {
    match get_tile(name) {
        Some((w, h, image)) => img(image.clone())
            .flex_none()
            .w(px(scale.scale(*w as f32)))
            .h(px(scale.scale(*h as f32)))
            .into_any_element(),
        None => div().flex_none().into_any_element(),
    }
}
