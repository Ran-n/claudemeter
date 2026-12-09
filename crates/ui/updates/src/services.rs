/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.985167
+ Revised: 	2026/12/09 17:10:30.985167
*/

use std::path::PathBuf;
use std::sync::Arc;

use network::{HttpClient, HttpError};
use semver::Version;
use update::signature::PublicKey;
use update::{Build, Replacer, SourceUrls};

/// What a client is for: a check is short; a download may take up to its own 30-minute limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Check,
    Download,
}

/// Builds the HTTP client for a purpose (each has its own time limit).
pub type HttpFactory = Arc<dyn Fn(Purpose) -> Result<Arc<dyn HttpClient>, HttpError> + Send + Sync>;

/// Everything the updater works through, wired by the composition root.
#[derive(Clone)]
pub struct UpdateServices {
    pub http_for: HttpFactory,
    pub sources: SourceUrls,
    pub keys: Vec<PublicKey>,
    pub build: Build,
    pub current: Version,
    pub download_folder: PathBuf,
    pub replacer: Arc<dyn Replacer>,
    /// The running program's path, read before any swap; what a restart starts.
    pub program: PathBuf,
    /// Off under the UI test driver, so a test never checks on its own.
    pub automatic_checks: bool,
}
