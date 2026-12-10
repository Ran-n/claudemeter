/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.233691
+ Revised: 	2026/12/10 08:01:53.513957
*/

use super::*;
use crate::target::{Form, Target, asset_name, checksum_name, signature_name};

pub(super) const TARGET: Target = Target::WindowsX86_64;

pub(super) fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

pub(super) fn asset(name: &str, source: &str) -> Asset {
    Asset { name: name.to_owned(), url: format!("https://{source}/{name}") }
}

/// A release with this target's three files, unless some are left out.
pub(super) fn release(text: &str, source: &str, leave_out: &[&str]) -> Release {
    let name = asset_name(&version(text), TARGET, Form::Portable);
    let names = [name.clone(), checksum_name(&name), signature_name(&name), format!("{name}.sig")];
    let assets = names
        .iter()
        .filter(|candidate| !leave_out.iter().any(|left| candidate.ends_with(left)))
        .map(|name| asset(name, source))
        .collect();
    Release { version: version(text), page: format!("https://{source}/page"), assets }
}

mod asking;
mod deciding;
