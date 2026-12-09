/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:53.877781
+ Revised: 	2026/12/09 17:10:53.877781
*/

//! Whole screens compared with reviewed baselines in `baselines/`. A failure writes
//! `<name>-actual.png` and `<name>-diff.png` under `target/ui-test-output/`. To approve a
//! change, rerun with `CLAUDEMETER_UPDATE_BASELINES=1`, then open every rewritten baseline and
//! check it before committing it.

use std::path::{Path, PathBuf};

use crate::image::Image;

/// A pixel counts as changed past this difference in any channel (text antialiasing varies).
const PIXEL_TOLERANCE: u8 = 24;
/// The share of changed pixels allowed (the version number in Settings changes every release).
const CHANGED_SHARE: f64 = 0.004;

fn folders() -> (PathBuf, PathBuf) {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    (crate_root.join("baselines"), crate_root.join("../../../target/ui-test-output"))
}

/// Keeps the capture of a screen that failed a layout check, so the failure can be seen.
pub fn keep_failed(name: &str, image: &Image) -> Result<(), String> {
    image.save(&folders().1.join(format!("{name}-actual.png")))
}

pub fn updating() -> bool {
    std::env::var_os("CLAUDEMETER_UPDATE_BASELINES").is_some_and(|value| value == "1")
}

/// Compares `image` with `baselines/<name>.png`, or writes it when updating.
pub fn check(name: &str, image: &Image) -> Result<(), String> {
    let (baselines, output) = folders();
    let baseline_path = baselines.join(format!("{name}.png"));
    if updating() || !baseline_path.exists() {
        image.save(&baseline_path)?;
        return if updating() { Ok(()) } else { Err(format!("{name}: no baseline yet; wrote one to review")) };
    }
    let baseline = Image::load(&baseline_path)?;
    if (baseline.width, baseline.height) != (image.width, image.height) {
        image.save(&output.join(format!("{name}-actual.png")))?;
        return Err(format!(
            "{name}: {}x{} instead of {}x{}",
            image.width, image.height, baseline.width, baseline.height
        ));
    }
    let (diff, changed) = difference(&baseline, image);
    let allowed = (f64::from(image.width * image.height) * CHANGED_SHARE) as usize;
    if changed > allowed {
        image.save(&output.join(format!("{name}-actual.png")))?;
        diff.save(&output.join(format!("{name}-diff.png")))?;
        return Err(format!("{name}: {changed} pixels changed (allowed {allowed}); see target/ui-test-output"));
    }
    Ok(())
}

/// The baseline faded, with changed pixels in red; and how many changed.
fn difference(baseline: &Image, actual: &Image) -> (Image, usize) {
    let mut rgba = Vec::with_capacity(baseline.rgba.len());
    let mut changed = 0;
    for (old, new) in baseline.rgba.as_chunks::<4>().0.iter().zip(actual.rgba.as_chunks::<4>().0) {
        if old.iter().zip(new).take(3).any(|(a, b)| a.abs_diff(*b) > PIXEL_TOLERANCE) {
            changed += 1;
            rgba.extend_from_slice(&[255, 0, 0, 255]);
        } else {
            rgba.extend(old.iter().take(3).map(|v| 128 + v / 2));
            rgba.push(255);
        }
    }
    (Image { width: baseline.width, height: baseline.height, rgba }, changed)
}
