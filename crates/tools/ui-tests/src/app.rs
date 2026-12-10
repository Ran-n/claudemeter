/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.475143
+ Revised: 	2026/12/10 08:01:55.768216
*/

//! The app under test: one process in driver mode, talked to over stdin/stdout.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::fresh::ensure_fresh_binary;
use crate::image::Image;

const REPLY_TIMEOUT: Duration = Duration::from_secs(30);
const QUIT_TIMEOUT: Duration = Duration::from_secs(15);

pub struct TestApp {
    child: Child,
    stdin: ChildStdin,
    lines: mpsc::Receiver<String>,
}

/// The debug app binary next to this test's own build.
pub fn app_binary() -> PathBuf {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let name = if cfg!(windows) { "claudemeter.exe" } else { "claudemeter" };
    crate_root.join("../../../target/debug").join(name)
}

impl TestApp {
    /// Starts the app on `home` (seeded) with extra environment, and waits for its window.
    pub fn launch(home: &Path, environment: &[(&str, String)]) -> Result<TestApp, String> {
        let app = TestApp::start(home, environment, &[])?;
        wait_for_window(app.child.id())?;
        Ok(app)
    }

    /// Starts the app as the logon entry does; whether a window opens is the test's to find out.
    pub fn launch_minimized(home: &Path, environment: &[(&str, String)]) -> Result<TestApp, String> {
        TestApp::start(home, environment, &["--minimized"])
    }

    /// Starts the app a second time on `home`, where it should hand over and end by itself.
    pub fn launch_again(home: &Path) -> Result<ExitStatus, String> {
        let mut second = command(home)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| error.to_string())?;
        let deadline = Instant::now() + QUIT_TIMEOUT;
        while Instant::now() < deadline {
            if let Some(status) = second.try_wait().map_err(|error| error.to_string())? {
                return Ok(status);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        second.kill().and_then(|()| second.wait()).map_err(|error| error.to_string())?;
        Err("the second copy kept running".to_owned())
    }

    fn start(home: &Path, environment: &[(&str, String)], arguments: &[&str]) -> Result<TestApp, String> {
        ensure_fresh_binary()?;
        let mut command = command(home);
        command
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(std::fs::File::create(home.join("stderr.log")).map_err(|e| e.to_string())?));
        for (name, value) in environment {
            command.env(name, value);
        }
        let mut child =
            command.spawn().map_err(|error| format!("couldn't start {}: {error}", app_binary().display()))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let lines = read_lines(child.stdout.take().ok_or("no stdout")?);
        let mut app = TestApp { child, stdin, lines };
        app.wait_until_loaded()?;
        Ok(app)
    }

    /// Sends one command and returns its `@@{…}` answer; a failed command is an error.
    pub fn send(&mut self, command: Value) -> Result<Value, String> {
        writeln!(self.stdin, "{command}").and_then(|()| self.stdin.flush()).map_err(|e| e.to_string())?;
        let reply = self.next_reply()?;
        if reply.get("ok") == Some(&Value::Bool(true)) {
            Ok(reply)
        } else {
            Err(format!("{command} failed: {}", reply.get("error").unwrap_or(&reply)))
        }
    }

    fn next_reply(&mut self) -> Result<Value, String> {
        let deadline = Instant::now() + REPLY_TIMEOUT;
        loop {
            let left = deadline.checked_duration_since(Instant::now()).ok_or("the app didn't answer in time")?;
            let line = self.lines.recv_timeout(left).map_err(|_| "the app didn't answer (gone or too slow)")?;
            if let Some(json) = line.strip_prefix("@@") {
                return serde_json::from_str(json).map_err(|error| format!("unreadable answer {json}: {error}"));
            }
        }
    }

    pub fn state(&mut self) -> Result<Value, String> {
        self.send(json!({ "cmd": "state" }))
    }

    /// Applies settings (merged) and a window size, then waits for the screen to settle.
    pub fn show(&mut self, settings: Value, size: (u32, u32)) -> Result<(), String> {
        self.send(json!({ "cmd": "show", "settings": settings, "size": [size.0, size.1] })).map(drop)
    }

