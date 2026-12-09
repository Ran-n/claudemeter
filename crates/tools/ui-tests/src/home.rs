/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.559142
+ Revised: 	2026/12/09 17:10:28.559142
*/

//! A scratch home for one test app: its settings start light, English, on the usage page.

use std::path::PathBuf;

use crate::{Scratch, TestApp};

pub struct Home {
    scratch: Scratch,
}

impl Home {
    pub fn new(name: &str) -> Result<Home, String> {
        let home = Home { scratch: Scratch::new(name)? };
        let config = home.path().join("config");
        std::fs::create_dir_all(&config).map_err(|error| error.to_string())?;
        let settings = r#"{"theme":"light","language":"english","page":"meter"}"#;
        std::fs::write(config.join("settings.json"), settings).map_err(|error| error.to_string())?;
        Ok(home)
    }

    /// The folder the app is told to use (`CLAUDEMETER_HOME`).
    pub fn path(&self) -> PathBuf {
        self.scratch.path().join("home")
    }

    /// Next to the home, for files a test adds (a scratch program, downloads).
    pub fn beside(&self, name: &str) -> PathBuf {
        self.scratch.path().join(name)
    }

    pub fn launch(&self, environment: &[(&str, String)]) -> Result<TestApp, String> {
        TestApp::launch(&self.path(), environment)
    }

    pub fn launch_minimized(&self) -> Result<TestApp, String> {
        TestApp::launch_minimized(&self.path(), &[])
    }
}
