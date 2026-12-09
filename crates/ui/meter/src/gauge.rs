/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:58:10.118105
+ Revised: 	2026/12/09 18:03:36.791231
*/

//! The current session as an arc gauge, drawn like the app icon's: a 240° track open at the
//! bottom, filled clockwise from the lower left.

use gpui_kit::{
    AnyElement, App, Bounds, Hsla, IntoElement, ParentElement, PathBuilder, Pixels, Point, Styled, Window, canvas, div,
    point, px,
};

/// Where the arc starts, clockwise from three o'clock on screen: the lower left.
const START_DEGREES: f32 = 150.;
const SWEEP_DEGREES: f32 = 240.;
const STROKE: f32 = 12.;

#[derive(Debug, Clone, Copy)]
pub struct GaugeColors {
    pub track: Hsla,
    pub fill: Hsla,
}

/// A square gauge `size` wide with `inside` centred in it.
pub fn render(percent: f64, colors: GaugeColors, size: f32, inside: AnyElement) -> AnyElement {
    let share = (percent.clamp(0., 100.) / 100.) as f32;
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .child(
            canvas(|_, _, _| (), move |bounds, (), window, _: &mut App| paint(bounds, share, colors, window))
                .absolute()
                .size_full(),
        )
        .child(div().absolute().size_full().flex().flex_col().items_center().justify_center().child(inside))
        .into_any_element()
}

fn paint(bounds: Bounds<Pixels>, share: f32, colors: GaugeColors, window: &mut Window) {
    let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2. - STROKE / 2. - 1.;
    let center = bounds.center();
    arc(window, Arc { center, radius, sweep: SWEEP_DEGREES }, colors.track);
    if share > 0. {
        // A sliver stays visible however small the share.
        arc(window, Arc { center, radius, sweep: (SWEEP_DEGREES * share).max(2.) }, colors.fill);
    }
}

#[derive(Clone, Copy)]
struct Arc {
    center: Point<Pixels>,
    radius: f32,
    sweep: f32,
}

impl Arc {
    fn at(self, degrees: f32) -> Point<Pixels> {
        let angle = degrees.to_radians();
        point(self.center.x + px(self.radius * angle.cos()), self.center.y + px(self.radius * angle.sin()))
    }
}

/// A stroked arc with round ends.
fn arc(window: &mut Window, arc: Arc, color: Hsla) {
    let (from, to) = (arc.at(START_DEGREES), arc.at(START_DEGREES + arc.sweep));
    let mut path = PathBuilder::stroke(px(STROKE));
    path.move_to(from);
    path.arc_to(point(px(arc.radius), px(arc.radius)), px(0.), arc.sweep > 180., true, to);
    paint_built(window, path, color);
    dot(window, from, color);
    dot(window, to, color);
}

fn dot(window: &mut Window, at: Point<Pixels>, color: Hsla) {
    let radius = px(STROKE / 2.);
    let (left, right) = (point(at.x - radius, at.y), point(at.x + radius, at.y));
    let mut path = PathBuilder::fill();
    path.move_to(left);
    path.arc_to(point(radius, radius), px(0.), false, true, right);
    path.arc_to(point(radius, radius), px(0.), false, true, left);
    path.close();
    paint_built(window, path, color);
}

fn paint_built(window: &mut Window, path: PathBuilder, color: Hsla) {
    match path.build() {
        Ok(path) => window.paint_path(path, color),
        Err(error) => tracing::error!(target: "claudemeter::meter", ?error, "gauge path not drawn"),
    }
}
