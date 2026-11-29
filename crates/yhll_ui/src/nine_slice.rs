//! 9-slice rendering engine.
//!
//! Cuts the 257×234 sprite sheet into individual tile images at module init,
//! then assembles a 9-slice component out of 9 absolutely positioned `div`s
//! when rendering.
//!
//! Stretch rules:
//!
//! | Position | Horizontal | Vertical | Size source |
//! |----------|-----------|----------|-------------|
//! | TL / TR / BL / BR | fixed | fixed | tile's own width/height |
//! | L / R | fixed width, flex height | flex | tile's own width; height = 100% minus corners |
//! | T / B | flex width | fixed height | tile's own height; width = 100% minus corners |
//! | C | flex | flex | fills the remaining inset |

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use gpui::{div, img, prelude::*, AnyElement, RenderImage};

use crate::scaling::Scale;
use crate::sheet::Sheet;
use crate::tile::{Component, Pos, State};

/// Cached tile images: tile_name → (width, height, Arc<RenderImage>).
type TileCache = HashMap<String, (u32, u32, Arc<RenderImage>)>;

static TILES: OnceLock<TileCache> = OnceLock::new();

/// One-time initialization. Call from your `App::new` before any yhll_ui
/// components are rendered. Safe to call multiple times; the inner cache is
/// populated exactly once.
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
            let tile = rgba.view(rect.x, rect.y, rect.w, rect.h);
            let owned = tile.to_image();
            let frame = image::Frame::new(rgba_to_slice(&owned));
            let render_image = RenderImage::new([frame]);
            cache.insert(name.clone(), (rect.w, rect.h, Arc::new(render_image)));
        }
        cache
    });
}

fn rgba_to_slice(img: &image::RgbaImage) -> Vec<u8> {
    let mut out = Vec::with_capacity(img.len());
    for pixel in img.pixels() {
        out.extend_from_slice(&pixel.0);
    }
    out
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

/// Simple single-tile name (for option boxes, toggles, sliders, icons).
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
        Some((w, h, img)) => img(img.clone())
            .size(px(scale.scale(*w as f32)), px(scale.scale(*h as f32)))
            .object_fit(gpui::ObjectFit::Fill)
            .into_any_element(),
        None => div().into_any_element(),
    }
}

/// Renders a 9-slice component. Children are placed in the center cell and
/// therefore receive the remaining space after all 8 border/edge cells are
/// laid out.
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

    // Collect fixed sizes from corner/edge tiles (in scaled points).
    let left_w = l_tile.as_ref().map(|(w, _, _)| scale.scale(*w as f32)).unwrap_or_default();
    let right_w = r_tile.as_ref().map(|(w, _, _)| scale.scale(*w as f32)).unwrap_or_default();
    let top_h = t_tile.as_ref().map(|(_, h, _)| scale.scale(*h as f32)).unwrap_or_default();
    let bottom_h = b_tile.as_ref().map(|(_, h, _)| scale.scale(*h as f32)).unwrap_or_default();

    // Each tile is a single absolute-positioned div with an img child.
    let tile_img = |tile: &Option<(u32, u32, Arc<RenderImage>)>| match tile {
        Some((w, h, img)) => img(img.clone())
            .size(px(scale.scale(*w as f32)), px(scale.scale(*h as f32)))
            .object_fit(gpui::ObjectFit::Fill)
            .into_any_element(),
        None => div().into_any_element(),
    };

    let corner = |tile, top, bottom, left, right| {
        div()
            .absolute()
            .top(top.map(px))
            .bottom(bottom.map(px))
            .left(left.map(px))
            .right(right.map(px))
            .child(tile_img(&tile))
    };

    // Edges stretch along their free axis.
    let edge_t = || {
        div()
            .absolute()
            .top(px(0.0))
            .left(px(left_w))
            .right(px(right_w))
            .child(tile_img(&t_tile))
    };
    let edge_b = || {
        div()
            .absolute()
            .bottom(px(0.0))
            .left(px(left_w))
            .right(px(right_w))
            .child(tile_img(&b_tile))
    };
    let edge_l = || {
        div()
            .absolute()
            .left(px(0.0))
            .top(px(top_h))
            .bottom(px(bottom_h))
            .child(tile_img(&l_tile))
    };
    let edge_r = || {
        div()
            .absolute()
            .right(px(0.0))
            .top(px(top_h))
            .bottom(px(bottom_h))
            .child(tile_img(&r_tile))
    };

    let mut outer = div().relative().size_full();
    outer = outer
        .child(corner(tl, Some(0.0), None, Some(0.0), None))
        .child(corner(tr, Some(0.0), None, None, Some(0.0)))
        .child(corner(bl, None, Some(0.0), Some(0.0), None))
        .child(corner(br, None, Some(0.0), None, Some(0.0)))
        .child(edge_t())
        .child(edge_b())
        .child(edge_l())
        .child(edge_r());

    // Center cell: inset by all edges. Contains children.
    let center = div()
        .absolute()
        .top(px(top_h))
        .bottom(px(bottom_h))
        .left(px(left_w))
        .right(px(right_w));

    let center = if let Some((_w, _h, img)) = &c_tile {
        center
            .child(
                img(img.clone())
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
        Some((w, h, img)) => img(img.clone())
            .flex_none()
            .size(px(scale.scale(*w as f32)), px(scale.scale(*h as f32)))
            .into_any_element(),
        None => div().flex_none().into_any_element(),
    }
}

/// Render the full sprite sheet tile image as an ImageSource (convenience for
/// callers that want to slice it themselves, e.g. non-9-slice icons).
pub fn raw_sheet() -> gpui::ImageSource {
    Sheet::global().image_source()
}
