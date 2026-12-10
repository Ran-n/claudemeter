/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.641808
+ Revised: 	2026/12/10 16:32:38.196164
*/

//! Where things are on a captured screen, found from pixels and the theme's colour tokens.

use serde_json::Value;

use crate::image::{Image, Rect, parse_hex};

/// The theme tokens the driver reported.
pub struct Colors {
    pub background: [u8; 3],
    pub foreground: [u8; 3],
    pub border: [u8; 3],
    pub accent: [u8; 3],
    pub primary: [u8; 3],
    pub danger: [u8; 3],
}

impl Colors {
    pub fn from_state(state: &Value) -> Result<Colors, String> {
        let token = |name: &str| parse_hex(state["colors"][name].as_str().unwrap_or_default());
        Ok(Colors {
            background: token("background")?,
            foreground: token("foreground")?,
            border: token("border")?,
            accent: token("accent")?,
            primary: token("primary")?,
            danger: token("danger")?,
        })
    }
}

/// Clearly unlike `background`: text, icons, borders.
fn is_ink(image: &Image, x: u32, y: u32, background: [u8; 3]) -> bool {
    let pixel = image.pixel(x, y);
    pixel.iter().zip(background).map(|(a, b)| u32::from(a.abs_diff(b))).sum::<u32>() > 90
}

fn is_close(pixel: [u8; 3], color: [u8; 3], tolerance: u8) -> bool {
    pixel.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= tolerance)
}

/// The header: from the top to its bottom border, a row mostly of the border colour.
pub fn header(image: &Image, colors: &Colors) -> Result<Rect, String> {
    let is_border_row = |y: u32| {
        let matching = (0..image.width).filter(|&x| is_close(image.pixel(x, y), colors.border, 6)).count();
        matching * 10 >= image.width as usize * 9
    };
    let bottom = (4..image.height.min(120)).find(|&y| is_border_row(y)).ok_or("no header border near the top")?;
    Ok(Rect { x: 0, y: 0, width: image.width, height: bottom })
}

/// The header's controls left to right: the usage tabs, then the Settings, hide and close buttons.
pub fn header_controls(image: &Image, colors: &Colors) -> Result<Vec<Rect>, String> {
    let area = header(image, colors)?;
    let controls = ink_columns(image, area, colors.background, 10);
    if controls.len() >= 6 {
        Ok(controls)
    } else {
        Err(format!("{} controls in the header, not at least 3 tabs, Settings, hide and close", controls.len()))
    }
}

/// The header's controls by what they are.
pub struct HeaderParts {
    pub tabs: Vec<Rect>,
    pub settings: Rect,
    pub hide: Rect,
    pub close: Rect,
}

impl HeaderParts {
    /// A point in the empty stretch between the last tab and Settings: the part that drags the window.
    pub fn drag_point(&self) -> (i32, i32) {
        let last_tab = self.tabs.last().map_or(0, |tab| tab.x + tab.width);
        (((last_tab + self.settings.x) / 2) as i32, self.settings.center().1)
    }
}

/// [`header_controls`], named.
pub fn header_parts(image: &Image, colors: &Colors) -> Result<HeaderParts, String> {
    let mut controls = header_controls(image, colors)?;
    let missing = || "the header lost a control".to_owned();
    let close = controls.pop().ok_or_else(missing)?;
    let hide = controls.pop().ok_or_else(missing)?;
    let settings = controls.pop().ok_or_else(missing)?;
    Ok(HeaderParts { tabs: controls, settings, hide, close })
}

/// Horizontal bands of ink inside `area`, top to bottom, merged across gaps up to `gap` rows.
pub fn ink_rows(image: &Image, area: Rect, background: [u8; 3], gap: u32) -> Vec<Rect> {
    let mut bands: Vec<Rect> = Vec::new();
    for y in area.y..area.y + area.height {
        let inked: Vec<u32> = (area.x..area.x + area.width).filter(|&x| is_ink(image, x, y, background)).collect();
        let (Some(&left), Some(&right)) = (inked.first(), inked.last()) else { continue };
        match bands.last_mut() {
            Some(band) if y <= band.y + band.height + gap => {
                let (x0, x1) = (band.x.min(left), (band.x + band.width).max(right + 1));
                *band = Rect { x: x0, y: band.y, width: x1 - x0, height: y + 1 - band.y };
            }
            _ => bands.push(Rect { x: left, y, width: right + 1 - left, height: 1 }),
        }
    }
    bands
}

/// Vertical clusters of ink inside `area`, left to right, merged across gaps up to `gap` columns.
pub fn ink_columns(image: &Image, area: Rect, background: [u8; 3], gap: u32) -> Vec<Rect> {
    let mut clusters: Vec<Rect> = Vec::new();
    for x in area.x..area.x + area.width {
        if !(area.y..area.y + area.height).any(|y| is_ink(image, x, y, background)) {
            continue;
        }
        match clusters.last_mut() {
            Some(cluster) if x <= cluster.x + cluster.width + gap => cluster.width = x + 1 - cluster.x,
            _ => clusters.push(Rect { x, y: area.y, width: 1, height: area.height }),
        }
    }
    clusters
}

/// A full-width bar of `color` right under the header (the update banner).
pub fn banner(image: &Image, colors: &Colors, color: [u8; 3]) -> Option<Rect> {
    let top = header(image, colors).ok()?.height + 1;
    let matches = |x: u32, y: u32| is_close(image.pixel(x, y), color, 1);
    let height =
        (top..image.height.min(top + 160)).take_while(|&y| matches(1, y) && matches(image.width - 2, y)).count() as u32;
    (20..140).contains(&height).then_some(Rect { x: 0, y: top, width: image.width, height })
}

/// Whether the outermost column on the right is free of ink: nothing pushed off-screen.
pub fn edges_are_clear(image: &Image, background: [u8; 3]) -> Result<(), String> {
    let right = image.width - 1;
    match (0..image.height).find(|&y| is_ink(image, right, y, background)) {
        Some(y) => Err(format!("something touches the right edge at y={y}")),
        None => Ok(()),
    }
}

/// WCAG relative luminance of an sRGB colour.
pub fn luminance(color: [u8; 3]) -> f64 {
    let linear = |channel: u8| {
        let value = f64::from(channel) / 255.;
        if value <= 0.039_28 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(color[0]) + 0.7152 * linear(color[1]) + 0.0722 * linear(color[2])
}

/// WCAG contrast ratio between two colours (1 to 21).
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (light, dark) = {
        let (x, y) = (luminance(a), luminance(b));
        if x > y { (x, y) } else { (y, x) }
    };
    (light + 0.05) / (dark + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_on_white_is_the_highest_contrast() {
        assert!((contrast([0, 0, 0], [255, 255, 255]) - 21.).abs() < 0.01);
        assert!((contrast([90, 90, 90], [90, 90, 90]) - 1.).abs() < 0.01);
    }
}
