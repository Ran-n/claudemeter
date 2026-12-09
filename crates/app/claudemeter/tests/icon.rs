/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.558358
+ Revised: 	2026/12/09 17:10:24.558358
*/

//! The icon files every build embeds or ships: present, square, and with the sizes Windows asks for.

use std::path::{Path, PathBuf};

fn icon_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/icon")
}

/// The width and height of every image in an .ico; 0 in the directory means 256.
fn ico_sizes(bytes: &[u8]) -> Vec<(u32, u32)> {
    assert_eq!(&bytes[..4], &[0, 0, 1, 0], "not an icon file");
    let count = usize::from(u16::from_le_bytes([bytes[4], bytes[5]]));
    let side = |byte: u8| if byte == 0 { 256 } else { u32::from(byte) };
    (0..count).map(|index| 6 + index * 16).map(|entry| (side(bytes[entry]), side(bytes[entry + 1]))).collect()
}

#[test]
fn the_windows_icon_holds_every_shell_size() {
    let sizes = ico_sizes(&std::fs::read(icon_dir().join("claudemeter.ico")).unwrap());
    for wanted in [16, 24, 32, 48, 256] {
        assert!(sizes.contains(&(wanted, wanted)), "{wanted}px missing from {sizes:?}");
    }
}

#[test]
fn the_png_icons_are_square_at_their_named_size() {
    for size in [256, 512] {
        let file = std::fs::File::open(icon_dir().join(format!("claudemeter-{size}.png"))).unwrap();
        let reader = png::Decoder::new(std::io::BufReader::new(file)).read_info().unwrap();
        let info = reader.info();
        assert_eq!((info.width, info.height), (size, size));
    }
}

#[test]
fn the_svg_source_is_a_square_drawing() {
    let svg = std::fs::read_to_string(icon_dir().join("claudemeter.svg")).unwrap();
    assert!(svg.contains(r#"viewBox="0 0 256 256""#));
}
