/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:54.988645
+ Revised: 	2026/12/09 22:47:55.596051
*/

//! An app that believes it is a Windows release build, a local forge with a signed release, a
//! test key, and a scratch program for the update to replace.

use std::path::PathBuf;
use std::time::Duration;

use semver::Version;
use serde_json::json;
use test_forge::{Reply, TestForge};
use ui_tests::{Home, TestApp};
use update::signature::SecretKey;
use update::signature::hashes::{checksum_line, digest};
use update::signature::minisign::{sign, statement};
use update::{Form, Target, asset_name};

pub const NEW: &str = "9.9.9";
pub const BINARY: &str = "/dl/program";
pub const OLD_PROGRAM: &[u8] = b"the program as it was";

pub fn new_program() -> Vec<u8> {
    (0..120_000u32).map(|n| (n % 241) as u8).collect()
}

pub struct Rig {
    pub forge: TestForge,
    pub key: SecretKey,
    pub program: PathBuf,
    pub downloads: PathBuf,
    home: Home,
}

impl Rig {
    pub fn new(name: &str) -> Result<Rig, String> {
        let home = Home::new(name)?;
        let program = home.beside("program.exe");
        std::fs::write(&program, OLD_PROGRAM).map_err(|e| e.to_string())?;
        let rig = Rig {
            forge: TestForge::start(),
            key: SecretKey::generate().map_err(|e| e.to_string())?,
            program,
            downloads: home.beside("downloads"),
            home,
        };
        rig.publish(&new_program());
        Ok(rig)
    }

    pub fn asset() -> String {
        asset_name(&Version::parse(NEW).expect("a version"), Target::WindowsX86_64, Form::Portable)
    }

    /// Both forges announce 9.9.9 with `bytes` as its program, checksum and signature by the test key.
    pub fn publish(&self, bytes: &[u8]) {
        let name = Rig::asset();
        self.forge.route(BINARY, Reply::ok(bytes.to_vec()));
        self.forge.route("/dl/b3", Reply::ok(checksum_line(&digest(bytes), &name)));
        self.forge.route("/dl/sig", Reply::ok(self.signature(&self.key, bytes)));
        let url = |path: &str| self.forge.url(path);
        let github = json!({ "tag_name": format!("v{NEW}"), "html_url": url("/page"), "assets": [
            { "name": name, "browser_download_url": url(BINARY) },
            { "name": format!("{name}.b3"), "browser_download_url": url("/dl/b3") },
            { "name": format!("{name}.minisig"), "browser_download_url": url("/dl/sig") } ] });
        let gitlab =
            json!({ "tag_name": format!("v{NEW}"), "_links": { "self": url("/page") }, "assets": { "links": [] } });
        self.forge.route("/github", Reply::ok(github.to_string()));
        self.forge.route("/gitlab", Reply::ok(gitlab.to_string()));
    }

    /// A signature over `bytes` and the matching statement, by `key`.
    pub fn signature(&self, key: &SecretKey, bytes: &[u8]) -> String {
        let digests = digest(bytes);
        let comment = statement(&Version::parse(NEW).expect("a version"), &Rig::asset(), &digests.blake3_hex());
        sign(key, &digests.blake2b, &comment).expect("a one-line comment")
    }

    /// Starts the app on the settings page (its content doesn't depend on the clock).
    pub fn launch(&self) -> Result<TestApp, String> {
        let environment = [
            ("CLAUDEMETER_RELEASE_TARGET", "windows-x86_64".to_owned()),
            ("CLAUDEMETER_UPDATE_SOURCES", format!("{}|{}", self.forge.url("/github"), self.forge.url("/gitlab"))),
            ("CLAUDEMETER_UPDATE_KEY", self.key.public().to_minisign()),
            ("CLAUDEMETER_UPDATE_DIR", self.downloads.display().to_string()),
            ("CLAUDEMETER_UPDATE_REPLACE", self.program.display().to_string()),
        ];
        let mut app = self.home.launch(&environment)?;
        app.show(
            json!({"page":"settings","settings_tab":"updates","theme":"light","language":"english"}),
            crate::screens::NORMAL,
        )?;
        Ok(app)
    }

    /// Check now, and wait until the offer is known.
    pub fn check_until_offered(&self, app: &mut TestApp) -> Result<(), String> {
        app.send(json!({ "cmd": "check" }))?;
        app.wait_for(Duration::from_secs(20), |state| state["update"]["status"] == format!("available {NEW}"))?;
        std::thread::sleep(Duration::from_millis(400));
        Ok(())
    }

    pub fn program_unchanged(&self) -> Result<(), String> {
        let now = std::fs::read(&self.program).map_err(|e| e.to_string())?;
        if now == OLD_PROGRAM { Ok(()) } else { Err("the program was replaced".to_owned()) }
    }

    pub fn no_downloads_left(&self) -> Result<(), String> {
        let left = std::fs::read_dir(&self.downloads).map(|entries| entries.count()).unwrap_or(0);
        if left == 0 { Ok(()) } else { Err(format!("{left} files left in the download folder")) }
    }
}
