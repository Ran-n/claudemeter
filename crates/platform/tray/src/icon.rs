/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.782665
+ Revised: 	2026/12/09 17:10:27.782665
*/

//! The app's icon at tray size.

use crate::TrayError;

/// Trays draw 16 to 32 pixels.
const SIDE: usize = 32;

/// RGBA pixels, square.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayPicture {
    pub side: u32,
    pub rgba: Vec<u8>,
}

impl TrayPicture {
    /// Shrinks an 8-bit RGBA PNG whose side is a multiple of 32.
    pub fn from_png(bytes: &[u8]) -> Result<Self, TrayError> {
        let mut reader = png::Decoder::new(bytes).read_info().map_err(TrayError::of)?;
        let mut pixels = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut pixels).map_err(TrayError::of)?;
        let side = info.width as usize;
        let is_usable = info.color_type == png::ColorType::Rgba
            && info.bit_depth == png::BitDepth::Eight
            && info.height == info.width
            && side >= SIDE
            && side.is_multiple_of(SIDE);
        if !is_usable {
            return Err(TrayError("the icon isn't a square RGBA picture of a usable size".to_owned()));
        }
        Ok(Self { side: SIDE as u32, rgba: shrink(&pixels, side) })
    }
}

/// Averages each block of pixels, weighted by alpha so transparent edges don't darken it.
fn shrink(pixels: &[u8], side: usize) -> Vec<u8> {
    let block = side / SIDE;
    let mut shrunk = Vec::with_capacity(SIDE * SIDE * 4);
    for (row, column) in (0..SIDE).flat_map(|row| (0..SIDE).map(move |column| (row, column))) {
        let mut sums = [0u32; 4];
        for (y, x) in (0..block).flat_map(|y| (0..block).map(move |x| (y, x))) {
            let at = ((row * block + y) * side + column * block + x) * 4;
            let alpha = u32::from(pixels[at + 3]);
            for channel in 0..3 {
                sums[channel] += u32::from(pixels[at + channel]) * alpha;
            }
            sums[3] += alpha;
        }
        let color = |channel: usize| sums[channel].checked_div(sums[3]).unwrap_or(0) as u8;
        shrunk.extend([color(0), color(1), color(2), (sums[3] / (block * block) as u32) as u8]);
    }
    shrunk
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_apps_icon_shrinks_to_something_visible() {
        let bytes = include_bytes!("../../../../assets/icon/claudemeter-256.png");
        let picture = TrayPicture::from_png(bytes).unwrap();
        assert_eq!((picture.side, picture.rgba.len()), (32, 32 * 32 * 4));
        assert!(picture.rgba.chunks(4).any(|pixel| pixel[3] > 200), "nothing would show");
    }

    #[test]
    fn transparent_pixels_do_not_darken_their_neighbours() {
        let mut pixels = vec![0u8; 64 * 64 * 4];
        pixels[..4].copy_from_slice(&[200, 100, 50, 255]);
        assert_eq!(shrink(&pixels, 64)[..4], [200, 100, 50, 63]);
    }

    #[test]
    fn a_damaged_picture_is_an_error() {
        assert!(TrayPicture::from_png(b"not a picture").is_err());
    }
}
