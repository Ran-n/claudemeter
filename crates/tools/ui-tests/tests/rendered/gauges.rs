/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:07:07.189243
+ Revised: 	2026/12/10 16:32:38.375238
*/

//! The gauges' figures are placed: measured on the capture, each percentage's ink is centred
//! across its arc and sits just above the circle's centre (as `ui/meter/src/gauge.rs` places
//! it), and the gauges are spread evenly across the window.

use serde_json::{Value, json};
use ui_tests::Image;
use ui_tests::snapshot;

use crate::screens::{MINIMUM, NORMAL};
use crate::{Case, Shared};

/// How far, in device pixels, a centre may be from where it belongs (glyphs round to pixels).
const TOLERANCE: f64 = 1.5;
/// The gauge's track thickness and the figure's lift over the circle's centre, as `gauge.rs`
/// sets them: shares of the gauge's size and of the radius.
const STROKE_SHARE: f64 = 0.094;
const FIGURE_LIFT_SHARE: f64 = 0.08;

pub fn cases() -> Vec<Case> {
    let variants = [
        ("light", "english", NORMAL),
        ("dark", "english", NORMAL),
        ("dark", "english", MINIMUM),
        ("light", "spanish", NORMAL),
    ];
    variants
        .into_iter()
        .map(|(theme, language, size)| -> Case {
            let name = format!("gauges centred {theme} {language} {}x{}", size.0, size.1);
            (name, Box::new(move |shared: &mut Shared| centred(shared, theme, language, size)))
        })
        .collect()
}

fn centred(shared: &mut Shared, theme: &str, language: &str, size: (u32, u32)) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"meter","theme":theme,"language":language}), size)?;
    let state = app.state()?;
    let image = app.capture()?;
    let result = check(&image, &state);
    app.show(json!({"page":"meter"}), NORMAL)?;
    result.or_else(|error| {
        let name = format!("gauges-{theme}-{language}");
        snapshot::keep_failed(&name, &image)?;
        Err(format!("{error}; see target/ui-test-output/{name}-actual.png"))
    })
}

#[derive(Debug, Clone, Copy)]
struct Box2 {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

impl Box2 {
    fn centre(self) -> (f64, f64) {
        (f64::from(self.left + self.right) / 2., f64::from(self.top + self.bottom) / 2.)
    }

    /// Where an arc's figure belongs: centred across it, just above its circle's centre. The arc
    /// is as wide as its circle plus one stroke, and its top is the circle's top less half a stroke.
    fn figure_spot(self) -> (f64, f64) {
        let width = f64::from(self.right - self.left);
        let stroke = STROKE_SHARE * (width + 2.);
        let radius = (width - stroke) / 2.;
        let centre_y = f64::from(self.top) + stroke / 2. + radius;
        (self.centre().0, centre_y - FIGURE_LIFT_SHARE * radius)
    }
}

fn check(image: &Image, state: &Value) -> Result<(), String> {
    let token = |name: &str| hex(state["colors"][name].as_str().unwrap_or_default());
    let (track, fill, text) = (token("muted")?, token("success")?, token("foreground")?);
    // Exact colours only: a stroke's core pixels are, and the light border is 5 off the track.
    let is_arc = |x, y| close(image.pixel(x, y), track, 2) || close(image.pixel(x, y), fill, 2);
    let arcs = gauge_arcs(image, &is_arc)?;
    if arcs.len() < 2 {
        return Err(format!("{} gauges found, not at least 2", arcs.len()));
    }
    for (index, arc) in arcs.iter().enumerate() {
        let figure =
            ink_box(image, *arc, |pixel| close(pixel, text, 40)).ok_or(format!("gauge {index} has no figure"))?;
        let ((ax, ay), (fx, fy)) = (arc.figure_spot(), figure.centre());
        if (ax - fx).abs() > TOLERANCE || (ay - fy).abs() > TOLERANCE {
            return Err(format!("gauge {index}: the figure's centre is ({fx}, {fy}), its place ({ax:.1}, {ay:.1})"));
        }
    }
    evenly_spread(image, &arcs)
}

/// Equal gaps between the gauges' centres, and the row centred in the window.
fn evenly_spread(image: &Image, arcs: &[Box2]) -> Result<(), String> {
    let centres: Vec<f64> = arcs.iter().map(|arc| arc.centre().0).collect();
    let steps: Vec<f64> = centres.windows(2).map(|pair| pair[1] - pair[0]).collect();
    if steps.iter().any(|step| (step - steps[0]).abs() > TOLERANCE) {
        return Err(format!("the gauges are unevenly spaced: centres at {centres:?}"));
    }
    let middle = (centres[0] + centres[centres.len() - 1]) / 2.;
    let window = f64::from(image.width - 1) / 2.;
    if (middle - window).abs() > TOLERANCE {
        return Err(format!("the gauges' row is centred on x={middle}, the window on x={window}"));
    }
    Ok(())
}

/// Each gauge's arc: the tallest band of arc-coloured rows, split into its columns.
fn gauge_arcs(image: &Image, is_arc: &dyn Fn(u32, u32) -> bool) -> Result<Vec<Box2>, String> {
    let rows: Vec<u32> = (0..image.height).filter(|&y| (0..image.width).any(|x| is_arc(x, y))).collect();
    let band = runs(&rows, 6).into_iter().max_by_key(|(top, bottom)| bottom - top).ok_or("no gauge on screen")?;
    let columns: Vec<u32> = (0..image.width).filter(|&x| (band.0..=band.1).any(|y| is_arc(x, y))).collect();
    Ok(runs(&columns, 6)
        .into_iter()
        .map(|(left, right)| {
            let ys: Vec<u32> = (band.0..=band.1).filter(|&y| (left..=right).any(|x| is_arc(x, y))).collect();
            Box2 { left, top: ys[0], right, bottom: ys[ys.len() - 1] }
        })
        .collect())
}

/// The bounding box of the pixels inside `area` that `wanted` picks.
fn ink_box(image: &Image, area: Box2, wanted: impl Fn([u8; 3]) -> bool) -> Option<Box2> {
    let mut found: Option<Box2> = None;
    for y in area.top..=area.bottom {
        for x in area.left..=area.right {
            if wanted(image.pixel(x, y)) {
                let next = found.map_or(Box2 { left: x, top: y, right: x, bottom: y }, |b| Box2 {
                    left: b.left.min(x),
                    top: b.top.min(y),
                    right: b.right.max(x),
                    bottom: b.bottom.max(y),
                });
                found = Some(next);
            }
        }
    }
    found
}

/// Sorted values grouped into (first, last) runs, a run going on across gaps up to `gap`.
fn runs(values: &[u32], gap: u32) -> Vec<(u32, u32)> {
    let mut result: Vec<(u32, u32)> = Vec::new();
    for &value in values {
        match result.last_mut() {
            Some(run) if value <= run.1 + gap => run.1 = value,
            _ => result.push((value, value)),
        }
    }
    result
}

fn close(pixel: [u8; 3], color: [u8; 3], tolerance: u8) -> bool {
    pixel.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= tolerance)
}

fn hex(text: &str) -> Result<[u8; 3], String> {
    let digits = text.trim_start_matches('#');
    let channel = |at: usize| u8::from_str_radix(digits.get(at..at + 2).unwrap_or("x"), 16);
    match (channel(0), channel(2), channel(4)) {
        (Ok(r), Ok(g), Ok(b)) => Ok([r, g, b]),
        _ => Err(format!("not a colour: {text}")),
    }
}