    /// The app's process id.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// The app's window as it is now: hiding closes it and showing opens another.
    pub fn window(&self) -> Result<isize, String> {
        desktop::test_window::find_window(self.child.id()).ok_or_else(|| "the app has no window".to_owned())
    }

    /// The window's pixels, after moving its hover state to an empty bottom-left corner:
    /// Windows sends the real mouse to the invisible window too, and a hover highlight left by
    /// it would make captures depend on where the cursor happens to be.
    pub fn capture(&self) -> Result<Image, String> {
        let window = self.window()?;
        let first = desktop::test_window::capture(window).map_err(|error| error.to_string())?;
        desktop::test_window::hover(window, 2, first.height as i32 - 2).map_err(|error| error.to_string())?;
        std::thread::sleep(Duration::from_millis(150));
        let capture = desktop::test_window::capture(window).map_err(|error| error.to_string())?;
        Ok(Image { width: capture.width, height: capture.height, rgba: capture.rgba })
    }

    /// A click at physical client coordinates, posted to the window.
    pub fn click(&self, (x, y): (i32, i32)) -> Result<(), String> {
        desktop::test_window::click(self.window()?, x, y).map_err(|error| error.to_string())
    }

    /// Turns the mouse wheel over physical client coordinates; positive notches scroll down.
    pub fn scroll(&self, (x, y): (i32, i32), notches: i32) -> Result<(), String> {
        desktop::test_window::scroll(self.window()?, x, y, notches).map_err(|error| error.to_string())
    }

    /// Types into the focused field, posted to the window.
    pub fn type_text(&self, text: &str) -> Result<(), String> {
        desktop::test_window::type_text(self.window()?, text).map_err(|error| error.to_string())
    }

    pub fn press_enter(&self) -> Result<(), String> {
        desktop::test_window::press_enter(self.window()?).map_err(|error| error.to_string())
    }

    /// The window's close button.
    pub fn close_window(&self) -> Result<(), String> {
        desktop::test_window::close(self.window()?).map_err(|error| error.to_string())
    }

    /// Waits for the app to end by itself; how it ended.
    pub fn wait_for_exit(&mut self) -> Result<ExitStatus, String> {
        let deadline = Instant::now() + QUIT_TIMEOUT;
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().map_err(|error| error.to_string())? {
                return Ok(status);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Err("the app didn't end in time".to_owned())
    }

    /// Waits until `condition` holds for the state, or fails after `timeout`.
    pub fn wait_for(&mut self, timeout: Duration, condition: impl Fn(&Value) -> bool) -> Result<Value, String> {
        let deadline = Instant::now() + timeout;
        loop {
            let state = self.state()?;
            if condition(&state) {
                return Ok(state);
            }
            if Instant::now() > deadline {
                return Err(format!("timed out; last state: {state}"));
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    }

    /// The stand-in's figures have arrived.
    fn wait_until_loaded(&mut self) -> Result<(), String> {
        self.wait_for(Duration::from_secs(30), |state| state["meter"]["limits"].as_u64().unwrap_or(0) > 0).map(drop)
    }

    /// Lines the app printed after the last answer (for example what it would restart).
    pub fn quit(mut self) -> Result<Vec<String>, String> {
        let _ = writeln!(self.stdin, "{}", json!({ "cmd": "quit" }));
        // Dropping an app that is still running kills it.
        self.wait_for_exit()?;
        Ok(self.lines.try_iter().collect())
    }

    pub fn has_exited(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(Some(_)))
    }

    pub fn remaining_output(&self) -> Vec<String> {
        self.lines.try_iter().collect()
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        if !self.has_exited() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn command(home: &Path) -> Command {
    let mut command = Command::new(app_binary());
    command.env("CLAUDEMETER_HOME", home).env("CLAUDEMETER_UI_TEST", "1").env("LOG_LEVEL", "warn");
    command
}

fn read_lines(stdout: std::process::ChildStdout) -> mpsc::Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    receiver
}

fn wait_for_window(pid: u32) -> Result<isize, String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Some(window) = desktop::test_window::find_window(pid) {
            return Ok(window);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("the app's window didn't appear".to_owned())
}
