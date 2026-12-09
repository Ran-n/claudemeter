/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.079168
+ Revised: 	2026/12/09 23:10:24.353615
*/

//! Rendered UI tests (Windows): the real app, hidden, on the stand-in usage.
//!
//! ```sh
//! cargo build -p claudemeter && cargo test -p claudemeter-ui-tests --test rendered [-- <name filter>]
//! ```
//!
//! `CLAUDEMETER_SHOW_TEST_WINDOW=1` shows the window while it runs. `CLAUDEMETER_UPDATE_BASELINES=1`
//! rewrites the baselines; open every rewritten image and check it before committing it.

mod about;
mod clicks;
mod gauges;
mod hiding;
mod screens;
mod updates;

use std::process::ExitCode;
use std::time::Instant;

/// A test that may use the shared app (screens and clicks) or start its own (hiding, updates).
pub type Case = (String, Box<dyn FnOnce(&mut Shared) -> Result<(), String>>);

/// One app process for every case that doesn't need its own environment.
pub struct Shared {
    pub app: Option<ui_tests::TestApp>,
    _home: ui_tests::Home,
}

impl Shared {
    fn start() -> Result<Shared, String> {
        let home = ui_tests::Home::new("screens")?;
        let app = home.launch(&[])?;
        Ok(Shared { app: Some(app), _home: home })
    }

    pub fn app(&mut self) -> &mut ui_tests::TestApp {
        self.app.as_mut().expect("the shared app is running")
    }
}

fn main() -> ExitCode {
    if !cfg!(windows) {
        println!("rendered UI tests run on Windows only; skipped");
        return ExitCode::SUCCESS;
    }
    let filter: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).collect();
    let groups =
        [screens::cases(), gauges::cases(), about::cases(), clicks::cases(), hiding::cases(), updates::cases()];
    let cases: Vec<Case> = groups
        .into_iter()
        .flatten()
        .filter(|(name, _)| filter.is_empty() || filter.iter().any(|f| name.contains(f.as_str())))
        .collect();
    let mut shared = match Shared::start() {
        Ok(shared) => shared,
        Err(error) => {
            eprintln!("the app couldn't be started: {error}");
            return ExitCode::FAILURE;
        }
    };
    let failures = run(cases, &mut shared);
    if failures == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Runs every case, then quits the shared app; how many failed.
fn run(cases: Vec<Case>, shared: &mut Shared) -> usize {
    let total = cases.len();
    let mut failures = 0;
    for (name, case) in cases {
        let started = Instant::now();
        match case(shared) {
            Ok(()) => println!("ok      {name} ({:.1} s)", started.elapsed().as_secs_f32()),
            Err(error) => {
                println!("FAILED  {name}: {error}");
                failures += 1;
            }
        }
    }
    if let Some(app) = shared.app.take()
        && let Err(error) = app.quit()
    {
        println!("FAILED  clean quit: {error}");
        failures += 1;
    }
    println!("\n{} of {total} passed", total.saturating_sub(failures));
    failures
}
