/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.767784
+ Revised: 	2026/12/09 17:10:23.767784
*/

//! Embeds the app icon in the Windows executable; does nothing on other targets.

use std::path::PathBuf;

fn main() {
    let crate_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let icon_dir = crate_dir.join("../../../assets/icon");
    let rc_file = crate_dir.join("resources/windows/claudemeter.rc");
    println!("cargo:rerun-if-changed={}", rc_file.display());
    println!("cargo:rerun-if-changed={}", icon_dir.join("claudemeter.ico").display());
    // Required, not optional: a Windows build without a resource compiler fails instead of shipping iconless.
    embed_resource::compile(&rc_file, embed_resource::ParamsIncludeDirs([&icon_dir]))
        .manifest_required()
        .expect("the Windows icon resource must compile");
}
