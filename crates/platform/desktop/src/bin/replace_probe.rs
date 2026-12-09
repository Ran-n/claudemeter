/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.849824
+ Revised: 	2026/12/09 17:10:26.849824
*/

//! Test helper: replaces its own program file with the file named on the command line.

fn main() {
    let Some(new_program) = std::env::args_os().nth(1) else {
        eprintln!("usage: claudemeter-replace-probe <new-program>");
        std::process::exit(2);
    };
    if let Err(error) = desktop::replace_running_program(std::path::Path::new(&new_program)) {
        eprintln!("could not replace: {error}");
        std::process::exit(1);
    }
}
