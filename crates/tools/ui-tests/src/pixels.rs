/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:53.448027
+ Revised: 	2026/12/09 17:10:53.448027
*/

//! Finding controls in a capture by their exact theme colour.

use crate::image::{Image, Rect};

fn close(a: [u8; 3], b: [u8; 3], tolerance: u8) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= tolerance)
}

/// Connected areas (4-neighbour) of pixels within `tolerance` of `color`, at least `min_area` big,
/// largest first.
pub fn blobs(image: &Image, color: [u8; 3], tolerance: u8, min_area: u32) -> Vec<Rect> {
    let mut fill = Fill { image, color, tolerance, seen: vec![false; image.width as usize * image.height as usize] };
    let mut found: Vec<Rect> = (0..fill.seen.len())
        .filter_map(|start| fill.grow(start))
        .filter(|(_, count)| *count >= min_area)
        .map(|(rect, _)| rect)
        .collect();
    found.sort_by_key(|rect| std::cmp::Reverse(rect.area()));
    found
}

/// A flood fill over the pixels close to one colour, remembering which it has visited.
struct Fill<'a> {
    image: &'a Image,
    color: [u8; 3],
    tolerance: u8,
    seen: Vec<bool>,
}

impl Fill<'_> {
    fn matches(&self, at: usize) -> bool {
        let width = self.image.width as usize;
        !self.seen[at] && close(self.image.pixel((at % width) as u32, (at / width) as u32), self.color, self.tolerance)
    }

    /// The area grown from `start` and its pixel count; `None` when `start` isn't a new match.
    fn grow(&mut self, start: usize) -> Option<(Rect, u32)> {
        if !self.matches(start) {
            return None;
        }
        let (width, height) = (self.image.width as usize, self.image.height as usize);
        let (mut left, mut top, mut right, mut bottom, mut count) = (usize::MAX, usize::MAX, 0, 0, 0u32);
        let mut stack = vec![start];
        self.seen[start] = true;
        while let Some(at) = stack.pop() {
            let (x, y) = (at % width, at / width);
            (left, top, right, bottom, count) = (left.min(x), top.min(y), right.max(x), bottom.max(y), count + 1);
            let neighbours = [
                (x > 0).then(|| at - 1),
                (x + 1 < width).then(|| at + 1),
                (y > 0).then(|| at - width),
                (y + 1 < height).then(|| at + width),
            ];
            for next in neighbours.into_iter().flatten().filter(|&next| self.matches(next)).collect::<Vec<_>>() {
                self.seen[next] = true;
                stack.push(next);
            }
        }
        let rect =
            Rect { x: left as u32, y: top as u32, width: (right - left + 1) as u32, height: (bottom - top + 1) as u32 };
        Some((rect, count))
    }
}

/// How many pixels are within `tolerance` of `color`.
pub fn count(image: &Image, color: [u8; 3], tolerance: u8) -> usize {
    image.rgba.as_chunks::<4>().0.iter().filter(|p| close([p[0], p[1], p[2]], color, tolerance)).count()
}

/// Whether a horizontal band holds any pixel unlike `background`: something is drawn there.
pub fn row_has_content(image: &Image, y: u32, background: [u8; 3]) -> bool {
    (0..image.width).any(|x| !close(image.pixel(x, y), background, 12))
}
