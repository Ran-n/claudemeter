/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.767784
+ Revised: 	2026/12/10 14:56:24.674295
*/

//! Embeds the app icon and its version details in the Windows executable; does nothing on other
//! targets. The version comes from the manifest, never typed into the resource.

use std::path::PathBuf;

fn main() {
    let crate_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let icon_dir = crate_dir.join("../../../assets/icon");
    let template = crate_dir.join("resources/windows/claudemeter.rc");
    println!("cargo:rerun-if-changed={}", template.display());
    println!("cargo:rerun-if-changed={}", icon_dir.join("claudemeter.ico").display());
    let rc_file = out_dir.join("claudemeter.rc");
    let filled = fill(&std::fs::read_to_string(&template).expect("the resource template must be readable"));
    std::fs::write(&rc_file, filled).expect("the filled resource must be writable");
    // Required, not optional: a Windows build without a resource compiler fails instead of shipping iconless.
    embed_resource::compile(&rc_file, embed_resource::ParamsIncludeDirs([&icon_dir]))
        .manifest_required()
        .expect("the Windows icon resource must compile");
}

/// The template with the manifest's version in place of its `@...@` fields.
fn fill(template: &str) -> String {
    let part = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("cargo sets {name}"));
    template
        .replace("@MAJOR@", &part("CARGO_PKG_VERSION_MAJOR"))
        .replace("@MINOR@", &part("CARGO_PKG_VERSION_MINOR"))
        .replace("@PATCH@", &part("CARGO_PKG_VERSION_PATCH"))
        .replace("@VERSION@", &part("CARGO_PKG_VERSION"))
}
