/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:58.016805
+ Revised: 	2026/12/09 17:10:58.016805
*/

use std::sync::Arc;

use gpui_kit::{RenderImage, SvgRenderer, px};

use super::{device_side, rasterize};

const LOGO: &[u8] = include_bytes!("../../../../../assets/branding/breren-logo-light.svg");
const APP_ICON: &[u8] = include_bytes!("../../../../../assets/icon/claudemeter.svg");

fn renderer() -> SvgRenderer {
    SvgRenderer::new(Arc::new(()))
}

fn alpha(image: &RenderImage) -> Vec<f64> {
    image.as_bytes(0).expect("one frame").as_chunks::<4>().0.iter().map(|pixel| f64::from(pixel[3])).collect()
}

/// Averages `factor` × `factor` blocks: the ideal way to shrink a bitmap.
fn box_shrink(values: &[f64], side: usize, factor: usize) -> Vec<f64> {
    let small = side / factor;
    let mut out = vec![0.; small * small];
    for (index, value) in values.iter().enumerate() {
        let (x, y) = (index % side / factor, index / side / factor);
        out[y * small + x] += value / (factor * factor) as f64;
    }
    out
}

/// Samples each pixel centre between the four nearest source pixels: how the GPU shrinks a texture.
fn bilinear_shrink(values: &[f64], side: usize, small: usize) -> Vec<f64> {
    let step = side as f64 / small as f64;
    let at = |x: usize, y: usize| values[y.min(side - 1) * side + x.min(side - 1)];
    let mut out = Vec::with_capacity(small * small);
    for y in 0..small {
        for x in 0..small {
            let (u, v) = ((x as f64 + 0.5) * step - 0.5, (y as f64 + 0.5) * step - 0.5);
            let (x0, y0, fu, fv) = (u.floor() as usize, v.floor() as usize, u.fract(), v.fract());
            let top = at(x0, y0) * (1. - fu) + at(x0 + 1, y0) * fu;
            let bottom = at(x0, y0 + 1) * (1. - fu) + at(x0 + 1, y0 + 1) * fu;
            out.push(top * (1. - fv) + bottom * fv);
        }
    }
    out
}

fn mean_difference(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>() / a.len() as f64
}

#[test]
fn draws_at_exactly_the_device_size() {
    for side in [40, 48, 50, 60, 72, 96, 144] {
        for svg in [LOGO, APP_ICON] {
            let image = rasterize(&renderer(), svg, side).expect("the SVG draws");
            let size = image.size(0);
            assert_eq!((size.width.0, size.height.0), (side as i32, side as i32));
        }
    }
}

#[test]
fn matches_a_supersampled_drawing() {
    // Drawn 8x larger and averaged down, the logo is as smooth as it can be at 48 px. The direct
    // drawing stays close to that; GPUI's own path (a 1024 px bitmap the GPU shrinks) is jagged.
    let reference = box_shrink(&alpha(&rasterize(&renderer(), LOGO, 384).expect("the SVG draws")), 384, 8);
    let direct = alpha(&rasterize(&renderer(), LOGO, 48).expect("the SVG draws"));
    let shrunk = bilinear_shrink(&alpha(&rasterize(&renderer(), LOGO, 1024).expect("the SVG draws")), 1024, 48);
    assert!(direct.iter().any(|value| *value > 250.) && direct.iter().any(|value| *value < 5.), "nothing drawn");
    let (direct_off, shrunk_off) = (mean_difference(&direct, &reference), mean_difference(&shrunk, &reference));
    assert!(direct_off < 4., "the 48 px logo is {direct_off:.2} alpha levels off a smooth drawing");
    assert!(direct_off * 3. < shrunk_off, "direct {direct_off:.2} is not clearly sharper than shrunk {shrunk_off:.2}");
}

#[test]
fn refuses_what_is_not_svg() {
    assert!(rasterize(&renderer(), b"not an svg", 48).is_err());
}

#[test]
fn device_side_rounds_to_whole_pixels() {
    assert_eq!(device_side(px(48.), 1.), 48);
    assert_eq!(device_side(px(48.), 1.25), 60);
    assert_eq!(device_side(px(48.), 1.5), 72);
    assert_eq!(device_side(px(40.), 1.75), 70);
    assert_eq!(device_side(px(48.), 2.), 96);
    assert_eq!(device_side(px(0.), 2.), 1);
}
