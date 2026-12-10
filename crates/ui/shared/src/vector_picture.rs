/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.625867
+ Revised: 	2026/12/10 08:01:57.369492
*/

//! Pictures drawn from SVG at the exact device-pixel size they are shown at, so they stay sharp.
//!
//! GPUI rasterizes an SVG `Image` once, at twice the SVG's own size, and lets the GPU shrink that
//! bitmap to the box. Shrinking a 1024 px bitmap to 48 px samples only a few of its pixels and
//! comes out jagged. A [`VectorPicture`] instead draws the vector straight at the box's size in
//! device pixels, and draws it again when that size changes (another display scale).

use std::sync::{Arc, Mutex, PoisonError};

use gpui_kit::{
    AnyElement, App, DevicePixels, IntoElement, Pixels, RenderImage, Size, Styled, SvgRenderer, SvgSize, Window, div,
    img,
};

/// An SVG shown as a square, kept drawn at the size last shown.
pub struct VectorPicture {
    name: &'static str,
    svg: &'static [u8],
    drawn: Mutex<Option<Drawn>>,
}

/// The bitmap for one size; `None` when drawing it failed (already logged).
struct Drawn {
    side: u32,
    image: Option<Arc<RenderImage>>,
}

impl VectorPicture {
    /// A picture of `svg`; `name` only labels its log lines, it is not shown.
    pub const fn new(name: &'static str, svg: &'static [u8]) -> Self {
        Self { name, svg, drawn: Mutex::new(None) }
    }

    /// The picture as a square `side` logical pixels wide, drawn at the window's scale.
    pub fn square(&self, side: Pixels, window: &mut Window, cx: &App) -> AnyElement {
        let device = device_side(side, window.scale_factor());
        match self.image_at(device, window, cx) {
            Some(image) => img(image).size(side).flex_none().into_any_element(),
            None => div().size(side).flex_none().into_any_element(),
        }
    }

    fn image_at(&self, side: u32, window: &mut Window, cx: &App) -> Option<Arc<RenderImage>> {
        // The cache holds no invariant a panic could break, so a poisoned lock is still usable.
        let mut drawn = self.drawn.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(current) = drawn.as_ref().filter(|current| current.side == side) {
            return current.image.clone();
        }
        let image = rasterize(&cx.svg_renderer(), self.svg, side)
            .inspect_err(|error| tracing::error!(picture = self.name, side, %error, "drawing the picture failed"))
            .ok();
        let replaced = drawn.replace(Drawn { side, image: image.clone() });
        if let Some(old) = replaced.and_then(|old| old.image) {
            // Frees the old size's bitmap from the GPU atlas instead of leaving it there unused.
            if let Err(error) = window.drop_image(old) {
                tracing::warn!(picture = self.name, %error, "freeing the previous size of the picture failed");
            }
        }
        image
    }
}

/// How many device pixels wide a box of `side` logical pixels is at `scale`.
pub fn device_side(side: Pixels, scale: f32) -> u32 {
    (f32::from(side) * scale).round().max(1.) as u32
}

/// Draws `svg` into a bitmap exactly `side` × `side` device pixels.
pub fn rasterize(renderer: &SvgRenderer, svg: &[u8], side: u32) -> Result<Arc<RenderImage>, String> {
    let parsed = renderer.parse_svg(svg).map_err(|error| error.to_string())?;
    let side = DevicePixels(i32::try_from(side).map_err(|error| error.to_string())?);
    renderer
        .render_parsed(&parsed, SvgSize::ExactSize(Size { width: side, height: side }))
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
