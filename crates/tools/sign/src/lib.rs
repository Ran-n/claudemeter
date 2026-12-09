/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.221543
+ Revised: 	2026/12/09 17:10:28.221543
*/

//! `claudemeter-sign`: release keys and signatures. Shares the updater's own signature and naming
//! code, so what it writes is exactly what the app checks.
//!
//! The secret key is one line of hex. It is never printed, and `-` reads it from a hidden
//! prompt or a pipe so it never has to rest in a plain file.

use std::fs::OpenOptions;
use std::io::{IsTerminal, Read, Write};
use std::path::Path;

use semver::Version;
use update::signature::hashes::digest_file;
use update::signature::minisign::{accept_file, accept_statement, parse, sign, statement};
use update::signature::{PublicKey, SecretKey, built_in_keys};
use update::{APP, signature_name};

/// `keygen <secret-file>`: a new key, never over an existing file. Returns the public key.
pub fn keygen(secret_file: &Path) -> Result<String, String> {
    let key = SecretKey::generate().map_err(|error| error.to_string())?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(secret_file).map_err(|error| match error.kind() {
        std::io::ErrorKind::AlreadyExists => {
            format!("{} already exists; it is never overwritten", secret_file.display())
        }
        _ => format!("couldn't create {}: {error}", secret_file.display()),
    })?;
    writeln!(file, "{}", key.to_hex()).and_then(|()| file.sync_all()).map_err(|error| error.to_string())?;
    Ok(describe(&key.public()))
}

/// `public <secret-file>`: the public key in hex (as the built-in list holds it) and minisign's form.
pub fn public(secret: &SecretKey) -> String {
    describe(&secret.public())
}

fn describe(key: &PublicKey) -> String {
    format!("{}\n{}\n", key.to_hex(), key.to_minisign())
}

/// Reads the secret key from a file, or with `-` from a hidden prompt (terminal) or standard input.
pub fn read_secret(source: &str) -> Result<SecretKey, String> {
    let text = if source == "-" {
        if std::io::stdin().is_terminal() {
            rpassword::prompt_password("Release secret key: ").map_err(|error| error.to_string())?
        } else {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text).map_err(|error| error.to_string())?;
            text
        }
    } else {
        std::fs::read_to_string(source).map_err(|error| format!("couldn't read {source}: {error}"))?
    };
    SecretKey::from_hex(&text).map_err(|error| format!("that isn't a release secret key: {error}"))
}

fn file_name(asset: &Path) -> Result<String, String> {
    asset
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{} isn't a file", asset.display()))
}

/// Refuses files that aren't this version's release files, so signing happens from the tag's checkout.
fn checked_name(asset: &Path, version: &Version) -> Result<String, String> {
    let name = file_name(asset)?;
    let prefix = format!("{APP}-{version}-");
    if name.starts_with(&prefix) {
        Ok(name)
    } else {
        Err(format!("{name} doesn't start with {prefix}; sign from the release tag's checkout"))
    }
}

/// `sign <secret-file> <asset>...`: writes `<asset>.minisig` next to each, as `version`.
pub fn sign_assets(secret: &SecretKey, assets: &[&Path], version: &Version) -> Result<Vec<String>, String> {
    let names = assets.iter().map(|asset| checked_name(asset, version)).collect::<Result<Vec<_>, _>>()?;
    let mut written = Vec::new();
    for (asset, name) in assets.iter().zip(names) {
        let digests = digest_file(asset).map_err(|error| format!("couldn't read {name}: {error}"))?;
        let text = sign(secret, &digests.blake2b, &statement(version, &name, &digests.blake3_hex()))
            .map_err(|error| error.to_string())?;
        let target = asset.with_file_name(signature_name(&name));
        std::fs::write(&target, text).map_err(|error| format!("couldn't write {}: {error}", target.display()))?;
        written.push(target.display().to_string());
    }
    Ok(written)
}

/// `verify <asset>...`: each `.minisig` holds for its file, as `version`, by one of `keys`.
pub fn verify_assets(assets: &[&Path], version: &Version, keys: &[PublicKey]) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for asset in assets {
        let name = checked_name(asset, version)?;
        let signature_file = asset.with_file_name(signature_name(&name));
        let text = std::fs::read_to_string(&signature_file)
            .map_err(|error| format!("couldn't read {}: {error}", signature_file.display()))?;
        let digests = digest_file(asset).map_err(|error| format!("couldn't read {name}: {error}"))?;
        let signature = parse(&text).map_err(|error| format!("{name}: {error}"))?;
        let key = accept_statement(&signature, keys, &statement(version, &name, &digests.blake3_hex()))
            .map_err(|error| format!("{name}: {error}"))?;
        accept_file(&signature, &key, &digests.blake2b).map_err(|error| format!("{name}: {error}"))?;
        lines.push(format!("{name}: signed by {}", key.to_minisign()));
    }
    Ok(lines)
}

/// `keys`: the built-in keys in minisign's form, signing key first.
pub fn keys() -> String {
    built_in_keys().iter().map(|key| format!("{}\n", key.to_minisign())).collect()
}

pub const USAGE: &str = "\
claudemeter-sign — release keys and signatures for claudemeter

  claudemeter-sign keygen <secret-file>          make a new key (never overwrites); prints its public key
  claudemeter-sign public <secret-file>          print the public key (hex, then minisign's form)
  claudemeter-sign sign <secret-file> <file>...  write <file>.minisig next to each release file
  claudemeter-sign verify <file>...              check each file against the keys built into the app
  claudemeter-sign keys                          print the built-in keys, signing key first

<secret-file> may be `-`: a hidden prompt in a terminal, otherwise standard input.";
